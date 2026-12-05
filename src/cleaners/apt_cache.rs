use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::cleaners::{CleanOutcome, Cleaner, ScanReport, details_with_limit};
use crate::core::{Context, format};

const ARCHIVES: &str = "/var/cache/apt/archives";
const DETAIL_LIMIT: usize = 50;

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
        let details = details_with_limit(
            packages.iter().map(|path| {
                let bytes = std::fs::metadata(path)
                    .map(|metadata| metadata.len())
                    .unwrap_or(0);
                let name = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                format!("{name} ({})", format::bytes(bytes))
            }),
            DETAIL_LIMIT,
        );

        Ok(ScanReport {
            bytes: packages
                .iter()
                .filter_map(|path| std::fs::metadata(path).ok())
                .map(|metadata| metadata.len())
                .sum(),
            items: packages.len(),
            note: None,
            details,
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
