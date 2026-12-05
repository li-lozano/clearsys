use std::path::Path;

use anyhow::Result;
use iced::Task;

use crate::cleaners::registry;
use crate::core::{Context, format};
use crate::gui::message::Message;
use crate::gui::state::{CategoryReport, CleanSummary, HelperInfo, ManagerInfo, SystemInfo};
use crate::packages::{self, Package};

fn context() -> Context {
    Context::detect(false, false).with_pkexec()
}

pub fn scan_cleaners(days: u64) -> Task<Message> {
    Task::perform(async move { Ok(scan(days)) }, Message::Scanned)
}

fn scan(days: u64) -> Vec<CategoryReport> {
    let ctx = context();

    registry::select(None, days)
        .into_iter()
        .map(|cleaner| match cleaner.scan(&ctx) {
            Ok(report) => CategoryReport {
                id: cleaner.id(),
                title: cleaner.title(),
                bytes: report.bytes,
                items: report.items,
                note: report.note,
                details: report.details,
                selected: report.items > 0 || report.bytes > 0,
            },
            Err(error) => CategoryReport {
                id: cleaner.id(),
                title: cleaner.title(),
                bytes: 0,
                items: 0,
                note: Some(format!("could not scan: {error}")),
                details: Vec::new(),
                selected: false,
            },
        })
        .collect()
}

pub fn apply_clean(days: u64, ids: Vec<&'static str>) -> Task<Message> {
    Task::perform(
        async move { Ok(apply_clean_blocking(days, ids)) },
        Message::Cleaned,
    )
}

fn apply_clean_blocking(days: u64, ids: Vec<&'static str>) -> CleanSummary {
    let ctx = context();
    let mut summary = CleanSummary {
        freed: 0,
        lines: Vec::new(),
    };

    for cleaner in registry::select(None, days) {
        if !ids.contains(&cleaner.id()) {
            continue;
        }

        match cleaner.clean(&ctx) {
            Ok(outcome) => {
                summary.freed += outcome.bytes;
                let mut line = format!(
                    "{}: {} freed ({} removed",
                    cleaner.id(),
                    format::bytes(outcome.bytes),
                    outcome.removed
                );
                if outcome.failed > 0 {
                    line.push_str(&format!(", {} failed", outcome.failed));
                }
                line.push(')');
                summary.lines.push(line);
            }
            Err(error) => summary
                .lines
                .push(format!("{}: failed: {error}", cleaner.id())),
        }
    }

    summary
}

pub fn load_packages() -> Task<Message> {
    Task::perform(
        async move { list_packages().map_err(|error| error.to_string()) },
        Message::PackagesLoaded,
    )
}

fn list_packages() -> Result<Vec<Package>> {
    let ctx = context();
    let mut packages = Vec::new();

    for manager in packages::available(&ctx) {
        if let Ok(mut listed) = manager.list(&ctx) {
            packages.append(&mut listed);
        }
    }

    packages.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
    });

    Ok(packages)
}

pub fn uninstall_package(manager_id: &'static str, name: String, purge: bool) -> Task<Message> {
    Task::perform(
        async move { uninstall_blocking(manager_id, name, purge).map_err(|error| error.to_string()) },
        Message::Uninstalled,
    )
}

fn uninstall_blocking(manager_id: &'static str, name: String, purge: bool) -> Result<String> {
    let ctx = context();
    let manager = packages::find(&ctx, manager_id)
        .ok_or_else(|| anyhow::anyhow!("package manager not available: {manager_id}"))?;

    manager.uninstall(&ctx, &name, purge)?;
    Ok(format!("Uninstalled {name} from {manager_id}."))
}

pub fn load_system() -> Task<Message> {
    Task::perform(async move { Ok(system_info()) }, Message::SystemLoaded)
}

fn system_info() -> SystemInfo {
    let ctx = context();
    let managers = packages::available(&ctx)
        .into_iter()
        .map(|manager| ManagerInfo {
            id: manager.id(),
            version: manager
                .version(&ctx)
                .unwrap_or_else(|| "unknown version".to_string()),
        })
        .collect();

    let helpers = [
        ("sudo", "/usr/bin/sudo"),
        ("pkexec", "/usr/bin/pkexec"),
        ("journalctl", "/usr/bin/journalctl"),
    ]
    .into_iter()
    .map(|(name, path)| HelperInfo {
        name,
        available: Path::new(path).exists(),
    })
    .collect();

    SystemInfo {
        distro: ctx.distro,
        is_root: ctx.is_root,
        managers,
        helpers,
    }
}
