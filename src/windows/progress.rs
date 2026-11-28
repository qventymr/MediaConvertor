//! A modeless Shell progress dialog keeps cancellation responsive during conversion.

use crate::{
    convert::{self, ConversionResult, Request},
    error::{Error, Result},
};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
            CoUninitialize,
        },
        UI::Shell::{
            CLSID_ProgressDialog, IProgressDialog, PROGDLG_MARQUEEPROGRESS, PROGDLG_NOMINIMIZE,
            PROGDLG_NOTIME,
        },
    },
    core::{IUnknown, PCWSTR, w},
};

const SHOW_DELAY: Duration = Duration::from_millis(400);

fn system_error(operation: &'static str, error: windows::core::Error) -> Error {
    Error::System {
        operation,
        code: error.code().0,
    }
}

struct Apartment;
impl Apartment {
    fn new() -> Result<Self> {
        // SAFETY: the shell-command thread initializes its own apartment once. Both S_OK
        // and S_FALSE require the matching CoUninitialize in Apartment::drop.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
            .ok()
            .map_err(|error| system_error("CoInitializeEx", error))?;
        Ok(Self)
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: this guard follows a successful initialization on this same thread.
        unsafe { CoUninitialize() };
    }
}

struct Progress {
    // Fields drop in declaration order: release the interface before its COM apartment.
    dialog: IProgressDialog,
    _apartment: Apartment,
}
impl Progress {
    fn new(request: &Request) -> Result<Self> {
        let apartment = Apartment::new()?;
        // SAFETY: COM is initialized on this thread; the system class implements IProgressDialog.
        let dialog = unsafe {
            CoCreateInstance::<_, IProgressDialog>(
                &CLSID_ProgressDialog,
                None::<&IUnknown>,
                CLSCTX_INPROC_SERVER,
            )
        }
        .map_err(|error| system_error("CoCreateInstance(ProgressDialog)", error))?;
        let progress = Self {
            dialog,
            _apartment: apartment,
        };
        let line = super::system::wide_str(&format!("Конвертация в {}…", request.target));
        let filename = super::system::wide(
            request
                .input
                .file_name()
                .unwrap_or(request.input.as_os_str()),
        );
        let configure = || -> windows::core::Result<()> {
            // SAFETY: all strings are live and NUL-terminated for these copying calls.
            // The modeless system dialog owns its UI thread and does not block Explorer.
            unsafe {
                progress.dialog.SetTitle(w!("MediaConvertor"))?;
                progress
                    .dialog
                    .SetLine(1, PCWSTR(line.as_ptr()), false, None)?;
                progress
                    .dialog
                    .SetLine(2, PCWSTR(filename.as_ptr()), true, None)?;
                progress
                    .dialog
                    .SetCancelMsg(w!("Отмена конвертации…"), None)?;
                progress.dialog.StartProgressDialog(
                    None,
                    None::<&IUnknown>,
                    PROGDLG_MARQUEEPROGRESS | PROGDLG_NOTIME | PROGDLG_NOMINIMIZE,
                    None,
                )?;
            }
            Ok(())
        };
        configure().map_err(|error| system_error("IProgressDialog", error))?;
        Ok(progress)
    }

    fn cancelled(&self) -> bool {
        // SAFETY: the live interface is used only on its initializing thread.
        unsafe { self.dialog.HasUserCancelled().as_bool() }
    }
}
impl Drop for Progress {
    fn drop(&mut self) {
        // SAFETY: stopping our own dialog joins its UI before the interface/apartment drop.
        let _ = unsafe { self.dialog.StopProgressDialog() };
    }
}

pub(crate) fn shell_progress(request: &Request) -> Result<ConversionResult> {
    let cancelled = AtomicBool::new(false);
    let started = Instant::now();
    let mut progress = None;
    convert::run_with_progress(request, &cancelled, || {
        if progress.is_none() && started.elapsed() >= SHOW_DELAY {
            progress = Some(Progress::new(request)?);
        }
        if progress.as_ref().is_some_and(Progress::cancelled) {
            cancelled.store(true, Ordering::Relaxed);
        }
        Ok(())
    })
}
