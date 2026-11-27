//! Reversible, per-user Explorer registration. No elevation or system-wide keys.

use super::system::{wide, wide_str};
use crate::{
    catalog,
    error::{Error, Result},
};
use std::{collections::BTreeSet, ffi::c_void, path::Path, ptr};

const KEY: &str = "Software\\Classes\\*\\shell\\MediaConvertor";
const HANDLER_KEY: &str = "Software\\Classes\\*\\shellex\\ContextMenuHandlers\\MediaConvertor";
const HKCU: *mut c_void = -2_147_483_647isize as *mut c_void;

struct Key(*mut c_void);
impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: this wrapper owns the open registry handle.
        unsafe {
            RegCloseKey(self.0);
        }
    }
}

fn create(path: &str) -> Result<Key> {
    let path = wide_str(path);
    let mut handle = ptr::null_mut();
    // SAFETY: HKCU is a predefined handle; all pointers have the documented sizes/lifetimes.
    let result = unsafe {
        RegCreateKeyExW(
            HKCU,
            path.as_ptr(),
            0,
            ptr::null_mut(),
            0,
            0x20006,
            ptr::null(),
            &mut handle,
            ptr::null_mut(),
        )
    };
    if result != 0 {
        return Err(Error::System {
            operation: "RegCreateKeyExW",
            code: result,
        });
    }
    Ok(Key(handle))
}

fn set(key: &Key, name: &str, value: &[u16]) -> Result<()> {
    let name = wide_str(name);
    let bytes = u32::try_from(value.len() * 2)
        .map_err(|_| Error::invalid("слишком длинная запись реестра"))?;
    // SAFETY: UTF-16 data includes its NUL, and bytes matches the slice length.
    let result =
        unsafe { RegSetValueExW(key.0, name.as_ptr(), 0, 1, value.as_ptr().cast(), bytes) };
    if result != 0 {
        return Err(Error::System {
            operation: "RegSetValueExW",
            code: result,
        });
    }
    Ok(())
}

pub(crate) fn install_menu(executable: &Path) -> Result<()> {
    let executable = std::fs::canonicalize(executable)
        .map_err(|e| Error::io("не найдено приложение", executable, e))?;
    if !executable.is_file()
        || !executable
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
    {
        return Err(Error::invalid("для пункта ПКМ нужен существующий EXE-файл"));
    }
    if !executable
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("mediaconvertor.exe"))
    {
        return Err(Error::invalid(
            "сохраните имя mediaconvertor.exe: обработчик Проводника запускает соседний EXE",
        ));
    }
    let dll = executable.with_file_name(super::shell_extension::LIBRARY_FILE);
    if !dll.is_file() {
        return Err(Error::invalid(
            "не найден обработчик меню рядом с EXE; нужен полный комплект приложения",
        ));
    }
    let dll = explorer_path(&wide(dll.as_os_str()))?;
    uninstall_menu()?;
    let class = format!(
        "Software\\Classes\\CLSID\\{}",
        super::shell_extension::CLSID_TEXT
    );
    let key = create(&class)?;
    set(&key, "", &wide_str("MediaConvertor Explorer menu"))?;
    let server = create(&format!("{class}\\InprocServer32"))?;
    set(&server, "", &dll)?;
    set(&server, "ThreadingModel", &wide_str("Apartment"))?;
    set(
        &create(HANDLER_KEY)?,
        "",
        &wide_str(super::shell_extension::CLSID_TEXT),
    )?;
    notify();
    Ok(())
}
fn explorer_path(path: &[u16]) -> Result<Vec<u16>> {
    // Shell verbs use DOS/UNC syntax; Rust canonical paths use the filesystem-only extended prefix.
    let prefix: Vec<u16> = "\\\\?\\".encode_utf16().collect();
    if !path.starts_with(&prefix) {
        return Ok(path.to_vec());
    }
    let unc: Vec<u16> = "UNC\\".encode_utf16().collect();
    let tail = &path[prefix.len()..];
    if tail.starts_with(&unc) {
        let mut normal: Vec<u16> = "\\\\".encode_utf16().collect();
        normal.extend_from_slice(&tail[unc.len()..]);
        return Ok(normal);
    }
    if tail.len() > 3 && tail[1] == u16::from(b':') && tail[2] == u16::from(b'\\') {
        return Ok(tail.to_vec());
    }
    Err(Error::invalid(
        "для Проводника поместите EXE в обычную папку диска или UNC-путь",
    ))
}

pub(crate) fn uninstall_menu() -> Result<()> {
    remove_key(KEY)?;
    remove_key(HANDLER_KEY)?;
    remove_key("Software\\Classes\\CLSID\\{B48FA4D0-27B1-4D1C-98D6-CB2D49227C63}")?;
    remove_key(&format!(
        "Software\\Classes\\CLSID\\{}",
        super::shell_extension::CLSID_TEXT
    ))?;
    let mut extensions = BTreeSet::new();
    for extension in catalog::extensions().keys() {
        extensions.insert(extension.rsplit('.').next().unwrap_or(extension).to_owned());
    }
    for extension in extensions {
        remove_key(&association_key(&extension))?;
    }
    notify();
    Ok(())
}

fn association_key(extension: &str) -> String {
    format!("Software\\Classes\\SystemFileAssociations\\.{extension}\\shell\\MediaConvertor")
}

fn remove_key(path: &str) -> Result<()> {
    let key = wide_str(path);
    // SAFETY: only our exact, namespaced subtree below HKCU is deleted.
    let result = unsafe { RegDeleteTreeW(HKCU, key.as_ptr()) };
    if result != 0 && result != 2 {
        return Err(Error::System {
            operation: "RegDeleteTreeW",
            code: result,
        });
    }
    Ok(())
}

fn notify() {
    // SAFETY: SHCNE_ASSOCCHANGED with SHCNF_IDLIST requires null item pointers.
    unsafe {
        SHChangeNotify(0x0800_0000, 0, ptr::null(), ptr::null());
    }
}

#[link(name = "advapi32")]
unsafe extern "system" {
    unsafe fn RegCreateKeyExW(
        key: *mut c_void,
        path: *const u16,
        reserved: u32,
        class: *mut u16,
        options: u32,
        access: u32,
        attributes: *const c_void,
        result: *mut *mut c_void,
        disposition: *mut u32,
    ) -> i32;
    unsafe fn RegSetValueExW(
        key: *mut c_void,
        name: *const u16,
        reserved: u32,
        kind: u32,
        data: *const u8,
        bytes: u32,
    ) -> i32;
    unsafe fn RegDeleteTreeW(key: *mut c_void, path: *const u16) -> i32;
    unsafe fn RegCloseKey(key: *mut c_void) -> i32;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explorer_commands_use_shell_paths_without_losing_unicode() {
        for (extended, normal) in [
            (
                "\\\\?\\C:\\Программа с пробелами\\app.exe",
                "C:\\Программа с пробелами\\app.exe",
            ),
            (
                "\\\\?\\UNC\\server\\share\\app.exe",
                "\\\\server\\share\\app.exe",
            ),
        ] {
            assert_eq!(
                explorer_path(&wide_str(extended)).unwrap(),
                wide_str(normal)
            );
        }
        assert!(explorer_path(&wide_str("\\\\?\\Volume{test}\\app.exe")).is_err());
    }
}
#[link(name = "shell32")]
unsafe extern "system" {
    unsafe fn SHChangeNotify(event: i32, flags: u32, item1: *const c_void, item2: *const c_void);
}
