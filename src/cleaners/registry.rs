use crate::cleaners::Cleaner;
use crate::cleaners::{apt_cache, journal, temp, trash, user_cache};

pub fn all(days: u64) -> Vec<Box<dyn Cleaner>> {
    vec![
        Box::new(temp::TempCleaner { days }),
        Box::new(trash::TrashCleaner),
        Box::new(user_cache::UserCacheCleaner),
        Box::new(apt_cache::AptCacheCleaner),
        Box::new(journal::JournalCleaner { days }),
    ]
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
