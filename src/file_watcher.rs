use crate::{Res, error::Error, open_repo};
use git2::Repository;
use notify::{
    Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher, WatcherKind, event::ModifyKind,
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
};

pub struct FileWatcher {
    pending_updates: Arc<AtomicBool>,
}

impl FileWatcher {
    pub fn new(repo_dir: &Path) -> Res<Self> {
        let pending_updates = Arc::new(AtomicBool::new(false));
        let pending_updates_w = pending_updates.clone();
        let repo_dir_clone = repo_dir.to_path_buf();

        std::thread::spawn(move || {
            if let Err(e) = watch(&repo_dir_clone, pending_updates_w) {
                log::error!("File watcher error: {:?}", e)
            }
        });

        Ok(Self { pending_updates })
    }

    pub fn pending_updates(&self) -> bool {
        self.pending_updates.swap(false, Ordering::Relaxed)
    }
}

fn watch(repo_dir: &Path, pending_updates_w: Arc<AtomicBool>) -> Res<()> {
    let repo = open_repo(repo_dir)?;
    let (tx, rx) = mpsc::channel();
    let mut watcher = notify::recommended_watcher(tx).map_err(Error::FileWatcher)?;
    let is_inotify = RecommendedWatcher::kind() == WatcherKind::Inotify;

    if is_inotify {
        watch_dirs(&mut watcher, &repo, repo_dir)?;
    } else {
        watcher
            .watch(repo_dir, RecursiveMode::Recursive)
            .map_err(Error::FileWatcher)?;
    }

    log::info!(
        "File watcher started (kind: {:?})",
        RecommendedWatcher::kind()
    );

    for event in rx.into_iter().flatten() {
        if !is_changed(&event) {
            continue;
        }

        for path in &event.paths {
            if repo.status_should_ignore(path).unwrap_or(false) {
                continue;
            }

            if is_inotify
                && is_added(&event)
                && path.is_dir()
                && let Err(e) = watch_dirs(&mut watcher, &repo, path)
            {
                log::error!("File watcher error: {:?}", e);
            }

            log::info!("File changed: {:?} ({:?})", path, event.kind);
            pending_updates_w.store(true, Ordering::Relaxed);
            break;
        }
    }

    Ok(())
}

fn watch_dirs(watcher: &mut RecommendedWatcher, repo: &Repository, dir: &Path) -> Res<()> {
    for dir in dirs_to_watch(repo, dir) {
        watcher
            .watch(&dir, RecursiveMode::NonRecursive)
            .map_err(Error::FileWatcher)?;
    }

    Ok(())
}

fn dirs_to_watch(repo: &Repository, dir: &Path) -> Vec<PathBuf> {
    let mut dirs = vec![];
    let mut pending = vec![dir.to_path_buf()];

    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if entry.file_type().is_ok_and(|file_type| file_type.is_dir())
                && !repo.status_should_ignore(&path).unwrap_or(false)
            {
                pending.push(path);
            }
        }

        dirs.push(dir);
    }

    dirs
}

fn is_changed(event: &Event) -> bool {
    matches!(
        event.kind,
        EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
    )
}

fn is_added(event: &Event) -> bool {
    matches!(
        event.kind,
        EventKind::Create(_) | EventKind::Modify(ModifyKind::Name(_))
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use temp_dir::TempDir;

    #[test]
    fn dirs_to_watch_skips_ignored_dirs() {
        let dir = TempDir::new().unwrap();
        let repo = Repository::init(dir.path()).unwrap();
        fs::write(dir.path().join(".gitignore"), "target/\n").unwrap();
        fs::create_dir_all(dir.path().join("src/nested")).unwrap();
        fs::create_dir_all(dir.path().join("target/debug")).unwrap();

        let dirs = dirs_to_watch(&repo, dir.path());

        assert!(dirs.contains(&dir.path().to_path_buf()));
        assert!(dirs.contains(&dir.path().join("src")));
        assert!(dirs.contains(&dir.path().join("src/nested")));
        assert!(
            !dirs
                .iter()
                .any(|path| path.starts_with(dir.path().join("target")))
        );
    }
}
