//! A small COM context-menu handler builds the full cascade without the static 16-command cap.
#![allow(non_snake_case)]

use ::windows::{
    Win32::{
        Foundation::{
            CLASS_E_CLASSNOTAVAILABLE, CLASS_E_NOAGGREGATION, E_FAIL, E_INVALIDARG, E_POINTER,
            HMODULE, S_FALSE, S_OK,
        },
        System::{
            Com::{
                DVASPECT_CONTENT, FORMATETC, IClassFactory, IClassFactory_Impl, IDataObject,
                STGMEDIUM, TYMED_HGLOBAL,
            },
            LibraryLoader::{
                GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
                GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW,
                GetModuleHandleExW,
            },
            Ole::ReleaseStgMedium,
            Registry::HKEY,
        },
        UI::{
            Shell::{
                CMINVOKECOMMANDINFO, Common::ITEMIDLIST, DragQueryFileW, HDROP, IContextMenu,
                IContextMenu_Impl, IShellExtInit, IShellExtInit_Impl,
            },
            WindowsAndMessaging::{
                CreatePopupMenu, DestroyMenu, HMENU, InsertMenuItemW, MENUITEMINFOW, MIIM_BITMAP,
                MIIM_ID, MIIM_STRING, MIIM_SUBMENU,
            },
        },
    },
    core::{
        BOOL, Error, GUID, HRESULT, IUnknown, Interface, PCWSTR, PSTR, PWSTR, Ref, Result,
        implement,
    },
};
use std::{
    ffi::{OsString, c_void},
    os::windows::{ffi::OsStringExt, process::CommandExt},
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    process::{Command, Stdio},
    ptr,
    sync::{
        Mutex,
        atomic::{AtomicU32, Ordering},
    },
};

pub(crate) const CLSID_TEXT: &str = "{49004889-9FA4-45A7-ADDC-0616EC5DC00A}";
pub(crate) const LIBRARY_FILE: &str =
    concat!("mediaconvertor_shell_", env!("CARGO_PKG_VERSION"), ".dll");
const CLSID: GUID = GUID::from_u128(0x49004889_9fa4_45a7_addc_0616ec5dc00a);
static OBJECTS: AtomicU32 = AtomicU32::new(0);
static LOCKS: AtomicU32 = AtomicU32::new(0);

fn failure() -> Error {
    Error::from_hresult(E_FAIL)
}
fn guarded<T>(operation: impl FnOnce() -> Result<T>) -> Result<T> {
    catch_unwind(AssertUnwindSafe(operation)).map_err(|_| failure())?
}
struct Counted;
impl Counted {
    fn new() -> Self {
        OBJECTS.fetch_add(1, Ordering::Relaxed);
        Self
    }
}
impl Drop for Counted {
    fn drop(&mut self) {
        OBJECTS.fetch_sub(1, Ordering::Release);
    }
}

pub(crate) fn module_path() -> Option<PathBuf> {
    let mut module = HMODULE::default();
    let mut name = vec![0u16; 32768];
    // SAFETY: FROM_ADDRESS interprets this live code address as an address, not a string;
    // UNCHANGED_REFCOUNT borrows the module already containing this function.
    unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            PCWSTR(module_path as *const () as *const u16),
            &mut module,
        )
        .ok()?;
        let length = GetModuleFileNameW(Some(module), &mut name) as usize;
        if length == 0 || length >= name.len() {
            return None;
        }
        Some(PathBuf::from(OsString::from_wide(&name[..length])))
    }
}
fn executable() -> Result<PathBuf> {
    // Resolve against this DLL rather than shared COM registration: Explorer can
    // cache a prior module while a newer installation changes the CLSID path.
    let candidate = module_path()
        .ok_or_else(failure)?
        .with_file_name("mediaconvertor.exe");
    if !candidate.is_file() {
        return Err(failure());
    }
    Ok(candidate)
}
#[derive(Default)]
struct State {
    input: Option<PathBuf>,
    targets: Vec<String>,
}
#[implement(IShellExtInit, IContextMenu)]
struct Menu {
    state: Mutex<State>,
    bitmaps: Mutex<Vec<super::icon::MenuBitmap>>,
    _count: Counted,
}
impl Menu {
    fn new() -> Self {
        Self {
            state: Mutex::new(State::default()),
            bitmaps: Mutex::new(Vec::new()),
            _count: Counted::new(),
        }
    }
}
struct Medium(STGMEDIUM);
impl Drop for Medium {
    fn drop(&mut self) {
        // SAFETY: this medium came from a successful IDataObject::GetData and is released exactly once.
        unsafe { ReleaseStgMedium(&mut self.0) }
    }
}
impl IShellExtInit_Impl for Menu_Impl {
    fn Initialize(&self, _: *const ITEMIDLIST, data: Ref<IDataObject>, _: HKEY) -> Result<()> {
        guarded(|| {
            *self.state.lock().map_err(|_| failure())? = State::default();
            let format = FORMATETC {
                cfFormat: 15,
                dwAspect: DVASPECT_CONTENT.0,
                lindex: -1,
                tymed: TYMED_HGLOBAL.0 as u32,
                ..Default::default()
            };
            // SAFETY: format requests standard CF_HDROP; the shell owns a live IDataObject for this call.
            let medium = Medium(unsafe { data.ok()?.GetData(&format)? });
            if medium.0.tymed != TYMED_HGLOBAL.0 as u32 {
                return Ok(());
            }
            // SAFETY: TYMED_HGLOBAL selects this union member; DragQueryFileW reads standard CF_HDROP.
            unsafe {
                let drop = HDROP(medium.0.u.hGlobal.0);
                if DragQueryFileW(drop, u32::MAX, None) != 1 {
                    return Ok(());
                }
                let length = DragQueryFileW(drop, 0, None) as usize;
                if length == 0 || length >= 32768 {
                    return Ok(());
                }
                let mut path = vec![0u16; length + 1];
                let copied = DragQueryFileW(drop, 0, Some(&mut path)) as usize;
                if copied != length {
                    return Ok(());
                }
                self.state.lock().map_err(|_| failure())?.input =
                    Some(PathBuf::from(OsString::from_wide(&path[..copied])));
            }
            Ok(())
        })
    }
}
struct Popup(HMENU);
impl Drop for Popup {
    fn drop(&mut self) {
        if !self.0.0.is_null() {
            // SAFETY: Popup owns a menu not yet transferred to Explorer's parent menu.
            let _ = unsafe { DestroyMenu(self.0) };
        }
    }
}
impl IContextMenu_Impl for Menu_Impl {
    fn QueryContextMenu(
        &self,
        parent: HMENU,
        position: u32,
        first: u32,
        last: u32,
        flags: u32,
    ) -> HRESULT {
        let result = guarded(|| {
            if flags & 1 != 0 || last < first {
                return Ok(0);
            } // CMF_DEFAULTONLY
            let input = self.state.lock().map_err(|_| failure())?.input.clone();
            let Some(input) = input else {
                return Ok(0);
            };
            let Ok(source) = crate::catalog::identify(&input) else {
                return Ok(0);
            };
            let formats = crate::catalog::targets(&source);
            if formats.is_empty() || formats.len() > last.saturating_sub(first) as usize + 1 {
                return Ok(0);
            }
            // SAFETY: CreatePopupMenu returns a fresh owned menu, wrapped until transfer succeeds.
            let mut popup = Popup(unsafe { CreatePopupMenu()? });
            for (index, spec) in formats.iter().enumerate() {
                let mut label = super::system::wide_str(&spec.menu_label());
                let item = MENUITEMINFOW {
                    cbSize: size_of::<MENUITEMINFOW>() as u32,
                    fMask: MIIM_ID | MIIM_STRING,
                    wID: first + index as u32,
                    dwTypeData: PWSTR(label.as_mut_ptr()),
                    ..Default::default()
                };
                // SAFETY: the menu is owned and label lives until InsertMenuItemW copies it.
                unsafe {
                    InsertMenuItemW(popup.0, index as u32, true, &item)?;
                }
            }
            let mut label = super::system::wide_str("Конвертировать в MediaConvertor…");
            let bitmap = super::icon::menu_bitmap().ok();
            let handle = bitmap.as_ref().map(|bitmap| bitmap.0).unwrap_or_default();
            if let Some(bitmap) = bitmap {
                self.bitmaps.lock().map_err(|_| failure())?.push(bitmap);
            }
            let item = MENUITEMINFOW {
                cbSize: size_of::<MENUITEMINFOW>() as u32,
                fMask: MIIM_STRING | MIIM_SUBMENU | MIIM_BITMAP,
                hSubMenu: popup.0,
                hbmpItem: handle,
                dwTypeData: PWSTR(label.as_mut_ptr()),
                ..Default::default()
            };
            // SAFETY: Explorer supplied parent/position; strings and submenu are live for insertion.
            unsafe {
                InsertMenuItemW(parent, position, true, &item)?;
            }
            popup.0 = HMENU::default(); // The parent now owns and destroys the cascade.
            self.state.lock().map_err(|_| failure())?.targets = formats
                .iter()
                .map(|spec| spec.target.name.clone())
                .collect();
            Ok(formats.len() as i32)
        });
        match result {
            Ok(count) => HRESULT(count),
            Err(error) => error.code(),
        }
    }
    fn InvokeCommand(&self, info: *const CMINVOKECOMMANDINFO) -> Result<()> {
        guarded(|| {
            if info.is_null() {
                return Err(E_POINTER.into());
            }
            // SAFETY: COM requires a live CMINVOKECOMMANDINFO. Only its documented common prefix is read.
            let info = unsafe { &*info };
            let index = info.lpVerb.0 as usize;
            if index > u16::MAX as usize {
                return Err(E_INVALIDARG.into());
            }
            let (input, target) = {
                let state = self.state.lock().map_err(|_| failure())?;
                (
                    state.input.clone().ok_or_else(failure)?,
                    state
                        .targets
                        .get(index)
                        .cloned()
                        .ok_or_else(|| Error::from_hresult(E_INVALIDARG))?,
                )
            };
            Command::new(executable()?)
                .arg("--shell-convert")
                .arg(target)
                .arg(input)
                .creation_flags(0x0800_0000)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|_| failure())?;
            Ok(())
        })
    }
    fn GetCommandString(
        &self,
        index: usize,
        flags: u32,
        _: *const u32,
        output: PSTR,
        capacity: u32,
    ) -> Result<()> {
        guarded(|| {
            let target = self
                .state
                .lock()
                .map_err(|_| failure())?
                .targets
                .get(index)
                .cloned()
                .ok_or_else(|| Error::from_hresult(E_INVALIDARG))?;
            if flags & 3 == 2 {
                return Ok(());
            } // GCS_VALIDATEA/W
            if output.is_null() || capacity == 0 {
                return Err(E_POINTER.into());
            }
            let text = if flags & 3 == 0 {
                format!("mediaconvertor_{}", target.to_ascii_lowercase())
            } else {
                format!("MediaConvertor: {target}")
            };
            // SAFETY: Explorer supplies a writable buffer of capacity characters, UTF-16 for GCS_*W.
            unsafe {
                if flags & 4 != 0 {
                    let text: Vec<u16> = text
                        .encode_utf16()
                        .take(capacity as usize - 1)
                        .chain(Some(0))
                        .collect();
                    ptr::copy_nonoverlapping(text.as_ptr(), output.0.cast::<u16>(), text.len());
                } else {
                    let text: Vec<u8> = text
                        .bytes()
                        .take(capacity as usize - 1)
                        .chain(Some(0))
                        .collect();
                    ptr::copy_nonoverlapping(text.as_ptr(), output.0, text.len());
                }
            }
            Ok(())
        })
    }
}

#[implement(IClassFactory)]
struct Factory {
    _count: Counted,
}
impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<IUnknown>,
        iid: *const GUID,
        result: *mut *mut c_void,
    ) -> Result<()> {
        guarded(|| {
            if result.is_null() || iid.is_null() {
                return Err(E_POINTER.into());
            }
            // SAFETY: COM provides writable output storage and a live interface GUID.
            unsafe {
                *result = ptr::null_mut();
                if outer.is_some() {
                    return Err(CLASS_E_NOAGGREGATION.into());
                }
                let menu: IContextMenu = Menu::new().into();
                menu.query(iid, result).ok()
            }
        })
    }
    fn LockServer(&self, lock: BOOL) -> Result<()> {
        if lock.as_bool() {
            LOCKS.fetch_add(1, Ordering::Relaxed);
        } else {
            let mut count = LOCKS.load(Ordering::Relaxed);
            loop {
                if count == 0 {
                    return Err(failure());
                }
                match LOCKS.compare_exchange_weak(
                    count,
                    count - 1,
                    Ordering::Release,
                    Ordering::Relaxed,
                ) {
                    Ok(_) => break,
                    Err(actual) => count = actual,
                }
            }
        }
        Ok(())
    }
}

/// COM DLL entry point.
///
/// # Safety
/// The caller must provide valid GUID pointers and writable result storage, as required by COM.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllGetClassObject(
    class: *const GUID,
    iid: *const GUID,
    result: *mut *mut c_void,
) -> HRESULT {
    let outcome = guarded(|| {
        if class.is_null() || iid.is_null() || result.is_null() {
            return Err(E_POINTER.into());
        }
        // SAFETY: checked pointers satisfy the entry point's COM contract.
        unsafe {
            *result = ptr::null_mut();
            if *class != CLSID {
                return Err(CLASS_E_CLASSNOTAVAILABLE.into());
            }
            let factory: IClassFactory = Factory {
                _count: Counted::new(),
            }
            .into();
            factory.query(iid, result).ok()
        }
    });
    outcome.map_or_else(|error| error.code(), |()| S_OK)
}
/// Reports whether all COM objects and server locks have been released.
#[unsafe(no_mangle)]
pub extern "system" fn DllCanUnloadNow() -> HRESULT {
    if OBJECTS.load(Ordering::Acquire) == 0 && LOCKS.load(Ordering::Acquire) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}
