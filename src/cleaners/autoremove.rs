use anyhow::Result;

use crate::cleaners::{CleanOutcome, Cleaner, ScanReport};
use crate::core::{Context, format};

pub struct AutoremoveCleaner;

impl Cleaner for AutoremoveCleaner {
    fn id(&self) -> &'static str {
        "autoremove"
    }

    fn title(&self) -> &'static str {
        "Unused dependencies and old kernels"
    }

    fn scan(&self, ctx: &Context) -> Result<ScanReport> {
        let output = ctx.capture("apt-get", &["-s", "autoremove", "--purge"])?;
        Ok(ScanReport {
            bytes: parse_freed_bytes(&output),
            items: parse_removed_count(&output),
            note: None,
        })
    }

    fn clean(&self, ctx: &Context) -> Result<CleanOutcome> {
        let report = self.scan(ctx)?;
        if report.items == 0 {
            return Ok(CleanOutcome::default());
        }

        if !ctx.dry_run {
            ctx.run_elevated("apt-get", &["autoremove", "--purge", "-y"])?;
        }

        Ok(CleanOutcome {
            bytes: report.bytes,
            removed: report.items,
            failed: 0,
        })
    }
}

fn parse_removed_count(output: &str) -> usize {
    output
        .lines()
        .filter(|line| {
            let line = line.trim_start();
            line.starts_with("Remv ") || line.starts_with("Purg ")
        })
        .count()
}

fn parse_freed_bytes(output: &str) -> u64 {
    let Some(line) = output
        .lines()
        .find(|line| line.contains("disk space will be freed"))
    else {
        return 0;
    };

    let tokens: Vec<String> = line
        .split_whitespace()
        .map(|token| token.replace(',', ""))
        .collect();

    for pair in tokens.windows(2) {
        let candidate = format!("{}{}", pair[0], pair[1]);
        if let Some(bytes) = format::parse_size(&candidate) {
            return bytes;
        }
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_freed_size() {
        let output = "The following packages will be REMOVED:\n  linux-image-6.8.0-49-generic\n0 upgraded, 0 newly installed, 1 to remove and 0 not upgraded.\nAfter this operation, 1,234 kB disk space will be freed.\n";
        assert_eq!(parse_freed_bytes(output), 1_234 * 1024);
    }

    #[test]
    fn counts_removed_packages() {
        let output = "Remv linux-image-6.8.0-49-generic [6.8.0-49.49]\nRemv linux-headers-6.8.0-49 [6.8.0-49.49]\nPurg linux-modules-6.8.0-49-generic [6.8.0-49.49]\n";
        assert_eq!(parse_removed_count(output), 3);
    }

    #[test]
    fn ignores_nothing_to_do() {
        let output = "0 upgraded, 0 newly installed, 0 to remove and 0 not upgraded.\n";
        assert_eq!(parse_freed_bytes(output), 0);
        assert_eq!(parse_removed_count(output), 0);
    }
}
