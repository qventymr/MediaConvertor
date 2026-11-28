//! Small native boundaries; application logic stays in safe, portable Rust.

mod ffi;
mod gui;
mod icon;
mod imaging;
mod progress;
mod shell;
mod shell_extension;
mod system;

pub(crate) use gui::{desktop, show_error};
pub(crate) use imaging::convert_image;
pub(crate) use progress::shell_progress;
pub(crate) use shell::{install_menu, uninstall_menu};
pub(crate) use shell_extension::module_path;
pub(crate) use system::{limit_worker, move_new, suppress_worker_error_dialogs};
