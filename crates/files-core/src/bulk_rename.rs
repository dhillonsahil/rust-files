use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RenameCaseMode {
    Keep,
    Lowercase,
    Uppercase,
    TitleCase,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkRenameSpec {
    /// If non-empty, replaces base name using tokens: `{name}`, `{ext}`, `{n}`, `{n:03}`
    pub pattern: String,
    pub find: String,
    pub replace: String,
    pub use_regex: bool,
    pub case_sensitive: bool,
    pub prefix: String,
    pub suffix: String,
    pub start_index: usize,
    pub step: usize,
    pub pad_width: usize,
    pub case_mode: RenameCaseMode,
    pub include_extension: bool,
}

impl Default for BulkRenameSpec {
    fn default() -> Self {
        Self {
            pattern: String::new(),
            find: String::new(),
            replace: String::new(),
            use_regex: false,
            case_sensitive: false,
            prefix: String::new(),
            suffix: String::new(),
            start_index: 1,
            step: 1,
            pad_width: 2,
            case_mode: RenameCaseMode::Keep,
            include_extension: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkRenamePreview {
    pub original_path: PathBuf,
    pub original_name: String,
    pub new_name: String,
    pub new_path: PathBuf,
    pub has_conflict: bool,
    pub is_valid: bool,
}

pub fn is_valid_windows_filename(name: &str) -> bool {
    if name.is_empty() || name == "." || name == ".." {
        return false;
    }
    if name.ends_with(' ') || name.ends_with('.') {
        return false;
    }
    const FORBIDDEN: &[char] = &['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
    if name.chars().any(|c| FORBIDDEN.contains(&c) || (c as u32) < 32) {
        return false;
    }
    let stem = name.split('.').next().unwrap_or(name).to_ascii_uppercase();
    !matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL"
            | "COM1" | "COM2" | "COM3" | "COM4" | "COM5" | "COM6" | "COM7" | "COM8" | "COM9"
            | "LPT1" | "LPT2" | "LPT3" | "LPT4" | "LPT5" | "LPT6" | "LPT7" | "LPT8" | "LPT9"
    )
}

pub fn preview_bulk_rename(items: &[(PathBuf, bool)], spec: &BulkRenameSpec) -> Vec<BulkRenamePreview> {
    let mut results = Vec::with_capacity(items.len());
    let mut seen_targets: HashSet<String> = HashSet::new();

    let compiled_re = if spec.use_regex && !spec.find.is_empty() {
        let pat = if spec.case_sensitive {
            spec.find.clone()
        } else {
            format!("(?i){}", spec.find)
        };
        Regex::new(&pat).ok()
    } else {
        None
    };

    for (idx, (path, is_dir)) in items.iter().enumerate() {
        let original_name = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();

        let (stem, ext) = if *is_dir || spec.include_extension {
            (original_name.clone(), String::new())
        } else {
            split_stem_ext(&original_name)
        };

        let num = spec.start_index + idx * spec.step;
        let num_padded = format!("{:0width$}", num, width = spec.pad_width);

        let mut base = if !spec.pattern.is_empty() {
            let mut out = spec.pattern.clone();
            out = out.replace("{name}", &stem);
            out = out.replace("{ext}", &ext);
            out = out.replace("{n:02}", &format!("{num:02}"));
            out = out.replace("{n:03}", &format!("{num:03}"));
            out = out.replace("{n:04}", &format!("{num:04}"));
            out = out.replace("{n}", &num_padded);
            out
        } else {
            stem.clone()
        };

        if !spec.find.is_empty() {
            if let Some(re) = &compiled_re {
                base = re.replace_all(&base, spec.replace.as_str()).to_string();
            } else if spec.case_sensitive {
                base = base.replace(&spec.find, &spec.replace);
            } else {
                let re_lit = Regex::new(&format!("(?i){}", regex::escape(&spec.find)));
                if let Ok(r) = re_lit {
                    base = r.replace_all(&base, spec.replace.as_str()).to_string();
                }
            }
        }

        base = format!("{}{}{}", spec.prefix, base, spec.suffix);

        base = match spec.case_mode {
            RenameCaseMode::Keep => base,
            RenameCaseMode::Lowercase => base.to_lowercase(),
            RenameCaseMode::Uppercase => base.to_uppercase(),
            RenameCaseMode::TitleCase => to_title_case(&base),
        };

        let new_name = if ext.is_empty() {
            base
        } else {
            format!("{base}.{ext}")
        };

        let parent = path.parent().unwrap_or_else(|| Path::new(""));
        let new_path = parent.join(&new_name);
        let key = new_path.to_string_lossy().to_ascii_lowercase();
        let valid = is_valid_windows_filename(&new_name);
        let duplicate = !seen_targets.insert(key);
        let disk_conflict = !new_name.eq_ignore_ascii_case(&original_name) && new_path.exists();

        results.push(BulkRenamePreview {
            original_path: path.clone(),
            original_name,
            new_name,
            new_path,
            has_conflict: duplicate || disk_conflict,
            is_valid: valid,
        });
    }

    results
}

fn split_stem_ext(name: &str) -> (String, String) {
    if let Some(dot) = name.rfind('.') {
        if dot > 0 {
            return (name[..dot].to_string(), name[dot + 1..].to_string());
        }
    }
    (name.to_string(), String::new())
}

fn to_title_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut cap_next = true;
    for ch in s.chars() {
        if ch.is_alphanumeric() {
            if cap_next {
                for u in ch.to_uppercase() {
                    out.push(u);
                }
                cap_next = false;
            } else {
                for l in ch.to_lowercase() {
                    out.push(l);
                }
            }
        } else {
            out.push(ch);
            cap_next = true;
        }
    }
    out
}
