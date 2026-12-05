use crate::gui::i18n::Language;
use crate::gui::state::{CategoryReport, CleanSummary, SystemInfo, Tab};
use crate::packages::Package;

#[derive(Debug, Clone)]
pub enum Message {
    TabSelected(Tab),
    ToggleTheme,
    LanguageChanged(Language),
    SettingsSaved,
    ScanRequested,
    Scanned(Result<Vec<CategoryReport>, String>),
    ToggleCategory(&'static str),
    ToggleDetails,
    RequestClean,
    CancelClean,
    ConfirmClean,
    Cleaned(Result<CleanSummary, String>),
    LoadPackages,
    PackagesLoaded(Result<Vec<Package>, String>),
    SearchChanged(String),
    ManagerSelected(Option<&'static str>),
    TogglePurge(bool),
    RequestUninstall(Package),
    CancelUninstall,
    ConfirmUninstall,
    Uninstalled(Result<String, String>),
    LoadSystem,
    SystemLoaded(Result<SystemInfo, String>),
}
