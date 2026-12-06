use files_core::{
    CloudDriveInfo, DriveInfo, DriveKind, LibraryInfo, PinnedFolder, WslDistroInfo,
};
use std::collections::HashSet;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use windows::Win32::Storage::FileSystem::{
    GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW,
};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, REG_SZ, RegCloseKey, RegEnumKeyExW,
    RegOpenKeyExW, RegQueryValueExW,
};
use windows::core::PCWSTR;

fn wide_null(s: &str) -> Vec<u16> {
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

pub fn list_drives() -> Vec<DriveInfo> {
    let mask = unsafe { GetLogicalDrives() };
    let mut drives = Vec::new();

    for i in 0..26 {
        if (mask & (1 << i)) == 0 {
            continue;
        }
        let letter = (b'A' + i as u8) as char;
        let root_str = format!("{letter}:\\");
        let root_wide = wide_null(&root_str);

        let dtype = unsafe { GetDriveTypeW(PCWSTR(root_wide.as_ptr())) };
        let kind = match dtype {
            2 => DriveKind::Removable,
            3 => DriveKind::Fixed,
            4 => DriveKind::Network,
            5 => DriveKind::Optical,
            6 => DriveKind::RamDisk,
            _ => DriveKind::Unknown,
        };

        let mut vol_name = [0u16; 260];
        let mut fs_name = [0u16; 64];
        let ok_vol = unsafe {
            GetVolumeInformationW(
                PCWSTR(root_wide.as_ptr()),
                Some(&mut vol_name),
                None,
                None,
                None,
                Some(&mut fs_name),
            )
        }
        .is_ok();

        let label = if ok_vol {
            let len = vol_name.iter().position(|&c| c == 0).unwrap_or(0);
            String::from_utf16_lossy(&vol_name[..len])
        } else {
            String::new()
        };

        let filesystem = if ok_vol {
            let len = fs_name.iter().position(|&c| c == 0).unwrap_or(0);
            String::from_utf16_lossy(&fs_name[..len])
        } else {
            String::new()
        };

        let mut free_bytes = 0u64;
        let mut total_bytes = 0u64;
        unsafe {
            let _ = GetDiskFreeSpaceExW(
                PCWSTR(root_wide.as_ptr()),
                None,
                Some(&mut total_bytes),
                Some(&mut free_bytes),
            );
        }

        let display_name = if label.is_empty() {
            format!("{} ({letter}:)", kind.label())
        } else {
            format!("{label} ({letter}:)")
        };

        drives.push(DriveInfo {
            path: PathBuf::from(&root_str),
            name: display_name,
            label,
            filesystem,
            kind,
            total_bytes,
            free_bytes,
        });
    }

    drives
}

pub fn list_cloud_drives() -> Vec<CloudDriveInfo> {
    let mut out = Vec::new();
    let mut seen_paths: HashSet<String> = HashSet::new();

    let mut push_if_valid = |provider: &str, account: &str, path: PathBuf| {
        if path.exists() {
            let key = path.to_string_lossy().to_ascii_lowercase();
            if seen_paths.insert(key) {
                out.push(CloudDriveInfo {
                    provider: provider.to_string(),
                    account_name: account.to_string(),
                    path,
                });
            }
        }
    };

    // OneDrive env vars
    for (env_var, label) in [
        ("OneDrive", "OneDrive"),
        ("OneDriveConsumer", "OneDrive Personal"),
        ("OneDriveCommercial", "OneDrive Work"),
    ] {
        if let Ok(val) = std::env::var(env_var) {
            push_if_valid("OneDrive", label, PathBuf::from(val));
        }
    }

    // OneDrive registry accounts
    for sub in read_hkcu_subkeys(r"Software\Microsoft\OneDrive\Accounts") {
        let key_path = format!(r"Software\Microsoft\OneDrive\Accounts\{sub}");
        if let Some(folder) = read_hkcu_string(&key_path, "UserFolder") {
            let name = read_hkcu_string(&key_path, "DisplayName").unwrap_or_else(|| sub.clone());
            push_if_valid("OneDrive", &name, PathBuf::from(folder));
        }
    }

    if let Ok(profile) = std::env::var("USERPROFILE") {
        let home = PathBuf::from(&profile);
        push_if_valid("Dropbox", "Dropbox", home.join("Dropbox"));
        push_if_valid("Google Drive", "Google Drive", home.join("Google Drive"));
        push_if_valid("iCloud Drive", "iCloud Drive", home.join("iCloudDrive"));
        push_if_valid("Box", "Box", home.join("Box"));
        push_if_valid("Nextcloud", "Nextcloud", home.join("Nextcloud"));
        push_if_valid("Proton Drive", "Proton Drive", home.join("Proton Drive"));
    }

    // Google Drive DriveFS virtual drive letter
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let drive_fs = PathBuf::from(local).join("Google").join("DriveFS");
        if drive_fs.exists() {
            for drive in list_drives() {
                if drive.label.to_ascii_lowercase().contains("google drive") {
                    push_if_valid("Google Drive", &drive.name, drive.path);
                }
            }
        }
    }

    out
}

pub fn list_wsl_distros() -> Vec<WslDistroInfo> {
    let mut out = Vec::new();
    let default_guid = read_hkcu_string(
        r"Software\Microsoft\Windows\CurrentVersion\Lxss",
        "DefaultDistribution",
    );
    for sub in read_hkcu_subkeys(r"Software\Microsoft\Windows\CurrentVersion\Lxss") {
        let key = format!(r"Software\Microsoft\Windows\CurrentVersion\Lxss\{sub}");
        if let Some(name) = read_hkcu_string(&key, "DistributionName") {
            let is_default = default_guid
                .as_deref()
                .map(|g| g.eq_ignore_ascii_case(&sub))
                .unwrap_or(false);
            let path = PathBuf::from(format!(r"\\wsl.localhost\{name}"));
            out.push(WslDistroInfo {
                name,
                path,
                is_default,
            });
        }
    }
    out
}

pub fn list_libraries() -> Vec<LibraryInfo> {
    let mut out = Vec::new();
    let Ok(appdata) = std::env::var("APPDATA") else {
        return out;
    };
    let lib_dir = PathBuf::from(appdata)
        .join("Microsoft")
        .join("Windows")
        .join("Libraries");
    let Ok(entries) = fs::read_dir(&lib_dir) else {
        return out;
    };
    for e in entries.flatten() {
        let p = e.path();
        if p.extension().and_then(|s| s.to_str()) == Some("library-ms") {
            let name = p
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            let folders = parse_library_ms_folders(&p);
            out.push(LibraryInfo {
                name,
                path: p,
                folders,
            });
        }
    }
    out
}

fn parse_library_ms_folders(path: &Path) -> Vec<PathBuf> {
    let Ok(xml) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut folders = Vec::new();
    let mut rest = xml.as_str();
    while let Some(start) = rest.find("<url>") {
        let after = &rest[start + 5..];
        if let Some(end) = after.find("</url>") {
            let raw = &after[..end];
            if !raw.starts_with("knownfolder:") {
                folders.push(PathBuf::from(raw));
            }
            rest = &after[end + 6..];
        } else {
            break;
        }
    }
    folders
}

pub fn default_quick_access_folders() -> Vec<PinnedFolder> {
    let home = PathBuf::from(std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\".into()));
    let candidates = [
        ("Desktop", home.join("Desktop"), "desktop"),
        ("Downloads", home.join("Downloads"), "downloads"),
        ("Documents", home.join("Documents"), "documents"),
        ("Pictures", home.join("Pictures"), "pictures"),
        ("Music", home.join("Music"), "music"),
        ("Videos", home.join("Videos"), "videos"),
    ];
    candidates
        .into_iter()
        .filter(|(_, p, _)| p.exists())
        .map(|(n, p, icon)| PinnedFolder {
            name: n.to_string(),
            path: p,
            icon_hint: Some(icon.to_string()),
        })
        .collect()
}

pub fn list_recent_files(limit: usize) -> Vec<PathBuf> {
    let Ok(appdata) = std::env::var("APPDATA") else {
        return Vec::new();
    };
    let recent_dir = PathBuf::from(appdata)
        .join("Microsoft")
        .join("Windows")
        .join("Recent");
    let Ok(entries) = fs::read_dir(&recent_dir) else {
        return Vec::new();
    };
    let mut items: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if p.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("lnk")).unwrap_or(false) {
            if let Ok(meta) = entry.metadata() {
                let mtime = meta.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH);
                if let Some(target) = crate::operations::resolve_shortcut_target(&p) {
                    if target.is_file() {
                        items.push((mtime, target));
                    }
                }
            }
        }
    }
    items.sort_by(|a, b| b.0.cmp(&a.0));
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (_, p) in items {
        let key = p.to_string_lossy().to_ascii_lowercase();
        if seen.insert(key) {
            out.push(p);
            if out.len() >= limit {
                break;
            }
        }
    }
    out
}

fn read_hkcu_subkeys(subkey: &str) -> Vec<String> {
    let mut out = Vec::new();
    let wide = wide_null(subkey);
    let mut hkey = Default::default();
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(wide.as_ptr()), 0, KEY_READ, &mut hkey) }.is_err() {
        return out;
    }
    let mut index = 0u32;
    let mut buf = [0u16; 256];
    loop {
        let mut len = buf.len() as u32;
        let res = unsafe {
            RegEnumKeyExW(
                hkey,
                index,
                windows::core::PWSTR(buf.as_mut_ptr()),
                &mut len,
                None,
                windows::core::PWSTR::null(),
                None,
                None,
            )
        };
        if res.is_err() {
            break;
        }
        out.push(String::from_utf16_lossy(&buf[..len as usize]));
        index += 1;
    }
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    out
}

fn read_hkcu_string(subkey: &str, value_name: &str) -> Option<String> {
    let _ = HKEY_LOCAL_MACHINE;
    let key_w = wide_null(subkey);
    let val_w = wide_null(value_name);
    let mut hkey = Default::default();
    unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(key_w.as_ptr()), 0, KEY_READ, &mut hkey) }.ok().ok()?;
    let mut data_type = REG_SZ;
    let mut buf = [0u16; 512];
    let mut byte_len = (buf.len() * 2) as u32;
    let ok = unsafe {
        RegQueryValueExW(
            hkey,
            PCWSTR(val_w.as_ptr()),
            None,
            Some(&mut data_type),
            Some(buf.as_mut_ptr() as *mut u8),
            Some(&mut byte_len),
        )
    };
    unsafe {
        let _ = RegCloseKey(hkey);
    }
    if ok.is_err() {
        return None;
    }
    let chars = (byte_len as usize) / 2;
    let slice = &buf[..chars.min(buf.len())];
    let end = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
    Some(String::from_utf16_lossy(&slice[..end]))
}
