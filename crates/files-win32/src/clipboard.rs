use crate::enumerator::to_wide_null;
use std::path::PathBuf;
use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND, POINT};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, RegisterClipboardFormatW,
    SetClipboardData,
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
use windows::Win32::System::Ole::CF_HDROP;
use windows::Win32::UI::Shell::{DROPFILES, DragQueryFileW, HDROP};
use windows::core::PCWSTR;

const DROPEFFECT_COPY: u32 = 1;
const DROPEFFECT_MOVE: u32 = 2;

pub fn copy_text_to_clipboard(text: &str) -> Result<(), String> {
    let wide = to_wide_null(text);
    let byte_len = wide.len() * 2;
    unsafe {
        OpenClipboard(HWND::default()).map_err(|e| e.to_string())?;
        let _ = EmptyClipboard();
        let hmem: HGLOBAL = GlobalAlloc(GMEM_MOVEABLE, byte_len).map_err(|e| {
            let _ = CloseClipboard();
            e.to_string()
        })?;
        let ptr = GlobalLock(hmem) as *mut u16;
        if !ptr.is_null() {
            std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
            let _ = GlobalUnlock(hmem);
        }
        const CF_UNICODETEXT: u32 = 13;
        let _ = SetClipboardData(CF_UNICODETEXT, HANDLE(hmem.0));
        let _ = CloseClipboard();
    }
    Ok(())
}

pub fn copy_files_to_clipboard(paths: &[PathBuf], is_cut: bool) -> Result<(), String> {
    if paths.is_empty() {
        return Ok(());
    }
    let mut wide_list: Vec<u16> = Vec::new();
    for p in paths {
        let mut w = to_wide_null(&p.to_string_lossy());
        wide_list.append(&mut w);
    }
    wide_list.push(0); // double-null terminator

    let header_size = std::mem::size_of::<DROPFILES>();
    let total_bytes = header_size + wide_list.len() * 2;

    unsafe {
        OpenClipboard(HWND::default()).map_err(|e| e.to_string())?;
        let _ = EmptyClipboard();

        let hdrop_mem = GlobalAlloc(GMEM_MOVEABLE, total_bytes).map_err(|e| {
            let _ = CloseClipboard();
            e.to_string()
        })?;
        let ptr = GlobalLock(hdrop_mem) as *mut u8;
        if !ptr.is_null() {
            let df = DROPFILES {
                pFiles: header_size as u32,
                pt: POINT { x: 0, y: 0 },
                fNC: false.into(),
                fWide: true.into(),
            };
            std::ptr::write(ptr as *mut DROPFILES, df);
            std::ptr::copy_nonoverlapping(
                wide_list.as_ptr(),
                ptr.add(header_size) as *mut u16,
                wide_list.len(),
            );
            let _ = GlobalUnlock(hdrop_mem);
        }
        let _ = SetClipboardData(CF_HDROP.0 as u32, HANDLE(hdrop_mem.0));

        let fmt_name = to_wide_null("Preferred DropEffect");
        let fmt_id = RegisterClipboardFormatW(PCWSTR(fmt_name.as_ptr()));
        if fmt_id != 0 {
            if let Ok(heffect) = GlobalAlloc(GMEM_MOVEABLE, 4) {
                let eptr = GlobalLock(heffect) as *mut u32;
                if !eptr.is_null() {
                    *eptr = if is_cut { DROPEFFECT_MOVE } else { DROPEFFECT_COPY };
                    let _ = GlobalUnlock(heffect);
                }
                let _ = SetClipboardData(fmt_id, HANDLE(heffect.0));
            }
        }

        let _ = CloseClipboard();
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct ClipboardFiles {
    pub paths: Vec<PathBuf>,
    pub is_move: bool,
}

pub fn read_files_from_clipboard() -> Option<ClipboardFiles> {
    unsafe {
        OpenClipboard(HWND::default()).ok()?;
        let handle = GetClipboardData(CF_HDROP.0 as u32);
        let Ok(h) = handle else {
            let _ = CloseClipboard();
            return None;
        };
        let hdrop = HDROP(h.0);
        let count = DragQueryFileW(hdrop, u32::MAX, None);
        let mut paths = Vec::with_capacity(count as usize);
        for i in 0..count {
            let len = DragQueryFileW(hdrop, i, None);
            if len > 0 {
                let mut buf = vec![0u16; (len + 1) as usize];
                DragQueryFileW(hdrop, i, Some(&mut buf));
                let str_len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                paths.push(PathBuf::from(String::from_utf16_lossy(&buf[..str_len])));
            }
        }

        let mut is_move = false;
        let fmt_name = to_wide_null("Preferred DropEffect");
        let fmt_id = RegisterClipboardFormatW(PCWSTR(fmt_name.as_ptr()));
        if fmt_id != 0 {
            if let Ok(heff) = GetClipboardData(fmt_id) {
                let ptr = GlobalLock(HGLOBAL(heff.0)) as *const u32;
                if !ptr.is_null() {
                    is_move = (*ptr & DROPEFFECT_MOVE) != 0;
                    let _ = GlobalUnlock(HGLOBAL(heff.0));
                }
            }
        }

        let _ = CloseClipboard();
        if paths.is_empty() {
            None
        } else {
            Some(ClipboardFiles { paths, is_move })
        }
    }
}
