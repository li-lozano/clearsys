pub mod apt_cache;
pub mod autoremove;
pub mod flatpak_unused;
pub mod journal;
pub mod registry;
pub mod snap_old;
pub mod temp;
pub mod trash;
pub mod user_cache;

use anyhow::Result;

use crate::core::Context;
use crate::core::fs::Removal;

#[derive(Debug, Clone)]
pub struct ScanReport {
    pub bytes: u64,
    pub items: usize,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CleanOutcome {
    pub bytes: u64,
    pub removed: usize,
    pub failed: usize,
}

impl From<Removal> for CleanOutcome {
    fn from(removal: Removal) -> Self {
        Self {
            bytes: removal.bytes,
            removed: removal.removed,
            failed: removal.failed,
        }
    }
}

pub trait Cleaner: Send + Sync {
    fn id(&self) -> &'static str;
    fn title(&self) -> &'static str;
    fn scan(&self, ctx: &Context) -> Result<ScanReport>;
    fn clean(&self, ctx: &Context) -> Result<CleanOutcome>;
}
