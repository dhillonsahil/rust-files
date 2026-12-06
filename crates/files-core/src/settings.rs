use crate::models::*;
use crate::persistence::{RustFilesPaths, write_atomic};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FolderAlias {
    pub alias: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct FolderLayoutPref {
    pub layout: LayoutMode,
    pub view_size: ViewSizePreset,
    pub sort_option: SortOption,
    pub sort_direction: SortDirection,
    pub group_option: GroupOption,
    pub group_direction: SortDirection,
    pub folder_sort_placement: FolderSortPlacement,
}

impl Default for FolderLayoutPref {
    fn default() -> Self {
        Self {
            layout: LayoutMode::Details,
            view_size: ViewSizePreset::Medium,
            sort_option: SortOption::Name,
            sort_direction: SortDirection::Ascending,
            group_option: GroupOption::None,
            group_direction: SortDirection::Ascending,
            folder_sort_placement: FolderSortPlacement::FoldersFirst,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralSettings {
    pub open_specific_page_on_startup: bool,
    pub startup_path: String,
    pub continue_last_session: bool,
    pub open_new_tab_on_startup: bool,
    pub last_session_tabs: Vec<String>,
    pub last_session_selected_tab: usize,
    pub path_history: Vec<String>,
    pub search_history: Vec<String>,
    pub archive_extract_history: Vec<String>,
    pub date_time_format: DateTimeFormat,
    pub always_switch_to_new_tab: bool,
    pub always_open_dual_pane_in_new_tab: bool,
    pub show_quick_access_widget: bool,
    pub show_recent_files_widget: bool,
    pub show_drives_widget: bool,
    pub show_network_widget: bool,
    pub show_file_tags_widget: bool,
    pub quick_access_expanded: bool,
    pub recent_files_expanded: bool,
    pub drives_expanded: bool,
    pub network_expanded: bool,
    pub file_tags_expanded: bool,
    pub show_pinned_section: bool,
    pub show_library_section: bool,
    pub show_drives_section: bool,
    pub show_cloud_section: bool,
    pub show_network_section: bool,
    pub show_wsl_section: bool,
    pub show_file_tags_section: bool,
    pub pinned_folders: Vec<PinnedFolder>,
    pub unpinned_default_paths: Vec<String>,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            open_specific_page_on_startup: false,
            startup_path: "Home".to_string(),
            continue_last_session: false,
            open_new_tab_on_startup: true,
            last_session_tabs: Vec::new(),
            last_session_selected_tab: 0,
            path_history: Vec::new(),
            search_history: Vec::new(),
            archive_extract_history: Vec::new(),
            date_time_format: DateTimeFormat::Application,
            always_switch_to_new_tab: true,
            always_open_dual_pane_in_new_tab: false,
            show_quick_access_widget: true,
            show_recent_files_widget: true,
            show_drives_widget: true,
            show_network_widget: true,
            show_file_tags_widget: true,
            quick_access_expanded: true,
            recent_files_expanded: true,
            drives_expanded: true,
            network_expanded: false,
            file_tags_expanded: true,
            show_pinned_section: true,
            show_library_section: true,
            show_drives_section: true,
            show_cloud_section: true,
            show_network_section: true,
            show_wsl_section: true,
            show_file_tags_section: true,
            pinned_folders: Vec::new(),
            unpinned_default_paths: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct FolderSettings {
    pub show_hidden_items: bool,
    pub show_protected_system_files: bool,
    pub show_dot_files: bool,
    pub show_file_extensions: bool,
    pub show_thumbnails: bool,
    pub calculate_folder_sizes: bool,
    pub open_files_single_click: bool,
    pub open_folders_single_click: bool,
    pub open_folders_in_new_tab: bool,
    pub double_click_to_go_up: bool,
    pub scroll_to_previous_on_up: bool,
    pub show_checkboxes_when_selecting: bool,
    pub select_files_on_hover: bool,
    pub delete_confirmation_policy: DeleteConfirmationPolicy,
    pub show_file_extension_warning: bool,
    pub size_unit_format: SizeUnitFormat,
    pub folder_aliases: Vec<FolderAlias>,
}

impl Default for FolderSettings {
    fn default() -> Self {
        Self {
            show_hidden_items: false,
            show_protected_system_files: false,
            show_dot_files: true,
            show_file_extensions: true,
            show_thumbnails: true,
            calculate_folder_sizes: false,
            open_files_single_click: false,
            open_folders_single_click: false,
            open_folders_in_new_tab: false,
            double_click_to_go_up: true,
            scroll_to_previous_on_up: true,
            show_checkboxes_when_selecting: true,
            select_files_on_hover: false,
            delete_confirmation_policy: DeleteConfirmationPolicy::Always,
            show_file_extension_warning: true,
            size_unit_format: SizeUnitFormat::Binary,
            folder_aliases: vec![
                FolderAlias {
                    alias: "dl".into(),
                    path: PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()).join("Downloads"),
                },
                FolderAlias {
                    alias: "docs".into(),
                    path: PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()).join("Documents"),
                },
                FolderAlias {
                    alias: "desk".into(),
                    path: PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()).join("Desktop"),
                },
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceSettings {
    pub theme_mode: ThemeMode,
    pub backdrop_material: BackdropMaterial,
    pub sidebar_width: f32,
    pub is_sidebar_open: bool,
    pub sidebar_mode: SidebarDisplayMode,
    pub show_toolbar: bool,
    pub show_toolbar_labels: bool,
    pub show_status_bar: bool,
    pub show_tab_actions: bool,
    pub show_shelf_pane_button: bool,
    pub show_filter_header: bool,
    pub use_windows_accent: bool,
    pub accent_color_hex: String,
    pub custom_bg_color_hex: String,
    pub custom_sidebar_bg_hex: String,
    pub custom_file_area_bg_hex: String,
    pub background_image_path: String,
    pub background_image_opacity: f32,
    pub font_size: f32,
    pub corner_radius: u8,
    pub ui_density: UiDensity,
    pub ui_scale: f32,
    pub visible_toolbar_commands: Vec<String>,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::System,
            backdrop_material: BackdropMaterial::Mica,
            sidebar_width: 228.0,
            is_sidebar_open: true,
            sidebar_mode: SidebarDisplayMode::Expanded,
            show_toolbar: true,
            show_toolbar_labels: false,
            show_status_bar: true,
            show_tab_actions: true,
            show_shelf_pane_button: true,
            show_filter_header: false,
            use_windows_accent: true,
            accent_color_hex: "#0078D4".to_string(),
            custom_bg_color_hex: String::new(),
            custom_sidebar_bg_hex: String::new(),
            custom_file_area_bg_hex: String::new(),
            background_image_path: String::new(),
            background_image_opacity: 0.18,
            font_size: 13.0,
            corner_radius: 8,
            ui_density: UiDensity::Comfortable,
            ui_scale: 1.0,
            visible_toolbar_commands: vec![
                "AddItem".into(),
                "CutItem".into(),
                "CopyItem".into(),
                "PasteItem".into(),
                "Rename".into(),
                "DeleteItem".into(),
                "OpenProperties".into(),
                "CompressIntoZip".into(),
                "DecompressArchiveHereSmart".into(),
                "OpenTerminal".into(),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LayoutSettings {
    pub sync_preferences_across_directories: bool,
    pub default_pref: FolderLayoutPref,
    pub per_folder_prefs: HashMap<String, FolderLayoutPref>,
    pub show_date_modified_col: bool,
    pub show_date_created_col: bool,
    pub show_type_col: bool,
    pub show_size_col: bool,
    pub show_file_tag_col: bool,
    pub show_git_status_col: bool,
    pub show_git_commit_date_col: bool,
    pub show_git_commit_msg_col: bool,
    pub show_git_commit_author_col: bool,
    pub show_git_commit_sha_col: bool,
    pub show_sync_status_col: bool,
    pub show_path_col: bool,
    pub show_original_folder_col: bool,
    pub show_date_deleted_col: bool,
}

impl Default for LayoutSettings {
    fn default() -> Self {
        Self {
            sync_preferences_across_directories: false,
            default_pref: FolderLayoutPref::default(),
            per_folder_prefs: HashMap::new(),
            show_date_modified_col: true,
            show_date_created_col: false,
            show_type_col: true,
            show_size_col: true,
            show_file_tag_col: true,
            show_git_status_col: true,
            show_git_commit_date_col: false,
            show_git_commit_msg_col: false,
            show_git_commit_author_col: false,
            show_git_commit_sha_col: false,
            show_sync_status_col: false,
            show_path_col: false,
            show_original_folder_col: true,
            show_date_deleted_col: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct InfoPaneSettings {
    pub is_enabled: bool,
    pub position: InfoPanePosition,
    pub width_px: f32,
    pub height_px: f32,
    pub selected_tab: InfoPaneTab,
}

impl Default for InfoPaneSettings {
    fn default() -> Self {
        Self {
            is_enabled: false,
            position: InfoPanePosition::Right,
            width_px: 290.0,
            height_px: 240.0,
            selected_tab: InfoPaneTab::Details,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DevToolsSettings {
    pub ide_name: String,
    pub ide_path: String,
    pub terminal_app: String,
    pub enable_git_integration: bool,
}

impl Default for DevToolsSettings {
    fn default() -> Self {
        Self {
            ide_name: "VS Code".to_string(),
            ide_path: "code".to_string(),
            terminal_app: "wt.exe".to_string(),
            enable_git_integration: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub schema_version: u32,
    pub general: GeneralSettings,
    pub folders: FolderSettings,
    pub appearance: AppearanceSettings,
    pub layout: LayoutSettings,
    pub info_pane: InfoPaneSettings,
    pub dev_tools: DevToolsSettings,
    pub file_tags: Vec<FileTagDef>,
    /// Map of tag UID -> list of tagged file paths (index mirror of NTFS `:files` ADS & tags.db).
    pub tagged_files_index: HashMap<String, Vec<String>>,
    /// Map of command code -> custom hotkey string (e.g. "Ctrl+Shift+N").
    pub custom_keybindings: HashMap<String, String>,
}

pub fn default_file_tags() -> Vec<FileTagDef> {
    vec![
        FileTagDef {
            uid: "f7e0e137-2eb5-4fa4-a50d-ddd65df17c34".into(),
            name: "Home".into(),
            color_hex: "#0072BD".into(),
        },
        FileTagDef {
            uid: "c84a8131-c4de-47d9-9440-26e859d14b3d".into(),
            name: "Work".into(),
            color_hex: "#D95319".into(),
        },
        FileTagDef {
            uid: "d4b8d4bd-ceaf-4e58-ac61-a185fcf96c5d".into(),
            name: "Photos".into(),
            color_hex: "#EDB120".into(),
        },
        FileTagDef {
            uid: "79376daf-c44a-4fe4-aa3b-8b30baea453e".into(),
            name: "Important".into(),
            color_hex: "#77AC30".into(),
        },
    ]
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            schema_version: 1,
            general: GeneralSettings {
                continue_last_session: true,
                ..GeneralSettings::default()
            },
            folders: FolderSettings::default(),
            appearance: AppearanceSettings::default(),
            layout: LayoutSettings::default(),
            info_pane: InfoPaneSettings::default(),
            dev_tools: DevToolsSettings::default(),
            file_tags: default_file_tags(),
            tagged_files_index: HashMap::new(),
            custom_keybindings: HashMap::new(),
        }
    }
}

impl AppSettings {
    pub fn config_dir() -> PathBuf {
        RustFilesPaths::root_dir()
    }

    pub fn settings_file_path() -> PathBuf {
        RustFilesPaths::settings_json()
    }

    pub fn load() -> Self {
        let path = Self::settings_file_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(mut parsed) = serde_json::from_str::<Self>(&raw) {
                if parsed.file_tags.is_empty() {
                    parsed.file_tags = default_file_tags();
                }
                parsed.schema_version = 1;
                return parsed;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::settings_file_path();
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        write_atomic(&path, json.as_bytes())
    }

    pub fn export_to(&self, dest: &Path) -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        write_atomic(dest, json.as_bytes())
    }

    pub fn import_from(src: &Path) -> std::io::Result<Self> {
        let raw = fs::read_to_string(src)?;
        let mut parsed: Self = serde_json::from_str(&raw)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        if parsed.file_tags.is_empty() {
            parsed.file_tags = default_file_tags();
        }
        parsed.schema_version = 1;
        Ok(parsed)
    }

    pub fn get_folder_pref(&self, folder_key: &str) -> FolderLayoutPref {
        if self.layout.sync_preferences_across_directories {
            return self.layout.default_pref.clone();
        }
        self.layout
            .per_folder_prefs
            .get(&folder_key.to_ascii_lowercase())
            .cloned()
            .unwrap_or_else(|| self.layout.default_pref.clone())
    }

    pub fn set_folder_pref(&mut self, folder_key: &str, pref: FolderLayoutPref) {
        if self.layout.sync_preferences_across_directories {
            self.layout.default_pref = pref;
        } else {
            self.layout
                .per_folder_prefs
                .insert(folder_key.to_ascii_lowercase(), pref);
        }
    }

    pub fn tag_by_uid(&self, uid: &str) -> Option<&FileTagDef> {
        self.file_tags.iter().find(|t| t.uid == uid)
    }

    pub fn resolve_alias(&self, input: &str) -> Option<&Path> {
        let trimmed = input.trim();
        let key = trimmed.strip_prefix('@').unwrap_or(trimmed);
        self.folders
            .folder_aliases
            .iter()
            .find(|a| a.alias.eq_ignore_ascii_case(key))
            .map(|a| a.path.as_path())
    }

    pub fn record_tagged_file(&mut self, path: &str, tag_uids: &[String]) {
        for list in self.tagged_files_index.values_mut() {
            list.retain(|p| !p.eq_ignore_ascii_case(path));
        }
        for uid in tag_uids {
            let entry = self.tagged_files_index.entry(uid.clone()).or_default();
            if !entry.iter().any(|p| p.eq_ignore_ascii_case(path)) {
                entry.push(path.to_string());
            }
        }
    }
}
