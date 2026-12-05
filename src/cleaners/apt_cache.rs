use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::cleaners::{CleanOutcome, Cleaner, ScanReport};
use crate::core::Context;

const ARCHIVES: &str = "/var/cache/apt/archives";

pub struct AptCacheCleaner;

impl Cleaner for AptCacheCleaner {
    fn id(&self) -> &'static str {
        "apt"
    }

    fn title(&self) -> &'static str {
        "APT package cache (/var/cache/apt/archives)"
    }

    fn scan(&self, _ctx: &Context) -> Result<ScanReport> {
        let packages = packages();
        let bytes = packages
            .iter()
            .filter_map(|path| std::fs::metadata(path).ok())
            .map(|metadata| metadata.len())
            .sum();

        Ok(ScanReport {
            bytes,
            items: packages.len(),
            note: None,
        })
    }

    fn clean(&self, ctx: &Context) -> Result<CleanOutcome> {
        let packages = packages();
        let bytes: u64 = packages
            .iter()
            .filter_map(|path| std::fs::metadata(path).ok())
            .map(|metadata| metadata.len())
            .sum();

        if ctx.dry_run {
            return Ok(CleanOutcome {
                bytes,
                removed: packages.len(),
                failed: 0,
            });
        }

        ctx.run_elevated("apt-get", &["clean"])?;

        Ok(CleanOutcome {
            bytes,
            removed: packages.len(),
            failed: 0,
        })
    }
}

fn packages() -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(Path::new(ARCHIVES)) else {
        return Vec::new();
    };

    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "deb"))
        .collect()
}
