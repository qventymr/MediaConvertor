//! ABI declarations used by the native window (Windows SDK winuser/commdlg/shellapi).

use std::ffi::c_void;
pub(super) type Handle = *mut c_void;
pub(super) type Hwnd = Handle;
pub(super) type WndProc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub(super) struct Point {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
pub(super) struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
#[repr(C)]
#[derive(Default)]
pub(super) struct Msg {
    pub hwnd: Hwnd,
    pub message: u32,
    pub wparam: usize,
    pub lparam: isize,
    pub time: u32,
    pub point: Point,
    pub private: u32,
}
#[repr(C)]
pub(super) struct WindowClass {
    pub size: u32,
    pub style: u32,
    pub proc: Option<WndProc>,
    pub class_extra: i32,
    pub window_extra: i32,
    pub instance: Handle,
    pub icon: Handle,
    pub cursor: Handle,
    pub background: Handle,
    pub menu: *const u16,
    pub class_name: *const u16,
    pub small_icon: Handle,
}
#[repr(C)]
pub(super) struct CreateStruct {
    pub params: *mut c_void,
    pub instance: Handle,
    pub menu: Handle,
    pub parent: Hwnd,
    pub cy: i32,
    pub cx: i32,
    pub y: i32,
    pub x: i32,
    pub style: i32,
    pub name: *const u16,
    pub class: *const u16,
    pub ex_style: u32,
}
#[repr(C)]
#[derive(Default)]
pub(super) struct MinMax {
    pub reserved: Point,
    pub max_size: Point,
    pub max_position: Point,
    pub min_track: Point,
    pub max_track: Point,
}
#[repr(C)]
pub(super) struct OpenFilename {
    pub size: u32,
    pub owner: Hwnd,
    pub instance: Handle,
    pub filter: *const u16,
    pub custom_filter: *mut u16,
    pub max_custom_filter: u32,
    pub filter_index: u32,
    pub file: *mut u16,
    pub max_file: u32,
    pub file_title: *mut u16,
    pub max_file_title: u32,
    pub initial_dir: *const u16,
    pub title: *const u16,
    pub flags: u32,
    pub file_offset: u16,
    pub file_extension: u16,
    pub default_extension: *const u16,
    pub custom_data: isize,
    pub hook: usize,
    pub template: *const u16,
    pub reserved: *mut c_void,
    pub reserved_word: u32,
    pub flags_ex: u32,
}
#[repr(C)]
pub(super) struct CommonControls {
    pub size: u32,
    pub classes: u32,
}
#[repr(C)]
pub(super) struct ScrollInfo {
    pub size: u32,
    pub mask: u32,
    pub min: i32,
    pub max: i32,
    pub page: u32,
    pub position: i32,
    pub track: i32,
}

#[link(name = "user32")]
unsafe extern "system" {
    pub(super) unsafe fn RegisterClassExW(class: *const WindowClass) -> u16;
    pub(super) unsafe fn CreateWindowExW(
        ex_style: u32,
        class: *const u16,
        name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        menu: Handle,
        instance: Handle,
        params: *mut c_void,
    ) -> Hwnd;
    pub(super) unsafe fn DefWindowProcW(
        hwnd: Hwnd,
        message: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize;
    pub(super) unsafe fn ShowWindow(hwnd: Hwnd, command: i32) -> i32;
    pub(super) unsafe fn UpdateWindow(hwnd: Hwnd) -> i32;
    pub(super) unsafe fn DestroyWindow(hwnd: Hwnd) -> i32;
    pub(super) unsafe fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
    pub(super) unsafe fn TranslateMessage(msg: *const Msg) -> i32;
    pub(super) unsafe fn DispatchMessageW(msg: *const Msg) -> isize;
    pub(super) unsafe fn IsDialogMessageW(hwnd: Hwnd, msg: *mut Msg) -> i32;
    pub(super) unsafe fn PostQuitMessage(exit: i32);
    pub(super) unsafe fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
    pub(super) unsafe fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
    pub(super) unsafe fn SendMessageW(
        hwnd: Hwnd,
        message: u32,
        wparam: usize,
        lparam: isize,
    ) -> isize;
    pub(super) unsafe fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
    pub(super) unsafe fn GetWindowTextW(hwnd: Hwnd, text: *mut u16, count: i32) -> i32;
    pub(super) unsafe fn GetWindowTextLengthW(hwnd: Hwnd) -> i32;
    pub(super) unsafe fn EnableWindow(hwnd: Hwnd, enabled: i32) -> i32;
    pub(super) unsafe fn MoveWindow(
        hwnd: Hwnd,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        repaint: i32,
    ) -> i32;
    pub(super) unsafe fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    pub(super) unsafe fn SetWindowPos(
        hwnd: Hwnd,
        after: Hwnd,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        flags: u32,
    ) -> i32;
    pub(super) unsafe fn LoadCursorW(instance: Handle, name: *const u16) -> Handle;
    pub(super) unsafe fn LoadIconW(instance: Handle, name: *const u16) -> Handle;
    pub(super) unsafe fn SetTimer(hwnd: Hwnd, id: usize, ms: u32, callback: usize) -> usize;
    pub(super) unsafe fn KillTimer(hwnd: Hwnd, id: usize) -> i32;
    pub(super) unsafe fn MessageBoxW(
        hwnd: Hwnd,
        text: *const u16,
        title: *const u16,
        kind: u32,
    ) -> i32;
    pub(super) unsafe fn SetFocus(hwnd: Hwnd) -> Hwnd;
    pub(super) unsafe fn GetDC(hwnd: Hwnd) -> Handle;
    pub(super) unsafe fn ReleaseDC(hwnd: Hwnd, dc: Handle) -> i32;
    pub(super) unsafe fn GetSysColorBrush(index: i32) -> Handle;
    pub(super) unsafe fn SetScrollInfo(
        hwnd: Hwnd,
        bar: i32,
        info: *const ScrollInfo,
        redraw: i32,
    ) -> i32;
    pub(super) unsafe fn GetScrollInfo(hwnd: Hwnd, bar: i32, info: *mut ScrollInfo) -> i32;
    pub(super) unsafe fn SystemParametersInfoW(
        action: u32,
        param: u32,
        value: *mut c_void,
        flags: u32,
    ) -> i32;
}
#[link(name = "gdi32")]
unsafe extern "system" {
    pub(super) unsafe fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strikeout: u32,
        charset: u32,
        precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> Handle;
    pub(super) unsafe fn DeleteObject(object: Handle) -> i32;
    pub(super) unsafe fn GetDeviceCaps(dc: Handle, index: i32) -> i32;
    pub(super) unsafe fn SetBkMode(dc: Handle, mode: i32) -> i32;
}
#[link(name = "kernel32")]
unsafe extern "system" {
    pub(super) unsafe fn GetModuleHandleW(name: *const u16) -> Handle;
}
#[link(name = "comctl32")]
unsafe extern "system" {
    pub(super) unsafe fn InitCommonControlsEx(controls: *const CommonControls) -> i32;
}
#[link(name = "comdlg32")]
unsafe extern "system" {
    pub(super) unsafe fn GetOpenFileNameW(dialog: *mut OpenFilename) -> i32;
    pub(super) unsafe fn CommDlgExtendedError() -> u32;
}
#[link(name = "shell32")]
unsafe extern "system" {
    pub(super) unsafe fn DragAcceptFiles(hwnd: Hwnd, accept: i32);
    pub(super) unsafe fn DragQueryFileW(
        drop: Handle,
        index: u32,
        path: *mut u16,
        count: u32,
    ) -> u32;
    pub(super) unsafe fn DragFinish(drop: Handle);
    pub(super) unsafe fn ShellExecuteW(
        hwnd: Hwnd,
        operation: *const u16,
        file: *const u16,
        params: *const u16,
        directory: *const u16,
        show: i32,
    ) -> Handle;
}
