use crate::core::distro::Distro;
use crate::packages::Package;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Clean,
    Packages,
    System,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    Info,
    Success,
    Error,
}

#[derive(Debug, Clone)]
pub struct Status {
    pub kind: StatusKind,
    pub text: String,
}

impl Status {
    pub fn info(text: impl Into<String>) -> Self {
        Self {
            kind: StatusKind::Info,
            text: text.into(),
        }
    }

    pub fn success(text: impl Into<String>) -> Self {
        Self {
            kind: StatusKind::Success,
            text: text.into(),
        }
    }

    pub fn error(text: impl Into<String>) -> Self {
        Self {
            kind: StatusKind::Error,
            text: text.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CleanPhase {
    #[default]
    Idle,
    Scanning,
    Ready,
    Cleaning,
}

#[derive(Debug, Clone)]
pub struct CategoryReport {
    pub id: &'static str,
    pub title: &'static str,
    pub bytes: u64,
    pub items: usize,
    pub note: Option<String>,
    pub details: Vec<String>,
    pub selected: bool,
}

pub struct CleanState {
    pub days: u64,
    pub phase: CleanPhase,
    pub reports: Vec<CategoryReport>,
    pub show_details: bool,
    pub confirm: bool,
    pub status: Option<Status>,
}

impl Default for CleanState {
    fn default() -> Self {
        Self {
            days: 7,
            phase: CleanPhase::Idle,
            reports: Vec::new(),
            show_details: false,
            confirm: false,
            status: None,
        }
    }
}

impl CleanState {
    pub fn selected_ids(&self) -> Vec<&'static str> {
        self.reports
            .iter()
            .filter(|report| report.selected && (report.items > 0 || report.bytes > 0))
            .map(|report| report.id)
            .collect()
    }

    pub fn selected_bytes(&self) -> u64 {
        self.reports
            .iter()
            .filter(|report| report.selected)
            .map(|report| report.bytes)
            .sum()
    }

    pub fn selected_items(&self) -> usize {
        self.reports
            .iter()
            .filter(|report| report.selected)
            .map(|report| report.items)
            .sum()
    }

    pub fn total_bytes(&self) -> u64 {
        self.reports.iter().map(|report| report.bytes).sum()
    }

    pub fn toggle(&mut self, id: &str) {
        if let Some(report) = self.reports.iter_mut().find(|report| report.id == id) {
            report.selected = !report.selected;
        }
    }
}

#[derive(Debug, Clone)]
pub struct CleanSummary {
    pub freed: u64,
    pub lines: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PackagePhase {
    #[default]
    Idle,
    Loading,
    Ready,
    Uninstalling,
}

pub struct PackagesState {
    pub phase: PackagePhase,
    pub packages: Vec<Package>,
    pub query: String,
    pub manager: Option<&'static str>,
    pub purge: bool,
    pub confirm: Option<Package>,
    pub status: Option<Status>,
}

impl Default for PackagesState {
    fn default() -> Self {
        Self {
            phase: PackagePhase::Idle,
            packages: Vec::new(),
            query: String::new(),
            manager: None,
            purge: false,
            confirm: None,
            status: None,
        }
    }
}

impl PackagesState {
    pub fn filtered(&self) -> Vec<&Package> {
        let query = self.query.trim().to_ascii_lowercase();

        self.packages
            .iter()
            .filter(|package| match self.manager {
                Some(manager) => package.manager == manager,
                None => true,
            })
            .filter(|package| {
                if query.is_empty() {
                    return true;
                }
                let name = package.name.to_ascii_lowercase();
                let description = package
                    .description
                    .as_deref()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                name.contains(&query) || description.contains(&query)
            })
            .collect()
    }

    pub fn matches_for(&self, manager: &str) -> usize {
        self.packages
            .iter()
            .filter(|package| package.manager == manager)
            .count()
    }
}

#[derive(Debug, Clone)]
pub struct ManagerInfo {
    pub id: &'static str,
    pub version: String,
}

#[derive(Debug, Clone)]
pub struct HelperInfo {
    pub name: &'static str,
    pub available: bool,
}

#[derive(Debug, Clone)]
pub struct SystemInfo {
    pub distro: Distro,
    pub is_root: bool,
    pub managers: Vec<ManagerInfo>,
    pub helpers: Vec<HelperInfo>,
}

pub struct SystemState {
    pub phase: PackagePhase,
    pub info: Option<SystemInfo>,
    pub status: Option<Status>,
}

impl Default for SystemState {
    fn default() -> Self {
        Self {
            phase: PackagePhase::Idle,
            info: None,
            status: None,
        }
    }
}
