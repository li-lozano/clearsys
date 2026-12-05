use std::path::Path;

use anyhow::Result;

use crate::core::Context;
use crate::packages;

pub fn run(ctx: &Context) -> Result<()> {
    println!("clearsys {}", env!("CARGO_PKG_VERSION"));
    println!();
    println!("Distribution : {} {}", ctx.distro.name, ctx.distro.version);
    println!("ID           : {}", ctx.distro.id);
    println!("Base         : {:?}", ctx.distro.base);
    println!(
        "Running as   : {}",
        if ctx.is_root { "root" } else { "user" }
    );
    println!();

    println!("Package managers:");
    for manager in packages::available(ctx) {
        let version = manager
            .version(ctx)
            .unwrap_or_else(|| "unknown version".to_string());
        println!("  {:<8} {}", manager.id(), version);
    }
    println!();

    println!("Helpers:");
    for (name, path) in [
        ("sudo", "/usr/bin/sudo"),
        ("pkexec", "/usr/bin/pkexec"),
        ("journalctl", "/usr/bin/journalctl"),
    ] {
        let status = if Path::new(path).exists() {
            "available"
        } else {
            "missing"
        };
        println!("  {name:<10} {status}");
    }

    Ok(())
}
