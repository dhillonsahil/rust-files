use files_core::BackdropMaterial;
use windows::Win32::Foundation::{BOOL, HWND};
use windows::Win32::Graphics::Dwm::{
    DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMSBT_AUTO, DWMSBT_MAINWINDOW,
    DWMSBT_NONE, DWMSBT_TABBEDWINDOW, DWMSBT_TRANSIENTWINDOW, DwmSetWindowAttribute,
};

pub fn apply_dwm_styling(hwnd_raw: isize, dark_mode: bool, material: BackdropMaterial) {
    let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
    if hwnd.0.is_null() {
        return;
    }
    let dark_val: BOOL = if dark_mode { TRUE_BOOL } else { FALSE_BOOL };
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark_val as *const _ as *const _,
            std::mem::size_of::<BOOL>() as u32,
        );
        let backdrop = match material {
            BackdropMaterial::Mica => DWMSBT_MAINWINDOW.0,
            BackdropMaterial::MicaAlt => DWMSBT_TABBEDWINDOW.0,
            BackdropMaterial::Acrylic => DWMSBT_TRANSIENTWINDOW.0,
            BackdropMaterial::Solid => DWMSBT_NONE.0,
        };
        let _ = DWMSBT_AUTO;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            &backdrop as *const _ as *const _,
            std::mem::size_of::<i32>() as u32,
        );
    }
}

const TRUE_BOOL: BOOL = BOOL(1);
const FALSE_BOOL: BOOL = BOOL(0);

fn read_hkcu_dword(subkey: &str, value_name: &str) -> Option<u32> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::System::Registry::{
        HKEY_CURRENT_USER, KEY_READ, REG_DWORD, RegCloseKey, RegOpenKeyExW, RegQueryValueExW,
    };
    use windows::core::PCWSTR;

    let subkey_w: Vec<u16> = std::ffi::OsStr::new(subkey)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let val_w: Vec<u16> = std::ffi::OsStr::new(value_name)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let mut hkey = Default::default();
    unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(subkey_w.as_ptr()), 0, KEY_READ, &mut hkey) }
        .ok()
        .ok()?;
    let mut dtype = REG_DWORD;
    let mut data = 0u32;
    let mut sz = 4u32;
    let ok = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(val_w.as_ptr()),
            None,
            Some(&mut dtype),
            Some(&mut data as *mut u32 as *mut u8),
            Some(&mut sz),
        )
    };
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    if ok.is_err() {
        None
    } else {
        Some(data)
    }
}

/// Reads Windows DWM AccentColor from HKCU\Software\Microsoft\Windows\DWM\AccentColor and returns `#RRGGBB`.
pub fn detect_windows_accent_hex() -> Option<String> {
    let abgr = read_hkcu_dword(r"Software\Microsoft\Windows\DWM", "AccentColor")?;
    if abgr == 0 {
        return None;
    }
    let r = (abgr & 0xFF) as u8;
    let g = ((abgr >> 8) & 0xFF) as u8;
    let b = ((abgr >> 16) & 0xFF) as u8;
    Some(format!("#{r:02X}{g:02X}{b:02X}"))
}

/// Reads HKCU\...\Personalize\AppsUseLightTheme directly via Win32 Registry API (no reg.exe process spawn).
pub fn detect_windows_dark_mode() -> bool {
    matches!(
        read_hkcu_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "AppsUseLightTheme"
        ),
        Some(0)
    )
}
