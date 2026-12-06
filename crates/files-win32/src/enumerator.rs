use chrono::{DateTime, Utc};
use files_core::{
    FileAttributesFlags, FileEntry, GitItemInfo, ItemKind, ParsedSearchQuery, is_archive_extension,
    list_archive_entries,
};
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use windows::Win32::Foundation::{FILETIME, HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_ARCHIVE, FILE_ATTRIBUTE_COMPRESSED, FILE_ATTRIBUTE_DIRECTORY,
    FILE_ATTRIBUTE_ENCRYPTED, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_OFFLINE,
    FILE_ATTRIBUTE_READONLY, FILE_ATTRIBUTE_REPARSE_POINT, FILE_ATTRIBUTE_SYSTEM,
    FIND_FIRST_EX_LARGE_FETCH, FindClose, FindExInfoBasic, FindExSearchNameMatch,
    FindFirstFileExW, FindFirstStreamW, FindNextFileW, FindNextStreamW, FindStreamInfoStandard,
    WIN32_FIND_DATAW, WIN32_FIND_STREAM_DATA,
};
use windows::core::PCWSTR;

pub fn to_wide_null(s: &str) -> Vec<u16> {
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

pub fn filetime_to_utc(ft: FILETIME) -> Option<DateTime<Utc>> {
    let ticks = ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64);
    if ticks == 0 {
        return None;
    }
    // Windows FILETIME epoch: 1601-01-01, Unix epoch: 1970-01-01 (11644473600 seconds)
    const EPOCH_DIFF_SECS: i64 = 11_644_473_600;
    let total_secs = (ticks / 10_000_000) as i64;
    let nanos = ((ticks % 10_000_000) * 100) as u32;
    DateTime::from_timestamp(total_secs - EPOCH_DIFF_SECS, nanos)
}

fn wide_buf_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

pub fn infer_type_name(is_dir: bool, ext: &str) -> String {
    if is_dir {
        return "File folder".to_string();
    }
    if ext.is_empty() {
        return "File".to_string();
    }
    match ext.to_ascii_lowercase().as_str() {
        "txt" | "log" => "Text Document",
        "md" | "markdown" => "Markdown Document",
        "rs" => "Rust Source File",
        "cs" => "C# Source File",
        "cpp" | "cc" | "cxx" => "C++ Source File",
        "c" => "C Source File",
        "h" | "hpp" => "C/C++ Header",
        "py" => "Python Script",
        "js" | "mjs" => "JavaScript File",
        "ts" | "tsx" => "TypeScript File",
        "json" => "JSON File",
        "toml" => "TOML Config",
        "yaml" | "yml" => "YAML Config",
        "xml" | "xaml" => "XML Document",
        "html" | "htm" => "HTML Document",
        "css" => "CSS Stylesheet",
        "pdf" => "PDF Document",
        "doc" | "docx" => "Word Document",
        "xls" | "xlsx" => "Excel Spreadsheet",
        "ppt" | "pptx" => "PowerPoint Presentation",
        "png" => "PNG Image",
        "jpg" | "jpeg" => "JPEG Image",
        "gif" => "GIF Image",
        "webp" => "WebP Image",
        "svg" => "SVG Image",
        "bmp" => "Bitmap Image",
        "ico" => "Icon File",
        "mp3" | "wav" | "flac" | "ogg" | "m4a" => "Audio File",
        "mp4" | "mkv" | "avi" | "mov" | "webm" => "Video File",
        "zip" => "Compressed (zipped) Folder",
        "7z" => "7-Zip Archive",
        "tar" | "gz" | "tgz" | "xz" | "bz2" => "Archive File",
        "rar" => "RAR Archive",
        "iso" => "Disc Image File",
        "exe" => "Application",
        "msi" => "Windows Installer Package",
        "dll" => "Application Extension",
        "lnk" => "Shortcut",
        "bat" | "cmd" => "Windows Batch File",
        "ps1" => "PowerShell Script",
        "sh" => "Shell Script",
        _ => return format!("{} File", ext.to_ascii_uppercase()),
    }
    .to_string()
}

pub fn build_tags_lookup(tagged_files_index: &HashMap<String, Vec<String>>) -> HashMap<String, Vec<String>> {
    let mut by_path: HashMap<String, Vec<String>> = HashMap::new();
    for (tag_uid, paths) in tagged_files_index {
        for p in paths {
            by_path
                .entry(p.to_ascii_lowercase())
                .or_default()
                .push(tag_uid.clone());
        }
    }
    by_path
}

pub fn enumerate_directory(
    dir: &Path,
    show_hidden: bool,
    show_system: bool,
    show_dotfiles: bool,
    tags_by_path: &HashMap<String, Vec<String>>,
) -> Result<Vec<FileEntry>, String> {
    let dir_str = dir.to_string_lossy();
    if let Some(tag_uid) = dir_str.strip_prefix("tag://") {
        return Ok(enumerate_tagged_virtual(tag_uid, tags_by_path));
    }
    if dir_str.eq_ignore_ascii_case("RecycleBin") || dir_str.eq_ignore_ascii_case("shell:RecycleBinFolder") {
        return Ok(enumerate_recycle_bin());
    }
    // Check if path points inside an archive (e.g. C:\foo\bar.zip or C:\foo\bar.zip\sub)
    if let Some((archive_path, inner_prefix)) = split_archive_virtual_path(dir) {
        return enumerate_archive_virtual(&archive_path, &inner_prefix);
    }

    let mut pattern = dir.to_string_lossy().to_string();
    let pb = pattern.as_bytes();
    if pb.len() == 2 && pb[0].is_ascii_alphabetic() && pb[1] == b':' {
        pattern.push('\\');
    }
    if !pattern.ends_with('\\') && !pattern.ends_with('/') {
        pattern.push('\\');
    }
    pattern.push('*');

    let wide = to_wide_null(&pattern);
    let mut data = WIN32_FIND_DATAW::default();

    let handle: HANDLE = unsafe {
        FindFirstFileExW(
            PCWSTR(wide.as_ptr()),
            FindExInfoBasic,
            &mut data as *mut _ as *mut _,
            FindExSearchNameMatch,
            None,
            FIND_FIRST_EX_LARGE_FETCH,
        )
    }
    .map_err(|e| format!("Cannot open directory {}: {}", dir.display(), e))?;

    if handle == INVALID_HANDLE_VALUE {
        return Err(format!("Cannot open directory {}", dir.display()));
    }

    let mut entries = Vec::with_capacity(256);

    unsafe {
        loop {
            let name = wide_buf_to_string(&data.cFileName);
            if name != "." && name != ".." {
                let attrs = data.dwFileAttributes;
                let is_dir = (attrs & FILE_ATTRIBUTE_DIRECTORY.0) != 0;
                let is_hidden = (attrs & FILE_ATTRIBUTE_HIDDEN.0) != 0;
                let is_system = (attrs & FILE_ATTRIBUTE_SYSTEM.0) != 0;
                let is_dot = name.starts_with('.');

                let visible = (show_hidden || !is_hidden)
                    && (show_system || !is_system)
                    && (show_dotfiles || !is_dot);

                if visible {
                    let full_path = dir.join(&name);
                    let ext = if is_dir {
                        String::new()
                    } else {
                        Path::new(&name)
                            .extension()
                            .map(|e| e.to_string_lossy().to_string())
                            .unwrap_or_default()
                    };
                    let is_lnk = !is_dir && ext.eq_ignore_ascii_case("lnk");
                    let is_archive = !is_dir && is_archive_extension(&ext);
                    let kind = if is_dir {
                        ItemKind::Folder
                    } else if is_lnk {
                        ItemKind::Shortcut
                    } else if is_archive {
                        ItemKind::Archive
                    } else {
                        ItemKind::File
                    };
                    let size = if is_dir {
                        None
                    } else {
                        Some(((data.nFileSizeHigh as u64) << 32) | (data.nFileSizeLow as u64))
                    };
                    let key_lower = full_path.to_string_lossy().to_ascii_lowercase();
                    let tags = tags_by_path.get(&key_lower).cloned().unwrap_or_default();

                    entries.push(FileEntry {
                        icon_key: if is_dir {
                            "__folder__".to_string()
                        } else if ext.is_empty() {
                            "__file__".to_string()
                        } else {
                            format!(".{}", ext.to_ascii_lowercase())
                        },
                        name,
                        path: full_path,
                        kind,
                        type_name: infer_type_name(is_dir, &ext),
                        extension: ext,
                        size_bytes: size,
                        folder_item_count: None,
                        modified: filetime_to_utc(data.ftLastWriteTime),
                        created: filetime_to_utc(data.ftCreationTime),
                        deleted_at: None,
                        original_folder: None,
                        attributes: FileAttributesFlags {
                            hidden: is_hidden,
                            system: is_system,
                            readonly: (attrs & FILE_ATTRIBUTE_READONLY.0) != 0,
                            archive: (attrs & FILE_ATTRIBUTE_ARCHIVE.0) != 0,
                            compressed: (attrs & FILE_ATTRIBUTE_COMPRESSED.0) != 0,
                            encrypted: (attrs & FILE_ATTRIBUTE_ENCRYPTED.0) != 0,
                            reparse_point: (attrs & FILE_ATTRIBUTE_REPARSE_POINT.0) != 0,
                            offline: (attrs & FILE_ATTRIBUTE_OFFLINE.0) != 0,
                        },
                        tags,
                        git: GitItemInfo::default(),
                        sync_status: Default::default(),
                        shortcut_target: None,
                        is_archive,
                    });
                }
            }

            if FindNextFileW(handle, &mut data).is_err() {
                break;
            }
        }
        let _ = FindClose(handle);
    }

    Ok(entries)
}

pub fn stat_single_path(path: &Path) -> Option<FileEntry> {
    let meta = fs::metadata(path).ok()?;
    let is_dir = meta.is_dir();
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string());
    let ext = if is_dir {
        String::new()
    } else {
        path.extension()
            .map(|e| e.to_string_lossy().to_string())
            .unwrap_or_default()
    };
    let is_archive = !is_dir && is_archive_extension(&ext);
    let kind = if is_dir {
        ItemKind::Folder
    } else if ext.eq_ignore_ascii_case("lnk") {
        ItemKind::Shortcut
    } else if is_archive {
        ItemKind::Archive
    } else {
        ItemKind::File
    };
    let modified = meta.modified().ok().map(DateTime::<Utc>::from);
    let created = meta.created().ok().map(DateTime::<Utc>::from);
    Some(FileEntry {
        icon_key: if is_dir {
            "__folder__".into()
        } else {
            format!(".{}", ext.to_ascii_lowercase())
        },
        name,
        path: path.to_path_buf(),
        kind,
        type_name: infer_type_name(is_dir, &ext),
        extension: ext,
        size_bytes: if is_dir { None } else { Some(meta.len()) },
        folder_item_count: None,
        modified,
        created,
        deleted_at: None,
        original_folder: None,
        attributes: FileAttributesFlags {
            readonly: meta.permissions().readonly(),
            ..Default::default()
        },
        tags: read_ntfs_file_tags(path),
        git: GitItemInfo::default(),
        sync_status: Default::default(),
        shortcut_target: None,
        is_archive,
    })
}

pub fn split_archive_virtual_path(path: &Path) -> Option<(PathBuf, String)> {
    let s = path.to_string_lossy();
    let lower = s.to_ascii_lowercase();
    for ext in [".zip", ".7z", ".tar.gz", ".tgz", ".tar"] {
        if let Some(idx) = lower.find(ext) {
            let end_archive = idx + ext.len();
            let after = &s[end_archive..];
            if after.is_empty() || after.starts_with('\\') || after.starts_with('/') {
                let archive_path = PathBuf::from(&s[..end_archive]);
                if archive_path.is_file() {
                    let inner = after.trim_start_matches(['\\', '/']).replace('\\', "/");
                    return Some((archive_path, inner));
                }
            }
        }
    }
    None
}

fn enumerate_archive_virtual(archive_path: &Path, inner_prefix: &str) -> Result<Vec<FileEntry>, String> {
    let raw = list_archive_entries(archive_path).map_err(|e| e.to_string())?;
    let prefix = if inner_prefix.is_empty() {
        String::new()
    } else {
        format!("{}/", inner_prefix.trim_end_matches('/'))
    };

    let mut seen = HashSet::new();
    let mut out = Vec::new();

    for e in raw {
        let clean = e.inner_path.trim_matches('/');
        if !prefix.is_empty() && !clean.starts_with(&prefix) {
            continue;
        }
        let rest = clean.strip_prefix(&prefix).unwrap_or(clean);
        if rest.is_empty() {
            continue;
        }
        let (child_name, is_nested) = match rest.split_once('/') {
            Some((first, _)) => (first.to_string(), true),
            None => (rest.to_string(), e.is_dir),
        };
        if !seen.insert(child_name.to_ascii_lowercase()) {
            continue;
        }
        let is_dir = is_nested || e.is_dir;
        let ext = if is_dir {
            String::new()
        } else {
            Path::new(&child_name)
                .extension()
                .map(|x| x.to_string_lossy().to_string())
                .unwrap_or_default()
        };
        out.push(FileEntry {
            icon_key: if is_dir {
                "__folder__".into()
            } else {
                format!(".{}", ext.to_ascii_lowercase())
            },
            name: child_name.clone(),
            path: archive_path.join(if prefix.is_empty() {
                child_name
            } else {
                format!("{}{}", prefix.replace('/', "\\"), child_name)
            }),
            kind: if is_dir { ItemKind::Folder } else { ItemKind::File },
            type_name: infer_type_name(is_dir, &ext),
            extension: ext,
            size_bytes: if is_dir { None } else { Some(e.size) },
            folder_item_count: None,
            modified: None,
            created: None,
            deleted_at: None,
            original_folder: None,
            attributes: FileAttributesFlags::default(),
            tags: Vec::new(),
            git: GitItemInfo::default(),
            sync_status: Default::default(),
            shortcut_target: None,
            is_archive: false,
        });
    }

    Ok(out)
}

fn enumerate_tagged_virtual(
    tag_uid: &str,
    tags_by_path: &HashMap<String, Vec<String>>,
) -> Vec<FileEntry> {
    let mut out = Vec::new();
    for (path_lower, uids) in tags_by_path {
        if tag_uid == "all" || uids.iter().any(|u| u.eq_ignore_ascii_case(tag_uid)) {
            let p = PathBuf::from(path_lower);
            if let Some(mut entry) = stat_single_path(&p) {
                entry.tags = uids.clone();
                out.push(entry);
            }
        }
    }
    out
}

/// Reads `$Recycle.Bin` `$I` metadata files on local fixed drives so Recycle Bin renders natively and fast.
pub fn enumerate_recycle_bin() -> Vec<FileEntry> {
    let mut out = Vec::new();
    for drive_byte in b'C'..=b'Z' {
        let rb_root = PathBuf::from(format!("{}:\\$Recycle.Bin", drive_byte as char));
        let Ok(sid_dirs) = fs::read_dir(&rb_root) else {
            continue;
        };
        for sid_entry in sid_dirs.flatten() {
            let sid_path = sid_entry.path();
            if !sid_path.is_dir() {
                continue;
            }
            let Ok(items) = fs::read_dir(&sid_path) else {
                continue;
            };
            for item in items.flatten() {
                let name = item.file_name().to_string_lossy().to_string();
                if let Some(suffix) = name.strip_prefix("$I") {
                    let info_path = item.path();
                    let r_path = sid_path.join(format!("$R{suffix}"));
                    if !r_path.exists() {
                        continue;
                    }
                    if let Some((orig_path, orig_size, deleted_at)) = parse_recycle_i_file(&info_path) {
                        let is_dir = r_path.is_dir();
                        let display_name = Path::new(&orig_path)
                            .file_name()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_else(|| orig_path.clone());
                        let orig_parent = Path::new(&orig_path)
                            .parent()
                            .map(|p| p.to_string_lossy().to_string())
                            .unwrap_or_default();
                        let ext = if is_dir {
                            String::new()
                        } else {
                            Path::new(&display_name)
                                .extension()
                                .map(|e| e.to_string_lossy().to_string())
                                .unwrap_or_default()
                        };
                        out.push(FileEntry {
                            icon_key: if is_dir {
                                "__folder__".into()
                            } else {
                                format!(".{}", ext.to_ascii_lowercase())
                            },
                            name: display_name,
                            path: r_path,
                            kind: if is_dir { ItemKind::Folder } else { ItemKind::File },
                            type_name: infer_type_name(is_dir, &ext),
                            extension: ext,
                            size_bytes: Some(orig_size),
                            folder_item_count: None,
                            modified: None,
                            created: None,
                            deleted_at,
                            original_folder: Some(orig_parent),
                            attributes: FileAttributesFlags::default(),
                            tags: Vec::new(),
                            git: GitItemInfo::default(),
                            sync_status: Default::default(),
                            shortcut_target: Some(info_path),
                            is_archive: false,
                        });
                    }
                }
            }
        }
    }
    out
}

pub fn parse_recycle_i_file(path: &Path) -> Option<(String, u64, Option<DateTime<Utc>>)> {
    let bytes = fs::read(path).ok()?;
    if bytes.len() < 28 {
        return None;
    }
    let version = u64::from_le_bytes(bytes[0..8].try_into().ok()?);
    let size = u64::from_le_bytes(bytes[8..16].try_into().ok()?);
    let ft_raw = u64::from_le_bytes(bytes[16..24].try_into().ok()?);
    let ft = FILETIME {
        dwLowDateTime: (ft_raw & 0xFFFF_FFFF) as u32,
        dwHighDateTime: (ft_raw >> 32) as u32,
    };
    let deleted_at = filetime_to_utc(ft);

    let name_bytes = if version >= 2 {
        let char_count = u32::from_le_bytes(bytes[24..28].try_into().ok()?) as usize;
        let end = (28 + char_count * 2).min(bytes.len());
        &bytes[28..end]
    } else {
        &bytes[24..]
    };

    let u16s: Vec<u16> = name_bytes
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .take_while(|&w| w != 0)
        .collect();
    let orig = String::from_utf16_lossy(&u16s);
    Some((orig, size, deleted_at))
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

pub fn calculate_folder_size(path: &Path, cancel: &AtomicBool) -> (u64, usize, usize) {
    if cancel.load(Ordering::Relaxed) {
        return (0, 0, 0);
    }
    let mut pattern = path.to_string_lossy().to_string();
    if !pattern.ends_with('\\') {
        pattern.push('\\');
    }
    pattern.push('*');
    let wide = to_wide_null(&pattern);
    let mut data = WIN32_FIND_DATAW::default();

    let Ok(handle) = (unsafe {
        FindFirstFileExW(
            PCWSTR(wide.as_ptr()),
            FindExInfoBasic,
            &mut data as *mut _ as *mut _,
            FindExSearchNameMatch,
            None,
            FIND_FIRST_EX_LARGE_FETCH,
        )
    }) else {
        return (0, 0, 0);
    };

    if handle == INVALID_HANDLE_VALUE {
        return (0, 0, 0);
    }

    let mut total_bytes = 0u64;
    let mut files = 0usize;
    let mut dirs = 0usize;
    let mut subdirs = Vec::new();

    unsafe {
        loop {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            let name = wide_buf_to_string(&data.cFileName);
            if name != "." && name != ".." {
                let is_dir = (data.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY.0) != 0;
                let is_reparse = (data.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT.0) != 0;
                if is_dir {
                    dirs += 1;
                    if !is_reparse {
                        subdirs.push(path.join(name));
                    }
                } else {
                    files += 1;
                    total_bytes += ((data.nFileSizeHigh as u64) << 32) | (data.nFileSizeLow as u64);
                }
            }
            if FindNextFileW(handle, &mut data).is_err() {
                break;
            }
        }
        let _ = FindClose(handle);
    }

    let sub_totals: Vec<(u64, usize, usize)> = subdirs
        .par_iter()
        .map(|sub| calculate_folder_size(sub, cancel))
        .collect();
    for (b, f, d) in sub_totals {
        total_bytes += b;
        files += f;
        dirs += d;
    }

    (total_bytes, files, dirs)
}

pub fn read_ntfs_file_tags(path: &Path) -> Vec<String> {
    let ads_path = format!("{}:files", path.to_string_lossy());
    if let Ok(raw) = fs::read_to_string(ads_path) {
        return raw
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }
    Vec::new()
}

pub fn list_alternate_data_streams(path: &Path) -> Vec<(String, u64)> {
    let wide = to_wide_null(&path.to_string_lossy());
    let mut stream_data = WIN32_FIND_STREAM_DATA::default();
    let Ok(handle) = (unsafe {
        FindFirstStreamW(
            PCWSTR(wide.as_ptr()),
            FindStreamInfoStandard,
            &mut stream_data as *mut _ as *mut _,
            0,
        )
    }) else {
        return Vec::new();
    };
    if handle == INVALID_HANDLE_VALUE {
        return Vec::new();
    }

    let mut out = Vec::new();
    unsafe {
        loop {
            let name = wide_buf_to_string(&stream_data.cStreamName);
            if !name.is_empty() && name != "::$DATA" {
                out.push((name, stream_data.StreamSize as u64));
            }
            if FindNextStreamW(handle, &mut stream_data as *mut _ as *mut _).is_err() {
                break;
            }
        }
        let _ = FindClose(handle);
    }
    out
}
