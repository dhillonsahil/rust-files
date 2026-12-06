pub mod clipboard;
pub mod drives;
pub mod enumerator;
pub mod icons;
pub mod operations;
pub mod security;
pub mod shell;
pub mod watcher;
pub mod window;

pub use clipboard::*;
pub use drives::*;
pub use enumerator::*;
pub use icons::*;
pub use operations::*;
pub use security::*;
pub use shell::*;
pub use watcher::*;
pub use window::*;

#[cfg(test)]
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

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
