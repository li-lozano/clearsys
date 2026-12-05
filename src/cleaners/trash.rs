use std::path::PathBuf;

use anyhow::Result;

use crate::cleaners::{CleanOutcome, Cleaner, ScanReport};
use crate::core::{Context, format, fs};

pub struct TrashCleaner;

impl Cleaner for TrashCleaner {
    fn id(&self) -> &'static str {
        "trash"
    }

    fn title(&self) -> &'static str {
        "Trash"
    }

    fn scan(&self, _ctx: &Context) -> Result<ScanReport> {
        let targets = targets();
        let details: Vec<String> = targets
            .iter()
            .map(|path| {
                format!(
                    "{} ({})",
                    path.display(),
                    format::bytes(fs::directory_size(path))
                )
            })
            .collect();

        Ok(ScanReport {
            bytes: targets.iter().map(|path| fs::directory_size(path)).sum(),
            items: targets.len(),
            note: None,
            details,
        })
    }

    fn clean(&self, ctx: &Context) -> Result<CleanOutcome> {
        let mut outcome = CleanOutcome::default();
        for target in targets() {
            let removal = fs::remove_contents(&target, ctx.dry_run);
            outcome.bytes += removal.bytes;
            outcome.removed += removal.removed;
            outcome.failed += removal.failed;
        }
        Ok(outcome)
    }
}

fn targets() -> Vec<PathBuf> {
    let Some(home) = dirs::home_dir() else {
        return Vec::new();
    };
    let trash = home.join(".local/share/Trash");
    vec![
        trash.join("files"),
        trash.join("expunged"),
        trash.join("info"),
    ]
}
