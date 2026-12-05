use std::path::Path;

use anyhow::Result;

use crate::core::Context;
use crate::packages::{Package, PackageManager, validate_name};

pub struct Snap;

impl PackageManager for Snap {
    fn id(&self) -> &'static str {
        "snap"
    }

    fn is_available(&self, _ctx: &Context) -> bool {
        Path::new("/usr/bin/snap").exists()
    }

    fn list(&self, ctx: &Context) -> Result<Vec<Package>> {
        let output = ctx.capture("snap", &["list"])?;
        Ok(parse(&output))
    }

    fn uninstall(&self, ctx: &Context, package: &str, _purge: bool) -> Result<()> {
        validate_name(package)?;
        ctx.run_elevated("snap", &["remove", package])
    }

    fn version(&self, ctx: &Context) -> Option<String> {
        ctx.capture("snap", &["--version"])
            .ok()
            .and_then(|output| output.lines().next().map(str::to_string))
    }
}

fn parse(output: &str) -> Vec<Package> {
    output
        .lines()
        .skip(1)
        .filter_map(|line| {
            let mut columns = line.split_whitespace();
            let name = columns.next()?;
            let version = columns.next().unwrap_or("-");
            if name.is_empty() {
                return None;
            }

            Some(Package {
                name: name.to_string(),
                version: version.to_string(),
                description: None,
                manager: "snap",
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_snap_list_output() {
        let output = "Name      Version   Rev    Tracking       Publisher   Notes\nfirefox   128.0     4530   latest/stable  mozilla✓    -\ncore22    20240823  1       latest/stable  canonical✓  base\n";
        let packages = parse(output);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].name, "firefox");
        assert_eq!(packages[0].version, "128.0");
        assert_eq!(packages[1].manager, "snap");
    }
}
