mod cleaners;
mod cli;
mod commands;
mod core;
mod gui;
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
        None | Some(Command::Gui) => launch_gui(),
        Some(Command::Doctor) => commands::doctor::run(&ctx),
        Some(Command::List(args)) => commands::list::run(&ctx, &args),
        Some(Command::Clean(args)) => commands::clean::run(&ctx, &args),
        Some(Command::Uninstall(args)) => commands::uninstall::run(&ctx, &args),
    }
}

fn launch_gui() -> Result<()> {
    gui::run().map_err(|error| anyhow::anyhow!("{error}"))
}
