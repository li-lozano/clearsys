use anyhow::{Result, anyhow, bail};

use crate::cli::UninstallArgs;
use crate::core::{Context, prompt};
use crate::packages;

pub fn run(ctx: &Context, args: &UninstallArgs) -> Result<()> {
    packages::validate_name(&args.name)?;

    let managers = match &args.manager {
        Some(id) => vec![
            packages::find(ctx, id)
                .ok_or_else(|| anyhow!("unknown or unavailable package manager: {id}"))?,
        ],
        None => packages::available(ctx),
    };

    let mut matches = Vec::new();
    for manager in &managers {
        if let Ok(found) = manager.list(ctx) {
            for package in found {
                if package.name.eq_ignore_ascii_case(&args.name) {
                    matches.push((manager, package));
                }
            }
        }
    }

    let (manager, package) = match matches.len() {
        0 => bail!("package not found: {}", args.name),
        1 => matches.remove(0),
        _ => {
            println!("Multiple matches for {}:", args.name);
            for (manager, package) in &matches {
                println!("  {:<8} {}", manager.id(), package.name);
            }
            bail!("use --manager to choose one");
        }
    };

    if ctx.dry_run {
        println!(
            "would uninstall {} from {}{}",
            package.name,
            manager.id(),
            if args.purge { " (with data)" } else { "" }
        );
        return Ok(());
    }

    prompt::confirm(
        &format!(
            "Uninstall {} from {}{}?",
            package.name,
            manager.id(),
            if args.purge {
                " and remove its data"
            } else {
                ""
            }
        ),
        ctx.assume_yes,
    )?;

    manager.uninstall(ctx, &package.name, args.purge)?;
    println!("Uninstalled {} from {}.", package.name, manager.id());
    Ok(())
}
