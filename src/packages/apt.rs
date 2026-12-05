use std::path::Path;

use anyhow::Result;

use crate::core::Context;
use crate::packages::{Package, PackageManager, validate_name};

pub struct Apt;

impl PackageManager for Apt {
    fn id(&self) -> &'static str {
        "apt"
    }

    fn is_available(&self, _ctx: &Context) -> bool {
        Path::new("/usr/bin/dpkg-query").exists()
    }

    fn list(&self, ctx: &Context) -> Result<Vec<Package>> {
        let output = ctx.capture(
            "dpkg-query",
            &["-W", "-f=${Package}\t${Version}\t${binary:Summary}\n"],
        )?;
        Ok(parse(&output))
    }

    fn uninstall(&self, ctx: &Context, package: &str, purge: bool) -> Result<()> {
        validate_name(package)?;

        let mut args = vec!["remove", "-y"];
        if purge {
            args.push("--purge");
        }
        args.push(package);
        ctx.run_elevated("apt-get", &args)?;

        if purge {
            ctx.run_elevated("apt-get", &["autoremove", "--purge", "-y"])?;
        }

        Ok(())
    }

    fn version(&self, ctx: &Context) -> Option<String> {
        ctx.capture("apt-get", &["--version"])
            .ok()
            .and_then(|output| output.lines().next().map(str::to_string))
    }
}

fn parse(output: &str) -> Vec<Package> {
    output
        .lines()
        .filter_map(|line| {
            let mut parts = line.splitn(3, '\t');
            let name = parts.next()?.trim();
            let version = parts.next()?.trim();
            if name.is_empty() {
                return None;
            }
            let description = parts
                .next()
                .map(str::trim)
                .filter(|text| !text.is_empty())
                .map(str::to_string);

            Some(Package {
                name: name.to_string(),
                version: version.to_string(),
                description,
                manager: "apt",
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_dpkg_query_output() {
        let output = "firefox\t128.0\tSafe and easy web browser\nlibc6\t2.39\tGNU C Library\n";
        let packages = parse(output);
        assert_eq!(packages.len(), 2);
        assert_eq!(packages[0].name, "firefox");
        assert_eq!(packages[0].version, "128.0");
        assert_eq!(
            packages[0].description.as_deref(),
            Some("Safe and easy web browser")
        );
        assert_eq!(packages[1].manager, "apt");
    }
}
