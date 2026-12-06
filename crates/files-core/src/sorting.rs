use crate::models::*;
use chrono::{DateTime, Datelike, Local, Utc};
use std::cmp::Ordering;

/// Windows Explorer-style natural numeric string comparison (`file2.txt` < `file10.txt`), case-insensitive.
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let mut i = 0;
    let mut j = 0;

    while i < ab.len() && j < bb.len() {
        if ab[i].is_ascii_digit() && bb[j].is_ascii_digit() {
            let mut ai_nz = i;
            while ai_nz < ab.len() && ab[ai_nz] == b'0' {
                ai_nz += 1;
            }
            let mut bi_nz = j;
            while bi_nz < bb.len() && bb[bi_nz] == b'0' {
                bi_nz += 1;
            }
            let mut a_end = ai_nz;
            while a_end < ab.len() && ab[a_end].is_ascii_digit() {
                a_end += 1;
            }
            let mut b_end = bi_nz;
            while b_end < bb.len() && bb[b_end].is_ascii_digit() {
                b_end += 1;
            }
            let a_len = a_end - ai_nz;
            let b_len = b_end - bi_nz;
            if a_len != b_len {
                return a_len.cmp(&b_len);
            }
            let ord = ab[ai_nz..a_end].cmp(&bb[bi_nz..b_end]);
            if ord != Ordering::Equal {
                return ord;
            }
            // Equal numeric value; shorter leading-zero run sorts first.
            let a_zeros = ai_nz - i;
            let b_zeros = bi_nz - j;
            if a_zeros != b_zeros {
                return a_zeros.cmp(&b_zeros);
            }
            i = a_end;
            j = b_end;
        } else {
            let ca = a[i..].chars().next().unwrap();
            let cb = b[j..].chars().next().unwrap();
            let la = ca.to_lowercase();
            let lb = cb.to_lowercase();
            let ord = la.cmp(lb);
            if ord != Ordering::Equal {
                return ord;
            }
            i += ca.len_utf8();
            j += cb.len_utf8();
        }
    }
    ab.len().cmp(&bb.len())
}

pub fn sort_entries(
    entries: &mut [FileEntry],
    option: SortOption,
    direction: SortDirection,
    placement: FolderSortPlacement,
) {
    entries.sort_by(|a, b| {
        match placement {
            FolderSortPlacement::FoldersFirst => {
                match (a.is_dir(), b.is_dir()) {
                    (true, false) => return Ordering::Less,
                    (false, true) => return Ordering::Greater,
                    _ => {}
                }
            }
            FolderSortPlacement::FilesFirst => {
                match (a.is_dir(), b.is_dir()) {
                    (true, false) => return Ordering::Greater,
                    (false, true) => return Ordering::Less,
                    _ => {}
                }
            }
            FolderSortPlacement::Together => {}
        }

        let mut ord = match option {
            SortOption::Name => natural_cmp(&a.name, &b.name),
            SortOption::DateModified => a.modified.cmp(&b.modified),
            SortOption::DateCreated => a.created.cmp(&b.created),
            SortOption::Size => a.size_bytes.unwrap_or(0).cmp(&b.size_bytes.unwrap_or(0)),
            SortOption::FileType => natural_cmp(&a.type_name, &b.type_name),
            SortOption::SyncStatus => a.sync_status.label().cmp(b.sync_status.label()),
            SortOption::FileTag => a.tags.join(",").cmp(&b.tags.join(",")),
            SortOption::OriginalFolder => natural_cmp(
                a.original_folder.as_deref().unwrap_or(""),
                b.original_folder.as_deref().unwrap_or(""),
            ),
            SortOption::DateDeleted => a.deleted_at.cmp(&b.deleted_at),
            SortOption::Path => natural_cmp(&a.parent_path_str(), &b.parent_path_str()),
        };

        if ord == Ordering::Equal && option != SortOption::Name {
            ord = natural_cmp(&a.name, &b.name);
        }

        if direction == SortDirection::Descending {
            ord.reverse()
        } else {
            ord
        }
    });
}

#[derive(Debug, Clone)]
pub struct DisplayGroup {
    pub title: String,
    pub item_indices: Vec<usize>,
}

pub fn group_entries(
    entries: &[FileEntry],
    group_option: GroupOption,
    direction: SortDirection,
    tags_lookup: &dyn Fn(&str) -> String,
) -> Vec<DisplayGroup> {
    if group_option == GroupOption::None {
        return vec![DisplayGroup {
            title: String::new(),
            item_indices: (0..entries.len()).collect(),
        }];
    }

    let mut buckets: Vec<(String, Vec<usize>)> = Vec::new();
    let mut bucket_map: std::collections::HashMap<String, usize> = std::collections::HashMap::new();

    for (idx, item) in entries.iter().enumerate() {
        let key = group_key(item, group_option, tags_lookup);
        if let Some(&b_idx) = bucket_map.get(&key) {
            buckets[b_idx].1.push(idx);
        } else {
            let b_idx = buckets.len();
            bucket_map.insert(key.clone(), b_idx);
            buckets.push((key, vec![idx]));
        }
    }

    buckets.sort_by(|a, b| {
        let ord = natural_cmp(&a.0, &b.0);
        if direction == SortDirection::Descending {
            ord.reverse()
        } else {
            ord
        }
    });

    buckets
        .into_iter()
        .map(|(title, item_indices)| DisplayGroup { title, item_indices })
        .collect()
}

fn group_key(
    item: &FileEntry,
    option: GroupOption,
    tags_lookup: &dyn Fn(&str) -> String,
) -> String {
    match option {
        GroupOption::None => String::new(),
        GroupOption::Name => {
            let first = item.name.chars().next().unwrap_or('#').to_ascii_uppercase();
            if first.is_ascii_alphabetic() {
                first.to_string()
            } else if first.is_ascii_digit() {
                "0-9".to_string()
            } else {
                "Symbols".to_string()
            }
        }
        GroupOption::DateModified => date_bucket(item.modified),
        GroupOption::DateCreated => date_bucket(item.created),
        GroupOption::DateDeleted => date_bucket(item.deleted_at),
        GroupOption::Size => {
            if item.is_dir() {
                "Folders".to_string()
            } else {
                match item.size_bytes.unwrap_or(0) {
                    0 => "Empty (0 B)".to_string(),
                    1..=16_384 => "Tiny (≤ 16 KB)".to_string(),
                    16_385..=1_048_576 => "Small (16 KB – 1 MB)".to_string(),
                    1_048_577..=134_217_728 => "Medium (1 MB – 128 MB)".to_string(),
                    134_217_729..=1_073_741_824 => "Large (128 MB – 1 GB)".to_string(),
                    _ => "Huge (> 1 GB)".to_string(),
                }
            }
        }
        GroupOption::FileType => item.type_name.clone(),
        GroupOption::SyncStatus => {
            let s = item.sync_status.label();
            if s.is_empty() { "Local".to_string() } else { s.to_string() }
        }
        GroupOption::FileTag => {
            if item.tags.is_empty() {
                "Untagged".to_string()
            } else {
                item.tags.iter().map(|id| tags_lookup(id)).collect::<Vec<_>>().join(", ")
            }
        }
        GroupOption::OriginalFolder => item
            .original_folder
            .clone()
            .unwrap_or_else(|| "Unknown".to_string()),
        GroupOption::FolderPath => item.parent_path_str(),
    }
}

fn date_bucket(dt: Option<DateTime<Utc>>) -> String {
    let Some(dt) = dt else {
        return "Unknown Date".to_string();
    };
    let local = dt.with_timezone(&Local);
    let now = Local::now();
    let days = (now.date_naive() - local.date_naive()).num_days();
    if days <= 0 {
        "Today".to_string()
    } else if days == 1 {
        "Yesterday".to_string()
    } else if days <= 7 {
        "Earlier this week".to_string()
    } else if local.year() == now.year() && local.month() == now.month() {
        "Earlier this month".to_string()
    } else if local.year() == now.year() {
        "Earlier this year".to_string()
    } else {
        "A long time ago".to_string()
    }
}
