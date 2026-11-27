//! Windows desktop conversion and silent Explorer commands share one bounded worker engine.

#[cfg(all(windows, not(target_pointer_width = "64")))]
compile_error!("MediaConvertor requires 64-bit Windows (x64 or ARM64)");

mod archives;
mod catalog;
mod cli;
mod convert;
mod data;
mod documents;
mod error;
mod external;
mod image_backend;
mod media;
mod pcm;
mod sheets;
mod subtitles;
mod text;
#[cfg(windows)]
mod windows;

use std::ffi::OsString;

/// Runs the console interface and returns its process exit code.
pub fn console_entry(args: impl Iterator<Item = OsString>) -> i32 {
    match cli::run(args.collect()) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("{error}");
            1
        }
    }
}

/// Opens the native desktop window, or handles a shell/worker command.
pub fn desktop_entry(args: impl Iterator<Item = OsString>) -> i32 {
    let args: Vec<_> = args.collect();
    if args.first().is_some_and(|arg| arg == "--worker") {
        return console_entry(args.into_iter());
    }
    if args.first().is_some_and(|arg| arg == "--shell-convert") {
        return cli::shell_convert(&args[1..]);
    }
    #[cfg(windows)]
    let result = windows::desktop(&args);
    #[cfg(not(windows))]
    let result = cli::run(args);
    match result {
        Ok(()) => 0,
        Err(error) => {
            #[cfg(windows)]
            windows::show_error(&error.to_string());
            #[cfg(not(windows))]
            eprintln!("{error}");
            1
        }
    }
}
