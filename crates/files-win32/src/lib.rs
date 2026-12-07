#[cfg(windows)]
pub mod clipboard;
#[cfg(windows)]
pub mod drives;
#[cfg(windows)]
pub mod enumerator;
#[cfg(windows)]
pub mod icons;
#[cfg(windows)]
pub mod operations;
#[cfg(windows)]
pub mod security;
#[cfg(windows)]
pub mod shell;
#[cfg(windows)]
pub mod watcher;
#[cfg(windows)]
pub mod window;

#[cfg(windows)]
pub use clipboard::*;
#[cfg(windows)]
pub use drives::*;
#[cfg(windows)]
pub use enumerator::*;
#[cfg(windows)]
pub use icons::*;
#[cfg(windows)]
pub use operations::*;
#[cfg(windows)]
pub use security::*;
#[cfg(windows)]
pub use shell::*;
#[cfg(windows)]
pub use watcher::*;
#[cfg(windows)]
pub use window::*;

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::atomic::AtomicBool;

    #[test]
    fn win32_drives_and_enumeration_work() {
        let drives = list_drives();
        assert!(!drives.is_empty());

        let tmp = std::env::temp_dir().join(format!("files_win32_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();

        for i in 0..200 {
            std::fs::write(tmp.join(format!("item_{i:03}.txt")), b"data").unwrap();
        }
        std::fs::create_dir_all(tmp.join("sub_folder")).unwrap();

        let t0 = std::time::Instant::now();
        let entries = enumerate_directory(&tmp, true, false, true, &HashMap::new()).unwrap();
        let elapsed = t0.elapsed();
        assert_eq!(entries.len(), 201);
        assert!(elapsed.as_millis() < 500, "enumeration took {:?}", elapsed);

        // NTFS ADS tags roundtrip (if filesystem supports ADS, skip gracefully if FAT32/exFAT)
        let target_file = tmp.join("item_000.txt");
        if write_ntfs_file_tags(&target_file, &["tag-1".into(), "tag-2".into()]).is_ok() {
            let read_back = read_ntfs_file_tags(&target_file);
            assert_eq!(read_back, vec!["tag-1".to_string(), "tag-2".to_string()]);
        }

        // Folder size calculation
        let cancel = AtomicBool::new(false);
        let (bytes, files, dirs) = calculate_folder_size(&tmp, &cancel);
        assert_eq!(files, 200);
        assert_eq!(dirs, 1);
        assert_eq!(bytes, 800);

        let file_menu = query_shell_context_menu(0, std::slice::from_ref(&target_file), false).unwrap();
        assert!(!file_menu.items.is_empty());
        assert!(file_menu.session_id > 0);
        close_shell_menu_session(file_menu.session_id);

        let bg_menu = query_shell_context_menu(0, std::slice::from_ref(&tmp), true).unwrap();
        assert!(!bg_menu.items.is_empty());
        close_shell_menu_session(bg_menu.session_id);

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
