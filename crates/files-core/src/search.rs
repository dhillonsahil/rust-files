use crate::models::{FileEntry, ItemKind, is_archive_extension, is_image_extension, is_text_or_code_extension};
use chrono::{Duration, Utc};
use regex::Regex;

#[derive(Debug, Clone)]
pub enum SizeCmp {
    Gt(u64),
    Lt(u64),
    Ge(u64),
    Le(u64),
}

#[derive(Debug, Clone)]
pub enum TypeFilter {
    Folder,
    File,
    Archive,
    Image,
    Text,
}

#[derive(Debug, Clone, Default)]
pub struct ParsedSearchQuery {
    pub name_terms: Vec<String>,
    pub wildcards: Vec<Regex>,
    pub regex_filters: Vec<Regex>,
    pub tag_filters: Vec<String>,
    pub ext_filters: Vec<String>,
    pub size_filters: Vec<SizeCmp>,
    pub type_filters: Vec<TypeFilter>,
    pub min_age_days: Option<i64>,
}

impl ParsedSearchQuery {
    pub fn parse(raw: &str) -> Self {
        let mut parsed = Self::default();
        for token in split_tokens(raw) {
            let lower = token.to_ascii_lowercase();
            if let Some(v) = lower.strip_prefix("tag:") {
                if !v.is_empty() {
                    parsed.tag_filters.push(v.to_string());
                }
            } else if let Some(v) = lower.strip_prefix("ext:") {
                let ext = v.trim_start_matches('.');
                if !ext.is_empty() {
                    parsed.ext_filters.push(ext.to_string());
                }
            } else if let Some(v) = token.strip_prefix("regex:").or_else(|| token.strip_prefix("REGEX:")) {
                if let Ok(re) = Regex::new(&format!("(?i){v}")) {
                    parsed.regex_filters.push(re);
                }
            } else if let Some(v) = lower.strip_prefix("size:") {
                if let Some(cmp) = parse_size_cmp(v) {
                    parsed.size_filters.push(cmp);
                }
            } else if let Some(v) = lower.strip_prefix("type:") {
                match v {
                    "folder" | "dir" | "directory" => parsed.type_filters.push(TypeFilter::Folder),
                    "file" => parsed.type_filters.push(TypeFilter::File),
                    "archive" | "zip" => parsed.type_filters.push(TypeFilter::Archive),
                    "image" | "img" | "photo" => parsed.type_filters.push(TypeFilter::Image),
                    "text" | "code" => parsed.type_filters.push(TypeFilter::Text),
                    _ => {}
                }
            } else if let Some(v) = lower.strip_prefix("date:") {
                match v {
                    "today" => parsed.min_age_days = Some(1),
                    "week" => parsed.min_age_days = Some(7),
                    "month" => parsed.min_age_days = Some(30),
                    "year" => parsed.min_age_days = Some(365),
                    _ => {}
                }
            } else if token.contains('*') || token.contains('?') {
                let mut re_str = String::from("(?i)^");
                for ch in token.chars() {
                    match ch {
                        '*' => re_str.push_str(".*"),
                        '?' => re_str.push('.'),
                        other => re_str.push_str(&regex::escape(&other.to_string())),
                    }
                }
                re_str.push('$');
                if let Ok(re) = Regex::new(&re_str) {
                    parsed.wildcards.push(re);
                }
            } else if !token.is_empty() {
                parsed.name_terms.push(lower);
            }
        }
        parsed
    }

    pub fn is_empty(&self) -> bool {
        self.name_terms.is_empty()
            && self.wildcards.is_empty()
            && self.regex_filters.is_empty()
            && self.tag_filters.is_empty()
            && self.ext_filters.is_empty()
            && self.size_filters.is_empty()
            && self.type_filters.is_empty()
            && self.min_age_days.is_none()
    }

    pub fn matches(&self, entry: &FileEntry, tag_names_for_entry: &[String]) -> bool {
        let name_lower = entry.name.to_ascii_lowercase();
        for term in &self.name_terms {
            if !name_lower.contains(term) {
                return false;
            }
        }
        for wc in &self.wildcards {
            if !wc.is_match(&entry.name) {
                return false;
            }
        }
        for re in &self.regex_filters {
            if !re.is_match(&entry.name) {
                return false;
            }
        }
        for tag_q in &self.tag_filters {
            let matched = tag_names_for_entry
                .iter()
                .any(|tn| tn.to_ascii_lowercase().contains(tag_q))
                || entry.tags.iter().any(|tid| tid.eq_ignore_ascii_case(tag_q));
            if !matched {
                return false;
            }
        }
        if !self.ext_filters.is_empty() {
            let ext_lower = entry.extension.to_ascii_lowercase();
            if !self.ext_filters.iter().any(|e| e == &ext_lower) {
                return false;
            }
        }
        for sf in &self.size_filters {
            let sz = entry.size_bytes.unwrap_or(0);
            let ok = match sf {
                SizeCmp::Gt(v) => sz > *v,
                SizeCmp::Lt(v) => sz < *v,
                SizeCmp::Ge(v) => sz >= *v,
                SizeCmp::Le(v) => sz <= *v,
            };
            if !ok {
                return false;
            }
        }
        if !self.type_filters.is_empty() {
            let ok = self.type_filters.iter().any(|tf| match tf {
                TypeFilter::Folder => entry.is_dir(),
                TypeFilter::File => !entry.is_dir(),
                TypeFilter::Archive => entry.is_archive || is_archive_extension(&entry.extension),
                TypeFilter::Image => is_image_extension(&entry.extension),
                TypeFilter::Text => is_text_or_code_extension(&entry.extension),
            });
            if !ok {
                return false;
            }
        }
        if let Some(days) = self.min_age_days {
            if let Some(m) = entry.modified {
                if Utc::now().signed_duration_since(m) > Duration::days(days) {
                    return false;
                }
            } else {
                return false;
            }
        }
        let _ = ItemKind::File;
        true
    }
}

fn split_tokens(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in input.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            ' ' | '\t' if !in_quotes => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            _ => cur.push(ch),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn parse_size_cmp(raw: &str) -> Option<SizeCmp> {
    let (op, num_part) = if let Some(r) = raw.strip_prefix(">=") {
        (">=", r)
    } else if let Some(r) = raw.strip_prefix("<=") {
        ("<=", r)
    } else if let Some(r) = raw.strip_prefix('>') {
        (">", r)
    } else if let Some(r) = raw.strip_prefix('<') {
        ("<", r)
    } else {
        (">=", raw)
    };
    let bytes = parse_byte_literal(num_part)?;
    Some(match op {
        ">=" => SizeCmp::Ge(bytes),
        "<=" => SizeCmp::Le(bytes),
        ">" => SizeCmp::Gt(bytes),
        _ => SizeCmp::Lt(bytes),
    })
}

fn parse_byte_literal(s: &str) -> Option<u64> {
    let s = s.trim().to_ascii_lowercase();
    let (num_str, mult): (&str, u64) = if let Some(n) = s.strip_suffix("gb") {
        (n, 1024 * 1024 * 1024)
    } else if let Some(n) = s.strip_suffix("mb") {
        (n, 1024 * 1024)
    } else if let Some(n) = s.strip_suffix("kb") {
        (n, 1024)
    } else if let Some(n) = s.strip_suffix('g') {
        (n, 1024 * 1024 * 1024)
    } else if let Some(n) = s.strip_suffix('m') {
        (n, 1024 * 1024)
    } else if let Some(n) = s.strip_suffix('k') {
        (n, 1024)
    } else if let Some(n) = s.strip_suffix('b') {
        (n, 1)
    } else {
        (s.as_str(), 1)
    };
    let val: f64 = num_str.trim().parse().ok()?;
    Some((val * mult as f64) as u64)
}
