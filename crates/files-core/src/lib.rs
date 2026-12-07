pub mod actions;
pub mod archive;
pub mod bulk_rename;
pub mod git;
pub mod hashes;
pub mod history;
pub mod models;
pub mod persistence;
pub mod search;
pub mod settings;
pub mod sorting;

pub use actions::*;
pub use archive::*;
pub use bulk_rename::*;
pub use git::*;
pub use hashes::*;
pub use history::*;
pub use models::*;
pub use persistence::*;
pub use search::*;
pub use settings::*;
pub use sorting::*;

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn natural_sorting_matches_explorer() {
        let mut names = vec!["file10.txt", "file2.txt", "file1.txt", "File20.txt", "a.txt"];
        names.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(names, vec!["a.txt", "file1.txt", "file2.txt", "file10.txt", "File20.txt"]);
    }

    #[test]
    fn search_query_parses_structured_filters() {
        let q = ParsedSearchQuery::parse("report ext:pdf size:>1MB tag:work");
        assert_eq!(q.name_terms, vec!["report"]);
        assert_eq!(q.ext_filters, vec!["pdf"]);
        assert_eq!(q.tag_filters, vec!["work"]);
        assert_eq!(q.size_filters.len(), 1);
    }

    #[test]
    fn bulk_rename_pattern_and_regex() {
        let items = vec![
            (PathBuf::from(r"C:\tmp\IMG_001.jpg"), false),
            (PathBuf::from(r"C:\tmp\IMG_002.jpg"), false),
        ];
        let spec = BulkRenameSpec {
            pattern: "Vacation_{n:03}".into(),
            start_index: 1,
            step: 1,
            ..Default::default()
        };
        let prev = preview_bulk_rename(&items, &spec);
        assert_eq!(prev[0].new_name, "Vacation_001.jpg");
        assert_eq!(prev[1].new_name, "Vacation_002.jpg");
        assert!(prev[0].is_valid);
    }

    #[test]
    fn byte_size_formatting() {
        assert_eq!(format_size(512, SizeUnitFormat::Binary), "512 B");
        assert_eq!(format_size(1536, SizeUnitFormat::Binary), "1.50 KB");
        assert_eq!(format_size(1500, SizeUnitFormat::Decimal), "1.50 kB");
    }

    #[test]
    fn archive_roundtrip_zip_and_hashes() {
        let tmp = std::env::temp_dir().join(format!("files_core_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let src_dir = tmp.join("src");
        std::fs::create_dir_all(&src_dir).unwrap();
        let f1 = src_dir.join("hello.txt");
        std::fs::write(&f1, b"Hello FilesRS world!").unwrap();

        let cancel = std::sync::atomic::AtomicBool::new(false);
        let hashes = compute_file_hashes(&f1, &cancel, |_, _| {}).unwrap();
        assert_eq!(hashes.sha256.len(), 64);
        assert_eq!(hashes.md5.len(), 32);
        assert_eq!(hashes.crc32.len(), 8);

        let zip_path = tmp.join("bundle.zip");
        create_archive(
            &[src_dir.clone()],
            &zip_path,
            ArchiveFormat::Zip,
            CompressionLevel::Normal,
            "",
            |_, _, _| {},
        )
        .unwrap();

        let listed = list_archive_entries(&zip_path).unwrap();
        assert!(listed.iter().any(|e| e.name == "hello.txt"));
        assert!(is_single_root_archive(&zip_path));

        let out_dir = tmp.join("out");
        extract_archive(&zip_path, &out_dir, "", |_, _, _| {}).unwrap();
        let extracted = std::fs::read_to_string(out_dir.join("src").join("hello.txt")).unwrap();
        assert_eq!(extracted, "Hello FilesRS world!");

        let sz_path = tmp.join("test.7z");
        create_archive(
            &[src_dir.clone()],
            &sz_path,
            ArchiveFormat::SevenZip,
            CompressionLevel::Normal,
            "",
            |_, _, _| {},
        )
        .unwrap();
        let out_7z = tmp.join("out7z");
        let mut updates = Vec::new();
        extract_archive(&sz_path, &out_7z, "", |done, tot, _| {
            updates.push((done, tot));
        })
        .unwrap();
        let ext_7z = std::fs::read_to_string(out_7z.join("src").join("hello.txt")).unwrap();
        assert_eq!(ext_7z, "Hello FilesRS world!");
        assert!(updates.len() >= 2);
        assert_eq!(updates.last().unwrap().0, updates.last().unwrap().1);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn settings_and_history_roundtrip() {
        let s = AppSettings::default();
        let json = serde_json::to_string(&s).unwrap();
        let parsed: AppSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.file_tags.len(), 4);
        assert_eq!(parsed.folders.folder_aliases.len(), 3);

        let mut hist = OperationHistory::default();
        assert!(!hist.can_undo());
        hist.push(UndoableOp::Rename {
            old_path: PathBuf::from("a"),
            new_path: PathBuf::from("b"),
        });
        assert!(hist.can_undo());
        let op = hist.pop_undo().unwrap();
        hist.push_redo(op);
        assert!(hist.can_redo());
    }

    #[test]
    fn session_and_atomic_persistence_roundtrip() {
        let tmp = std::env::temp_dir().join(format!("files_persist_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        let export_path = tmp.join("exported.json");
        let mut s = AppSettings::default();
        s.appearance.ui_density = UiDensity::Compact;
        s.appearance.font_size = 15.0;
        s.appearance.corner_radius = 10;
        s.export_to(&export_path).unwrap();
        let imported = AppSettings::import_from(&export_path).unwrap();
        assert_eq!(imported.appearance.ui_density, UiDensity::Compact);
        assert_eq!(imported.appearance.corner_radius, 10);

        let atomic_file = tmp.join("atomic.json");
        let sess = SavedSession {
            schema_version: 1,
            active_tab_index: 1,
            tabs: vec![SavedTabState {
                pinned: true,
                dual_pane: true,
                split_orientation: PaneSplitOrientation::Vertical,
                split_ratio: 0.45,
                active_pane: 1,
                panes: [
                    SavedPaneState {
                        location: SavedLocation::Folder(PathBuf::from(r"C:\")),
                        history: vec![SavedLocation::Home, SavedLocation::Folder(PathBuf::from(r"C:\"))],
                        history_index: 1,
                        pref: FolderLayoutPref {
                            layout: LayoutMode::Gallery,
                            ..Default::default()
                        },
                        col_widths: SavedColWidths {
                            name: 280.0,
                            tags: 80.0,
                            git: 60.0,
                            date_modified: 150.0,
                            file_type: 120.0,
                            size: 90.0,
                        },
                        filter_text: "rs".into(),
                        search_input: "cargo".into(),
                        search_scope: SearchScope::EntireDrive,
                        selected_paths: vec![],
                    },
                    SavedPaneState {
                        location: SavedLocation::Home,
                        history: vec![SavedLocation::Home],
                        history_index: 0,
                        pref: FolderLayoutPref::default(),
                        col_widths: SavedColWidths {
                            name: 280.0,
                            tags: 80.0,
                            git: 60.0,
                            date_modified: 150.0,
                            file_type: 120.0,
                            size: 90.0,
                        },
                        filter_text: String::new(),
                        search_input: String::new(),
                        search_scope: SearchScope::CurrentAndSubfolders,
                        selected_paths: vec![],
                    },
                ],
            }],
            closed_tabs: vec![],
            shelf_items: vec![PathBuf::from(r"C:\Windows")],
            show_shelf_pane: true,
            last_previewed_path: None,
            info_pane_enabled: true,
            info_pane_tab: InfoPaneTab::Preview,
            info_pane_pos: InfoPanePosition::Bottom,
            info_pane_width: 310.0,
            info_pane_height: 220.0,
        };
        let bytes = serde_json::to_vec_pretty(&sess).unwrap();
        write_atomic(&atomic_file, &bytes).unwrap();
        let parsed: SavedSession = serde_json::from_slice(&std::fs::read(&atomic_file).unwrap()).unwrap();
        assert_eq!(parsed.active_tab_index, 1);
        assert!(parsed.tabs[0].pinned);
        assert_eq!(parsed.tabs[0].panes[0].pref.layout, LayoutMode::Gallery);
        assert_eq!(parsed.tabs[0].panes[0].search_scope, SearchScope::EntireDrive);
        assert!(parsed.show_shelf_pane);

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
