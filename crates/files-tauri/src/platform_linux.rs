use chrono::{DateTime, Utc};
use files_core::{
    AceInfo, BackdropMaterial, CloudDriveInfo, CloudSyncStatus, ConflictResolution, DriveInfo,
    DriveKind, FileAttributesFlags, FileEntry, GitItemInfo, ItemKind, LibraryInfo,
    ParsedSearchQuery, PinnedFolder, SignatureInfo, WslDistroInfo,
};
use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Mutex;

#[derive(Debug, Clone)]
pub struct TransferProgress {
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub current_item: String,
}

#[derive(Debug, Clone)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub struct FolderWatcher {
    watcher: Option<RecommendedWatcher>,
}

impl FolderWatcher {
    pub fn new() -> Self {
        Self { watcher: None }
    }

    pub fn watch(&mut self, dir: &Path, tx: Sender<()>) {
        self.watcher = None;
        if !dir.is_dir() {
            return;
        }
        let Ok(mut w) = RecommendedWatcher::new(
            move |res: Result<Event, notify::Error>| {
                if res.is_ok() {
                    let _ = tx.send(());
                }
            },
            Config::default(),
        ) else {
            return;
        };
        if w.watch(dir, RecursiveMode::NonRecursive).is_ok() {
            self.watcher = Some(w);
        }
    }
}

impl Default for FolderWatcher {
    fn default() -> Self {
        Self::new()
    }
}

pub fn normalize_win_path(p: &Path) -> PathBuf {
    p.to_path_buf()
}

pub fn apply_dwm_styling(_hwnd_raw: isize, _dark_mode: bool, _material: BackdropMaterial) {}

pub fn detect_windows_accent_hex() -> Option<String> {
    None
}

pub fn detect_windows_dark_mode() -> bool {
    if let Ok(out) = Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "color-scheme"])
        .output()
    {
        let txt = String::from_utf8_lossy(&out.stdout).to_ascii_lowercase();
        if txt.contains("prefer-dark") {
            return true;
        }
        if txt.contains("prefer-light") || txt.contains("default") {
            return false;
        }
    }
    false
}

pub fn expand_windows_env_vars(input: &str) -> String {
    if let Some(rest) = input.strip_prefix("~/") {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(rest).to_string_lossy().to_string();
        }
    } else if input == "~" {
        if let Ok(home) = std::env::var("HOME") {
            return home;
        }
    }
    input.to_string()
}

pub fn list_drives() -> Vec<DriveInfo> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mounts = fs::read_to_string("/proc/mounts").unwrap_or_default();
    let mut candidates: Vec<(PathBuf, String)> = Vec::new();

    for line in mounts.lines() {
        let mut parts = line.split_whitespace();
        let dev = parts.next().unwrap_or("");
        let mnt = parts.next().unwrap_or("").replace("\\040", " ");
        let fs_type = parts.next().unwrap_or("");
        if mnt.is_empty() {
            continue;
        }
        let keep = mnt == "/"
            || mnt == "/home"
            || mnt.starts_with("/mnt/")
            || mnt.starts_with("/media/")
            || mnt.starts_with("/run/media/");
        let pseudo = matches!(
            fs_type,
            "proc" | "sysfs" | "tmpfs" | "devtmpfs" | "cgroup" | "cgroup2" | "overlay" | "squashfs"
        );
        if keep && !pseudo && seen.insert(mnt.clone()) {
            candidates.push((PathBuf::from(&mnt), format!("{fs_type}:{dev}")));
        }
    }

    if candidates.is_empty() {
        candidates.push((PathBuf::from("/"), "root".into()));
    }

    for (path, info) in candidates {
        let (total_bytes, free_bytes) = statvfs_bytes(&path);
        let name = if path == Path::new("/") {
            "File System (/)".to_string()
        } else {
            path.file_name()
                .map(|n| format!("{} ({})", n.to_string_lossy(), path.display()))
                .unwrap_or_else(|| path.display().to_string())
        };
        let fs_name = info.split(':').next().unwrap_or("ext4").to_string();
        let kind = if path.to_string_lossy().starts_with("/media/")
            || path.to_string_lossy().starts_with("/run/media/")
        {
            DriveKind::Removable
        } else {
            DriveKind::Fixed
        };
        out.push(DriveInfo {
            path,
            name,
            label: String::new(),
            filesystem: fs_name,
            kind,
            total_bytes,
            free_bytes,
        });
    }
    out
}

fn statvfs_bytes(path: &Path) -> (u64, u64) {
    use std::ffi::CString;
    let Ok(cpath) = CString::new(path.to_string_lossy().as_bytes()) else {
        return (0, 0);
    };
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statvfs(cpath.as_ptr(), &mut stat) };
    if rc == 0 {
        let fr = stat.f_frsize as u64;
        (stat.f_blocks as u64 * fr, stat.f_bavail as u64 * fr)
    } else {
        (0, 0)
    }
}

pub fn list_cloud_drives() -> Vec<CloudDriveInfo> {
    Vec::new()
}

pub fn list_wsl_distros() -> Vec<WslDistroInfo> {
    Vec::new()
}

pub fn list_libraries() -> Vec<LibraryInfo> {
    Vec::new()
}

pub fn default_quick_access_folders() -> Vec<PinnedFolder> {
    let mut out = Vec::new();
    let home = std::env::var("HOME").unwrap_or_else(|_| "/".into());
    let hp = PathBuf::from(&home);
    if hp.is_dir() {
        out.push(PinnedFolder {
            name: "Home Dir".into(),
            path: hp.clone(),
            icon_hint: Some("home".into()),
        });
    }
    for name in ["Desktop", "Downloads", "Documents", "Pictures", "Music", "Videos"] {
        let p = hp.join(name);
        if p.is_dir() {
            out.push(PinnedFolder {
                name: name.into(),
                path: p,
                icon_hint: None,
            });
        }
    }
    out
}

pub fn list_recent_files(limit: usize) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let Ok(home) = std::env::var("HOME") else {
        return out;
    };
    let xbel = PathBuf::from(home).join(".local/share/recently-used.xbel");
    let Ok(txt) = fs::read_to_string(xbel) else {
        return out;
    };
    for line in txt.lines() {
        if let Some(pos) = line.find("href=\"file://") {
            let rest = &line[pos + 13..];
            if let Some(end) = rest.find('"') {
                let raw = &rest[..end];
                let decoded = urlencoding::decode(raw).map(|c| c.into_owned()).unwrap_or_else(|_| raw.to_string());
                let p = PathBuf::from(decoded);
                if p.exists() && !out.contains(&p) {
                    out.push(p);
                    if out.len() >= limit {
                        break;
                    }
                }
            }
        }
    }
    out
}

pub fn query_recycle_bin_stats() -> (u64, u64) {
    match trash::os_limited::list() {
        Ok(items) => {
            let cnt = items.len() as u64;
            let sz: u64 = items.iter().map(|it| fs::metadata(&it.id).map(|m| m.len()).unwrap_or(0)).sum();
            (cnt, sz)
        }
        Err(_) => (0, 0),
    }
}

pub fn empty_recycle_bin() -> Result<(), String> {
    let items = trash::os_limited::list().map_err(|e| e.to_string())?;
    trash::os_limited::purge_all(items).map_err(|e| e.to_string())
}

pub fn restore_recycle_bin_item(recycle_item_path: &Path, _info_path: &Path) -> Result<(), String> {
    let items = trash::os_limited::list().map_err(|e| e.to_string())?;
    if let Some(found) = items.into_iter().find(|it| Path::new(&it.id) == recycle_item_path) {
        trash::os_limited::restore_all([found]).map_err(|e| e.to_string())
    } else {
        Err("Trash item not found".into())
    }
}

pub fn delete_to_recycle_bin(paths: &[PathBuf]) -> Result<(), String> {
    trash::delete_all(paths).map_err(|e| e.to_string())
}

pub fn delete_permanently(paths: &[PathBuf]) -> io::Result<()> {
    for p in paths {
        if p.is_dir() {
            fs::remove_dir_all(p)?;
        } else {
            fs::remove_file(p)?;
        }
    }
    Ok(())
}

pub fn enumerate_directory(
    dir: &Path,
    show_hidden: bool,
    _show_system: bool,
    show_dotfiles: bool,
    tags_by_path: &HashMap<String, Vec<String>>,
) -> Result<Vec<FileEntry>, String> {
    let key_str = dir.to_string_lossy();
    if key_str == "RecycleBin" {
        let items = trash::os_limited::list().map_err(|e| e.to_string())?;
        return Ok(items
            .into_iter()
            .map(|it| {
                let name_str = it.name.to_string_lossy().to_string();
                let ext = Path::new(&name_str)
                    .extension()
                    .map(|e| e.to_string_lossy().to_string())
                    .unwrap_or_default();
                FileEntry {
                    name: name_str,
                    path: PathBuf::from(&it.id),
                    kind: ItemKind::File,
                    extension: ext,
                    type_name: "Trashed Item".into(),
                    size_bytes: fs::metadata(&it.id).ok().map(|m| m.len()),
                    folder_item_count: None,
                    modified: None,
                    created: None,
                    deleted_at: DateTime::from_timestamp(it.time_deleted, 0),
                    original_folder: Some(it.original_parent.to_string_lossy().to_string()),
                    attributes: FileAttributesFlags::default(),
                    tags: Vec::new(),
                    git: GitItemInfo::default(),
                    sync_status: CloudSyncStatus::Unknown,
                    shortcut_target: None,
                    is_archive: false,
                    icon_key: String::new(),
                }
            })
            .collect());
    }

    if let Some(tag_uid) = key_str.strip_prefix("tag://") {
        let mut out = Vec::new();
        for (path_s, uids) in tags_by_path {
            if uids.iter().any(|u| u == tag_uid) {
                let p = PathBuf::from(path_s);
                if p.exists() {
                    if let Some(mut e) = stat_single_path(&p) {
                        e.tags = uids.clone();
                        out.push(e);
                    }
                }
            }
        }
        return Ok(out);
    }

    let rd = fs::read_dir(dir).map_err(|e| format!("Cannot open {}: {e}", dir.display()))?;
    let mut out = Vec::new();
    for entry in rd.flatten() {
        let p = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') && (!show_hidden || !show_dotfiles) {
            continue;
        }
        if let Some(mut fe) = stat_single_path(&p) {
            if let Some(tags) = tags_by_path.get(&fe.path.to_string_lossy().to_string()) {
                fe.tags = tags.clone();
            }
            out.push(fe);
        }
    }
    Ok(out)
}

pub fn stat_single_path(path: &Path) -> Option<FileEntry> {
    let meta = fs::symlink_metadata(path).ok()?;
    let real_meta = fs::metadata(path).unwrap_or_else(|_| meta.clone());
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string());
    let is_dir = real_meta.is_dir();
    let is_symlink = meta.file_type().is_symlink();
    let ext = if is_dir {
        String::new()
    } else {
        path.extension()
            .map(|e| e.to_string_lossy().to_string())
            .unwrap_or_default()
    };
    let mode = meta.permissions().mode();
    let readonly = (mode & 0o200) == 0;
    let hidden = name.starts_with('.');
    let kind = if is_dir {
        ItemKind::Folder
    } else if ext.eq_ignore_ascii_case("desktop") {
        ItemKind::Shortcut
    } else {
        ItemKind::File
    };
    let type_name = if is_dir {
        if is_symlink {
            "Symbolic Link (Folder)".into()
        } else {
            "Folder".into()
        }
    } else if ext.is_empty() {
        "File".into()
    } else {
        format!("{} File", ext.to_ascii_uppercase())
    };
    let modified = real_meta.modified().ok().map(DateTime::<Utc>::from);
    let created = real_meta.created().ok().map(DateTime::<Utc>::from);
    let is_archive = files_core::is_archive_extension(&ext);
    let icon_key = ext.to_ascii_lowercase();
    let shortcut_target = if is_symlink { fs::read_link(path).ok() } else { None };

    Some(FileEntry {
        name,
        path: path.to_path_buf(),
        kind,
        extension: ext,
        type_name,
        size_bytes: if is_dir { None } else { Some(real_meta.len()) },
        folder_item_count: None,
        modified,
        created,
        deleted_at: None,
        original_folder: None,
        attributes: FileAttributesFlags {
            hidden,
            system: false,
            readonly,
            archive: false,
            compressed: false,
            encrypted: false,
            reparse_point: is_symlink,
            offline: false,
        },
        tags: Vec::new(),
        git: GitItemInfo::default(),
        sync_status: CloudSyncStatus::Unknown,
        shortcut_target,
        is_archive,
        icon_key,
    })
}

pub fn build_tags_lookup(tagged_files_index: &HashMap<String, Vec<String>>) -> HashMap<String, Vec<String>> {
    let mut by_path: HashMap<String, Vec<String>> = HashMap::new();
    for (tag_uid, paths) in tagged_files_index {
        for p in paths {
            by_path
                .entry(p.clone())
                .or_default()
                .push(tag_uid.clone());
        }
    }
    by_path
}

pub fn search_directory_stream(
    root: &Path,
    query: &ParsedSearchQuery,
    tag_names_lookup: &HashMap<String, String>,
    tags_by_path: &HashMap<String, Vec<String>>,
    show_hidden: bool,
    cancel: &AtomicBool,
    tx: &Sender<Vec<FileEntry>>,
) {
    let mut stack = vec![root.to_path_buf()];
    let mut batch = Vec::with_capacity(64);

    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let Ok(entries) = enumerate_directory(&dir, show_hidden, false, true, tags_by_path) else {
            continue;
        };
        for entry in entries {
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            if entry.is_dir() && !entry.attributes.reparse_point {
                stack.push(entry.path.clone());
            }
            let tag_names: Vec<String> = entry
                .tags
                .iter()
                .filter_map(|id| tag_names_lookup.get(id).cloned())
                .collect();
            if query.matches(&entry, &tag_names) {
                batch.push(entry);
                if batch.len() >= 64 {
                    if tx.send(std::mem::take(&mut batch)).is_err() {
                        return;
                    }
                }
            }
        }
    }

    if !batch.is_empty() {
        let _ = tx.send(batch);
    }
}

pub fn calculate_folder_size(dir: &Path, cancel: &AtomicBool) -> (u64, usize, usize) {
    let mut total = 0u64;
    let mut files = 0usize;
    let mut dirs = 0usize;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(cur) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let Ok(rd) = fs::read_dir(&cur) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            if let Ok(m) = e.metadata() {
                if m.is_dir() {
                    dirs += 1;
                    stack.push(p);
                } else {
                    files += 1;
                    total += m.len();
                }
            }
        }
    }
    (total, files, dirs)
}

pub fn extract_shell_icon(_path_or_ext: &str, _is_dir: bool, _large: bool) -> Option<RgbaImage> {
    None
}

pub fn extract_shell_thumbnail(path: &Path, target_px: i32, _thumbnail_only: bool) -> Option<RgbaImage> {
    let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
    if !files_core::is_image_extension(&ext) || ext == "svg" {
        return None;
    }
    let img = image::open(path).ok()?;
    let sz = target_px.max(16) as u32;
    let rgba = img.thumbnail(sz, sz).to_rgba8();
    Some(RgbaImage {
        width: rgba.width(),
        height: rgba.height(),
        rgba: rgba.into_raw(),
    })
}

pub fn find_transfer_conflicts(sources: &[PathBuf], dest_dir: &Path) -> Vec<String> {
    let mut conflicts = Vec::new();
    for src in sources {
        if let Some(name) = src.file_name() {
            let target = dest_dir.join(name);
            if target.exists() && target != *src {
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
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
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
        let cand_name = if idx == 1 {
            format!("{stem} - Copy{ext}")
        } else {
            format!("{stem} - Copy ({idx}){ext}")
        };
        let cand = parent.join(cand_name);
        if !cand.exists() {
            return cand;
        }
    }
    target.to_path_buf()
}

pub fn copy_or_move_items<F>(
    sources: &[PathBuf],
    dest_dir: &Path,
    is_move: bool,
    conflict_policy: ConflictResolution,
    cancel: &AtomicBool,
    mut on_progress: F,
) -> io::Result<Vec<(PathBuf, PathBuf)>>
where
    F: FnMut(TransferProgress),
{
    let total_bytes: u64 = sources
        .iter()
        .map(|s| {
            if s.is_dir() {
                calculate_folder_size(s, cancel).0
            } else {
                fs::metadata(s).map(|m| m.len()).unwrap_or(0)
            }
        })
        .sum();
    let mut done_bytes = 0u64;
    let mut pairs = Vec::new();

    for src in sources {
        if cancel.load(Ordering::Relaxed) {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "Cancelled"));
        }
        let Some(name) = src.file_name() else { continue };
        let mut target = dest_dir.join(name);
        if target.exists() {
            match conflict_policy {
                ConflictResolution::Skip => continue,
                ConflictResolution::KeepBoth | ConflictResolution::Ask => {
                    target = unique_target_path(&target);
                }
                ConflictResolution::Replace => {}
            }
        }
        if is_move && fs::rename(src, &target).is_ok() {
            pairs.push((src.clone(), target));
            continue;
        }
        copy_recursive(src, &target, total_bytes, &mut done_bytes, cancel, &mut on_progress)?;
        if is_move {
            if src.is_dir() {
                fs::remove_dir_all(src)?;
            } else {
                fs::remove_file(src)?;
            }
        }
        pairs.push((src.clone(), target));
    }
    Ok(pairs)
}

fn copy_recursive<F>(
    src: &Path,
    dst: &Path,
    total_bytes: u64,
    done_bytes: &mut u64,
    cancel: &AtomicBool,
    on_progress: &mut F,
) -> io::Result<()>
where
    F: FnMut(TransferProgress),
{
    if cancel.load(Ordering::Relaxed) {
        return Err(io::Error::new(io::ErrorKind::Interrupted, "Cancelled"));
    }
    if src.is_dir() {
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(src)?.flatten() {
            copy_recursive(&entry.path(), &dst.join(entry.file_name()), total_bytes, done_bytes, cancel, on_progress)?;
        }
        return Ok(());
    }
    let mut r = File::open(src)?;
    let mut w = File::create(dst)?;
    let mut buf = vec![0u8; 64 * 1024];
    let item_name = src.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    loop {
        if cancel.load(Ordering::Relaxed) {
            drop(w);
            let _ = fs::remove_file(dst);
            return Err(io::Error::new(io::ErrorKind::Interrupted, "Cancelled"));
        }
        let n = r.read(&mut buf)?;
        if n == 0 {
            break;
        }
        w.write_all(&buf[..n])?;
        *done_bytes += n as u64;
        on_progress(TransferProgress {
            bytes_done: *done_bytes,
            bytes_total: total_bytes,
            current_item: item_name.clone(),
        });
    }
    Ok(())
}

pub fn rename_item(old_path: &Path, new_name: &str) -> io::Result<PathBuf> {
    let parent = old_path.parent().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "No parent"))?;
    let dst = parent.join(new_name);
    fs::rename(old_path, &dst)?;
    Ok(dst)
}

pub fn create_new_folder(parent: &Path, name: &str) -> io::Result<PathBuf> {
    let base = if name.trim().is_empty() { "New folder" } else { name.trim() };
    let target = unique_target_path(&parent.join(base));
    fs::create_dir_all(&target)?;
    Ok(target)
}

pub fn create_new_file(parent: &Path, name: &str) -> io::Result<PathBuf> {
    let base = if name.trim().is_empty() { "New Text Document.txt" } else { name.trim() };
    let target = unique_target_path(&parent.join(base));
    File::create(&target)?;
    Ok(target)
}

pub fn create_shortcut(
    shortcut_path: &Path,
    target: &Path,
    _args: &str,
    _working_dir: &str,
    _description: &str,
) -> Result<(), String> {
    std::os::unix::fs::symlink(target, shortcut_path).map_err(|e| e.to_string())
}

pub fn resolve_shortcut_target(shortcut_path: &Path) -> Option<PathBuf> {
    fs::read_link(shortcut_path).ok()
}

pub fn flatten_folder(dir: &Path) -> io::Result<usize> {
    let mut moved = 0usize;
    let mut dirs_to_clean = Vec::new();
    for entry in fs::read_dir(dir)?.flatten() {
        let sub = entry.path();
        if sub.is_dir() {
            dirs_to_clean.push(sub.clone());
            let mut stack = vec![sub];
            while let Some(c) = stack.pop() {
                for item in fs::read_dir(&c)?.flatten() {
                    let ip = item.path();
                    if ip.is_dir() {
                        stack.push(ip);
                    } else if let Some(fname) = ip.file_name() {
                        let target = unique_target_path(&dir.join(fname));
                        if fs::rename(&ip, &target).is_ok() {
                            moved += 1;
                        }
                    }
                }
            }
        }
    }
    for d in dirs_to_clean {
        let _ = fs::remove_dir_all(d);
    }
    Ok(moved)
}

pub fn write_ntfs_file_tags(_path: &Path, _tag_uids: &[String]) -> io::Result<()> {
    Ok(())
}

pub fn write_alternate_data_stream(_path: &Path, _stream_name: &str, _content: &[u8]) -> io::Result<()> {
    Err(io::Error::new(io::ErrorKind::Unsupported, "Alternate Data Streams are NTFS-only"))
}

pub fn list_alternate_data_streams(_path: &Path) -> Vec<(String, u64)> {
    Vec::new()
}

pub fn set_file_readonly_hidden(path: &Path, readonly: bool, _hidden: bool) -> io::Result<()> {
    let mut perms = fs::metadata(path)?.permissions();
    perms.set_readonly(readonly);
    fs::set_permissions(path, perms)
}

pub fn read_file_acls(path: &Path) -> Vec<AceInfo> {
    if let Ok(m) = fs::metadata(path) {
        vec![AceInfo {
            principal: format!("uid:{} gid:{}", m.uid(), m.gid()),
            kind: "POSIX".into(),
            rights: format!("{:o}", m.permissions().mode() & 0o777),
            inherited: false,
        }]
    } else {
        Vec::new()
    }
}

pub fn verify_authenticode_signature(_path: &Path) -> SignatureInfo {
    SignatureInfo {
        is_signed: false,
        is_valid: false,
        signer: String::new(),
        issuer: String::new(),
        status_message: "Authenticode verification is Windows-only.".into(),
    }
}

#[derive(Debug, Clone)]
pub struct ClipboardFiles {
    pub paths: Vec<PathBuf>,
    pub is_move: bool,
}

static CUT_PATHS: Mutex<Option<(Vec<PathBuf>, bool)>> = Mutex::new(None);

pub fn copy_text_to_clipboard(text: &str) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    cb.set_text(text.to_string()).map_err(|e| e.to_string())
}

pub fn copy_files_to_clipboard(paths: &[PathBuf], is_cut: bool) -> Result<(), String> {
    if let Ok(mut g) = CUT_PATHS.lock() {
        *g = Some((paths.to_vec(), is_cut));
    }
    let text = paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n");
    let _ = copy_text_to_clipboard(&text);
    Ok(())
}

pub fn read_files_from_clipboard() -> Option<ClipboardFiles> {
    if let Ok(g) = CUT_PATHS.lock() {
        if let Some((ps, cut)) = g.as_ref() {
            if !ps.is_empty() {
                return Some(ClipboardFiles {
                    paths: ps.clone(),
                    is_move: *cut,
                });
            }
        }
    }
    None
}

pub fn open_item_with_shell(path: &Path) -> Result<(), String> {
    Command::new("xdg-open")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to open with xdg-open: {e}"))
}

pub fn open_with_dialog(_hwnd_raw: isize, path: &Path) {
    let _ = open_item_with_shell(path);
}

pub fn run_as_admin(path: &Path) -> Result<(), String> {
    Command::new("pkexec")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to elevate: {e}"))
}

pub fn run_with_powershell(script: &Path) -> Result<(), String> {
    Command::new("bash")
        .arg(script)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn open_in_ide(target: &Path, ide_cmd: &str) -> Result<(), String> {
    let cmd = if ide_cmd.trim().is_empty() { "code" } else { ide_cmd.trim() };
    Command::new(cmd)
        .arg(target)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to launch IDE ({cmd}): {e}"))
}

pub fn edit_in_notepad(path: &Path) -> Result<(), String> {
    open_item_with_shell(path)
}

pub fn open_terminal_in(dir: &Path, terminal_app: &str, _as_admin: bool) -> Result<(), String> {
    if !terminal_app.trim().is_empty() {
        if Command::new(terminal_app).current_dir(dir).spawn().is_ok() {
            return Ok(());
        }
    }
    for term in ["x-terminal-emulator", "gnome-terminal", "konsole", "xfce4-terminal", "kitty", "alacritty", "xterm"] {
        if Command::new(term).current_dir(dir).spawn().is_ok() {
            return Ok(());
        }
    }
    Err("No supported Linux terminal emulator found".into())
}

pub fn open_in_file_explorer(path: &Path) {
    let target = if path.is_file() {
        path.parent().unwrap_or(path)
    } else {
        path
    };
    let _ = Command::new("xdg-open").arg(target).spawn();
}

pub fn open_classic_properties(path: &Path) -> Result<(), String> {
    open_item_with_shell(path)
}

pub fn show_native_shell_context_menu(_hwnd_raw: isize, _path: &Path) -> Result<(), String> {
    Ok(())
}

pub fn query_shell_context_menu(
    _hwnd_raw: isize,
    _paths: &[PathBuf],
    _is_background: bool,
) -> Result<files_core::ShellMenuSessionDto, String> {
    Ok(files_core::ShellMenuSessionDto {
        session_id: 0,
        items: Vec::new(),
    })
}

pub fn invoke_shell_menu_item(_session_id: u64, _cmd_id: u32) -> Result<(), String> {
    Ok(())
}

pub fn close_shell_menu_session(_session_id: u64) {}

pub fn eject_removable_drive(drive_root: &Path) -> Result<(), String> {
    let out = Command::new("umount")
        .arg(drive_root)
        .output()
        .map_err(|e| format!("Unmount failed: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).to_string())
    }
}

pub fn set_desktop_wallpaper(image_path: &Path) -> Result<(), String> {
    let uri = format!("file://{}", image_path.display());
    let _ = Command::new("gsettings")
        .args(["set", "org.gnome.desktop.background", "picture-uri", &uri])
        .spawn();
    Ok(())
}

pub fn open_storage_sense() {}

pub fn spawn_new_app_window(initial_path: Option<&Path>) {
    if let Ok(exe) = std::env::current_exe() {
        let mut cmd = Command::new(exe);
        if let Some(p) = initial_path {
            cmd.arg(p);
        }
        let _ = cmd.spawn();
    }
}
