use std::path::Path;

use crate::cleaners::Cleaner;
use crate::cleaners::{
    apt_cache, autoremove, flatpak_unused, journal, snap_old, temp, trash, user_cache,
};

fn available(binary: &str) -> bool {
    Path::new(binary).exists()
}

pub fn all(days: u64) -> Vec<Box<dyn Cleaner>> {
    let mut cleaners: Vec<Box<dyn Cleaner>> = vec![
        Box::new(temp::TempCleaner { days }),
        Box::new(trash::TrashCleaner),
        Box::new(user_cache::UserCacheCleaner),
    ];

    if available("/usr/bin/apt-get") {
        cleaners.push(Box::new(apt_cache::AptCacheCleaner));
        cleaners.push(Box::new(autoremove::AutoremoveCleaner));
    }

    if available("/usr/bin/journalctl") {
        cleaners.push(Box::new(journal::JournalCleaner { days }));
    }

    if available("/usr/bin/snap") {
        cleaners.push(Box::new(snap_old::SnapOldCleaner));
    }

    if available("/usr/bin/flatpak") {
        cleaners.push(Box::new(flatpak_unused::FlatpakUnusedCleaner));
    }

    cleaners
}

pub fn select(only: Option<&str>, days: u64) -> Vec<Box<dyn Cleaner>> {
    let all = all(days);

    match only {
        None => all,
        Some(list) => {
            let wanted: Vec<&str> = list.split(',').map(str::trim).collect();
            all.into_iter()
                .filter(|cleaner| wanted.contains(&cleaner.id()))
                .collect()
        }
    }
}
