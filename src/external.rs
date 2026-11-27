//! Trusted bundled tools run with fixed arguments inside the worker's Windows job.

use crate::error::{Error, Result};
use std::{
    ffi::OsString,
    fs::{self, OpenOptions},
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};

pub(crate) fn tool(relative: &str) -> Option<PathBuf> {
    #[cfg(windows)]
    let executable = crate::windows::module_path().or_else(|| std::env::current_exe().ok())?;
    #[cfg(not(windows))]
    let executable = std::env::current_exe().ok()?;
    if let Some(parent) = executable.parent() {
        let path = parent.join("tools").join(relative);
        if path.is_file() {
            return Some(path);
        }
    }
    let project = Path::new(env!("CARGO_MANIFEST_DIR"));
    if executable.starts_with(project.join("target")) {
        let path = project.join("tools").join(relative);
        if path.is_file() {
            return Some(path);
        }
    }
    None
}

pub(crate) fn required(relative: &str) -> Result<PathBuf> {
    tool(relative).ok_or_else(|| {
        Error::Unavailable(format!(
            "не найден tools/{relative}; восстановите комплект приложения"
        ))
    })
}

pub(crate) fn native_path(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::{OsStrExt, OsStringExt};
        let value: Vec<u16> = path.as_os_str().encode_wide().collect();
        let prefix: Vec<u16> = "\\\\?\\".encode_utf16().collect();
        if let Some(tail) = value.strip_prefix(prefix.as_slice()) {
            let unc: Vec<u16> = "UNC\\".encode_utf16().collect();
            if let Some(rest) = tail.strip_prefix(unc.as_slice()) {
                let mut normal: Vec<u16> = "\\\\".encode_utf16().collect();
                normal.extend_from_slice(rest);
                return PathBuf::from(OsString::from_wide(&normal));
            }
            if tail.len() > 3 && tail[1] == u16::from(b':') {
                return PathBuf::from(OsString::from_wide(tail));
            }
        }
    }
    path.to_path_buf()
}

struct Child(std::process::Child);
impl Drop for Child {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub(crate) fn capture(
    executable: &Path,
    args: &[OsString],
    work: &Path,
    label: &str,
    timeout: Duration,
) -> Result<Vec<u8>> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let stdout = work.join(format!("tool-{id}.out"));
    let stderr = work.join(format!("tool-{id}.err"));
    let open = |path: &Path| {
        OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(path)
            .map_err(|e| Error::io("не удалось создать журнал инструмента", path, e))
    };
    let mut command = Command::new(native_path(executable));
    if executable
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case("python.exe"))
    {
        if let Some(parent) = executable.parent() {
            command.env("PYTHONPATH", native_path(parent));
        }
        command
            .env("PYTHONNOUSERSITE", "1")
            .env("PYTHONDONTWRITEBYTECODE", "1");
    }
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::from(open(&stdout)?))
        .stderr(Stdio::from(open(&stderr)?))
        .current_dir(work);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let mut child = Child(
        command
            .spawn()
            .map_err(|e| Error::io("не удалось запустить инструмент", executable, e))?,
    );
    let start = Instant::now();
    loop {
        if start.elapsed() > timeout {
            return Err(Error::Timeout);
        }
        for path in [&stdout, &stderr] {
            if fs::metadata(path).is_ok_and(|m| m.len() > 1024 * 1024) {
                return Err(Error::Limit(format!(
                    "{label}: слишком большой ответ инструмента"
                )));
            }
        }
        if let Some(status) = child
            .0
            .try_wait()
            .map_err(|e| Error::io("не удалось проверить инструмент", executable, e))?
        {
            if !status.success() {
                let message = read_log(&stderr)?;
                let text = String::from_utf8_lossy(&message);
                let brief: String = text.chars().take(2400).collect();
                return Err(Error::invalid(format!(
                    "{label}: {} ({status})",
                    brief.trim()
                )));
            }
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    read_log(&stdout)
}

fn read_log(path: &Path) -> Result<Vec<u8>> {
    let file =
        fs::File::open(path).map_err(|e| Error::io("не удалось прочитать журнал", path, e))?;
    let mut bytes = Vec::new();
    file.take(1024 * 1024 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| Error::io("не удалось прочитать журнал", path, e))?;
    if bytes.len() > 1024 * 1024 {
        return Err(Error::Limit("ответ инструмента больше 1 МиБ".into()));
    }
    Ok(bytes)
}

pub(crate) fn args(values: &[&str]) -> Vec<OsString> {
    values.iter().map(OsString::from).collect()
}
