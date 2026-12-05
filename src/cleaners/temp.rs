use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::cleaners::{CleanOutcome, Cleaner, ScanReport};
use crate::core::{Context, fs};

const DEFAULT_ROOTS: [&str; 2] = ["/tmp", "/var/tmp"];

pub struct TempCleaner {
    pub days: u64,
}

impl Cleaner for TempCleaner {
    fn id(&self) -> &'static str {
        "temp"
    }

    fn title(&self) -> &'static str {
        "Temporary files (/tmp, /var/tmp)"
    }

    fn scan(&self, _ctx: &Context) -> Result<ScanReport> {
        let files = collect(self.days);
        let bytes = files
            .iter()
            .filter_map(|path| std::fs::metadata(path).ok())
            .map(|metadata| metadata.len())
            .sum();

        Ok(ScanReport {
            bytes,
            items: files.len(),
            note: Some(format!("older than {} days", self.days)),
        })
    }

    fn clean(&self, ctx: &Context) -> Result<CleanOutcome> {
        let files = collect(self.days);
        Ok(fs::remove_files(&files, ctx.dry_run).into())
    }
}

fn collect(days: u64) -> Vec<PathBuf> {
    DEFAULT_ROOTS
        .iter()
        .flat_map(|root| fs::collect_old_files(Path::new(root), days))
        .collect()
}
