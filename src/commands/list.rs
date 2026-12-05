use anyhow::{Result, anyhow};

use crate::cli::ListArgs;
use crate::core::Context;
use crate::packages;

pub fn run(ctx: &Context, args: &ListArgs) -> Result<()> {
    let managers = match &args.manager {
        Some(id) => vec![
            packages::find(ctx, id)
                .ok_or_else(|| anyhow!("unknown or unavailable package manager: {id}"))?,
        ],
        None => packages::available(ctx),
    };

    let query = args.query.as_ref().map(|text| text.to_lowercase());
    let mut rows = Vec::new();

    for manager in &managers {
        match manager.list(ctx) {
            Ok(found) => {
                for package in found {
                    if matches_query(&package, query.as_deref()) {
                        rows.push(package);
                    }
                }
            }
            Err(error) => eprintln!("warning: {}: {error}", manager.id()),
        }
    }

    rows.sort_by(|a, b| a.manager.cmp(b.manager).then_with(|| a.name.cmp(&b.name)));

    let name_width = rows
        .iter()
        .map(|package| package.name.len())
        .max()
        .unwrap_or(4)
        .min(60);

    for package in &rows {
        let description = package.description.as_deref().unwrap_or("");
        println!(
            "{:<7} {:<width$} {:<14} {}",
            package.manager,
            package.name,
            package.version,
            description,
            width = name_width
        );
    }

    println!("\n{} package(s)", rows.len());
    Ok(())
}

fn matches_query(package: &packages::Package, query: Option<&str>) -> bool {
    match query {
        None => true,
        Some(query) => {
            package.name.to_lowercase().contains(query)
                || package
                    .description
                    .as_deref()
                    .is_some_and(|text| text.to_lowercase().contains(query))
        }
    }
}
