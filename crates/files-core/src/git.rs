use crate::models::{GitBranchInfo, GitFileStatus, GitItemInfo, GitRepoState};
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn git_cmd() -> Command {
    let mut cmd = Command::new("git");
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

pub fn find_repo_root(dir: &Path) -> Option<PathBuf> {
    let mut cur = Some(dir);
    while let Some(p) = cur {
        if p.join(".git").exists() {
            return Some(p.to_path_buf());
        }
        cur = p.parent();
    }
    None
}

pub struct GitFolderSnapshot {
    pub repo: GitRepoState,
    pub item_statuses: HashMap<PathBuf, GitItemInfo>,
}

pub fn inspect_git_folder(folder: &Path) -> Option<GitFolderSnapshot> {
    let root = find_repo_root(folder)?;

    let branch_out = git_cmd()
        .arg("-C")
        .arg(&root)
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .output()
        .ok()?;
    let branch = String::from_utf8_lossy(&branch_out.stdout).trim().to_string();

    let sha_out = git_cmd()
        .arg("-C")
        .arg(&root)
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok();
    let head_sha = sha_out
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();

    let mut ahead = 0usize;
    let mut behind = 0usize;
    if let Ok(ab) = git_cmd()
        .arg("-C")
        .arg(&root)
        .args(["rev-list", "--left-right", "--count", "@{upstream}...HEAD"])
        .output()
    {
        if ab.status.success() {
            let txt = String::from_utf8_lossy(&ab.stdout);
            let mut parts = txt.split_whitespace();
            behind = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            ahead = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        }
    }

    let mut item_statuses: HashMap<PathBuf, GitItemInfo> = HashMap::new();
    let mut modified_count = 0usize;
    let mut untracked_count = 0usize;
    let mut staged_count = 0usize;

    if let Ok(st) = git_cmd()
        .arg("-C")
        .arg(&root)
        .args(["status", "--porcelain=v1", "-z"])
        .output()
    {
        let bytes = st.stdout;
        let mut entries = bytes.split(|&b| b == 0);
        while let Some(raw) = entries.next() {
            if raw.len() < 4 {
                continue;
            }
            let x = raw[0] as char;
            let y = raw[1] as char;
            let rel_str = String::from_utf8_lossy(&raw[3..]).to_string();
            if x == 'R' || x == 'C' {
                let _ = entries.next();
            }
            let status = match (x, y) {
                ('?', '?') => {
                    untracked_count += 1;
                    GitFileStatus::Untracked
                }
                ('!', '!') => GitFileStatus::Ignored,
                ('U', _) | (_, 'U') | ('A', 'A') | ('D', 'D') => GitFileStatus::Conflicted,
                ('A', _) => {
                    staged_count += 1;
                    GitFileStatus::Added
                }
                ('D', _) | (_, 'D') => {
                    modified_count += 1;
                    GitFileStatus::Deleted
                }
                ('R', _) => {
                    staged_count += 1;
                    GitFileStatus::Renamed
                }
                (a, b) if a != ' ' || b != ' ' => {
                    if a != ' ' {
                        staged_count += 1;
                    }
                    if b != ' ' {
                        modified_count += 1;
                    }
                    GitFileStatus::Modified
                }
                _ => GitFileStatus::Clean,
            };

            let full = root.join(rel_str.replace('/', "\\"));
            item_statuses.insert(
                full.clone(),
                GitItemInfo {
                    status,
                    ..Default::default()
                },
            );
            // Also propagate dirty status up to immediate folder children inside `folder`
            if let Ok(rel_to_folder) = full.strip_prefix(folder) {
                if let Some(first_comp) = rel_to_folder.components().next() {
                    let child = folder.join(first_comp.as_os_str());
                    if child != full {
                        item_statuses.entry(child).or_insert(GitItemInfo {
                            status: GitFileStatus::Modified,
                            ..Default::default()
                        });
                    }
                }
            }
        }
    }

    // Fetch last commit info for the folder / recent files cheaply
    if let Ok(log_out) = git_cmd()
        .arg("-C")
        .arg(&root)
        .args([
            "log",
            "-n",
            "1",
            "--format=%h%x00%an%x00%cI%x00%s",
            "--",
            &folder.to_string_lossy(),
        ])
        .output()
    {
        let txt = String::from_utf8_lossy(&log_out.stdout);
        let parts: Vec<&str> = txt.trim().split('\0').collect();
        if parts.len() == 4 {
            let dt = DateTime::parse_from_rfc3339(parts[2])
                .ok()
                .map(|d| d.with_timezone(&Utc));
            let repo_commit = GitItemInfo {
                status: GitFileStatus::Clean,
                last_commit_sha: parts[0].to_string(),
                last_commit_author: parts[1].to_string(),
                last_commit_date: dt,
                last_commit_message: parts[3].to_string(),
            };
            for info in item_statuses.values_mut() {
                if info.last_commit_sha.is_empty() {
                    info.last_commit_sha = repo_commit.last_commit_sha.clone();
                    info.last_commit_author = repo_commit.last_commit_author.clone();
                    info.last_commit_date = repo_commit.last_commit_date;
                    info.last_commit_message = repo_commit.last_commit_message.clone();
                }
            }
        }
    }

    let mut branches = Vec::new();
    if let Ok(br_out) = git_cmd()
        .arg("-C")
        .arg(&root)
        .args(["branch", "--format=%(HEAD)%00%(refname:short)"])
        .output()
    {
        for line in String::from_utf8_lossy(&br_out.stdout).lines() {
            let mut p = line.split('\0');
            let head = p.next().unwrap_or("") == "*";
            let name = p.next().unwrap_or("").trim().to_string();
            if !name.is_empty() {
                branches.push(GitBranchInfo {
                    name,
                    is_current: head,
                    is_remote: false,
                    ahead: if head { ahead } else { 0 },
                    behind: if head { behind } else { 0 },
                });
            }
        }
    }

    Some(GitFolderSnapshot {
        repo: GitRepoState {
            root,
            branch,
            head_sha,
            ahead,
            behind,
            modified_count,
            untracked_count,
            staged_count,
            branches,
        },
        item_statuses,
    })
}

pub fn run_git_action(repo_or_dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = git_cmd()
        .arg("-C")
        .arg(repo_or_dir)
        .args(args)
        .output()
        .map_err(|e| format!("Failed to invoke git: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() {
        Ok(if stdout.is_empty() { stderr } else { stdout })
    } else {
        Err(if stderr.is_empty() { stdout } else { stderr })
    }
}

pub fn git_clone(url: &str, dest_parent: &Path, folder_name: Option<&str>) -> Result<String, String> {
    let mut cmd = git_cmd();
    cmd.current_dir(dest_parent).arg("clone").arg(url);
    if let Some(name) = folder_name {
        if !name.trim().is_empty() {
            cmd.arg(name.trim());
        }
    }
    let out = cmd.output().map_err(|e| format!("Failed to invoke git clone: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() {
        Ok(if stdout.is_empty() { stderr } else { stdout })
    } else {
        Err(if stderr.is_empty() { stdout } else { stderr })
    }
}
