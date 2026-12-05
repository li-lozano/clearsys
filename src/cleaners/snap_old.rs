use std::collections::HashSet;
use std::path::Path;

use anyhow::Result;

use crate::cleaners::{CleanOutcome, Cleaner, ScanReport, details_with_limit};
use crate::core::{Context, format};

const SNAPS_DIR: &str = "/var/lib/snapd/snaps";
const DETAIL_LIMIT: usize = 200;

pub struct SnapOldCleaner;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Revision {
    name: String,
    revision: String,
}

impl Cleaner for SnapOldCleaner {
    fn id(&self) -> &'static str {
        "snap"
    }

    fn title(&self) -> &'static str {
        "Old Snap revisions"
    }

    fn scan(&self, ctx: &Context) -> Result<ScanReport> {
        let old = old_revisions(ctx)?;
        let details = details_with_limit(
            old.iter().map(|revision| {
                format!(
                    "{}_{}.snap ({})",
                    revision.name,
                    revision.revision,
                    format::bytes(revision_size(revision))
                )
            }),
            DETAIL_LIMIT,
        );

        Ok(ScanReport {
            bytes: old.iter().map(revision_size).sum(),
            items: old.len(),
            note: Some("disabled revisions only".to_string()),
            details,
        })
    }

    fn clean(&self, ctx: &Context) -> Result<CleanOutcome> {
        let old = old_revisions(ctx)?;
        let mut outcome = CleanOutcome::default();

        for revision in &old {
            outcome.bytes += revision_size(revision);
            let revision_arg = format!("--revision={}", revision.revision);

            match ctx.run_elevated(
                "snap",
                &["remove", revision.name.as_str(), revision_arg.as_str()],
            ) {
                Ok(()) => outcome.removed += 1,
                Err(error) => {
                    eprintln!(
                        "  warning: could not remove {}_{}: {error}",
                        revision.name, revision.revision
                    );
                    outcome.failed += 1;
                }
            }
        }

        Ok(outcome)
    }
}

fn old_revisions(ctx: &Context) -> Result<Vec<Revision>> {
    let active: HashSet<Revision> = parse_revisions(&ctx.capture("snap", &["list"])?)
        .into_iter()
        .collect();
    let all = parse_revisions(&ctx.capture("snap", &["list", "--all"])?);

    let mut old: Vec<Revision> = all
        .into_iter()
        .filter(|revision| !active.contains(revision))
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    old.sort_by(|a, b| {
        a.name
            .cmp(&b.name)
            .then_with(|| a.revision.cmp(&b.revision))
    });

    Ok(old)
}

fn parse_revisions(output: &str) -> Vec<Revision> {
    output
        .lines()
        .skip(1)
        .filter_map(|line| {
            let mut columns = line.split_whitespace();
            let name = columns.next()?.to_string();
            let _version = columns.next()?;
            let revision = columns.next()?.to_string();
            Some(Revision { name, revision })
        })
        .collect()
}

fn revision_size(revision: &Revision) -> u64 {
    let path = Path::new(SNAPS_DIR).join(format!("{}_{}.snap", revision.name, revision.revision));
    std::fs::metadata(path)
        .map(|metadata| metadata.len())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_snap_list_revisions() {
        let output = "Name      Version   Rev    Tracking       Publisher   Notes\ncore22    20260824  2955   latest/stable  canonical*  base,disabled\ncore22    20261022  3129   latest/stable  canonical*  base\n";
        let revisions = parse_revisions(output);
        assert_eq!(revisions.len(), 2);
        assert_eq!(revisions[0].name, "core22");
        assert_eq!(revisions[0].revision, "2955");
        assert_eq!(revisions[1].revision, "3129");
    }
}
