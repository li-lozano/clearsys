mod cleaners;
mod cli;
mod commands;
mod core;
mod packages;

use anyhow::Result;
use clap::Parser;

use crate::cli::{Cli, Command};
use crate::core::Context;

fn main() -> Result<()> {
    crate::core::signals::reset_sigpipe();

    let cli = Cli::parse();
    let ctx = Context::detect(cli.dry_run, cli.yes);

    match cli.command {
        Command::Doctor => commands::doctor::run(&ctx),
        Command::List(args) => commands::list::run(&ctx, &args),
        Command::Clean(args) => commands::clean::run(&ctx, &args),
        Command::Uninstall(args) => commands::uninstall::run(&ctx, &args),
    }
}
