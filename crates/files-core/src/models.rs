use chrono::{DateTime, Local, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItemKind {
    File,
    Folder,
    Shortcut,
    Archive,
    Drive,
    Virtual,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileAttributesFlags {
    pub hidden: bool,
    pub system: bool,
    pub readonly: bool,
    pub archive: bool,
    pub compressed: bool,
    pub encrypted: bool,
    pub reparse_point: bool,
    pub offline: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum GitFileStatus {
    #[default]
    None,
    Modified,
    Added,
    Deleted,
    Renamed,
    Untracked,
    Ignored,
    Conflicted,
    Clean,
}

impl GitFileStatus {
    pub fn short_label(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Modified => "M",
            Self::Added => "A",
            Self::Deleted => "D",
            Self::Renamed => "R",
            Self::Untracked => "?",
            Self::Ignored => "!",
            Self::Conflicted => "U",
            Self::Clean => "✓",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Modified => "Modified",
            Self::Added => "Added",
            Self::Deleted => "Deleted",
            Self::Renamed => "Renamed",
            Self::Untracked => "Untracked",
            Self::Ignored => "Ignored",
            Self::Conflicted => "Conflicted",
            Self::Clean => "Clean",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GitItemInfo {
    pub status: GitFileStatus,
    pub last_commit_date: Option<DateTime<Utc>>,
    pub last_commit_message: String,
    pub last_commit_author: String,
    pub last_commit_sha: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitBranchInfo {
    pub name: String,
    pub is_current: bool,
    pub is_remote: bool,
    pub ahead: usize,
    pub behind: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GitRepoState {
    pub root: PathBuf,
    pub branch: String,
    pub head_sha: String,
    pub ahead: usize,
    pub behind: usize,
    pub modified_count: usize,
    pub untracked_count: usize,
    pub staged_count: usize,
    pub branches: Vec<GitBranchInfo>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum CloudSyncStatus {
    #[default]
    Unknown,
    Synced,
    Syncing,
    CloudOnly,
    LocallyAvailable,
    AlwaysAvailable,
    Excluded,
    Error,
}

impl CloudSyncStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unknown => "",
            Self::Synced => "Synced",
            Self::Syncing => "Syncing",
            Self::CloudOnly => "Online-only",
            Self::LocallyAvailable => "Available locally",
            Self::AlwaysAvailable => "Always keep on device",
            Self::Excluded => "Excluded",
            Self::Error => "Sync error",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub kind: ItemKind,
    pub extension: String,
    pub type_name: String,
    pub size_bytes: Option<u64>,
    pub folder_item_count: Option<usize>,
    pub modified: Option<DateTime<Utc>>,
    pub created: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub original_folder: Option<String>,
    pub attributes: FileAttributesFlags,
    pub tags: Vec<String>,
    pub git: GitItemInfo,
    pub sync_status: CloudSyncStatus,
    pub shortcut_target: Option<PathBuf>,
    pub is_archive: bool,
    pub icon_key: String,
}

impl FileEntry {
    pub fn is_dir(&self) -> bool {
        self.kind == ItemKind::Folder || self.kind == ItemKind::Drive
    }

    pub fn display_name(&self, show_extensions: bool) -> &str {
        if show_extensions || self.is_dir() || self.extension.is_empty() {
            &self.name
        } else {
            let suffix_len = self.extension.len() + 1; // '.' + ext
            if self.name.len() > suffix_len && self.name.as_bytes()[self.name.len() - suffix_len] == b'.' {
                &self.name[..self.name.len() - suffix_len]
            } else {
                &self.name
            }
        }
    }

    pub fn parent_path_str(&self) -> String {
        self.path
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DriveKind {
    Fixed,
    Removable,
    Network,
    Optical,
    RamDisk,
    Cloud,
    Unknown,
}

impl DriveKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fixed => "Local Disk",
            Self::Removable => "Removable Drive",
            Self::Network => "Network Drive",
            Self::Optical => "CD/DVD Drive",
            Self::RamDisk => "RAM Disk",
            Self::Cloud => "Cloud Drive",
            Self::Unknown => "Drive",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DriveInfo {
    pub path: PathBuf,
    pub name: String,
    pub label: String,
    pub filesystem: String,
    pub kind: DriveKind,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

impl DriveInfo {
    pub fn used_bytes(&self) -> u64 {
        self.total_bytes.saturating_sub(self.free_bytes)
    }

    pub fn used_fraction(&self) -> f32 {
        if self.total_bytes == 0 {
            0.0
        } else {
            (self.used_bytes() as f64 / self.total_bytes as f64) as f32
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudDriveInfo {
    pub provider: String,
    pub account_name: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WslDistroInfo {
    pub name: String,
    pub path: PathBuf,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryInfo {
    pub name: String,
    pub path: PathBuf,
    pub folders: Vec<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PinnedFolder {
    pub name: String,
    pub path: PathBuf,
    pub icon_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileTagDef {
    pub uid: String,
    pub name: String,
    pub color_hex: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum LayoutMode {
    #[default]
    Details,
    List,
    Cards,
    Grid,
    Columns,
    Gallery,
    Adaptive,
}

impl LayoutMode {
    pub fn all() -> &'static [Self] {
        &[
            Self::Details,
            Self::List,
            Self::Cards,
            Self::Grid,
            Self::Columns,
            Self::Gallery,
            Self::Adaptive,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Details => "Details",
            Self::List => "List",
            Self::Cards => "Cards",
            Self::Grid => "Grid",
            Self::Columns => "Columns",
            Self::Gallery => "Gallery",
            Self::Adaptive => "Adaptive",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum UiDensity {
    #[default]
    Comfortable,
    Compact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SidebarDisplayMode {
    #[default]
    Expanded,
    Compact,
    Hidden,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SearchScope {
    #[default]
    CurrentAndSubfolders,
    CurrentFolderOnly,
    EntireDrive,
    Home,
}

impl SearchScope {
    pub fn label(self) -> &'static str {
        match self {
            Self::CurrentAndSubfolders => "Current folder & subfolders",
            Self::CurrentFolderOnly => "Current folder only",
            Self::EntireDrive => "Entire drive",
            Self::Home => "All drives / Home",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ViewSizePreset {
    Compact,
    #[default]
    Medium,
    Large,
    ExtraLarge,
}

impl ViewSizePreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Medium => "Medium",
            Self::Large => "Large",
            Self::ExtraLarge => "Extra Large",
        }
    }

    pub fn row_height(self) -> f32 {
        match self {
            Self::Compact => 24.0,
            Self::Medium => 30.0,
            Self::Large => 38.0,
            Self::ExtraLarge => 46.0,
        }
    }

    pub fn grid_tile_size(self) -> f32 {
        match self {
            Self::Compact => 86.0,
            Self::Medium => 114.0,
            Self::Large => 154.0,
            Self::ExtraLarge => 204.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SortOption {
    #[default]
    Name,
    DateModified,
    DateCreated,
    Size,
    FileType,
    SyncStatus,
    FileTag,
    OriginalFolder,
    DateDeleted,
    Path,
}

impl SortOption {
    pub fn all() -> &'static [Self] {
        &[
            Self::Name,
            Self::DateModified,
            Self::DateCreated,
            Self::Size,
            Self::FileType,
            Self::SyncStatus,
            Self::FileTag,
            Self::OriginalFolder,
            Self::DateDeleted,
            Self::Path,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Name => "Name",
            Self::DateModified => "Date modified",
            Self::DateCreated => "Date created",
            Self::Size => "Size",
            Self::FileType => "Type",
            Self::SyncStatus => "Sync status",
            Self::FileTag => "Tags",
            Self::OriginalFolder => "Original location",
            Self::DateDeleted => "Date deleted",
            Self::Path => "Path",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SortDirection {
    #[default]
    Ascending,
    Descending,
}

impl SortDirection {
    pub fn toggle(self) -> Self {
        match self {
            Self::Ascending => Self::Descending,
            Self::Descending => Self::Ascending,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum FolderSortPlacement {
    #[default]
    FoldersFirst,
    FilesFirst,
    Together,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum GroupOption {
    #[default]
    None,
    Name,
    DateModified,
    DateCreated,
    Size,
    FileType,
    SyncStatus,
    FileTag,
    OriginalFolder,
    DateDeleted,
    FolderPath,
}

impl GroupOption {
    pub fn all() -> &'static [Self] {
        &[
            Self::None,
            Self::Name,
            Self::DateModified,
            Self::DateCreated,
            Self::Size,
            Self::FileType,
            Self::SyncStatus,
            Self::FileTag,
            Self::OriginalFolder,
            Self::DateDeleted,
            Self::FolderPath,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Name => "Name",
            Self::DateModified => "Date modified",
            Self::DateCreated => "Date created",
            Self::Size => "Size",
            Self::FileType => "Type",
            Self::SyncStatus => "Sync status",
            Self::FileTag => "Tags",
            Self::OriginalFolder => "Original location",
            Self::DateDeleted => "Date deleted",
            Self::FolderPath => "Folder",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DateTimeFormat {
    #[default]
    Application,
    System,
    Universal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SizeUnitFormat {
    #[default]
    Binary,
    Decimal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum PaneSplitOrientation {
    #[default]
    Vertical,
    Horizontal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum InfoPaneTab {
    #[default]
    Details,
    Preview,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum InfoPanePosition {
    #[default]
    Right,
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    #[default]
    System,
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum BackdropMaterial {
    #[default]
    Mica,
    MicaAlt,
    Acrylic,
    Solid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum DeleteConfirmationPolicy {
    #[default]
    Always,
    PermanentOnly,
    Never,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ConflictResolution {
    #[default]
    Ask,
    Replace,
    Skip,
    KeepBoth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArchiveFormat {
    Zip,
    SevenZip,
    Tar,
    TarGz,
}

impl ArchiveFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Zip => "zip",
            Self::SevenZip => "7z",
            Self::Tar => "tar",
            Self::TarGz => "tar.gz",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Zip => "ZIP (.zip)",
            Self::SevenZip => "7-Zip (.7z)",
            Self::Tar => "TAR (.tar)",
            Self::TarGz => "GZip TAR (.tar.gz)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum CompressionLevel {
    Store,
    Fast,
    #[default]
    Normal,
    Maximum,
    Ultra,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchiveEntryInfo {
    pub inner_path: String,
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub compressed_size: u64,
    pub modified: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileHashes {
    pub md5: String,
    pub sha1: String,
    pub sha256: String,
    pub sha512: String,
    pub crc32: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AceInfo {
    pub principal: String,
    pub kind: String,
    pub rights: String,
    pub inherited: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignatureInfo {
    pub is_signed: bool,
    pub is_valid: bool,
    pub signer: String,
    pub issuer: String,
    pub status_message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationKind {
    Copy,
    Move,
    Delete,
    Recycle,
    Restore,
    Compress,
    Decompress,
    Hash,
    Git,
    FolderSize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationStatus {
    InProgress,
    Success,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone)]
pub struct StatusCard {
    pub id: u64,
    pub kind: OperationKind,
    pub title: String,
    pub subtitle: String,
    pub status: OperationStatus,
    pub progress: f32,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub speed_bps: f64,
    pub speed_history: Vec<f32>,
    pub started_at: DateTime<Local>,
}

/// Format byte sizes in Binary (KiB/MiB/GiB or Windows-style KB/MB/GB base-1024) or Decimal (base-1000).
pub fn format_size(bytes: u64, unit_format: SizeUnitFormat) -> String {
    let base: f64 = match unit_format {
        SizeUnitFormat::Binary => 1024.0,
        SizeUnitFormat::Decimal => 1000.0,
    };
    let units = match unit_format {
        SizeUnitFormat::Binary => ["B", "KB", "MB", "GB", "TB", "PB"],
        SizeUnitFormat::Decimal => ["B", "kB", "MB", "GB", "TB", "PB"],
    };
    if bytes < base as u64 {
        return format!("{bytes} B");
    }
    let mut val = bytes as f64;
    let mut idx = 0;
    while val >= base && idx + 1 < units.len() {
        val /= base;
        idx += 1;
    }
    if val >= 100.0 {
        format!("{val:.0} {}", units[idx])
    } else if val >= 10.0 {
        format!("{val:.1} {}", units[idx])
    } else {
        format!("{val:.2} {}", units[idx])
    }
}

pub fn format_datetime(dt: Option<DateTime<Utc>>, mode: DateTimeFormat) -> String {
    let Some(dt) = dt else {
        return String::new();
    };
    let local: DateTime<Local> = dt.with_timezone(&Local);
    match mode {
        DateTimeFormat::Universal => dt.format("%Y-%m-%d %H:%M:%S UTC").to_string(),
        DateTimeFormat::System => local.format("%Y-%m-%d %H:%M").to_string(),
        DateTimeFormat::Application => {
            let now = Local::now();
            let diff = now.signed_duration_since(local);
            if diff.num_seconds() < 60 && diff.num_seconds() >= 0 {
                "Just now".to_string()
            } else if diff.num_minutes() < 60 && diff.num_minutes() >= 0 {
                format!("{} min ago", diff.num_minutes())
            } else if local.date_naive() == now.date_naive() {
                local.format("Today %H:%M").to_string()
            } else if local.date_naive() == now.date_naive().pred_opt().unwrap_or(now.date_naive()) {
                local.format("Yesterday %H:%M").to_string()
            } else {
                local.format("%b %d, %Y %H:%M").to_string()
            }
        }
    }
}

pub fn is_archive_extension(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "zip" | "7z" | "tar" | "gz" | "tgz" | "xz" | "bz2" | "rar" | "iso"
    )
}

pub fn is_image_extension(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "ico" | "tiff" | "tif" | "tga" | "svg" | "avif"
    )
}

pub fn is_video_extension(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "mp4" | "webm" | "mkv" | "mov" | "m4v" | "avi" | "ogv" | "wmv" | "flv"
    )
}

pub fn is_audio_extension(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "mp3" | "wav" | "ogg" | "flac" | "m4a" | "aac" | "opus" | "wma"
    )
}

pub fn is_pdf_extension(ext: &str) -> bool {
    ext.eq_ignore_ascii_case("pdf")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellMenuItemDto {
    pub id: u32,
    pub label: String,
    pub verb: String,
    pub icon_data_url: Option<String>,
    pub is_separator: bool,
    pub disabled: bool,
    pub children: Vec<ShellMenuItemDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShellMenuSessionDto {
    pub session_id: u64,
    pub items: Vec<ShellMenuItemDto>,
}

/// Fast pure-Rust RGBA -> PNG data URL helper for small shell icons.
pub fn encode_rgba_png_data_url(w: u32, h: u32, rgba: &[u8]) -> Option<String> {
    use flate2::write::ZlibEncoder;
    use flate2::Compression;
    use std::io::Write;

    if w == 0 || h == 0 || rgba.len() != (w as usize) * (h as usize) * 4 {
        return None;
    }

    let stride = (w as usize) * 4;
    let mut raw = Vec::with_capacity((stride + 1) * (h as usize));
    for y in 0..(h as usize) {
        raw.push(0); // filter type 0 (None)
        raw.extend_from_slice(&rgba[y * stride..(y + 1) * stride]);
    }
    let mut z = ZlibEncoder::new(Vec::new(), Compression::fast());
    z.write_all(&raw).ok()?;
    let idat = z.finish().ok()?;

    let mut png = Vec::with_capacity(64 + idat.len());
    png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

    let write_chunk = |out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        out.extend_from_slice(tag);
        out.extend_from_slice(data);
        let mut crc_buf = Vec::with_capacity(4 + data.len());
        crc_buf.extend_from_slice(tag);
        crc_buf.extend_from_slice(data);
        out.extend_from_slice(&crc32fast::hash(&crc_buf).to_be_bytes());
    };

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&w.to_be_bytes());
    ihdr[4..8].copy_from_slice(&h.to_be_bytes());
    ihdr[8] = 8; // bit depth
    ihdr[9] = 6; // RGBA
    write_chunk(&mut png, b"IHDR", &ihdr);
    write_chunk(&mut png, b"IDAT", &idat);
    write_chunk(&mut png, b"IEND", &[]);

    const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut b64 = String::with_capacity(((png.len() + 2) / 3) * 4);
    for chunk in png.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = *chunk.get(1).unwrap_or(&0) as usize;
        let b2 = *chunk.get(2).unwrap_or(&0) as usize;
        let n = (b0 << 16) | (b1 << 8) | b2;
        b64.push(B64[(n >> 18) & 63] as char);
        b64.push(B64[(n >> 12) & 63] as char);
        b64.push(if chunk.len() > 1 { B64[(n >> 6) & 63] as char } else { '=' });
        b64.push(if chunk.len() > 2 { B64[n & 63] as char } else { '=' });
    }
    Some(format!("data:image/png;base64,{b64}"))
}

pub fn is_text_or_code_extension(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "txt" | "md" | "markdown" | "mdx" | "rs" | "toml" | "json" | "jsonc" | "yaml" | "yml"
            | "xml" | "html" | "htm" | "css" | "scss" | "less" | "js" | "jsx" | "mjs" | "cjs"
            | "ts" | "tsx" | "py" | "cs" | "xaml" | "cpp" | "cc" | "cxx" | "c" | "h" | "hpp"
            | "go" | "java" | "kt" | "kts" | "swift" | "ps1" | "psm1" | "bat" | "cmd" | "sh"
            | "bash" | "zsh" | "fish" | "ini" | "cfg" | "conf" | "log" | "csv" | "tsv" | "sql"
            | "gitignore" | "gitattributes" | "env" | "vue" | "svelte" | "php" | "rb" | "lua"
            | "r" | "dart" | "zig" | "lock" | "properties" | "reg" | "inf" | "nfo"
    )
}
