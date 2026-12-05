use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use walkdir::WalkDir;

use crate::core::safety;

pub fn directory_size(path: &Path) -> u64 {
    if !path.exists() {
        return 0;
    }

    WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter_map(|entry| entry.metadata().ok())
        .map(|metadata| metadata.len())
        .sum()
}

pub fn collect_old_files(root: &Path, days: u64) -> Vec<PathBuf> {
    if !root.exists() {
        return Vec::new();
    }

    let cutoff = SystemTime::now()
        .checked_sub(Duration::from_secs(days.saturating_mul(86_400)))
        .unwrap_or(SystemTime::UNIX_EPOCH);

    WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_entry(|entry| {
            !entry
                .file_name()
                .to_string_lossy()
                .starts_with("systemd-private-")
        })
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter_map(|entry| {
            let metadata = entry.metadata().ok()?;
            let modified = metadata.modified().ok()?;
            (modified < cutoff).then(|| entry.into_path())
        })
        .collect()
}

pub fn remove_files(files: &[PathBuf], dry_run: bool) -> Removal {
    let mut removal = Removal::default();

    for path in files {
        let size = fs::metadata(path)
            .map(|metadata| metadata.len())
            .unwrap_or(0);
        removal.bytes += size;

        if safety::ensure_safe(path).is_err() {
            removal.failed += 1;
            continue;
        }

        if dry_run {
            removal.removed += 1;
            continue;
        }
        match fs::remove_file(path) {
            Ok(()) => removal.removed += 1,
            Err(_) => removal.failed += 1,
        }
    }

    removal
}

pub fn remove_contents(path: &Path, dry_run: bool) -> Removal {
    let mut removal = Removal::default();
    if !path.exists() {
        return removal;
    }

    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(_) => return removal,
    };

    for entry in entries.flatten() {
        let entry_path = entry.path();

        if safety::ensure_safe(&entry_path).is_err() {
            removal.failed += 1;
            continue;
        }

        let size = if entry_path.is_dir() {
            directory_size(&entry_path)
        } else {
            entry.metadata().map(|metadata| metadata.len()).unwrap_or(0)
        };

        removal.bytes += size;
        if dry_run {
            removal.removed += 1;
            continue;
        }

        let result = if entry_path.is_dir() {
            fs::remove_dir_all(&entry_path)
        } else {
            fs::remove_file(&entry_path)
        };

        match result {
            Ok(()) => removal.removed += 1,
            Err(_) => removal.failed += 1,
        }
    }

    removal
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Removal {
    pub bytes: u64,
    pub removed: usize,
    pub failed: usize,
}
