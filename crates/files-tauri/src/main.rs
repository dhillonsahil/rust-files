#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use base64::Engine;
use files_core::persistence::{RecentsDb, RustFilesPaths, SavedSession, TagsDb};
use files_core::*;
#[cfg(windows)]
use files_win32::*;
#[cfg(not(windows))]
mod platform_linux;
#[cfg(not(windows))]
use platform_linux::*;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ExtendedColorType, ImageEncoder, ImageFormat};
#[cfg(windows)]
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock, RwLock};
use tauri::{Emitter, Manager, State};

#[derive(Clone)]
struct CachedThumb {
    content_type: &'static str,
    bytes: Vec<u8>,
}

struct AppState {
    settings: Mutex<AppSettings>,
    tags_db: Mutex<Option<TagsDb>>,
    recents_db: Mutex<Option<RecentsDb>>,
    op_history: Mutex<OperationHistory>,
    watcher: Mutex<FolderWatcher>,
    search_cancels: Mutex<HashMap<String, Arc<AtomicBool>>>,
    op_cancels: Mutex<HashMap<String, Arc<AtomicBool>>>,
    #[allow(dead_code)]
    thumb_cache: Arc<RwLock<HashMap<String, CachedThumb>>>,
    hwnd_raw: Mutex<isize>,
}

#[cfg(windows)]
fn normalize_win_path(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    let bytes = s.as_bytes();
    if bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        PathBuf::from(format!("{s}\\"))
    } else {
        p.to_path_buf()
    }
}

/// LIFO thumbnail worker pool: newest visible items run first when navigating or scrolling fast.
fn enqueue_thumb_work(job: Box<dyn FnOnce() + Send>) {
    static POOL: OnceLock<Arc<(Mutex<VecDeque<Box<dyn FnOnce() + Send>>>, Condvar)>> = OnceLock::new();
    let queue = POOL.get_or_init(|| {
        let q = Arc::new((Mutex::new(VecDeque::<Box<dyn FnOnce() + Send>>::new()), Condvar::new()));
        for _ in 0..8 {
            let qc = Arc::clone(&q);
            std::thread::spawn(move || loop {
                let next = {
                    let mut lock = match qc.0.lock() {
                        Ok(g) => g,
                        Err(p) => p.into_inner(),
                    };
                    while lock.is_empty() {
                        lock = match qc.1.wait(lock) {
                            Ok(g) => g,
                            Err(p) => p.into_inner(),
                        };
                    }
                    lock.pop_back()
                };
                if let Some(f) = next {
                    f();
                }
            });
        }
        q
    });
    if let Ok(mut lock) = queue.0.lock() {
        lock.push_back(job);
        queue.1.notify_one();
    }
}

/// Separate FIFO pool for video/audio/PDF media streaming so large previews never stall thumbnails.
fn enqueue_media_work(job: Box<dyn FnOnce() + Send>) {
    static POOL: OnceLock<std::sync::mpsc::Sender<Box<dyn FnOnce() + Send>>> = OnceLock::new();
    let tx = POOL.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<Box<dyn FnOnce() + Send>>();
        let rx = Arc::new(Mutex::new(rx));
        for _ in 0..4 {
            let r = Arc::clone(&rx);
            std::thread::spawn(move || loop {
                let next = {
                    let guard = r.lock().ok();
                    guard.and_then(|g| g.recv().ok())
                };
                match next {
                    Some(f) => f(),
                    None => break,
                }
            });
        }
        tx
    });
    let _ = tx.send(job);
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BootstrapPayload {
    settings: AppSettings,
    saved_session: Option<SavedSession>,
    initial_path: Option<String>,
    drives: Vec<DriveInfo>,
    cloud_drives: Vec<CloudDriveInfo>,
    wsl_distros: Vec<WslDistroInfo>,
    libraries: Vec<LibraryInfo>,
    quick_access: Vec<PinnedFolder>,
    recent_files: Vec<PathBuf>,
    recent_folders: Vec<PathBuf>,
    recent_searches: Vec<String>,
    recycle_bin_count: u64,
    recycle_bin_bytes: u64,
    all_actions: Vec<ActionDto>,
    windows_dark: bool,
    windows_accent: String,
    data_dir: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ActionDto {
    id: &'static str,
    code: CommandCode,
    label: &'static str,
    description: &'static str,
    category: &'static str,
    default_hotkey: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DirListingResult {
    entries: Vec<FileEntry>,
    git_state: Option<GitRepoState>,
    git_items: HashMap<String, GitItemInfo>,
    is_missing: bool,
    error: Option<String>,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct SearchChunkPayload {
    search_id: String,
    entries: Vec<FileEntry>,
    done: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct TaskProgressPayload {
    task_id: String,
    kind: String,
    title: String,
    subtitle: String,
    progress: f32,
    speed_bps: f64,
    status: String,
    error: Option<String>,
}

#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum PreviewPayload {
    None,
    Folder {
        files: usize,
        dirs: usize,
        total_bytes: u64,
        top_items: Vec<String>,
    },
    Image {
        width: u32,
        height: u32,
        data_url: String,
    },
    Video {
        url: String,
        ext: String,
        size: u64,
    },
    Audio {
        url: String,
        ext: String,
        size: u64,
    },
    Pdf {
        url: String,
        size: u64,
    },
    Text {
        content: String,
        line_count: usize,
        ext: String,
        truncated: bool,
    },
    Archive {
        entries: Vec<ArchiveEntryInfo>,
        total_count: usize,
    },
    Shortcut {
        target: Option<String>,
    },
    Binary {
        size: u64,
        hex_preview: String,
        ascii_preview: String,
        ext: String,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PropertiesPayload {
    entry: FileEntry,
    folder_stats: Option<(u64, usize, usize)>,
    acls: Vec<AceInfo>,
    signature: Option<SignatureInfo>,
    shortcut_target: String,
    streams: Vec<(String, u64)>,
}

#[tauri::command]
async fn get_bootstrap_data(state: State<'_, AppState>) -> Result<BootstrapPayload, String> {
    let mut settings = state.settings.lock().map_err(|e| e.to_string())?.clone();
    if let Ok(guard) = state.tags_db.lock() {
        if let Some(ref db) = *guard {
            if !settings.file_tags.is_empty() {
                db.sync_tags_list(&settings.file_tags);
            }
            let db_idx = db.load_tagged_index();
            if !db_idx.is_empty() {
                for (path, uids) in db_idx {
                    settings.tagged_files_index.entry(path).or_insert(uids);
                }
            }
        }
    }
    let saved_session = SavedSession::load();
    let (recent_folders, recent_searches) = if let Ok(guard) = state.recents_db.lock() {
        (
            guard.as_ref().map(|d| d.list_recent_folders(18)).unwrap_or_default(),
            guard.as_ref().map(|d| d.list_recent_searches(15)).unwrap_or_default(),
        )
    } else {
        (Vec::new(), Vec::new())
    };

    let initial_path = std::env::args()
        .nth(1)
        .filter(|s| !s.starts_with('-'))
        .map(|s| normalize_win_path(Path::new(&s)).to_string_lossy().to_string());

    let (drives, cloud_drives, wsl_distros, libraries, quick_access, recent_files, rb_stats) =
        tauri::async_runtime::spawn_blocking(|| {
            (
                list_drives(),
                list_cloud_drives(),
                list_wsl_distros(),
                list_libraries(),
                default_quick_access_folders(),
                list_recent_files(16),
                query_recycle_bin_stats(),
            )
        })
        .await
        .map_err(|e| e.to_string())?;

    let all_actions = all_actions()
        .into_iter()
        .map(|a| ActionDto {
            id: a.id,
            code: a.code,
            label: a.label,
            description: a.description,
            category: a.category.label(),
            default_hotkey: a.default_hotkey,
        })
        .collect();

    Ok(BootstrapPayload {
        settings,
        saved_session,
        initial_path,
        drives,
        cloud_drives,
        wsl_distros,
        libraries,
        quick_access,
        recent_files,
        recent_folders,
        recent_searches,
        recycle_bin_count: rb_stats.0,
        recycle_bin_bytes: rb_stats.1,
        all_actions,
        windows_dark: detect_windows_dark_mode(),
        windows_accent: detect_windows_accent_hex().unwrap_or_else(|| "#0067C0".to_string()),
        data_dir: RustFilesPaths::root_dir().to_string_lossy().to_string(),
    })
}

#[tauri::command]
async fn refresh_catalogs() -> Result<serde_json::Value, String> {
    let data = tauri::async_runtime::spawn_blocking(|| {
        let drives = list_drives();
        let cloud_drives = list_cloud_drives();
        let wsl_distros = list_wsl_distros();
        let libraries = list_libraries();
        let quick_access = default_quick_access_folders();
        let recent_files = list_recent_files(16);
        let rb = query_recycle_bin_stats();
        serde_json::json!({
            "drives": drives,
            "cloudDrives": cloud_drives,
            "wslDistros": wsl_distros,
            "libraries": libraries,
            "quickAccess": quick_access,
            "recentFiles": recent_files,
            "recycleBinCount": rb.0,
            "recycleBinBytes": rb.1,
        })
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(data)
}

#[tauri::command]
async fn read_directory(
    state: State<'_, AppState>,
    location: String,
    record_visit: Option<bool>,
) -> Result<DirListingResult, String> {
    let settings = state.settings.lock().map_err(|e| e.to_string())?.clone();
    let tags_by_path = build_tags_lookup(&settings.tagged_files_index);
    let show_hidden = settings.folders.show_hidden_items;
    let show_system = settings.folders.show_protected_system_files;
    let show_dotfiles = settings.folders.show_dot_files;
    let enable_git = settings.dev_tools.enable_git_integration;

    let norm_loc = if location == "RecycleBin" || location.starts_with("tag://") {
        PathBuf::from(&location)
    } else {
        normalize_win_path(Path::new(&location))
    };

    if record_visit.unwrap_or(false) && location != "RecycleBin" && !location.starts_with("tag://") {
        if norm_loc.is_dir() {
            if let Ok(guard) = state.recents_db.lock() {
                if let Some(ref db) = *guard {
                    db.record_folder_visit(&norm_loc.to_string_lossy());
                }
            }
        }
    }

    let loc_clone = norm_loc.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        let enum_res = enumerate_directory(
            &loc_clone,
            show_hidden,
            show_system,
            show_dotfiles,
            &tags_by_path,
        );
        match enum_res {
            Ok(mut entries) => {
                let mut git_state = None;
                let mut git_items_map: HashMap<String, GitItemInfo> = HashMap::new();
                if enable_git && loc_clone.is_dir() {
                    if let Some(snap) = inspect_git_folder(&loc_clone) {
                        for e in &mut entries {
                            if let Some(gi) = snap.item_statuses.get(&e.path) {
                                e.git = gi.clone();
                            }
                        }
                        for (k, v) in snap.item_statuses {
                            git_items_map.insert(k.to_string_lossy().to_string(), v);
                        }
                        git_state = Some(snap.repo);
                    }
                }
                DirListingResult {
                    entries,
                    git_state,
                    git_items: git_items_map,
                    is_missing: false,
                    error: None,
                }
            }
            Err(err) => {
                let is_missing = loc_clone.to_string_lossy() != "RecycleBin"
                    && !loc_clone.to_string_lossy().starts_with("tag://")
                    && !loc_clone.exists();
                DirListingResult {
                    entries: Vec::new(),
                    git_state: None,
                    git_items: HashMap::new(),
                    is_missing,
                    error: Some(err),
                }
            }
        }
    })
    .await
    .map_err(|e| e.to_string())?;

    Ok(res)
}

#[tauri::command]
async fn list_subfolders(path: String) -> Result<Vec<(String, String)>, String> {
    let p = normalize_win_path(Path::new(&path));
    tauri::async_runtime::spawn_blocking(move || {
        let Ok(rd) = std::fs::read_dir(&p) else {
            return Vec::new();
        };
        let mut out: Vec<(String, String)> = rd
            .flatten()
            .filter_map(|e| {
                let ep = e.path();
                if ep.is_dir() {
                    let name = ep.file_name()?.to_string_lossy().to_string();
                    Some((name, ep.to_string_lossy().to_string()))
                } else {
                    None
                }
            })
            .take(50)
            .collect();
        out.sort_by(|a, b| natural_cmp(&a.0, &b.0));
        out
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn watch_folder(state: State<'_, AppState>, app_handle: tauri::AppHandle, path: String) {
    let p = normalize_win_path(Path::new(&path));
    if !p.is_dir() {
        return;
    }
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    if let Ok(mut w) = state.watcher.lock() {
        w.watch(&p, tx);
    }
    let watch_path_str = p.to_string_lossy().to_string();
    std::thread::spawn(move || {
        while rx.recv().is_ok() {
            // debounce burst
            std::thread::sleep(std::time::Duration::from_millis(250));
            while rx.try_recv().is_ok() {}
            let _ = app_handle.emit("folder-changed", watch_path_str.clone());
        }
    });
}

#[tauri::command]
fn start_search(
    state: State<'_, AppState>,
    app_handle: tauri::AppHandle,
    search_id: String,
    root: String,
    query: String,
    scope: SearchScope,
) -> Result<(), String> {
    let settings = state.settings.lock().map_err(|e| e.to_string())?.clone();
    if let Ok(guard) = state.recents_db.lock() {
        if let Some(ref db) = *guard {
            db.record_search(&query, scope);
        }
    }
    let cancel = Arc::new(AtomicBool::new(false));
    if let Ok(mut map) = state.search_cancels.lock() {
        map.insert(search_id.clone(), Arc::clone(&cancel));
    }

    let parsed = ParsedSearchQuery::parse(&query);
    let tags_by_path = build_tags_lookup(&settings.tagged_files_index);
    let tag_names: HashMap<String, String> = settings
        .file_tags
        .iter()
        .map(|t| (t.uid.clone(), t.name.clone()))
        .collect();
    let show_hidden = settings.folders.show_hidden_items;
    let root_path = normalize_win_path(Path::new(&root));

    let search_roots: Vec<PathBuf> = match scope {
        SearchScope::EntireDrive => {
            let s = root_path.to_string_lossy();
            if s.len() >= 2 && s.as_bytes()[1] == b':' {
                vec![PathBuf::from(format!("{}:\\", &s[..1]))]
            } else {
                vec![root_path.clone()]
            }
        }
        SearchScope::Home => {
            let qa = default_quick_access_folders();
            if qa.is_empty() {
                vec![root_path.clone()]
            } else {
                qa.into_iter().map(|q| q.path).collect()
            }
        }
        _ => vec![root_path.clone()],
    };

    std::thread::spawn(move || {
        let (chunk_tx, chunk_rx) = std::sync::mpsc::channel();
        let app2 = app_handle.clone();
        let sid2 = search_id.clone();
        std::thread::spawn(move || {
            while let Ok(entries) = chunk_rx.recv() {
                let _ = app2.emit(
                    "search-chunk",
                    SearchChunkPayload {
                        search_id: sid2.clone(),
                        entries,
                        done: false,
                    },
                );
            }
            let _ = app2.emit(
                "search-chunk",
                SearchChunkPayload {
                    search_id: sid2,
                    entries: Vec::new(),
                    done: true,
                },
            );
        });

        if scope == SearchScope::CurrentFolderOnly {
            if let Ok(entries) = enumerate_directory(&root_path, show_hidden, false, true, &tags_by_path) {
                let matched: Vec<FileEntry> = entries
                    .into_iter()
                    .filter(|entry| {
                        let tnames: Vec<String> = entry
                            .tags
                            .iter()
                            .filter_map(|id| tag_names.get(id).cloned())
                            .collect();
                        parsed.matches(entry, &tnames)
                    })
                    .collect();
                if !matched.is_empty() {
                    let _ = chunk_tx.send(matched);
                }
            }
        } else {
            for r in search_roots {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                search_directory_stream(
                    &r,
                    &parsed,
                    &tag_names,
                    &tags_by_path,
                    show_hidden,
                    &cancel,
                    &chunk_tx,
                );
            }
        }
    });
    Ok(())
}

#[tauri::command]
fn cancel_search(state: State<'_, AppState>, search_id: String) {
    if let Ok(mut map) = state.search_cancels.lock() {
        if let Some(flag) = map.remove(&search_id) {
            flag.store(true, Ordering::Relaxed);
        }
    }
}

fn filemedia_url(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let enc = urlencoding::encode(&raw);
    if cfg!(windows) {
        format!("http://filemedia.localhost/?path={enc}")
    } else {
        format!("filemedia://localhost/?path={enc}")
    }
}

fn format_hex_ascii(bytes: &[u8]) -> (String, String) {
    let mut hex = String::new();
    let mut ascii = String::new();
    for (row, chunk) in bytes.chunks(16).enumerate() {
        hex.push_str(&format!("{:04X}: ", row * 16));
        for (idx, b) in chunk.iter().enumerate() {
            if idx == 8 {
                hex.push(' ');
            }
            hex.push_str(&format!("{b:02X} "));
            ascii.push(if b.is_ascii_graphic() || *b == b' ' {
                *b as char
            } else {
                '.'
            });
        }
        hex.push('\n');
        ascii.push('\n');
    }
    (hex, ascii)
}

#[tauri::command]
async fn load_preview(path: String) -> Result<PreviewPayload, String> {
    let p = PathBuf::from(&path);
    tauri::async_runtime::spawn_blocking(move || {
        if !p.exists() {
            return PreviewPayload::None;
        }
        if p.is_dir() {
            let cancel = AtomicBool::new(false);
            let (total_bytes, files, dirs) = calculate_folder_size(&p, &cancel);
            let top_items = std::fs::read_dir(&p)
                .ok()
                .map(|rd| {
                    rd.flatten()
                        .take(15)
                        .filter_map(|e| e.file_name().into_string().ok())
                        .collect()
                })
                .unwrap_or_default();
            return PreviewPayload::Folder {
                files,
                dirs,
                total_bytes,
                top_items,
            };
        }
        let size = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        let ext = p
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        let fname_lower = p
            .file_name()
            .map(|n| n.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();

        if ext == "svg" {
            return PreviewPayload::Image {
                width: 0,
                height: 0,
                data_url: filemedia_url(&p),
            };
        }
        if is_image_extension(&ext) {
            if let Ok(img) = image::open(&p) {
                let (orig_w, orig_h) = (img.width(), img.height());
                let thumb = img.thumbnail(900, 900);
                let mut buf = Vec::new();
                if thumb.write_to(&mut Cursor::new(&mut buf), ImageFormat::Png).is_ok() {
                    let b64 = base64::engine::general_purpose::STANDARD.encode(&buf);
                    return PreviewPayload::Image {
                        width: orig_w,
                        height: orig_h,
                        data_url: format!("data:image/png;base64,{b64}"),
                    };
                }
            }
        }
        if is_video_extension(&ext) {
            return PreviewPayload::Video {
                url: filemedia_url(&p),
                ext,
                size,
            };
        }
        if is_audio_extension(&ext) {
            return PreviewPayload::Audio {
                url: filemedia_url(&p),
                ext,
                size,
            };
        }
        if is_pdf_extension(&ext) {
            return PreviewPayload::Pdf {
                url: filemedia_url(&p),
                size,
            };
        }
        if ext == "lnk" {
            return PreviewPayload::Shortcut {
                target: resolve_shortcut_target(&p).map(|t| t.display().to_string()),
            };
        }
        if is_archive_extension(&ext) {
            let entries = list_archive_entries(&p).unwrap_or_default();
            let total_count = entries.len();
            return PreviewPayload::Archive {
                entries: entries.into_iter().take(250).collect(),
                total_count,
            };
        }
        let known_text_name = matches!(
            fname_lower.as_str(),
            "readme" | "license" | "dockerfile" | "makefile" | ".gitignore" | ".env" | ".editorconfig"
        );
        if is_text_or_code_extension(&ext) || known_text_name {
            if let Ok(mut f) = std::fs::File::open(&p) {
                let cap = 128 * 1024;
                let mut buf = vec![0u8; cap];
                let n = f.read(&mut buf).unwrap_or(0);
                let content = String::from_utf8_lossy(&buf[..n]).to_string();
                let line_count = content.lines().count();
                return PreviewPayload::Text {
                    content,
                    line_count,
                    ext,
                    truncated: size > cap as u64,
                };
            }
        }
        // Smart sniff unknown extension: if valid UTF-8 without NUL in first 8KB, preview as text; else hex+ASCII dump!
        if let Ok(mut f) = std::fs::File::open(&p) {
            let sniff_cap = 32 * 1024;
            let mut buf = vec![0u8; sniff_cap];
            let n = f.read(&mut buf).unwrap_or(0);
            let slice = &buf[..n];
            if n > 0 && !slice.contains(&0) {
                if let Ok(s) = std::str::from_utf8(slice) {
                    let line_count = s.lines().count();
                    return PreviewPayload::Text {
                        content: s.to_string(),
                        line_count,
                        ext,
                        truncated: size > sniff_cap as u64,
                    };
                }
            }
            let (hex_preview, ascii_preview) = format_hex_ascii(&slice[..n.min(512)]);
            return PreviewPayload::Binary {
                size,
                hex_preview,
                ascii_preview,
                ext,
            };
        }
        PreviewPayload::Binary {
            size,
            hex_preview: String::new(),
            ascii_preview: String::new(),
            ext,
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn inspect_properties(path: String) -> Result<PropertiesPayload, String> {
    let p = PathBuf::from(&path);
    tauri::async_runtime::spawn_blocking(move || {
        let entry = stat_single_path(&p).ok_or_else(|| format!("Path not found: {}", p.display()))?;
        let folder_stats = if entry.is_dir() {
            let cancel = AtomicBool::new(false);
            Some(calculate_folder_size(&p, &cancel))
        } else {
            None
        };
        let acls = read_file_acls(&p);
        let signature = if !entry.is_dir() {
            Some(verify_authenticode_signature(&p))
        } else {
            None
        };
        let shortcut_target = if entry.kind == ItemKind::Shortcut {
            resolve_shortcut_target(&p)
                .map(|t| t.display().to_string())
                .unwrap_or_default()
        } else {
            String::new()
        };
        let streams = list_alternate_data_streams(&p);
        Ok(PropertiesPayload {
            entry,
            folder_stats,
            acls,
            signature,
            shortcut_target,
            streams,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn compute_hashes_cmd(path: String) -> Result<FileHashes, String> {
    let p = PathBuf::from(path);
    tauri::async_runtime::spawn_blocking(move || {
        let cancel = AtomicBool::new(false);
        compute_file_hashes(&p, &cancel, |_, _| {}).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn apply_properties_cmd(
    path: String,
    new_name: String,
    readonly: bool,
    hidden: bool,
) -> Result<String, String> {
    let p = PathBuf::from(&path);
    set_file_readonly_hidden(&p, readonly, hidden).map_err(|e| e.to_string())?;
    let cur_name = p
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    if !new_name.trim().is_empty() && new_name.trim() != cur_name {
        let new_p = rename_item(&p, new_name.trim()).map_err(|e| e.to_string())?;
        return Ok(new_p.to_string_lossy().to_string());
    }
    Ok(path)
}

#[tauri::command]
fn write_ads_cmd(path: String, stream_name: String, content: String) -> Result<(), String> {
    write_alternate_data_stream(Path::new(&path), &stream_name, content.as_bytes())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn save_settings_cmd(state: State<'_, AppState>, settings: AppSettings) -> Result<(), String> {
    if let Ok(guard) = state.tags_db.lock() {
        if let Some(ref db) = *guard {
            db.sync_tags_list(&settings.file_tags);
        }
    }
    settings.save().map_err(|e| e.to_string())?;
    if let Ok(mut guard) = state.settings.lock() {
        *guard = settings;
    }
    Ok(())
}

#[tauri::command]
fn save_session_cmd(session: SavedSession) -> Result<(), String> {
    session.save().map_err(|e| e.to_string())
}

#[tauri::command]
fn export_settings_cmd(state: State<'_, AppState>) -> Result<bool, String> {
    let Some(dest) = rfd::FileDialog::new()
        .set_file_name("rust-files-settings.json")
        .add_filter("JSON", &["json"])
        .save_file()
    else {
        return Ok(false);
    };
    let s = state.settings.lock().map_err(|e| e.to_string())?.clone();
    s.export_to(&dest).map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
fn import_settings_cmd(state: State<'_, AppState>) -> Result<Option<AppSettings>, String> {
    let Some(src) = rfd::FileDialog::new().add_filter("JSON", &["json"]).pick_file() else {
        return Ok(None);
    };
    let loaded = AppSettings::import_from(&src).map_err(|e| e.to_string())?;
    loaded.save().map_err(|e| e.to_string())?;
    if let Ok(mut guard) = state.settings.lock() {
        *guard = loaded.clone();
    }
    Ok(Some(loaded))
}

#[tauri::command]
fn reset_settings_cmd(state: State<'_, AppState>) -> Result<AppSettings, String> {
    let def = AppSettings::default();
    def.save().map_err(|e| e.to_string())?;
    if let Ok(mut guard) = state.settings.lock() {
        *guard = def.clone();
    }
    Ok(def)
}

#[tauri::command]
fn clear_recents_cmd(state: State<'_, AppState>) -> Result<(), String> {
    if let Ok(guard) = state.recents_db.lock() {
        if let Some(ref db) = *guard {
            db.clear_all();
        }
    }
    if let Ok(mut s) = state.settings.lock() {
        s.general.path_history.clear();
        let _ = s.save();
    }
    Ok(())
}

#[tauri::command]
fn set_file_tags_cmd(
    state: State<'_, AppState>,
    paths: Vec<String>,
    uids: Vec<String>,
) -> Result<(), String> {
    let mut settings = state.settings.lock().map_err(|e| e.to_string())?;
    for p in &paths {
        let _ = write_ntfs_file_tags(Path::new(p), &uids);
        settings.record_tagged_file(p, &uids);
        if let Ok(guard) = state.tags_db.lock() {
            if let Some(ref db) = *guard {
                db.set_file_tags(p, &uids);
            }
        }
    }
    settings.save().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn create_item_cmd(
    state: State<'_, AppState>,
    parent_dir: String,
    kind: String,
    name: String,
    shortcut_target: String,
    shortcut_args: String,
) -> Result<String, String> {
    let parent = normalize_win_path(Path::new(&parent_dir));
    let trimmed = name.trim();
    if !is_valid_windows_filename(trimmed) {
        return Err("Invalid Windows filename".into());
    }
    let created = match kind.as_str() {
        "file" => create_new_file(&parent, trimmed).map_err(|e| e.to_string())?,
        "shortcut" => {
            let lnk = parent.join(format!("{trimmed}.lnk"));
            create_shortcut(&lnk, Path::new(&shortcut_target), &shortcut_args, "", "")?;
            lnk
        }
        _ => create_new_folder(&parent, trimmed).map_err(|e| e.to_string())?,
    };
    if let Ok(mut h) = state.op_history.lock() {
        h.push(UndoableOp::Create {
            created: vec![created.clone()],
        });
    }
    Ok(created.to_string_lossy().to_string())
}

#[tauri::command]
fn create_folder_with_selection_cmd(
    state: State<'_, AppState>,
    app_handle: tauri::AppHandle,
    parent_dir: String,
    sources: Vec<String>,
) -> Result<String, String> {
    let parent = normalize_win_path(Path::new(&parent_dir));
    let new_dir = create_new_folder(&parent, "New folder").map_err(|e| e.to_string())?;
    let dest = new_dir.to_string_lossy().to_string();
    spawn_transfer_background(
        &state,
        app_handle,
        sources,
        dest.clone(),
        true,
        ConflictResolution::KeepBoth,
    );
    Ok(dest)
}

#[tauri::command]
fn rename_item_cmd(
    state: State<'_, AppState>,
    old_path: String,
    new_name: String,
) -> Result<String, String> {
    let old_p = PathBuf::from(&old_path);
    let new_p = rename_item(&old_p, new_name.trim()).map_err(|e| e.to_string())?;
    if let Ok(mut h) = state.op_history.lock() {
        h.push(UndoableOp::Rename {
            old_path: old_p,
            new_path: new_p.clone(),
        });
    }
    Ok(new_p.to_string_lossy().to_string())
}

#[tauri::command]
fn preview_bulk_rename_cmd(
    items: Vec<(String, bool)>,
    spec: BulkRenameSpec,
) -> Vec<BulkRenamePreview> {
    let conv: Vec<(PathBuf, bool)> = items.into_iter().map(|(p, d)| (PathBuf::from(p), d)).collect();
    preview_bulk_rename(&conv, &spec)
}

#[tauri::command]
fn execute_bulk_rename_cmd(
    state: State<'_, AppState>,
    items: Vec<(String, bool)>,
    spec: BulkRenameSpec,
) -> Result<usize, String> {
    let conv: Vec<(PathBuf, bool)> = items.into_iter().map(|(p, d)| (PathBuf::from(p), d)).collect();
    let previews = preview_bulk_rename(&conv, &spec);
    if previews.iter().any(|p| !p.is_valid || p.has_conflict) {
        return Err("Some target names are invalid or conflict".into());
    }
    let mut count = 0usize;
    if let Ok(mut h) = state.op_history.lock() {
        for p in previews {
            if p.original_path != p.new_path && std::fs::rename(&p.original_path, &p.new_path).is_ok() {
                h.push(UndoableOp::Rename {
                    old_path: p.original_path,
                    new_path: p.new_path,
                });
                count += 1;
            }
        }
    }
    Ok(count)
}

#[tauri::command]
fn check_conflicts_cmd(sources: Vec<String>, dest_dir: String) -> Vec<String> {
    let srcs: Vec<PathBuf> = sources.into_iter().map(PathBuf::from).collect();
    find_transfer_conflicts(&srcs, &normalize_win_path(Path::new(&dest_dir)))
}

fn spawn_transfer_background(
    state: &AppState,
    app_handle: tauri::AppHandle,
    sources: Vec<String>,
    dest_dir: String,
    is_move: bool,
    policy: ConflictResolution,
) -> String {
    let task_id = uuid::Uuid::new_v4().to_string();
    let cancel = Arc::new(AtomicBool::new(false));
    if let Ok(mut m) = state.op_cancels.lock() {
        m.insert(task_id.clone(), Arc::clone(&cancel));
    }
    let srcs: Vec<PathBuf> = sources.into_iter().map(PathBuf::from).collect();
    let dst = normalize_win_path(Path::new(&dest_dir));
    let title = format!("{} {} item(s)", if is_move { "Moving" } else { "Copying" }, srcs.len());
    let subtitle = dst.display().to_string();
    let tid = task_id.clone();

    std::thread::spawn(move || {
        let _ = app_handle.emit(
            "task-update",
            TaskProgressPayload {
                task_id: tid.clone(),
                kind: if is_move { "Move".into() } else { "Copy".into() },
                title: title.clone(),
                subtitle: subtitle.clone(),
                progress: 0.0,
                speed_bps: 0.0,
                status: "InProgress".into(),
                error: None,
            },
        );
        let start = std::time::Instant::now();
        let res = copy_or_move_items(&srcs, &dst, is_move, policy, &cancel, |prog| {
            let elapsed = start.elapsed().as_secs_f64().max(0.05);
            let frac = if prog.bytes_total == 0 {
                1.0
            } else {
                prog.bytes_done as f32 / prog.bytes_total as f32
            };
            let _ = app_handle.emit(
                "task-update",
                TaskProgressPayload {
                    task_id: tid.clone(),
                    kind: if is_move { "Move".into() } else { "Copy".into() },
                    title: title.clone(),
                    subtitle: prog.current_item,
                    progress: frac.clamp(0.0, 1.0),
                    speed_bps: prog.bytes_done as f64 / elapsed,
                    status: "InProgress".into(),
                    error: None,
                },
            );
        });
        match res {
            Ok(_) => {
                let _ = app_handle.emit(
                    "task-update",
                    TaskProgressPayload {
                        task_id: tid.clone(),
                        kind: if is_move { "Move".into() } else { "Copy".into() },
                        title,
                        subtitle,
                        progress: 1.0,
                        speed_bps: 0.0,
                        status: "Success".into(),
                        error: None,
                    },
                );
                let _ = app_handle.emit("folder-changed", dst.to_string_lossy().to_string());
            }
            Err(e) => {
                let was_cancelled = cancel.load(Ordering::Relaxed);
                let _ = app_handle.emit(
                    "task-update",
                    TaskProgressPayload {
                        task_id: tid.clone(),
                        kind: if is_move { "Move".into() } else { "Copy".into() },
                        title,
                        subtitle: if was_cancelled { "Cancelled by user".into() } else { subtitle },
                        progress: 0.0,
                        speed_bps: 0.0,
                        status: if was_cancelled { "Cancelled".into() } else { "Failed".into() },
                        error: if was_cancelled { None } else { Some(e.to_string()) },
                    },
                );
            }
        }
        if let Ok(mut map) = app_handle.state::<AppState>().op_cancels.lock() {
            map.remove(&tid);
        }
    });
    task_id
}

#[tauri::command]
fn cancel_task_cmd(state: State<'_, AppState>, task_id: String) -> bool {
    if let Ok(map) = state.op_cancels.lock() {
        if let Some(flag) = map.get(&task_id) {
            flag.store(true, Ordering::Relaxed);
            return true;
        }
    }
    false
}

#[tauri::command]
fn transfer_items_cmd(
    state: State<'_, AppState>,
    app_handle: tauri::AppHandle,
    sources: Vec<String>,
    dest_dir: String,
    is_move: bool,
    policy: ConflictResolution,
) -> String {
    spawn_transfer_background(&state, app_handle, sources, dest_dir, is_move, policy)
}

#[tauri::command]
async fn delete_items_cmd(paths: Vec<String>, permanent: bool) -> Result<(), String> {
    let ps: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    tauri::async_runtime::spawn_blocking(move || {
        if permanent {
            delete_permanently(&ps).map_err(|e| e.to_string())
        } else {
            delete_to_recycle_bin(&ps)
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn restore_recycle_items_cmd(pairs: Vec<(String, String)>) -> Result<usize, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut count = 0usize;
        for (r, i) in pairs {
            if restore_recycle_bin_item(Path::new(&r), Path::new(&i)).is_ok() {
                count += 1;
            }
        }
        count
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn empty_recycle_bin_cmd() -> Result<(), String> {
    empty_recycle_bin()
}

#[tauri::command]
fn flatten_folder_cmd(dir: String) -> Result<usize, String> {
    flatten_folder(&normalize_win_path(Path::new(&dir))).map_err(|e| e.to_string())
}

#[tauri::command]
async fn rotate_images_cmd(paths: Vec<String>, ccw: bool) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        for s in paths {
            let p = Path::new(&s);
            if let Ok(img) = image::open(p) {
                let rot = if ccw { img.rotate270() } else { img.rotate90() };
                let _ = rot.save(p);
            }
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_wallpaper_cmd(path: String) -> Result<(), String> {
    set_desktop_wallpaper(Path::new(&path))
}

#[tauri::command]
fn compress_archive_cmd(
    app_handle: tauri::AppHandle,
    sources: Vec<String>,
    dest_path: String,
    format: ArchiveFormat,
    level: CompressionLevel,
    password: String,
) -> String {
    let task_id = uuid::Uuid::new_v4().to_string();
    let srcs: Vec<PathBuf> = sources.into_iter().map(PathBuf::from).collect();
    let out = unique_target_path(Path::new(&dest_path));
    let tid = task_id.clone();
    std::thread::spawn(move || {
        let title = format!("Compressing {}", out.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
        let _ = app_handle.emit("task-update", TaskProgressPayload {
            task_id: tid.clone(),
            kind: "Archive".into(),
            title: title.clone(),
            subtitle: out.display().to_string(),
            progress: 0.0,
            speed_bps: 0.0,
            status: "InProgress".into(),
            error: None,
        });
        let started = std::time::Instant::now();
        match create_archive(&srcs, &out, format, level, &password, |done, tot, item| {
            let frac = if tot == 0 { 1.0 } else { done as f32 / tot as f32 };
            let elapsed = started.elapsed().as_secs_f64().max(0.05);
            let _ = app_handle.emit("task-update", TaskProgressPayload {
                task_id: tid.clone(),
                kind: "Archive".into(),
                title: title.clone(),
                subtitle: item.to_string(),
                progress: frac.clamp(0.0, 1.0),
                speed_bps: if tot > 100 { done as f64 / elapsed } else { 0.0 },
                status: "InProgress".into(),
                error: None,
            });
        }) {
            Ok(_) => {
                let _ = app_handle.emit("task-update", TaskProgressPayload {
                    task_id: tid,
                    kind: "Archive".into(),
                    title,
                    subtitle: out.display().to_string(),
                    progress: 1.0,
                    speed_bps: 0.0,
                    status: "Success".into(),
                    error: None,
                });
                if let Some(par) = out.parent() {
                    let _ = app_handle.emit("folder-changed", par.to_string_lossy().to_string());
                }
            }
            Err(e) => {
                let _ = app_handle.emit("task-update", TaskProgressPayload {
                    task_id: tid,
                    kind: "Archive".into(),
                    title,
                    subtitle: out.display().to_string(),
                    progress: 0.0,
                    speed_bps: 0.0,
                    status: "Failed".into(),
                    error: Some(e.to_string()),
                });
            }
        }
    });
    task_id
}

#[tauri::command]
fn extract_archive_cmd(
    app_handle: tauri::AppHandle,
    archive_path: String,
    dest_dir: String,
    smart: bool,
    password: String,
) -> String {
    let task_id = uuid::Uuid::new_v4().to_string();
    let arch = PathBuf::from(&archive_path);
    let tid = task_id.clone();
    std::thread::spawn(move || {
        let dest = if smart {
            let par = arch.parent().unwrap_or_else(|| Path::new("."));
            if is_single_root_archive(&arch) {
                par.to_path_buf()
            } else {
                let stem = arch.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "Extracted".into());
                par.join(stem)
            }
        } else {
            PathBuf::from(&dest_dir)
        };
        let title = format!("Extracting {}", arch.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
        let _ = app_handle.emit("task-update", TaskProgressPayload {
            task_id: tid.clone(),
            kind: "Extract".into(),
            title: title.clone(),
            subtitle: dest.display().to_string(),
            progress: 0.0,
            speed_bps: 0.0,
            status: "InProgress".into(),
            error: None,
        });
        let started = std::time::Instant::now();
        match extract_archive(&arch, &dest, &password, |done, tot, item| {
            let frac = if tot == 0 { 1.0 } else { done as f32 / tot as f32 };
            let elapsed = started.elapsed().as_secs_f64().max(0.05);
            let _ = app_handle.emit("task-update", TaskProgressPayload {
                task_id: tid.clone(),
                kind: "Extract".into(),
                title: title.clone(),
                subtitle: item.to_string(),
                progress: frac.clamp(0.0, 1.0),
                speed_bps: if tot > 100 { done as f64 / elapsed } else { 0.0 },
                status: "InProgress".into(),
                error: None,
            });
        }) {
            Ok(_) => {
                let _ = app_handle.emit("task-update", TaskProgressPayload {
                    task_id: tid,
                    kind: "Extract".into(),
                    title,
                    subtitle: dest.display().to_string(),
                    progress: 1.0,
                    speed_bps: 0.0,
                    status: "Success".into(),
                    error: None,
                });
                let _ = app_handle.emit("folder-changed", dest.to_string_lossy().to_string());
            }
            Err(e) => {
                let _ = app_handle.emit("task-update", TaskProgressPayload {
                    task_id: tid,
                    kind: "Extract".into(),
                    title,
                    subtitle: dest.display().to_string(),
                    progress: 0.0,
                    speed_bps: 0.0,
                    status: "Failed".into(),
                    error: Some(e.to_string()),
                });
            }
        }
    });
    task_id
}

#[tauri::command]
fn undo_cmd(state: State<'_, AppState>) -> Result<bool, String> {
    let mut h = state.op_history.lock().map_err(|e| e.to_string())?;
    let Some(op) = h.pop_undo() else {
        return Ok(false);
    };
    let cancel = AtomicBool::new(false);
    match &op {
        UndoableOp::Rename { old_path, new_path } => {
            std::fs::rename(new_path, old_path).map_err(|e| e.to_string())?;
        }
        UndoableOp::Move { moves } => {
            for (src, dst) in moves {
                if let Some(par) = src.parent() {
                    let _ = copy_or_move_items(&[dst.clone()], par, true, ConflictResolution::KeepBoth, &cancel, |_| {});
                }
            }
        }
        UndoableOp::Copy { created } | UndoableOp::Create { created } => {
            let _ = delete_to_recycle_bin(created);
        }
    }
    h.push_redo(op);
    Ok(true)
}

#[tauri::command]
fn redo_cmd(state: State<'_, AppState>) -> Result<bool, String> {
    let mut h = state.op_history.lock().map_err(|e| e.to_string())?;
    let Some(op) = h.pop_redo() else {
        return Ok(false);
    };
    let cancel = AtomicBool::new(false);
    match &op {
        UndoableOp::Rename { old_path, new_path } => {
            std::fs::rename(old_path, new_path).map_err(|e| e.to_string())?;
        }
        UndoableOp::Move { moves } => {
            for (src, dst) in moves {
                if let Some(par) = dst.parent() {
                    let _ = copy_or_move_items(&[src.clone()], par, true, ConflictResolution::KeepBoth, &cancel, |_| {});
                }
            }
        }
        _ => {}
    }
    h.push(op);
    Ok(true)
}

#[tauri::command]
fn get_history_flags(state: State<'_, AppState>) -> (bool, bool) {
    state
        .op_history
        .lock()
        .map(|h| (h.can_undo(), h.can_redo()))
        .unwrap_or((false, false))
}

#[tauri::command]
fn clipboard_copy_cmd(paths: Vec<String>, is_cut: bool) -> Result<(), String> {
    let ps: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    copy_files_to_clipboard(&ps, is_cut)
}

#[tauri::command]
fn clipboard_paste_read_cmd() -> Option<(Vec<String>, bool)> {
    read_files_from_clipboard().map(|c| {
        (
            c.paths.into_iter().map(|p| p.to_string_lossy().to_string()).collect(),
            c.is_move,
        )
    })
}

#[tauri::command]
fn paste_as_shortcut_cmd(dest_dir: String) -> Result<usize, String> {
    let dst = normalize_win_path(Path::new(&dest_dir));
    let Some(clip) = read_files_from_clipboard() else {
        return Ok(0);
    };
    let mut n = 0usize;
    for src in clip.paths {
        let name = src
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "Shortcut".into());
        let lnk = unique_target_path(&dst.join(format!("{name}.lnk")));
        if create_shortcut(&lnk, &src, "", "", "").is_ok() {
            n += 1;
        }
    }
    Ok(n)
}

#[tauri::command]
fn copy_text_cmd(text: String) -> Result<(), String> {
    copy_text_to_clipboard(&text)
}

#[tauri::command]
fn open_item_cmd(path: String) -> Result<Option<String>, String> {
    let p = PathBuf::from(&path);
    if let Some(ext) = p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()) {
        if ext == "lnk" {
            if let Some(target) = resolve_shortcut_target(&p) {
                if target.is_dir() {
                    return Ok(Some(target.to_string_lossy().to_string()));
                }
            }
        }
    }
    open_item_with_shell(&p)?;
    Ok(None)
}

#[tauri::command]
fn open_with_cmd(state: State<'_, AppState>, path: String) {
    let hwnd = *state.hwnd_raw.lock().unwrap_or_else(|e| e.into_inner());
    std::thread::spawn(move || {
        open_with_dialog(hwnd, Path::new(&path));
    });
}

#[tauri::command]
fn run_as_admin_cmd(path: String) -> Result<(), String> {
    run_as_admin(Path::new(&path))
}

#[tauri::command]
fn run_ps1_cmd(path: String) -> Result<(), String> {
    run_with_powershell(Path::new(&path))
}

#[tauri::command]
fn edit_notepad_cmd(path: String) -> Result<(), String> {
    edit_in_notepad(Path::new(&path))
}

#[tauri::command]
fn open_terminal_cmd(state: State<'_, AppState>, dir: String, as_admin: bool) -> Result<(), String> {
    let term = state
        .settings
        .lock()
        .map_err(|e| e.to_string())?
        .dev_tools
        .terminal_app
        .clone();
    open_terminal_in(&normalize_win_path(Path::new(&dir)), &term, as_admin)
}

#[tauri::command]
fn open_ide_cmd(state: State<'_, AppState>, dir: String) -> Result<(), String> {
    let ide = state
        .settings
        .lock()
        .map_err(|e| e.to_string())?
        .dev_tools
        .ide_path
        .clone();
    open_in_ide(&normalize_win_path(Path::new(&dir)), &ide)
}

#[tauri::command]
fn open_in_explorer_cmd(path: String) {
    open_in_file_explorer(&normalize_win_path(Path::new(&path)));
}

#[tauri::command]
fn open_classic_properties_cmd(path: String) -> Result<(), String> {
    open_classic_properties(Path::new(&path))
}

#[tauri::command]
fn show_native_shell_menu_cmd(state: State<'_, AppState>, path: String) -> Result<(), String> {
    let hwnd = *state.hwnd_raw.lock().unwrap_or_else(|e| e.into_inner());
    show_native_shell_context_menu(hwnd, Path::new(&path))
}

#[tauri::command]
async fn query_shell_context_menu_cmd(
    state: State<'_, AppState>,
    paths: Vec<String>,
    is_background: bool,
) -> Result<ShellMenuSessionDto, String> {
    let hwnd = *state.hwnd_raw.lock().unwrap_or_else(|e| e.into_inner());
    let norm: Vec<PathBuf> = paths
        .into_iter()
        .map(|s| normalize_win_path(Path::new(&s)))
        .collect();
    tauri::async_runtime::spawn_blocking(move || query_shell_context_menu(hwnd, &norm, is_background))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn invoke_shell_menu_item_cmd(session_id: u64, cmd_id: u32) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || invoke_shell_menu_item(session_id, cmd_id))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn close_shell_menu_session_cmd(session_id: u64) {
    close_shell_menu_session(session_id);
}

#[tauri::command]
fn eject_drive_cmd(path: String) -> Result<(), String> {
    eject_removable_drive(Path::new(&path))
}

#[tauri::command]
fn open_storage_sense_cmd() {
    open_storage_sense();
}

#[tauri::command]
fn spawn_new_window_cmd(path: Option<String>) {
    spawn_new_app_window(path.as_deref().map(Path::new));
}

#[tauri::command]
fn git_action_cmd(repo_root: String, args: Vec<String>) -> Result<String, String> {
    let refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    run_git_action(Path::new(&repo_root), &refs)
}

#[tauri::command]
async fn git_clone_cmd(repo_url: String, dest_parent: String, folder_name: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        git_clone(
            repo_url.trim(),
            &normalize_win_path(Path::new(&dest_parent)),
            if folder_name.trim().is_empty() {
                None
            } else {
                Some(folder_name.trim())
            },
        )
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn pick_folder_dialog_cmd() -> Option<String> {
    rfd::FileDialog::new()
        .pick_folder()
        .map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
fn pick_file_dialog_cmd(filter_name: String, exts: Vec<String>) -> Option<String> {
    let refs: Vec<&str> = exts.iter().map(|s| s.as_str()).collect();
    let mut dlg = rfd::FileDialog::new();
    if !refs.is_empty() {
        dlg = dlg.add_filter(&filter_name, &refs);
    }
    dlg.pick_file().map(|p| p.to_string_lossy().to_string())
}

#[tauri::command]
fn expand_env_vars_cmd(input: String) -> String {
    expand_windows_env_vars(&input)
}

#[tauri::command]
fn apply_dwm_theme_cmd(
    #[allow(unused_variables)] state: State<'_, AppState>,
    #[allow(unused_variables)] window: tauri::Window,
    theme_mode: ThemeMode,
    #[allow(unused_variables)] backdrop: BackdropMaterial,
) -> (bool, String) {
    let dark = match theme_mode {
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
        ThemeMode::System => detect_windows_dark_mode(),
    };
    #[cfg(windows)]
    {
        let hwnd = *state.hwnd_raw.lock().unwrap_or_else(|e| e.into_inner());
        if hwnd != 0 {
            apply_dwm_styling(hwnd, dark, backdrop);
        } else if let Ok(h) = window.window_handle() {
            if let RawWindowHandle::Win32(w) = h.as_raw() {
                let val = w.hwnd.get();
                if let Ok(mut g) = state.hwnd_raw.lock() {
                    *g = val;
                }
                apply_dwm_styling(val, dark, backdrop);
            }
        }
    }
    (dark, detect_windows_accent_hex().unwrap_or_else(|| "#0067C0".into()))
}

fn filemedia_mime(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mkv" => "video/x-matroska",
        "mov" => "video/quicktime",
        "avi" => "video/x-msvideo",
        "ogv" => "video/ogg",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" | "opus" => "audio/ogg",
        "flac" => "audio/flac",
        "m4a" => "audio/mp4",
        "aac" => "audio/aac",
        "pdf" => "application/pdf",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        _ => "application/octet-stream",
    }
}

fn parse_byte_range(range_header: Option<&str>, total_len: u64) -> Option<(u64, u64)> {
    let h = range_header?.trim();
    let spec = h.strip_prefix("bytes=")?;
    let (s_str, e_str) = spec.split_once('-')?;
    if total_len == 0 {
        return None;
    }
    if s_str.is_empty() {
        let suffix: u64 = e_str.parse().ok()?;
        let start = total_len.saturating_sub(suffix);
        return Some((start, total_len - 1));
    }
    let start: u64 = s_str.parse().ok()?;
    if start >= total_len {
        return None;
    }
    let default_end = (start + 2 * 1024 * 1024 - 1).min(total_len - 1);
    let end: u64 = if e_str.is_empty() {
        default_end
    } else {
        e_str.parse::<u64>().ok()?.min(total_len - 1).min(start + 4 * 1024 * 1024 - 1)
    };
    if end < start {
        None
    } else {
        Some((start, end))
    }
}

fn parse_query_params(uri: &str) -> HashMap<String, String> {
    let mut out = HashMap::new();
    if let Some((_, q)) = uri.split_once('?') {
        for pair in q.split('&') {
            if let Some((k, v)) = pair.split_once('=') {
                let dec = urlencoding::decode(v).map(|c| c.into_owned()).unwrap_or_else(|_| v.to_string());
                out.insert(k.to_string(), dec);
            }
        }
    }
    out
}

fn encode_thumb_fast(w: u32, h: u32, rgba: Vec<u8>, allow_jpeg: bool) -> Option<(&'static str, Vec<u8>)> {
    if w == 0 || h == 0 || rgba.len() != (w as usize) * (h as usize) * 4 {
        return None;
    }
    if allow_jpeg && rgba.chunks_exact(4).all(|c| c[3] >= 252) {
        let mut rgb = Vec::with_capacity((w as usize) * (h as usize) * 3);
        for c in rgba.chunks_exact(4) {
            rgb.push(c[0]);
            rgb.push(c[1]);
            rgb.push(c[2]);
        }
        let mut buf = Vec::with_capacity(8192);
        let enc = JpegEncoder::new_with_quality(&mut buf, 84);
        if enc.write_image(&rgb, w, h, ExtendedColorType::Rgb8).is_ok() {
            return Some(("image/jpeg", buf));
        }
    }
    let mut buf = Vec::with_capacity(8192);
    let enc = PngEncoder::new_with_quality(&mut buf, CompressionType::Fast, FilterType::NoFilter);
    enc.write_image(&rgba, w, h, ExtendedColorType::Rgba8).ok()?;
    Some(("image/png", buf))
}

fn thumb_cache_key(path: &str, size: i32, is_dir: bool) -> String {
    if size < 48 {
        let p = Path::new(path);
        let is_drive_root = path.len() <= 3 && path.as_bytes().get(1) == Some(&b':');
        if !is_drive_root {
            if is_dir {
                return format!("ext:{size}:1");
            }
            let ext = p
                .extension()
                .map(|e| e.to_string_lossy().to_ascii_lowercase())
                .unwrap_or_default();
            let unique_icon = matches!(ext.as_str(), "exe" | "lnk" | "ico" | "cur" | "url" | "scr" | "appref-ms");
            if !unique_icon && !ext.is_empty() {
                return format!("ext:{size}:0:{ext}");
            }
        }
    }
    format!("{size}:{is_dir}:{path}")
}

fn main() {
    let settings = AppSettings::load();
    let tags_db = TagsDb::open().ok();
    let recents_db = RecentsDb::open().ok();
    let thumb_cache: Arc<RwLock<HashMap<String, CachedThumb>>> = Arc::new(RwLock::new(HashMap::new()));
    let cache_for_proto = Arc::clone(&thumb_cache);

    tauri::Builder::default()
        .manage(AppState {
            settings: Mutex::new(settings.clone()),
            tags_db: Mutex::new(tags_db),
            recents_db: Mutex::new(recents_db),
            op_history: Mutex::new(OperationHistory::default()),
            watcher: Mutex::new(FolderWatcher::new()),
            search_cancels: Mutex::new(HashMap::new()),
            op_cancels: Mutex::new(HashMap::new()),
            thumb_cache,
            hwnd_raw: Mutex::new(0),
        })
        .register_asynchronous_uri_scheme_protocol("shellthumb", move |_ctx, request, responder| {
            let uri = request.uri().to_string();
            let params = parse_query_params(&uri);
            let path = params.get("path").cloned().unwrap_or_default();
            let size: i32 = params.get("size").and_then(|s| s.parse().ok()).unwrap_or(64);
            let is_dir = params.get("dir").map(|s| s == "1").unwrap_or(false);
            let cache_key = thumb_cache_key(&path, size, is_dir);

            if let Ok(guard) = cache_for_proto.read() {
                if let Some(entry) = guard.get(&cache_key) {
                    let resp = tauri::http::Response::builder()
                        .status(200)
                        .header("Content-Type", entry.content_type)
                        .header("Access-Control-Allow-Origin", "*")
                        .header("Cache-Control", "public, max-age=3600")
                        .body(entry.bytes.clone())
                        .unwrap_or_default();
                    responder.respond(resp);
                    return;
                }
            }

            let cache_write = Arc::clone(&cache_for_proto);
            enqueue_thumb_work(Box::new(move || {
                // Re-check cache in case another worker populated the shared extension icon while queued.
                if let Ok(guard) = cache_write.read() {
                    if let Some(entry) = guard.get(&cache_key) {
                        let resp = tauri::http::Response::builder()
                            .status(200)
                            .header("Content-Type", entry.content_type)
                            .header("Access-Control-Allow-Origin", "*")
                            .header("Cache-Control", "public, max-age=3600")
                            .body(entry.bytes.clone())
                            .unwrap_or_default();
                        responder.respond(resp);
                        return;
                    }
                }
                let p = Path::new(&path);
                let img = if p.exists() && size >= 48 {
                    extract_shell_thumbnail(p, size, false)
                        .or_else(|| extract_shell_icon(&path, is_dir, true))
                } else {
                    extract_shell_icon(&path, is_dir, size >= 48)
                };
                if let Some(rgba) = img {
                    if let Some((ct, encoded)) = encode_thumb_fast(rgba.width, rgba.height, rgba.rgba, size >= 48) {
                        if let Ok(mut w) = cache_write.write() {
                            if w.len() > 6000 {
                                w.clear();
                            }
                            w.insert(cache_key, CachedThumb { content_type: ct, bytes: encoded.clone() });
                        }
                        let resp = tauri::http::Response::builder()
                            .status(200)
                            .header("Content-Type", ct)
                            .header("Access-Control-Allow-Origin", "*")
                            .header("Cache-Control", "public, max-age=3600")
                            .body(encoded)
                            .unwrap_or_default();
                        responder.respond(resp);
                        return;
                    }
                }
                let resp = tauri::http::Response::builder()
                    .status(404)
                    .body(Vec::new())
                    .unwrap_or_default();
                responder.respond(resp);
            }));
        })
        .register_asynchronous_uri_scheme_protocol("filemedia", move |_ctx, request, responder| {
            let uri = request.uri().to_string();
            let params = parse_query_params(&uri);
            let path_str = params.get("path").cloned().unwrap_or_default();
            let range_hdr = request
                .headers()
                .get("range")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.to_string());

            enqueue_media_work(Box::new(move || {
                let p = PathBuf::from(&path_str);
                let Ok(mut file) = std::fs::File::open(&p) else {
                    let resp = tauri::http::Response::builder()
                        .status(404)
                        .header("Access-Control-Allow-Origin", "*")
                        .body(Vec::new())
                        .unwrap_or_default();
                    responder.respond(resp);
                    return;
                };
                let total_len = file.metadata().map(|m| m.len()).unwrap_or(0);
                let mime = filemedia_mime(&p);
                if let Some((start, end)) = parse_byte_range(range_hdr.as_deref(), total_len) {
                    let chunk_len = (end - start + 1) as usize;
                    let mut buf = vec![0u8; chunk_len];
                    if file.seek(SeekFrom::Start(start)).is_ok() && file.read_exact(&mut buf).is_ok() {
                        let resp = tauri::http::Response::builder()
                            .status(206)
                            .header("Content-Type", mime)
                            .header("Accept-Ranges", "bytes")
                            .header("Content-Range", format!("bytes {start}-{end}/{total_len}"))
                            .header("Content-Length", chunk_len.to_string())
                            .header("Access-Control-Allow-Origin", "*")
                            .body(buf)
                            .unwrap_or_default();
                        responder.respond(resp);
                        return;
                    }
                }
                let cap = (total_len as usize).min(24 * 1024 * 1024);
                let mut buf = vec![0u8; cap];
                let n = file.read(&mut buf).unwrap_or(0);
                buf.truncate(n);
                let resp = tauri::http::Response::builder()
                    .status(200)
                    .header("Content-Type", mime)
                    .header("Accept-Ranges", "bytes")
                    .header("Content-Length", n.to_string())
                    .header("Access-Control-Allow-Origin", "*")
                    .body(buf)
                    .unwrap_or_default();
                responder.respond(resp);
            }));
        })
        .setup(move |#[allow(unused_variables)] app| {
            #[cfg(windows)]
            if let Some(win) = app.get_webview_window("main") {
                let dark = match settings.appearance.theme_mode {
                    ThemeMode::Dark => true,
                    ThemeMode::Light => false,
                    ThemeMode::System => detect_windows_dark_mode(),
                };
                if let Ok(h) = win.window_handle() {
                    if let RawWindowHandle::Win32(w) = h.as_raw() {
                        let raw = w.hwnd.get();
                        if let Ok(mut g) = app.state::<AppState>().hwnd_raw.lock() {
                            *g = raw;
                        }
                        apply_dwm_styling(raw, dark, settings.appearance.backdrop_material);
                    }
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_bootstrap_data,
            refresh_catalogs,
            read_directory,
            list_subfolders,
            watch_folder,
            start_search,
            cancel_search,
            load_preview,
            inspect_properties,
            compute_hashes_cmd,
            apply_properties_cmd,
            write_ads_cmd,
            save_settings_cmd,
            save_session_cmd,
            export_settings_cmd,
            import_settings_cmd,
            reset_settings_cmd,
            clear_recents_cmd,
            set_file_tags_cmd,
            create_item_cmd,
            create_folder_with_selection_cmd,
            rename_item_cmd,
            preview_bulk_rename_cmd,
            execute_bulk_rename_cmd,
            check_conflicts_cmd,
            transfer_items_cmd,
            cancel_task_cmd,
            delete_items_cmd,
            restore_recycle_items_cmd,
            empty_recycle_bin_cmd,
            flatten_folder_cmd,
            rotate_images_cmd,
            set_wallpaper_cmd,
            compress_archive_cmd,
            extract_archive_cmd,
            undo_cmd,
            redo_cmd,
            get_history_flags,
            clipboard_copy_cmd,
            clipboard_paste_read_cmd,
            paste_as_shortcut_cmd,
            copy_text_cmd,
            open_item_cmd,
            open_with_cmd,
            run_as_admin_cmd,
            run_ps1_cmd,
            edit_notepad_cmd,
            open_terminal_cmd,
            open_ide_cmd,
            open_in_explorer_cmd,
            open_classic_properties_cmd,
            show_native_shell_menu_cmd,
            query_shell_context_menu_cmd,
            invoke_shell_menu_item_cmd,
            close_shell_menu_session_cmd,
            eject_drive_cmd,
            open_storage_sense_cmd,
            spawn_new_window_cmd,
            git_action_cmd,
            git_clone_cmd,
            pick_folder_dialog_cmd,
            pick_file_dialog_cmd,
            expand_env_vars_cmd,
            apply_dwm_theme_cmd,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Rust Files");
}
