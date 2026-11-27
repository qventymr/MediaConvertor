//! Process resource limits and non-replacing file publication.

use crate::error::{Error, Result};
use std::{
    ffi::{OsStr, c_void},
    io,
    os::windows::{ffi::OsStrExt, io::AsRawHandle},
    path::Path,
    process::Child,
    ptr,
};

pub(super) fn wide(value: &OsStr) -> Vec<u16> {
    value.encode_wide().chain(Some(0)).collect()
}
pub(super) fn wide_str(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(Some(0)).collect()
}

pub(crate) fn suppress_worker_error_dialogs() {
    // SAFETY: process-wide flags are set once at worker startup, before threads
    // or backend children exist. Children inherit this mode; no global OS setting changes.
    unsafe {
        SetErrorMode(GetErrorMode() | 0x8003); // critical errors, crash UI, missing-file UI
        let _ = WerSetFlags(32); // WER_FAULT_REPORTING_NO_UI for the worker itself
    }
}

pub(crate) fn move_new(source: &Path, target: &Path) -> io::Result<()> {
    let source = wide(source.as_os_str());
    let target = wide(target.as_os_str());
    // SAFETY: both paths are live, NUL-terminated UTF-16; flags omit REPLACE_EXISTING.
    if unsafe { MoveFileExW(source.as_ptr(), target.as_ptr(), 8) } == 0 {
        let error = io::Error::last_os_error();
        return Err(if matches!(error.raw_os_error(), Some(80 | 183)) {
            io::Error::new(io::ErrorKind::AlreadyExists, error)
        } else {
            error
        });
    }
    Ok(())
}

#[repr(C)]
#[derive(Default)]
struct BasicLimits {
    process_time: i64,
    job_time: i64,
    flags: u32,
    minimum_working_set: usize,
    maximum_working_set: usize,
    active_process_limit: u32,
    affinity: usize,
    priority_class: u32,
    scheduling_class: u32,
}
#[repr(C)]
#[derive(Default)]
struct IoCounters {
    read_ops: u64,
    write_ops: u64,
    other_ops: u64,
    read_bytes: u64,
    write_bytes: u64,
    other_bytes: u64,
}
#[repr(C)]
#[derive(Default)]
struct ExtendedLimits {
    basic: BasicLimits,
    io: IoCounters,
    process_memory_limit: usize,
    job_memory_limit: usize,
    peak_process_memory_used: usize,
    peak_job_memory_used: usize,
}

pub(crate) struct Job(*mut c_void);
impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: Job owns exactly this valid handle; KILL_ON_JOB_CLOSE terminates a lingering worker.
        unsafe {
            CloseHandle(self.0);
        }
    }
}

pub(crate) fn limit_worker(child: &Child) -> Result<Job> {
    // SAFETY: null security/name requests an unnamed handle with default security.
    let handle = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
    if handle.is_null() {
        return Err(last_error("CreateJobObjectW"));
    }
    let job = Job(handle);
    let mut limits = ExtendedLimits::default();
    limits.basic.flags = 0x2000 | 0x100 | 0x8; // kill on close, process memory, active process count
    limits.basic.active_process_limit = 8;
    limits.basic.flags |= 0x200; // total job memory, including LibreOffice / FFmpeg descendants
    limits.process_memory_limit = 1536 * 1024 * 1024;
    limits.job_memory_limit = 3 * 1024 * 1024 * 1024;
    // SAFETY: the pointer and byte size match JOBOBJECT_EXTENDED_LIMIT_INFORMATION (class 9).
    if unsafe {
        SetInformationJobObject(
            handle,
            9,
            &limits as *const _ as *const c_void,
            size_of::<ExtendedLimits>() as u32,
        )
    } == 0
    {
        return Err(last_error("SetInformationJobObject"));
    }
    // SAFETY: both the job and child process handles are live for this call.
    if unsafe { AssignProcessToJobObject(handle, child.as_raw_handle()) } == 0 {
        return Err(last_error("AssignProcessToJobObject"));
    }
    Ok(job)
}

pub(super) fn last_error(operation: &'static str) -> Error {
    Error::System {
        operation,
        code: io::Error::last_os_error().raw_os_error().unwrap_or(0),
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    unsafe fn GetErrorMode() -> u32;
    unsafe fn SetErrorMode(mode: u32) -> u32;
    unsafe fn WerSetFlags(flags: u32) -> i32;
    unsafe fn MoveFileExW(existing: *const u16, target: *const u16, flags: u32) -> i32;
    unsafe fn CreateJobObjectW(attributes: *const c_void, name: *const u16) -> *mut c_void;
    unsafe fn SetInformationJobObject(
        job: *mut c_void,
        class: i32,
        info: *const c_void,
        size: u32,
    ) -> i32;
    unsafe fn AssignProcessToJobObject(job: *mut c_void, process: *mut c_void) -> i32;
    unsafe fn CloseHandle(handle: *mut c_void) -> i32;
}
