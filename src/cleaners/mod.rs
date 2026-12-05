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
    pub details: Vec<String>,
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

pub fn details_with_limit<I>(items: I, limit: usize) -> Vec<String>
where
    I: IntoIterator<Item = String>,
{
    let mut iter = items.into_iter();
    let mut details: Vec<String> = iter.by_ref().take(limit).collect();
    let remaining = iter.count();

    if remaining > 0 {
        details.push(format!("... and {remaining} more"));
    }

    details
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caps_details_and_reports_remainder() {
        let details = details_with_limit((1..=5).map(|value| format!("item {value}")), 3);
        assert_eq!(
            details,
            vec!["item 1", "item 2", "item 3", "... and 2 more"]
        );
    }

    #[test]
    fn keeps_all_details_below_limit() {
        let details = details_with_limit((1..=2).map(|value| format!("item {value}")), 5);
        assert_eq!(details, vec!["item 1", "item 2"]);
    }
}
