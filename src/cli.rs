use clap::{Args, Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "clearsys",
    version,
    about = "Safe cleaner and app uninstaller for elementary OS and Ubuntu",
    long_about = None
)]
pub struct Cli {
    /// Show what would be done without changing anything.
    #[arg(long, global = true)]
    pub dry_run: bool,

    /// Assume yes for confirmations.
    #[arg(long, short = 'y', global = true)]
    pub yes: bool,

    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Open the graphical interface.
    Gui,
    /// Show the detected distribution and package managers.
    Doctor,
    /// List installed applications.
    List(ListArgs),
    /// Clean temporary files and caches.
    Clean(CleanArgs),
    /// Uninstall an application.
    Uninstall(UninstallArgs),
}

#[derive(Debug, Args)]
pub struct ListArgs {
    /// Filter by package manager: apt, snap or flatpak.
    #[arg(long, short, value_name = "MANAGER")]
    pub manager: Option<String>,

    /// Filter by name (case-insensitive substring).
    #[arg(long, short, value_name = "TEXT")]
    pub query: Option<String>,
}

#[derive(Debug, Args)]
pub struct CleanArgs {
    /// Only clean these categories (comma separated):
    /// temp, trash, cache, apt, autoremove, journal, snap, flatpak.
    #[arg(long, value_name = "CATEGORIES")]
    pub only: Option<String>,

    /// Minimum age in days for temporary files and journal entries.
    #[arg(long, default_value_t = 7, value_name = "DAYS")]
    pub older_than: u64,

    /// Show the exact items that would be removed.
    #[arg(long, short = 'v')]
    pub verbose: bool,

    /// Actually delete files and run commands.
    #[arg(long)]
    pub apply: bool,
}

#[derive(Debug, Args)]
pub struct UninstallArgs {
    /// Package name (apt/snap) or application id (flatpak).
    pub name: String,

    /// Force a package manager: apt, snap or flatpak.
    #[arg(long, short, value_name = "MANAGER")]
    pub manager: Option<String>,

    /// Also remove configuration files (apt) or application data (flatpak).
    #[arg(long)]
    pub purge: bool,
}
