use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::mpsc::Sender;

pub struct FolderWatcher {
    watcher: Option<RecommendedWatcher>,
}

impl FolderWatcher {
    pub fn new() -> Self {
        Self { watcher: None }
    }

    pub fn watch(&mut self, dir: &Path, tx: Sender<()>) {
        self.watcher = None;
        if !dir.is_dir() {
            return;
        }
        let Ok(mut w) = RecommendedWatcher::new(
            move |res: Result<Event, notify::Error>| {
                if res.is_ok() {
                    let _ = tx.send(());
                }
            },
            Config::default(),
        ) else {
            return;
        };
        if w.watch(dir, RecursiveMode::NonRecursive).is_ok() {
            self.watcher = Some(w);
        }
    }
}

impl Default for FolderWatcher {
    fn default() -> Self {
        Self::new()
    }
}
