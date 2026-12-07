use crate::enumerator::to_wide_null;
use std::path::Path;
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits, GetObjectW, HBITMAP,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::UI::Shell::{
    IShellItemImageFactory, SHCreateItemFromParsingName, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON,
    SHGFI_SMALLICON, SHGFI_USEFILEATTRIBUTES, SHGetFileInfoW, SIIGBF_BIGGERSIZEOK,
    SIIGBF_INCACHEONLY, SIIGBF_RESIZETOFIT, SIIGBF_THUMBNAILONLY,
};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};
use windows::core::PCWSTR;

#[derive(Debug, Clone)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Extracts the Windows Shell icon for a file extension, folder, or path as RGBA pixels.
pub fn extract_shell_icon(path_or_ext: &str, is_dir: bool, large: bool) -> Option<RgbaImage> {
    let wide = to_wide_null(path_or_ext);
    let mut sfi = SHFILEINFOW::default();
    let mut flags = SHGFI_ICON | if large { SHGFI_LARGEICON } else { SHGFI_SMALLICON };
    let is_existing_path = Path::new(path_or_ext).exists();
    if !is_existing_path {
        flags |= SHGFI_USEFILEATTRIBUTES;
    }
    let attrs = if is_dir {
        windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_DIRECTORY
    } else {
        windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL
    };

    let res = unsafe {
        SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            attrs,
            Some(&mut sfi),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            flags,
        )
    };
    if res == 0 || sfi.hIcon.is_invalid() {
        return None;
    }
    let img = hicon_to_rgba(sfi.hIcon);
    unsafe {
        let _ = DestroyIcon(sfi.hIcon);
    }
    img
}

/// Extracts a high-resolution thumbnail (or icon fallback) for a real file path using IShellItemImageFactory.
pub fn extract_shell_thumbnail(path: &Path, target_px: i32, thumbnail_only: bool) -> Option<RgbaImage> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let wide = to_wide_null(&path.to_string_lossy());
    let factory: Result<IShellItemImageFactory, _> =
        unsafe { SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None) };
    let Ok(factory) = factory else {
        unsafe { CoUninitialize() };
        return None;
    };

    let size = SIZE {
        cx: target_px,
        cy: target_px,
    };
    // Try Windows Explorer's in-memory/disk thumbcache first (~0.2ms hit) before decoding.
    let mut hbmp = unsafe { factory.GetImage(size, SIIGBF_RESIZETOFIT | SIIGBF_INCACHEONLY) };
    if !matches!(&hbmp, Ok(b) if !b.is_invalid()) {
        let flags = if thumbnail_only {
            SIIGBF_RESIZETOFIT | SIIGBF_THUMBNAILONLY
        } else {
            SIIGBF_RESIZETOFIT | SIIGBF_BIGGERSIZEOK
        };
        hbmp = unsafe { factory.GetImage(size, flags) };
    }
    let result = match hbmp {
        Ok(bmp) if !bmp.is_invalid() => {
            let img = hbitmap_to_rgba(bmp);
            unsafe {
                let _ = DeleteObject(bmp);
            }
            img
        }
        _ => None,
    };
    unsafe { CoUninitialize() };
    result
}

fn hicon_to_rgba(hicon: HICON) -> Option<RgbaImage> {
    let mut info = ICONINFO::default();
    if unsafe { GetIconInfo(hicon, &mut info) }.is_err() {
        return None;
    }
    let img = if !info.hbmColor.is_invalid() {
        hbitmap_to_rgba(info.hbmColor)
    } else {
        None
    };
    unsafe {
        if !info.hbmColor.is_invalid() {
            let _ = DeleteObject(info.hbmColor);
        }
        if !info.hbmMask.is_invalid() {
            let _ = DeleteObject(info.hbmMask);
        }
    }
    img
}

pub fn hbitmap_to_rgba(hbm: HBITMAP) -> Option<RgbaImage> {
    let mut bmp = BITMAP::default();
    let got = unsafe {
        GetObjectW(
            hbm,
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bmp as *mut _ as *mut _),
        )
    };
    if got == 0 || bmp.bmWidth <= 0 || bmp.bmHeight <= 0 {
        return None;
    }
    let w = bmp.bmWidth;
    let h = bmp.bmHeight;

    let hdc = unsafe { CreateCompatibleDC(None) };
    if hdc.is_invalid() {
        return None;
    }

    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h, // top-down
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let mut pixels = vec![0u8; (w * h * 4) as usize];
    let lines = unsafe {
        GetDIBits(
            hdc,
            hbm,
            0,
            h as u32,
            Some(pixels.as_mut_ptr() as *mut _),
            &mut bmi,
            DIB_RGB_COLORS,
        )
    };
    unsafe {
        let _ = DeleteDC(hdc);
    }
    if lines == 0 {
        return None;
    }

    // BGRA -> RGBA
    let mut has_alpha = false;
    for chunk in pixels.chunks_exact_mut(4) {
        chunk.swap(0, 2);
        if chunk[3] != 0 {
            has_alpha = true;
        }
    }
    if !has_alpha {
        for chunk in pixels.chunks_exact_mut(4) {
            chunk[3] = 255;
        }
    }

    Some(RgbaImage {
        width: w as u32,
        height: h as u32,
        rgba: pixels,
    })
}
