use std::path::PathBuf;

use anyhow::Result;

use crate::cleaners::{CleanOutcome, Cleaner, ScanReport};
use crate::core::{Context, fs};

const SAFE_CACHE_DIRS: [&str; 3] = ["thumbnails", "fontconfig", "mesa_shader_cache"];

pub struct UserCacheCleaner;

impl Cleaner for UserCacheCleaner {
    fn id(&self) -> &'static str {
        "cache"
    }

    fn title(&self) -> &'static str {
        "User cache (thumbnails, fonts, shaders)"
    }

    fn scan(&self, _ctx: &Context) -> Result<ScanReport> {
        let targets = targets();
        let bytes = targets.iter().map(|path| fs::directory_size(path)).sum();
        Ok(ScanReport {
            bytes,
            items: targets.len(),
            note: None,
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
    let Some(cache) = dirs::cache_dir() else {
        return Vec::new();
    };
    SAFE_CACHE_DIRS
        .iter()
        .map(|name| cache.join(name))
        .filter(|path| path.exists())
        .collect()
}
