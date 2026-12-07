use crate::enumerator::to_wide_null;
use crate::icons::hbitmap_to_rgba;
use files_core::{encode_rgba_png_data_url, ShellMenuItemDto, ShellMenuSessionDto};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{mpsc, OnceLock};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{
    BHID_SFObject, CMF_EXPLORE, CMF_NORMAL, CMINVOKECOMMANDINFOEX, GCS_VERBW, IContextMenu,
    IContextMenu2, IShellFolder, IShellItem, SEE_MASK_INVOKEIDLIST, SEE_MASK_UNICODE,
    SHBindToParent, SHCreateItemFromParsingName, SHELLEXECUTEINFOW, SHGetIDListFromObject,
    ShellExecuteExW, ShellExecuteW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreatePopupMenu, DestroyMenu, GetCursorPos, GetMenuItemCount, GetMenuItemInfoW, HMENU,
    MENUITEMINFOW, MFS_DISABLED, MFT_SEPARATOR, MIIM_BITMAP, MIIM_FTYPE, MIIM_ID, MIIM_STATE,
    MIIM_STRING, MIIM_SUBMENU, SPI_SETDESKWALLPAPER, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE,
    SW_SHOWNORMAL, SystemParametersInfoW, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenuEx,
    WM_INITMENUPOPUP,
};
use windows::core::{Interface, PCSTR, PCWSTR, PSTR, PWSTR};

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
        CoTaskMemFree(Some(pidl as *const _));
        CoUninitialize();
    }
    Ok(())
}

enum ShellMenuWorkerCmd {
    Query {
        hwnd_raw: isize,
        paths: Vec<PathBuf>,
        is_background: bool,
        reply: mpsc::Sender<Result<ShellMenuSessionDto, String>>,
    },
    Invoke {
        session_id: u64,
        cmd_id: u32,
        reply: mpsc::Sender<Result<(), String>>,
    },
    Close {
        session_id: u64,
    },
}

struct ActiveShellMenu {
    session_id: u64,
    ctx_menu: IContextMenu,
    hmenu: HMENU,
    hwnd: HWND,
    work_dir: String,
}

impl Drop for ActiveShellMenu {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyMenu(self.hmenu);
        }
    }
}

fn shell_menu_worker() -> &'static mpsc::Sender<ShellMenuWorkerCmd> {
    static WORKER: OnceLock<mpsc::Sender<ShellMenuWorkerCmd>> = OnceLock::new();
    WORKER.get_or_init(|| {
        let (tx, rx) = mpsc::channel::<ShellMenuWorkerCmd>();
        std::thread::spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            }
            let mut active: Option<ActiveShellMenu> = None;
            let mut next_id: u64 = 1;

            while let Ok(msg) = rx.recv() {
                match msg {
                    ShellMenuWorkerCmd::Query {
                        hwnd_raw,
                        paths,
                        is_background,
                        reply,
                    } => {
                        active = None;
                        let sid = next_id;
                        next_id += 1;
                        let res = unsafe {
                            build_shell_menu_on_sta(hwnd_raw, &paths, is_background, sid)
                        };
                        match res {
                            Ok((session, dto)) => {
                                active = Some(session);
                                let _ = reply.send(Ok(dto));
                            }
                            Err(e) => {
                                let _ = reply.send(Err(e));
                            }
                        }
                    }
                    ShellMenuWorkerCmd::Invoke {
                        session_id,
                        cmd_id,
                        reply,
                    } => {
                        let res = if let Some(sess) = active.as_ref() {
                            if sess.session_id == session_id {
                                unsafe { invoke_session_cmd(sess, cmd_id) }
                            } else {
                                Err("Shell menu session expired".into())
                            }
                        } else {
                            Err("No active shell menu session".into())
                        };
                        active = None;
                        let _ = reply.send(res);
                    }
                    ShellMenuWorkerCmd::Close { session_id } => {
                        if active.as_ref().map(|s| s.session_id == session_id).unwrap_or(false) {
                            active = None;
                        }
                    }
                }
            }

            drop(active);
            unsafe {
                CoUninitialize();
            }
        });
        tx
    })
}

fn clean_menu_label(raw: &str) -> String {
    let main = raw.split('\t').next().unwrap_or(raw);
    let mut out = String::with_capacity(main.len());
    let mut chars = main.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '&' {
            if chars.peek() == Some(&'&') {
                out.push('&');
                let _ = chars.next();
            }
        } else {
            out.push(ch);
        }
    }
    out.trim().to_string()
}

unsafe fn query_verb_string(ctx_menu: &IContextMenu, cmd_id: u32) -> String {
    if cmd_id == 0 || cmd_id > 0x7FFF {
        return String::new();
    }
    let mut buf = [0u16; 128];
    let ok = unsafe {
        ctx_menu
            .GetCommandString(
                (cmd_id - 1) as usize,
                GCS_VERBW,
                None,
                PSTR(buf.as_mut_ptr() as *mut u8),
                buf.len() as u32,
            )
            .is_ok()
    };
    if !ok {
        return String::new();
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len]).to_ascii_lowercase()
}

unsafe fn extract_hmenu_items(
    ctx_menu: &IContextMenu,
    cm2: Option<&IContextMenu2>,
    hmenu: HMENU,
    depth: u8,
) -> Vec<ShellMenuItemDto> {
    if depth > 2 {
        return Vec::new();
    }
    let count = unsafe { GetMenuItemCount(hmenu) };
    if count <= 0 {
        return Vec::new();
    }
    let limit = count.min(80) as u32;
    let mut out = Vec::new();

    for idx in 0..limit {
        let mut text_buf = [0u16; 256];
        let mut mii = MENUITEMINFOW {
            cbSize: std::mem::size_of::<MENUITEMINFOW>() as u32,
            fMask: MIIM_ID | MIIM_FTYPE | MIIM_STATE | MIIM_STRING | MIIM_SUBMENU | MIIM_BITMAP,
            dwTypeData: PWSTR(text_buf.as_mut_ptr()),
            cch: text_buf.len() as u32,
            ..Default::default()
        };
        if unsafe { GetMenuItemInfoW(hmenu, idx, true, &mut mii) }.is_err() {
            continue;
        }
        if (mii.fType.0 & MFT_SEPARATOR.0) != 0 {
            if !out.is_empty() && !out.last().map(|x: &ShellMenuItemDto| x.is_separator).unwrap_or(false) {
                out.push(ShellMenuItemDto {
                    id: 0,
                    label: String::new(),
                    verb: String::new(),
                    icon_data_url: None,
                    is_separator: true,
                    disabled: false,
                    children: Vec::new(),
                });
            }
            continue;
        }

        let len = text_buf.iter().position(|&c| c == 0).unwrap_or(0);
        let raw_label = String::from_utf16_lossy(&text_buf[..len]);
        let label = clean_menu_label(&raw_label);
        if label.is_empty() {
            continue;
        }

        let verb = unsafe { query_verb_string(ctx_menu, mii.wID) };
        let disabled = (mii.fState.0 & MFS_DISABLED.0) != 0;
        let icon_data_url = if (mii.hbmpItem.0 as usize) > 0x1000 {
            hbitmap_to_rgba(mii.hbmpItem)
                .and_then(|rgba| encode_rgba_png_data_url(rgba.width, rgba.height, &rgba.rgba))
        } else {
            None
        };

        let mut children = Vec::new();
        if !mii.hSubMenu.is_invalid() && depth < 2 {
            if let Some(c2) = cm2 {
                let _ = unsafe {
                    c2.HandleMenuMsg(
                        WM_INITMENUPOPUP,
                        WPARAM(mii.hSubMenu.0 as usize),
                        LPARAM(idx as isize),
                    )
                };
            }
            children = unsafe { extract_hmenu_items(ctx_menu, cm2, mii.hSubMenu, depth + 1) };
        }

        out.push(ShellMenuItemDto {
            id: mii.wID,
            label,
            verb,
            icon_data_url,
            is_separator: false,
            disabled,
            children,
        });
    }

    while out.last().map(|x| x.is_separator).unwrap_or(false) {
        out.pop();
    }
    out
}

unsafe fn build_shell_menu_on_sta(
    hwnd_raw: isize,
    paths: &[PathBuf],
    is_background: bool,
    session_id: u64,
) -> Result<(ActiveShellMenu, ShellMenuSessionDto), String> {
    if paths.is_empty() {
        return Err("No target path provided".into());
    }
    let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
    let mut pidls_to_free: Vec<*mut ITEMIDLIST> = Vec::new();

    let ctx_menu: IContextMenu = unsafe {
        if is_background {
            let wide = to_wide_null(&paths[0].to_string_lossy());
            let item: IShellItem = SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None)
                .map_err(|e| format!("SHCreateItemFromParsingName failed: {e}"))?;
            let folder: IShellFolder = item
                .BindToHandler(None, &BHID_SFObject)
                .map_err(|e| format!("BindToHandler IShellFolder failed: {e}"))?;
            folder
                .CreateViewObject(hwnd)
                .map_err(|e| format!("CreateViewObject IContextMenu failed: {e}"))?
        } else {
            let first_wide = to_wide_null(&paths[0].to_string_lossy());
            let first_item: IShellItem = SHCreateItemFromParsingName(PCWSTR(first_wide.as_ptr()), None)
                .map_err(|e| format!("SHCreateItemFromParsingName failed: {e}"))?;
            let first_pidl = SHGetIDListFromObject(&first_item)
                .map_err(|e| format!("SHGetIDListFromObject failed: {e}"))?;
            pidls_to_free.push(first_pidl);

            let mut first_child: *mut ITEMIDLIST = std::ptr::null_mut();
            let parent: IShellFolder = SHBindToParent(first_pidl, Some(&mut first_child))
                .map_err(|e| format!("SHBindToParent failed: {e}"))?;

            let mut child_ptrs: Vec<*const ITEMIDLIST> = vec![first_child as *const ITEMIDLIST];
            let first_parent_dir = paths[0].parent().map(|p| p.to_path_buf());
            for extra in paths.iter().skip(1).take(15) {
                if extra.parent().map(|p| p.to_path_buf()) != first_parent_dir {
                    continue;
                }
                let ew = to_wide_null(&extra.to_string_lossy());
                if let Ok(ei) = SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(ew.as_ptr()), None) {
                    if let Ok(epidl) = SHGetIDListFromObject(&ei) {
                        pidls_to_free.push(epidl);
                        let mut cpidl: *mut ITEMIDLIST = std::ptr::null_mut();
                        if SHBindToParent::<IShellFolder>(epidl, Some(&mut cpidl)).is_ok() && !cpidl.is_null() {
                            child_ptrs.push(cpidl as *const ITEMIDLIST);
                        }
                    }
                }
            }

            let res = parent
                .GetUIObjectOf(hwnd, &child_ptrs, None)
                .map_err(|e| format!("GetUIObjectOf IContextMenu failed: {e}"));
            for p in pidls_to_free.drain(..) {
                CoTaskMemFree(Some(p as *const _));
            }
            res?
        }
    };

    unsafe {
        for p in pidls_to_free {
            CoTaskMemFree(Some(p as *const _));
        }
    }

    let hmenu = unsafe { CreatePopupMenu() }.map_err(|e| format!("CreatePopupMenu failed: {e}"))?;
    let q_res = unsafe { ctx_menu.QueryContextMenu(hmenu, 0, 1, 0x7FFF, CMF_NORMAL | CMF_EXPLORE) };
    if let Err(e) = q_res {
        unsafe {
            let _ = DestroyMenu(hmenu);
        }
        return Err(format!("QueryContextMenu failed: {e}"));
    }

    let cm2: Option<IContextMenu2> = ctx_menu.cast().ok();
    let items = unsafe { extract_hmenu_items(&ctx_menu, cm2.as_ref(), hmenu, 0) };
    let work_dir = if is_background {
        paths[0].to_string_lossy().to_string()
    } else {
        paths[0]
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| paths[0].to_string_lossy().to_string())
    };

    let sess = ActiveShellMenu {
        session_id,
        ctx_menu,
        hmenu,
        hwnd,
        work_dir,
    };
    let dto = ShellMenuSessionDto { session_id, items };
    Ok((sess, dto))
}

unsafe fn invoke_session_cmd(sess: &ActiveShellMenu, cmd_id: u32) -> Result<(), String> {
    if cmd_id == 0 || cmd_id > 0x7FFF {
        return Err("Invalid shell menu command ID".into());
    }
    let cmd_offset = (cmd_id - 1) as usize;
    let dir_wide = to_wide_null(&sess.work_dir);
    let info = CMINVOKECOMMANDINFOEX {
        cbSize: std::mem::size_of::<CMINVOKECOMMANDINFOEX>() as u32,
        fMask: SEE_MASK_UNICODE,
        hwnd: sess.hwnd,
        lpVerb: PCSTR(cmd_offset as *const u8),
        lpVerbW: PCWSTR(cmd_offset as *const u16),
        lpDirectoryW: PCWSTR(dir_wide.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    unsafe {
        sess.ctx_menu
            .InvokeCommand(&info as *const _ as *const _)
            .map_err(|e| format!("InvokeCommand failed: {e}"))
    }
}

pub fn query_shell_context_menu(
    hwnd_raw: isize,
    paths: &[PathBuf],
    is_background: bool,
) -> Result<ShellMenuSessionDto, String> {
    let (reply_tx, reply_rx) = mpsc::channel();
    shell_menu_worker()
        .send(ShellMenuWorkerCmd::Query {
            hwnd_raw,
            paths: paths.to_vec(),
            is_background,
            reply: reply_tx,
        })
        .map_err(|e| e.to_string())?;
    reply_rx.recv().map_err(|e| e.to_string())?
}

pub fn invoke_shell_menu_item(session_id: u64, cmd_id: u32) -> Result<(), String> {
    let (reply_tx, reply_rx) = mpsc::channel();
    shell_menu_worker()
        .send(ShellMenuWorkerCmd::Invoke {
            session_id,
            cmd_id,
            reply: reply_tx,
        })
        .map_err(|e| e.to_string())?;
    reply_rx.recv().map_err(|e| e.to_string())?
}

pub fn close_shell_menu_session(session_id: u64) {
    let _ = shell_menu_worker().send(ShellMenuWorkerCmd::Close { session_id });
}
