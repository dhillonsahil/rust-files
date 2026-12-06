use crate::models::{
    FileTagDef, InfoPanePosition, InfoPaneTab, PaneSplitOrientation, SearchScope,
};
use crate::settings::{FolderLayoutPref, default_file_tags};
use chrono::Utc;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

pub struct RustFilesPaths;

impl RustFilesPaths {
    fn portable_data_dir() -> Option<PathBuf> {
        let exe = std::env::current_exe().ok()?;
        let dir = exe.parent()?;
        if dir.join("portable.txt").is_file()
            || dir.join(".portable").is_file()
            || dir.join("RustFilesData").is_dir()
        {
            Some(dir.join("RustFilesData"))
        } else {
            None
        }
    }

    pub fn is_portable_mode() -> bool {
        Self::portable_data_dir().is_some()
    }

    pub fn root_dir() -> PathBuf {
        if let Some(dir) = Self::portable_data_dir() {
            return dir;
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            PathBuf::from(appdata).join("RustFiles")
        } else if let Some(proj) = directories::ProjectDirs::from("org", "RustFiles", "RustFiles") {
            proj.config_dir().to_path_buf()
        } else {
            PathBuf::from(".rustfiles")
        }
    }

    pub fn ensure_dirs() -> PathBuf {
        let root = Self::root_dir();
        for sub in ["", "backups", "logs", "cache", "thumbnails", "eframe_state"] {
            let p = if sub.is_empty() { root.clone() } else { root.join(sub) };
            let _ = fs::create_dir_all(p);
        }
        root
    }

    pub fn settings_json() -> PathBuf {
        Self::ensure_dirs().join("settings.json")
    }

    pub fn session_json() -> PathBuf {
        Self::ensure_dirs().join("session.json")
    }

    pub fn tags_db() -> PathBuf {
        Self::ensure_dirs().join("tags.db")
    }

    pub fn recents_db() -> PathBuf {
        Self::ensure_dirs().join("recents.db")
    }

    pub fn eframe_state_dir() -> PathBuf {
        Self::ensure_dirs().join("eframe_state")
    }

    pub fn thumbnails_dir() -> PathBuf {
        Self::ensure_dirs().join("thumbnails")
    }
}

/// Atomic file write: writes to a temporary sibling file and renames into place, keeping a backup of prior valid state.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension(format!("tmp.{}", std::process::id()));
    fs::write(&tmp, bytes)?;
    if path.exists() {
        if let Some(name) = path.file_name() {
            let backup = RustFilesPaths::root_dir()
                .join("backups")
                .join(format!("{}.bak", name.to_string_lossy()));
            let _ = fs::copy(path, backup);
        }
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp, path)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", content = "data")]
pub enum SavedLocation {
    Home,
    Folder(PathBuf),
    RecycleBin,
    Tag { uid: String, name: String },
    Search { root: PathBuf, query: String, scope: SearchScope },
    Settings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedColWidths {
    pub name: f32,
    pub tags: f32,
    pub git: f32,
    pub date_modified: f32,
    pub file_type: f32,
    pub size: f32,
}

impl Default for SavedColWidths {
    fn default() -> Self {
        Self {
            name: 340.0,
            tags: 90.0,
            git: 62.0,
            date_modified: 155.0,
            file_type: 150.0,
            size: 95.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedPaneState {
    pub location: SavedLocation,
    pub history: Vec<SavedLocation>,
    pub history_index: usize,
    pub pref: FolderLayoutPref,
    pub col_widths: SavedColWidths,
    pub filter_text: String,
    pub search_input: String,
    pub search_scope: SearchScope,
    pub selected_paths: Vec<PathBuf>,
}

impl Default for SavedPaneState {
    fn default() -> Self {
        Self {
            location: SavedLocation::Home,
            history: vec![SavedLocation::Home],
            history_index: 0,
            pref: FolderLayoutPref::default(),
            col_widths: SavedColWidths::default(),
            filter_text: String::new(),
            search_input: String::new(),
            search_scope: SearchScope::CurrentAndSubfolders,
            selected_paths: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedTabState {
    pub pinned: bool,
    pub dual_pane: bool,
    pub split_orientation: PaneSplitOrientation,
    pub split_ratio: f32,
    pub active_pane: usize,
    pub panes: [SavedPaneState; 2],
}

impl Default for SavedTabState {
    fn default() -> Self {
        Self {
            pinned: false,
            dual_pane: false,
            split_orientation: PaneSplitOrientation::Vertical,
            split_ratio: 0.5,
            active_pane: 0,
            panes: [SavedPaneState::default(), SavedPaneState::default()],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedSession {
    pub schema_version: u32,
    pub active_tab_index: usize,
    pub tabs: Vec<SavedTabState>,
    pub closed_tabs: Vec<SavedTabState>,
    pub shelf_items: Vec<PathBuf>,
    pub show_shelf_pane: bool,
    pub last_previewed_path: Option<PathBuf>,
    pub info_pane_enabled: bool,
    pub info_pane_tab: InfoPaneTab,
    pub info_pane_pos: InfoPanePosition,
    pub info_pane_width: f32,
    pub info_pane_height: f32,
}

impl Default for SavedSession {
    fn default() -> Self {
        Self {
            schema_version: 1,
            active_tab_index: 0,
            tabs: Vec::new(),
            closed_tabs: Vec::new(),
            shelf_items: Vec::new(),
            show_shelf_pane: false,
            last_previewed_path: None,
            info_pane_enabled: false,
            info_pane_tab: InfoPaneTab::Details,
            info_pane_pos: InfoPanePosition::Right,
            info_pane_width: 290.0,
            info_pane_height: 240.0,
        }
    }
}

impl SavedSession {
    pub fn load() -> Option<Self> {
        let p = RustFilesPaths::session_json();
        let raw = fs::read_to_string(&p).ok()?;
        let parsed: Self = serde_json::from_str(&raw).ok()?;
        if parsed.tabs.is_empty() {
            None
        } else {
            Some(parsed)
        }
    }

    pub fn save(&self) -> std::io::Result<()> {
        let p = RustFilesPaths::session_json();
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        write_atomic(&p, json.as_bytes())
    }
}

pub struct TagsDb {
    conn: Connection,
}

impl TagsDb {
    pub fn open() -> Result<Self, String> {
        let path = RustFilesPaths::tags_db();
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS tags (
                uid TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                color_hex TEXT NOT NULL,
                shortcut TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS tagged_files (
                path_lower TEXT NOT NULL,
                path_display TEXT NOT NULL,
                tag_uid TEXT NOT NULL,
                PRIMARY KEY(path_lower, tag_uid)
            );",
        )
        .map_err(|e| e.to_string())?;

        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM tags", [], |r| r.get(0))
            .unwrap_or(0);
        if count == 0 {
            let now = Utc::now().to_rfc3339();
            for t in default_file_tags() {
                let _ = conn.execute(
                    "INSERT OR IGNORE INTO tags (uid, name, color_hex, shortcut, created_at) VALUES (?1, ?2, ?3, '', ?4)",
                    params![t.uid, t.name, t.color_hex, now],
                );
            }
        }
        Ok(Self { conn })
    }

    pub fn sync_tags_list(&self, tags: &[FileTagDef]) {
        let now = Utc::now().to_rfc3339();
        let _ = self.conn.execute("DELETE FROM tags", []);
        for t in tags {
            let _ = self.conn.execute(
                "INSERT INTO tags (uid, name, color_hex, shortcut, created_at) VALUES (?1, ?2, ?3, '', ?4)",
                params![t.uid, t.name, t.color_hex, now],
            );
        }
    }

    pub fn set_file_tags(&self, path: &str, uids: &[String]) {
        let lower = path.to_ascii_lowercase();
        let _ = self
            .conn
            .execute("DELETE FROM tagged_files WHERE path_lower = ?1", params![lower]);
        for uid in uids {
            let _ = self.conn.execute(
                "INSERT OR IGNORE INTO tagged_files (path_lower, path_display, tag_uid) VALUES (?1, ?2, ?3)",
                params![lower, path, uid],
            );
        }
    }

    pub fn load_tagged_index(&self) -> HashMap<String, Vec<String>> {
        let mut map: HashMap<String, Vec<String>> = HashMap::new();
        if let Ok(mut stmt) = self
            .conn
            .prepare("SELECT tag_uid, path_display FROM tagged_files")
        {
            if let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
                for row in rows.flatten() {
                    map.entry(row.0).or_default().push(row.1);
                }
            }
        }
        map
    }
}

pub struct RecentsDb {
    conn: Connection,
}

impl RecentsDb {
    pub fn open() -> Result<Self, String> {
        let path = RustFilesPaths::recents_db();
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS recent_folders (
                path TEXT PRIMARY KEY,
                visit_count INTEGER NOT NULL DEFAULT 1,
                last_visited TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS recent_files (
                path TEXT PRIMARY KEY,
                last_opened TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS recent_searches (
                query TEXT PRIMARY KEY,
                scope TEXT NOT NULL,
                last_used TEXT NOT NULL
            );",
        )
        .map_err(|e| e.to_string())?;
        Ok(Self { conn })
    }

    pub fn record_folder_visit(&self, path: &str) {
        let now = Utc::now().to_rfc3339();
        let _ = self.conn.execute(
            "INSERT INTO recent_folders (path, visit_count, last_visited) VALUES (?1, 1, ?2)
             ON CONFLICT(path) DO UPDATE SET visit_count = visit_count + 1, last_visited = excluded.last_visited",
            params![path, now],
        );
    }

    pub fn list_recent_folders(&self, limit: usize) -> Vec<PathBuf> {
        let mut out = Vec::new();
        if let Ok(mut stmt) = self
            .conn
            .prepare("SELECT path FROM recent_folders ORDER BY last_visited DESC LIMIT ?1")
        {
            if let Ok(rows) = stmt.query_map(params![limit as i64], |r| r.get::<_, String>(0)) {
                for p in rows.flatten() {
                    let pb = PathBuf::from(p);
                    if pb.exists() {
                        out.push(pb);
                    }
                }
            }
        }
        out
    }

    pub fn record_search(&self, query: &str, scope: SearchScope) {
        let now = Utc::now().to_rfc3339();
        let _ = self.conn.execute(
            "INSERT INTO recent_searches (query, scope, last_used) VALUES (?1, ?2, ?3)
             ON CONFLICT(query) DO UPDATE SET scope = excluded.scope, last_used = excluded.last_used",
            params![query, format!("{scope:?}"), now],
        );
    }

    pub fn list_recent_searches(&self, limit: usize) -> Vec<String> {
        let mut out = Vec::new();
        if let Ok(mut stmt) = self
            .conn
            .prepare("SELECT query FROM recent_searches ORDER BY last_used DESC LIMIT ?1")
        {
            if let Ok(rows) = stmt.query_map(params![limit as i64], |r| r.get::<_, String>(0)) {
                for q in rows.flatten() {
                    out.push(q);
                }
            }
        }
        out
    }

    pub fn clear_all(&self) {
        let _ = self.conn.execute_batch(
            "DELETE FROM recent_folders; DELETE FROM recent_files; DELETE FROM recent_searches;",
        );
    }
}
