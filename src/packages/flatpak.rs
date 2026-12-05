use std::path::Path;

use anyhow::Result;

use crate::core::Context;
use crate::packages::{Package, PackageManager, validate_name};

pub struct Flatpak;

impl PackageManager for Flatpak {
    fn id(&self) -> &'static str {
        "flatpak"
    }

    fn is_available(&self, _ctx: &Context) -> bool {
        Path::new("/usr/bin/flatpak").exists()
    }

    fn list(&self, ctx: &Context) -> Result<Vec<Package>> {
        let output = ctx.capture(
            "flatpak",
            &["list", "--app", "--columns=application,name,version"],
        )?;
        Ok(parse(&output))
    }

    fn uninstall(&self, ctx: &Context, package: &str, purge: bool) -> Result<()> {
        validate_name(package)?;

        let mut args = vec!["uninstall", "-y"];
        if purge {
            args.push("--delete-data");
        }
        args.push(package);
        ctx.run("flatpak", &args)
    }

    fn version(&self, ctx: &Context) -> Option<String> {
        ctx.capture("flatpak", &["--version"])
            .ok()
            .and_then(|output| output.lines().next().map(str::to_string))
    }
}

fn parse(output: &str) -> Vec<Package> {
    output
        .lines()
        .filter(|line| !line.to_ascii_lowercase().starts_with("application"))
        .filter_map(|line| {
            let mut parts = line.splitn(3, '\t');
            let name = parts.next()?.trim();
            let display_name = parts.next().unwrap_or("").trim();
            let version = parts.next().unwrap_or("").trim();
            if name.is_empty() {
                return None;
            }

            Some(Package {
                name: name.to_string(),
                version: version.to_string(),
                description: (!display_name.is_empty()).then(|| display_name.to_string()),
                manager: "flatpak",
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_flatpak_list_output() {
        let output = "Application\tName\tVersion\norg.gnome.Builder\tBuilder\t46.1\norg.mozilla.firefox\tFirefox\t128.0\n";
        let packages = parse(output);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].name, "org.gnome.Builder");
        assert_eq!(packages[0].description.as_deref(), Some("Builder"));
        assert_eq!(packages[1].manager, "flatpak");
    }
}
