use anyhow::{Result, bail};

use crate::cleaners::registry;
use crate::cli::CleanArgs;
use crate::core::{Context, format, prompt};

pub fn run(ctx: &Context, args: &CleanArgs) -> Result<()> {
    let cleaners = registry::select(args.only.as_deref(), args.older_than);
    if cleaners.is_empty() {
        bail!("no matching categories (try: temp,trash,cache,apt,autoremove,journal,snap,flatpak)");
    }

    println!("Scanning disk usage...\n");
    let mut reports = Vec::new();
    let mut total = 0u64;

    for cleaner in &cleaners {
        match cleaner.scan(ctx) {
            Ok(report) => {
                total += report.bytes;
                let note = report
                    .note
                    .as_deref()
                    .map(|text| format!(" ({text})"))
                    .unwrap_or_default();
                println!(
                    "  {:<8} {:>10}  {} ({} item(s)){}",
                    cleaner.id(),
                    format::bytes(report.bytes),
                    cleaner.title(),
                    report.items,
                    note
                );

                if args.verbose {
                    for detail in &report.details {
                        println!("            - {detail}");
                    }
                }

                reports.push((cleaner, report));
            }
            Err(error) => eprintln!("  {:<8} could not scan: {error}", cleaner.id()),
        }
    }

    println!("\nReclaimable: {}", format::bytes(total));

    if !args.apply || ctx.dry_run {
        println!("Dry run: nothing was deleted. Re-run with --apply to clean.");
        return Ok(());
    }

    prompt::confirm(
        &format!("Delete {} of temporary data?", format::bytes(total)),
        ctx.assume_yes,
    )?;

    let mut freed = 0u64;
    for (cleaner, _) in reports {
        match cleaner.clean(ctx) {
            Ok(outcome) => {
                freed += outcome.bytes;
                println!(
                    "  {:<8} freed {} ({} item(s), {} failed)",
                    cleaner.id(),
                    format::bytes(outcome.bytes),
                    outcome.removed,
                    outcome.failed
                );
            }
            Err(error) => eprintln!("  {:<8} failed: {error}", cleaner.id()),
        }
    }

    println!("\nFreed: {}", format::bytes(freed));
    Ok(())
}
