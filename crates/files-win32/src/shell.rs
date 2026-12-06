use crate::enumerator::to_wide_null;
use std::path::Path;
use std::process::Command;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    CMINVOKECOMMANDINFOEX, CMF_NORMAL, IContextMenu, IShellFolder, SEE_MASK_INVOKEIDLIST,
    SHBindToParent, SHCreateItemFromParsingName, SHELLEXECUTEINFOW, SHGetIDListFromObject,
    ShellExecuteExW, ShellExecuteW, IShellItem,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreatePopupMenu, DestroyMenu, GetCursorPos, SPI_SETDESKWALLPAPER, SPIF_SENDCHANGE,
    SPIF_UPDATEINIFILE, SW_SHOWNORMAL, SystemParametersInfoW, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    TrackPopupMenuEx,
};
use windows::core::{PCSTR, PCWSTR};

pub fn open_item_with_shell(path: &Path) -> Result<(), String> {
    let verb = to_wide_null("open");
    let file = to_wide_null(&path.to_string_lossy());
    let dir = path
        .parent()
        .map(|p| to_wide_null(&p.to_string_lossy()))
        .unwrap_or_else(|| to_wide_null(""));

    let res = unsafe {
        ShellExecuteW(
            HWND::default(),
            PCWSTR(verb.as_ptr()),
            PCWSTR(file.as_ptr()),
            PCWSTR::null(),
            PCWSTR(dir.as_ptr()),
            SW_SHOWNORMAL,
        )
    };
    if (res.0 as isize) <= 32 {
        Err(format!("ShellExecuteW failed for {}", path.display()))
    } else {
        Ok(())
    }
}

pub fn run_as_admin(path: &Path) -> Result<(), String> {
    let verb = to_wide_null("runas");
    let file = to_wide_null(&path.to_string_lossy());
    let dir = path
        .parent()
        .map(|p| to_wide_null(&p.to_string_lossy()))
        .unwrap_or_else(|| to_wide_null(""));

    let res = unsafe {
        ShellExecuteW(
            HWND::default(),
            PCWSTR(verb.as_ptr()),
            PCWSTR(file.as_ptr()),
            PCWSTR::null(),
            PCWSTR(dir.as_ptr()),
            SW_SHOWNORMAL,
        )
    };
    if (res.0 as isize) <= 32 {
        Err("Elevation was cancelled or failed".to_string())
    } else {
        Ok(())
    }
}

pub fn open_classic_properties(path: &Path) -> Result<(), String> {
    let verb = to_wide_null("properties");
    let file = to_wide_null(&path.to_string_lossy());
    let mut sei = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_INVOKEIDLIST,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    if let Err(e) = unsafe { ShellExecuteExW(&mut sei) } {
        return Err(format!("Failed to open Windows Properties: {e}"));
    }
    Ok(())
}

pub fn open_in_file_explorer(path: &Path) {
    use std::os::windows::process::CommandExt;
    if path.is_file() {
        let mut cmd = Command::new("explorer.exe");
        cmd.raw_arg(format!("/select,\"{}\"", path.display()));
        let _ = cmd.spawn();
    } else {
        let _ = Command::new("explorer.exe").arg(path).spawn();
    }
}

pub fn expand_windows_env_vars(input: &str) -> String {
    let mut out = input.to_string();
    for var in [
        "USERPROFILE",
        "APPDATA",
        "LOCALAPPDATA",
        "TEMP",
        "TMP",
        "WINDIR",
        "SystemRoot",
        "ProgramFiles",
        "ProgramFiles(x86)",
        "OneDrive",
    ] {
        let token = format!("%{var}%");
        if let Some(pos) = out.to_ascii_lowercase().find(&token.to_ascii_lowercase()) {
            if let Ok(val) = std::env::var(var) {
                out.replace_range(pos..pos + token.len(), &val);
            }
        }
    }
    out
}

pub fn eject_removable_drive(drive_root: &Path) -> Result<(), String> {
    let s = drive_root.to_string_lossy();
    let letter = s
        .chars()
        .next()
        .filter(|c| c.is_ascii_alphabetic())
        .ok_or_else(|| "Invalid drive letter".to_string())?;
    let script = format!(
        "(New-Object -comObject Shell.Application).Namespace(17).ParseName('{letter}:').InvokeVerb('Eject')"
    );
    let out = {
        use std::os::windows::process::CommandExt;
        Command::new("powershell.exe")
            .creation_flags(0x0800_0000)
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
            .output()
            .map_err(|e| format!("Eject failed: {e}"))?
    };
    if out.status.success() {
        Ok(())
    } else {
        Err("Could not eject drive".into())
    }
}

pub fn open_with_dialog(hwnd_raw: isize, path: &Path) {
    use windows::Win32::UI::Shell::{
        OAIF_ALLOW_REGISTRATION, OAIF_EXEC, OPENASINFO, SHOpenWithDialog,
    };
    let file_w = to_wide_null(&path.to_string_lossy());
    let info = OPENASINFO {
        pcszFile: PCWSTR(file_w.as_ptr()),
        pcszClass: PCWSTR::null(),
        oaifInFlags: OAIF_ALLOW_REGISTRATION | OAIF_EXEC,
    };
    let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
    if unsafe { SHOpenWithDialog(hwnd, &info) }.is_err() {
        let _ = Command::new("rundll32.exe")
            .args(["shell32.dll,OpenAs_RunDLL", &path.to_string_lossy()])
            .spawn();
    }
}

pub fn open_terminal_in(dir: &Path, terminal_app: &str, as_admin: bool) -> Result<(), String> {
    let dir_str = dir.to_string_lossy().to_string();
    if as_admin {
        let verb = to_wide_null("runas");
        let exe = to_wide_null(if terminal_app.is_empty() {
            "pwsh.exe"
        } else {
            terminal_app
        });
        let args_str = if terminal_app.to_ascii_lowercase().contains("wt") {
            format!("-d \"{}\"", dir_str)
        } else {
            format!("-NoExit -Command \"Set-Location -LiteralPath '{}'\"", dir_str)
        };
        let args = to_wide_null(&args_str);
        let wd = to_wide_null(&dir_str);
        let res = unsafe {
            ShellExecuteW(
                HWND::default(),
                PCWSTR(verb.as_ptr()),
                PCWSTR(exe.as_ptr()),
                PCWSTR(args.as_ptr()),
                PCWSTR(wd.as_ptr()),
                SW_SHOWNORMAL,
            )
        };
        if (res.0 as isize) <= 32 {
            return Err("Failed to launch elevated terminal".into());
        }
        return Ok(());
    }

    if terminal_app.to_ascii_lowercase().contains("wt") {
        if Command::new("wt.exe").args(["-d", &dir_str]).spawn().is_ok() {
            return Ok(());
        }
    }
    if Command::new("pwsh.exe")
        .current_dir(dir)
        .args(["-NoExit"])
        .spawn()
        .is_ok()
    {
        return Ok(());
    }
    Command::new("powershell.exe")
        .current_dir(dir)
        .args(["-NoExit"])
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to open terminal: {e}"))
}

pub fn run_with_powershell(script: &Path) -> Result<(), String> {
    Command::new("powershell.exe")
        .args(["-NoExit", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(script)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn open_in_ide(target: &Path, ide_cmd: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let cmd = if ide_cmd.trim().is_empty() { "code" } else { ide_cmd.trim() };
    Command::new(cmd)
        .creation_flags(0x0800_0000)
        .arg(target)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to launch IDE ({cmd}): {e}"))
}

pub fn edit_in_notepad(path: &Path) -> Result<(), String> {
    Command::new("notepad.exe")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn set_desktop_wallpaper(image_path: &Path) -> Result<(), String> {
    let wide = to_wide_null(&image_path.to_string_lossy());
    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            Some(wide.as_ptr() as *mut _),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    }
    .map_err(|e| format!("Failed to set wallpaper: {e}"))
}

pub fn open_storage_sense() {
    let _ = Command::new("explorer.exe")
        .arg("ms-settings:storagesense")
        .spawn();
}

pub fn spawn_new_app_window(initial_path: Option<&Path>) {
    if let Ok(exe) = std::env::current_exe() {
        let mut cmd = Command::new(exe);
        if let Some(p) = initial_path {
            cmd.arg(p);
        }
        let _ = cmd.spawn();
    }
}

/// Shows the native Windows Explorer shell context menu ("Show more options") for a path at the current cursor.
pub fn show_native_shell_context_menu(hwnd_raw: isize, path: &Path) -> Result<(), String> {
    let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
    let wide = to_wide_null(&path.to_string_lossy());
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None)
            .map_err(|e| format!("SHCreateItemFromParsingName failed: {e}"))?;
        let pidl = SHGetIDListFromObject(&item)
            .map_err(|e| format!("SHGetIDListFromObject failed: {e}"))?;

        let mut child_pidl: *mut ITEMIDLIST = std::ptr::null_mut();
        let parent: IShellFolder = SHBindToParent(pidl, Some(&mut child_pidl))
            .map_err(|e| format!("SHBindToParent failed: {e}"))?;

        let child_slice = [child_pidl as *const ITEMIDLIST];
        let ctx_menu: IContextMenu = parent
            .GetUIObjectOf(hwnd, &child_slice, None)
            .map_err(|e| format!("GetUIObjectOf IContextMenu failed: {e}"))?;

        let hmenu = CreatePopupMenu().map_err(|e| format!("CreatePopupMenu failed: {e}"))?;
        let _ = ctx_menu.QueryContextMenu(hmenu, 0, 1, 0x7FFF, CMF_NORMAL);

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let cmd = TrackPopupMenuEx(
            hmenu,
            (TPM_RETURNCMD | TPM_RIGHTBUTTON).0,
            pt.x,
            pt.y,
            hwnd,
            None,
        );
        if cmd.0 > 0 {
            let cmd_offset = (cmd.0 - 1) as usize;
            let info = CMINVOKECOMMANDINFOEX {
                cbSize: std::mem::size_of::<CMINVOKECOMMANDINFOEX>() as u32,
                hwnd,
                lpVerb: PCSTR(cmd_offset as *const u8),
                nShow: SW_SHOWNORMAL.0,
                ..Default::default()
            };
            let _ = ctx_menu.InvokeCommand(&info as *const _ as *const _);
        }
        let _ = DestroyMenu(hmenu);
        windows::Win32::System::Com::CoTaskMemFree(Some(pidl as *const _));
        CoUninitialize();
    }
    Ok(())
}
