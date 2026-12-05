use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::cleaners::{CleanOutcome, Cleaner, ScanReport, details_with_limit};
use crate::core::{Context, format, fs};

const DEFAULT_ROOTS: [&str; 2] = ["/tmp", "/var/tmp"];
const DETAIL_LIMIT: usize = 25;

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
        let entries: Vec<(PathBuf, u64)> = collect(self.days)
            .into_iter()
            .map(|path| {
                let bytes = std::fs::metadata(&path)
                    .map(|metadata| metadata.len())
                    .unwrap_or(0);
                (path, bytes)
            })
            .collect();

        Ok(ScanReport {
            bytes: entries.iter().map(|(_, bytes)| bytes).sum(),
            items: entries.len(),
            note: Some(format!("older than {} days", self.days)),
            details: details_with_limit(
                entries
                    .iter()
                    .map(|(path, bytes)| format!("{} ({})", path.display(), format::bytes(*bytes))),
                DETAIL_LIMIT,
            ),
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
