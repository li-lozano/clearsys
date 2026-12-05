use anyhow::Result;

use crate::cleaners::{CleanOutcome, Cleaner, ScanReport};
use crate::core::{Context, format};

pub struct JournalCleaner {
    pub days: u64,
}

impl Cleaner for JournalCleaner {
    fn id(&self) -> &'static str {
        "journal"
    }

    fn title(&self) -> &'static str {
        "System journal logs"
    }

    fn scan(&self, ctx: &Context) -> Result<ScanReport> {
        let raw = ctx
            .capture("journalctl", &["--disk-usage"])
            .unwrap_or_default();
        let bytes = raw
            .split_whitespace()
            .find_map(format::parse_size)
            .unwrap_or(0);

        Ok(ScanReport {
            bytes,
            items: 0,
            note: Some(format!("vacuum older than {} days", self.days)),
            details: Vec::new(),
        })
    }

    fn clean(&self, ctx: &Context) -> Result<CleanOutcome> {
        let bytes = self.scan(ctx).map(|report| report.bytes).unwrap_or(0);
        let vacuum = format!("--vacuum-time={}d", self.days);

        if ctx.dry_run {
            return Ok(CleanOutcome {
                bytes,
                removed: 0,
                failed: 0,
            });
        }

        ctx.run_elevated("journalctl", &[vacuum.as_str()])?;

        Ok(CleanOutcome {
            bytes,
            removed: 0,
            failed: 0,
        })
    }
}
