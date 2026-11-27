//! Alpha-aware menu artwork and explicit ownership of GDI resources.
use ::windows::{
    Win32::{
        Foundation::{HINSTANCE, HMODULE},
        Graphics::Gdi::{
            BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection,
            DIB_RGB_COLORS, DeleteDC, DeleteObject, GdiFlush, HBITMAP, HDC, HGDIOBJ, SelectObject,
        },
        System::LibraryLoader::{
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            GetModuleHandleExW,
        },
        UI::{
            HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi},
            WindowsAndMessaging::{
                DI_NORMAL, DestroyIcon, DrawIconEx, GetForegroundWindow, HICON, IMAGE_ICON,
                LR_DEFAULTCOLOR, LoadImageW, SM_CXSMICON, SM_CYSMICON,
            },
        },
    },
    core::{Error, PCWSTR, Result},
};
use std::{ffi::c_void, ptr};

pub(super) struct MenuBitmap(pub(super) HBITMAP);
impl Drop for MenuBitmap {
    fn drop(&mut self) {
        // SAFETY: this object owns a bitmap deselected from its temporary DC before return.
        let _ = unsafe { DeleteObject(HGDIOBJ(self.0.0)) };
    }
}
struct Icon(HICON);
impl Drop for Icon {
    fn drop(&mut self) {
        // SAFETY: LoadImageW was called without LR_SHARED, transferring ownership to this wrapper.
        let _ = unsafe { DestroyIcon(self.0) };
    }
}
struct Dc(HDC);
impl Drop for Dc {
    fn drop(&mut self) {
        // SAFETY: this wrapper owns the memory DC returned by CreateCompatibleDC.
        let _ = unsafe { DeleteDC(self.0) };
    }
}
struct Selection<'a> {
    dc: &'a Dc,
    previous: HGDIOBJ,
}
impl Drop for Selection<'_> {
    fn drop(&mut self) {
        // SAFETY: dc is live and previous is the original bitmap replaced by this selection.
        unsafe {
            SelectObject(self.dc.0, self.previous);
        }
    }
}

pub(super) fn menu_bitmap() -> Result<MenuBitmap> {
    let mut module = HMODULE::default();
    // SAFETY: FROM_ADDRESS uses this function's live code address, without changing its module refcount.
    unsafe {
        GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            PCWSTR(menu_bitmap as *const () as *const u16),
            &mut module,
        )?;
    }
    // SAFETY: these APIs query the active window's DPI and return small-icon dimensions; no handles are owned.
    let (width, height) = unsafe {
        let dpi = GetDpiForWindow(GetForegroundWindow()).max(96);
        (
            GetSystemMetricsForDpi(SM_CXSMICON, dpi).clamp(16, 64),
            GetSystemMetricsForDpi(SM_CYSMICON, dpi).clamp(16, 64),
        )
    };
    // SAFETY: resource ordinal 101 identifies our embedded ICO; the module remains loaded for this callback.
    let icon = Icon(HICON(
        unsafe {
            LoadImageW(
                Some(HINSTANCE(module.0)),
                PCWSTR(101usize as *const u16),
                IMAGE_ICON,
                width,
                height,
                LR_DEFAULTCOLOR,
            )?
        }
        .0,
    ));
    // SAFETY: a null reference DC creates a new memory DC owned by this function.
    let dc = Dc(unsafe { CreateCompatibleDC(None) });
    if dc.0.0.is_null() {
        return Err(Error::from_thread());
    }
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut pixels: *mut c_void = ptr::null_mut();
    // SAFETY: info describes a bounded top-down 32-bit DIB; pixels receives its writable allocation.
    let bitmap = MenuBitmap(unsafe {
        CreateDIBSection(Some(dc.0), &info, DIB_RGB_COLORS, &mut pixels, None, 0)?
    });
    if pixels.is_null() {
        return Err(Error::from_thread());
    }
    // SAFETY: width/height are 16..64 and the 32-bit DIB has width*height*4 writable bytes.
    unsafe {
        ptr::write_bytes(pixels.cast::<u8>(), 0, (width * height * 4) as usize);
    }
    // SAFETY: both owned GDI objects are live; bitmap is not selected into any other DC.
    let previous = unsafe { SelectObject(dc.0, HGDIOBJ(bitmap.0.0)) };
    if previous.0.is_null() || previous.0 as isize == -1 {
        return Err(Error::from_thread());
    }
    let selected = Selection { dc: &dc, previous };
    // SAFETY: the selected DIB is large enough; DI_NORMAL preserves the embedded icon's alpha channel.
    unsafe {
        DrawIconEx(dc.0, 0, 0, icon.0, width, height, 0, None, DI_NORMAL)?;
    }
    // SAFETY: flush this thread's completed drawing before the bitmap is read by the menu.
    unsafe {
        GdiFlush().ok()?;
    }
    drop(selected);
    Ok(bitmap)
}
