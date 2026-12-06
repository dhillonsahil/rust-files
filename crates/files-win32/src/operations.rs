use crate::enumerator::{parse_recycle_i_file, to_wide_null};
use files_core::ConflictResolution;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoUninitialize, IPersistFile,
};
use windows::Win32::UI::Shell::{IShellLinkW, SHEmptyRecycleBinW, SHQUERYRBINFO, SHQueryRecycleBinW, ShellLink, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND, SLGP_RAWPATH};
use windows::core::{Interface, PCWSTR, PWSTR};

#[derive(Debug, Clone)]
pub struct TransferProgress {
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub current_item: String,
}

pub fn find_transfer_conflicts(sources: &[PathBuf], dest_dir: &Path) -> Vec<String> {
    let mut conflicts = Vec::new();
    for src in sources {
        if let Some(name) = src.file_name() {
            let target = dest_dir.join(name);
            if target.exists() && !target.eq_ignore_ascii_case_path(src) {
                conflicts.push(name.to_string_lossy().to_string());
            }
        }
    }
    conflicts
}

pub fn unique_target_path(target: &Path) -> PathBuf {
    if !target.exists() {
        return target.to_path_buf();
    }
    let parent = target.parent().unwrap_or_else(|| Path::new(""));
    let is_dir = target.is_dir();
    let name = target
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Item".into());

    let (stem, ext) = if is_dir {
        (name, String::new())
    } else if let Some(dot) = name.rfind('.') {
        if dot > 0 {
            (name[..dot].to_string(), name[dot..].to_string())
        } else {
            (name, String::new())
        }
    } else {
        (name, String::new())
    };

    for idx in 1..10_000 {
        let candidate_name = if idx == 1 {
            format!("{stem} - Copy{ext}")
        } else {
            format!("{stem} - Copy ({idx}){ext}")
        };
        let cand = parent.join(candidate_name);
        if !cand.exists() {
            return cand;
        }
    }
    target.to_path_buf()
}

pub fn compute_total_transfer_bytes(sources: &[PathBuf]) -> u64 {
    let mut total = 0u64;
    for src in sources {
        if src.is_dir() {
            if let Ok(rd) = fs::read_dir(src) {
                let children: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
                total += compute_total_transfer_bytes(&children);
            }
        } else if let Ok(meta) = fs::metadata(src) {
            total += meta.len();
        }
    }
    total
}

pub fn copy_or_move_items(
    sources: &[PathBuf],
    dest_dir: &Path,
    is_move: bool,
    conflict_policy: ConflictResolution,
    cancel: &AtomicBool,
    mut on_progress: impl FnMut(TransferProgress),
) -> io::Result<Vec<(PathBuf, PathBuf)>> {
    fs::create_dir_all(dest_dir)?;
    let total_bytes = compute_total_transfer_bytes(sources);
    let mut done_bytes = 0u64;
    let mut completed_pairs = Vec::new();

    for src in sources {
        if cancel.load(Ordering::Relaxed) {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "Cancelled"));
        }
        let Some(name) = src.file_name() else {
            continue;
        };
        let mut target = dest_dir.join(name);
        if target.exists() {
            if target.eq_ignore_ascii_case_path(src) {
                if is_move {
                    continue;
                }
                target = unique_target_path(&target);
            } else {
                match conflict_policy {
                    ConflictResolution::Skip => continue,
                    ConflictResolution::KeepBoth | ConflictResolution::Ask => {
                        target = unique_target_path(&target);
                    }
                    ConflictResolution::Replace => {}
                }
            }
        }

        if is_move && fs::rename(src, &target).is_ok() {
            let sz = if target.is_file() {
                fs::metadata(&target).map(|m| m.len()).unwrap_or(0)
            } else {
                0
            };
            done_bytes += sz;
            on_progress(TransferProgress {
                bytes_done: done_bytes,
                bytes_total: total_bytes,
                current_item: name.to_string_lossy().to_string(),
            });
            completed_pairs.push((src.clone(), target));
            continue;
        }

        copy_recursive(
            src,
            &target,
            conflict_policy,
            cancel,
            &mut done_bytes,
            total_bytes,
            &mut on_progress,
        )?;
        if is_move {
            if src.is_dir() {
                fs::remove_dir_all(src)?;
            } else {
                fs::remove_file(src)?;
            }
        }
        completed_pairs.push((src.clone(), target));
    }

    Ok(completed_pairs)
}

fn copy_recursive(
    src: &Path,
    dst: &Path,
    conflict_policy: ConflictResolution,
    cancel: &AtomicBool,
    done_bytes: &mut u64,
    total_bytes: u64,
    on_progress: &mut impl FnMut(TransferProgress),
) -> io::Result<()> {
    if cancel.load(Ordering::Relaxed) {
        return Err(io::Error::new(io::ErrorKind::Interrupted, "Cancelled"));
    }
    if src.is_dir() {
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let child_src = entry.path();
            let mut child_dst = dst.join(entry.file_name());
            if child_dst.exists() && child_src.is_file() {
                match conflict_policy {
                    ConflictResolution::Skip => continue,
                    ConflictResolution::KeepBoth | ConflictResolution::Ask => {
                        child_dst = unique_target_path(&child_dst);
                    }
                    ConflictResolution::Replace => {}
                }
            }
            copy_recursive(
                &child_src,
                &child_dst,
                conflict_policy,
                cancel,
                done_bytes,
                total_bytes,
                on_progress,
            )?;
        }
        Ok(())
    } else {
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut reader = File::open(src)?;
        let mut writer = File::create(dst)?;
        let mut buf = vec![0u8; 512 * 1024];
        let item_label = src
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        loop {
            if cancel.load(Ordering::Relaxed) {
                drop(writer);
                let _ = fs::remove_file(dst);
                return Err(io::Error::new(io::ErrorKind::Interrupted, "Cancelled"));
            }
            let n = reader.read(&mut buf)?;
            if n == 0 {
                break;
            }
            writer.write_all(&buf[..n])?;
            *done_bytes += n as u64;
            on_progress(TransferProgress {
                bytes_done: *done_bytes,
                bytes_total: total_bytes,
                current_item: item_label.clone(),
            });
        }
        Ok(())
    }
}

trait PathExtCmp {
    fn eq_ignore_ascii_case_path(&self, other: &Path) -> bool;
}

impl PathExtCmp for Path {
    fn eq_ignore_ascii_case_path(&self, other: &Path) -> bool {
        self.to_string_lossy()
            .eq_ignore_ascii_case(&other.to_string_lossy())
    }
}

pub fn delete_to_recycle_bin(paths: &[PathBuf]) -> Result<(), String> {
    trash::delete_all(paths).map_err(|e| format!("Failed to recycle items: {e}"))
}

pub fn delete_permanently(paths: &[PathBuf]) -> io::Result<()> {
    for p in paths {
        if p.is_dir() {
            fs::remove_dir_all(p)?;
        } else if p.exists() {
            fs::remove_file(p)?;
        }
    }
    Ok(())
}

pub fn query_recycle_bin_stats() -> (u64, u64) {
    let mut info = SHQUERYRBINFO {
        cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32,
        ..Default::default()
    };
    let ok = unsafe { SHQueryRecycleBinW(PCWSTR::null(), &mut info) }.is_ok();
    if ok {
        (info.i64NumItems as u64, info.i64Size as u64)
    } else {
        (0, 0)
    }
}

pub fn empty_recycle_bin() -> Result<(), String> {
    unsafe {
        SHEmptyRecycleBinW(
            HWND::default(),
            PCWSTR::null(),
            SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND,
        )
    }
    .map_err(|e| format!("Failed to empty Recycle Bin: {e}"))
}

pub fn restore_recycle_bin_item(r_path: &Path, i_path: &Path) -> Result<PathBuf, String> {
    let (orig_str, _, _) =
        parse_recycle_i_file(i_path).ok_or_else(|| "Invalid Recycle Bin metadata".to_string())?;
    let target = PathBuf::from(&orig_str);
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let final_target = if target.exists() {
        unique_target_path(&target)
    } else {
        target
    };
    fs::rename(r_path, &final_target).map_err(|e| e.to_string())?;
    let _ = fs::remove_file(i_path);
    Ok(final_target)
}

pub fn rename_item(old_path: &Path, new_name: &str) -> io::Result<PathBuf> {
    let parent = old_path.parent().unwrap_or_else(|| Path::new(""));
    let new_path = parent.join(new_name);
    fs::rename(old_path, &new_path)?;
    Ok(new_path)
}

pub fn create_new_folder(parent: &Path, name: &str) -> io::Result<PathBuf> {
    let mut target = parent.join(name);
    if target.exists() {
        for i in 2..1000 {
            let cand = parent.join(format!("{name} ({i})"));
            if !cand.exists() {
                target = cand;
                break;
            }
        }
    }
    fs::create_dir_all(&target)?;
    Ok(target)
}

pub fn create_new_file(parent: &Path, name: &str) -> io::Result<PathBuf> {
    let mut target = parent.join(name);
    if target.exists() {
        target = unique_target_path(&target);
    }
    File::create(&target)?;
    Ok(target)
}

pub fn flatten_folder(dir: &Path) -> io::Result<usize> {
    let mut moved = 0usize;
    let mut subdirs = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.path().is_dir() {
            subdirs.push(entry.path());
        }
    }
    for sub in subdirs {
        let mut stack = vec![sub.clone()];
        while let Some(cur) = stack.pop() {
            for entry in fs::read_dir(&cur)? {
                let entry = entry?;
                let p = entry.path();
                if p.is_dir() {
                    stack.push(p);
                } else if let Some(fname) = p.file_name() {
                    let mut dst = dir.join(fname);
                    if dst.exists() {
                        dst = unique_target_path(&dst);
                    }
                    fs::rename(&p, &dst)?;
                    moved += 1;
                }
            }
        }
        let _ = fs::remove_dir_all(&sub);
    }
    Ok(moved)
}

pub fn write_ntfs_file_tags(path: &Path, tag_uids: &[String]) -> io::Result<()> {
    let ads_path = format!("{}:files", path.to_string_lossy());
    if tag_uids.is_empty() {
        let _ = fs::remove_file(&ads_path);
        return Ok(());
    }
    let meta = fs::metadata(path)?;
    let was_readonly = meta.permissions().readonly();
    let mtime = meta.modified().ok();
    if was_readonly {
        let mut perms = meta.permissions();
        perms.set_readonly(false);
        let _ = fs::set_permissions(path, perms);
    }
    let res = fs::write(&ads_path, tag_uids.join(","));
    if was_readonly {
        if let Ok(m) = fs::metadata(path) {
            let mut perms = m.permissions();
            perms.set_readonly(true);
            let _ = fs::set_permissions(path, perms);
        }
    }
    if let Some(t) = mtime {
        if let Ok(f) = fs::OpenOptions::new().write(true).open(path) {
            let _ = f.set_modified(t);
        }
    }
    res
}

pub fn write_alternate_data_stream(path: &Path, stream_name: &str, content: &[u8]) -> io::Result<()> {
    let clean = stream_name.trim_start_matches(':');
    let ads_path = format!("{}:{}", path.to_string_lossy(), clean);
    fs::write(ads_path, content)
}

pub fn set_file_readonly_hidden(path: &Path, readonly: bool, hidden: bool) -> io::Result<()> {
    use windows::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_READONLY, GetFileAttributesW, SetFileAttributesW,
        FILE_FLAGS_AND_ATTRIBUTES, INVALID_FILE_ATTRIBUTES,
    };
    let wide = to_wide_null(&path.to_string_lossy());
    let cur = unsafe { GetFileAttributesW(PCWSTR(wide.as_ptr())) };
    if cur == INVALID_FILE_ATTRIBUTES {
        return Err(io::Error::last_os_error());
    }
    let mut next = cur;
    if readonly {
        next |= FILE_ATTRIBUTE_READONLY.0;
    } else {
        next &= !FILE_ATTRIBUTE_READONLY.0;
    }
    if hidden {
        next |= FILE_ATTRIBUTE_HIDDEN.0;
    } else {
        next &= !FILE_ATTRIBUTE_HIDDEN.0;
    }
    unsafe { SetFileAttributesW(PCWSTR(wide.as_ptr()), FILE_FLAGS_AND_ATTRIBUTES(next)) }
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e.to_string()))
}

pub fn create_shortcut(
    shortcut_path: &Path,
    target_path: &Path,
    args: &str,
    working_dir: &str,
    description: &str,
) -> Result<(), String> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| format!("CoCreateInstance ShellLink failed: {e}"))?;
        let target_w = to_wide_null(&target_path.to_string_lossy());
        link.SetPath(PCWSTR(target_w.as_ptr()))
            .map_err(|e| e.to_string())?;
        if !args.is_empty() {
            let args_w = to_wide_null(args);
            let _ = link.SetArguments(PCWSTR(args_w.as_ptr()));
        }
        if !working_dir.is_empty() {
            let wd_w = to_wide_null(working_dir);
            let _ = link.SetWorkingDirectory(PCWSTR(wd_w.as_ptr()));
        }
        if !description.is_empty() {
            let desc_w = to_wide_null(description);
            let _ = link.SetDescription(PCWSTR(desc_w.as_ptr()));
        }
        let persist: IPersistFile = link.cast().map_err(|e| e.to_string())?;
        let sc_w = to_wide_null(&shortcut_path.to_string_lossy());
        persist
            .Save(PCWSTR(sc_w.as_ptr()), true)
            .map_err(|e| format!("Failed saving shortcut: {e}"))?;
        CoUninitialize();
    }
    Ok(())
}

pub fn resolve_shortcut_target(lnk_path: &Path) -> Option<PathBuf> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let persist: IPersistFile = link.cast().ok()?;
        let wide = to_wide_null(&lnk_path.to_string_lossy());
        if persist.Load(PCWSTR(wide.as_ptr()), windows::Win32::System::Com::STGM_READ).is_err() {
            CoUninitialize();
            return None;
        }
        let mut buf = [0u16; 520];
        let res = link.GetPath(&mut buf, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32);
        CoUninitialize();
        if res.is_err() {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(0);
        if len == 0 {
            return None;
        }
        let _ = PWSTR::null();
        Some(PathBuf::from(String::from_utf16_lossy(&buf[..len])))
    }
}
