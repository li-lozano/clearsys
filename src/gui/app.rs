use iced::widget::combo_box;
use iced::{Element, Task, Theme};

use crate::gui::i18n::{self, Language};
use crate::gui::message::Message;
use crate::gui::state::{
    CleanPhase, CleanState, PackagePhase, PackagesState, Status, SystemState, Tab,
};
use crate::gui::{tasks, views};

pub struct App {
    pub tab: Tab,
    pub dark: bool,
    pub language: Language,
    pub combo_state: combo_box::State<Language>,
    pub settings_message: Option<String>,
    pub clean: CleanState,
    pub packages: PackagesState,
    pub system: SystemState,
}

impl App {
    pub fn new() -> (Self, Task<Message>) {
        let app = Self {
            tab: Tab::Clean,
            dark: false,
            language: Language::default(),
            combo_state: combo_box::State::default(),
            settings_message: None,
            clean: CleanState::default(),
            packages: PackagesState::default(),
            system: SystemState::default(),
        };

        let boot = Task::batch([tasks::scan_cleaners(app.clean.days), tasks::load_system()]);

        (app, boot)
    }

    pub fn title(&self) -> String {
        "ClearSys".to_string()
    }

    pub fn theme(&self) -> Theme {
        if self.dark { Theme::Dark } else { Theme::Light }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::TabSelected(tab) => {
                self.tab = tab;
                match tab {
                    Tab::Packages if self.packages.phase == PackagePhase::Idle => {
                        self.begin_packages()
                    }
                    Tab::System if self.system.info.is_none() => self.begin_system(),
                    _ => Task::none(),
                }
            }
            Message::ToggleTheme => {
                self.dark = !self.dark;
                Task::none()
            }
            Message::LanguageChanged(lang) => {
                self.language = lang;
                Task::none()
            }
            Message::SettingsSaved => {
                self.settings_message = Some(i18n::t("settings_saved", self.language).to_string());
                Task::none()
            }
            Message::ScanRequested => self.begin_scan(),
            Message::Scanned(result) => {
                self.clean.phase = CleanPhase::Ready;
                match result {
                    Ok(reports) => {
                        let had_reports = !self.clean.reports.is_empty();
                        let previous: Vec<&'static str> = self
                            .clean
                            .reports
                            .iter()
                            .filter(|report| report.selected)
                            .map(|report| report.id)
                            .collect();

                        self.clean.reports = reports
                            .into_iter()
                            .map(|mut report| {
                                if had_reports {
                                    report.selected =
                                        report.selected && previous.contains(&report.id);
                                }
                                report
                            })
                            .collect();
                    }
                    Err(error) => {
                        self.clean.status = Some(Status::error(error));
                    }
                }
                Task::none()
            }
            Message::ToggleCategory(id) => {
                self.clean.toggle(id);
                Task::none()
            }
            Message::ToggleDetails => {
                self.clean.show_details = !self.clean.show_details;
                Task::none()
            }
            Message::RequestClean => {
                if self.clean.selected_bytes() > 0 {
                    self.clean.confirm = true;
                    self.clean.status = None;
                }
                Task::none()
            }
            Message::CancelClean => {
                self.clean.confirm = false;
                Task::none()
            }
            Message::ConfirmClean => {
                let ids = self.clean.selected_ids();
                self.clean.confirm = false;

                if ids.is_empty() {
                    return Task::none();
                }

                self.clean.phase = CleanPhase::Cleaning;
                self.clean.status = Some(Status::info("Cleaning selected categories..."));
                tasks::apply_clean(self.clean.days, ids)
            }
            Message::Cleaned(result) => match result {
                Ok(summary) => {
                    let detailed = if summary.lines.is_empty() {
                        "Nothing needed cleaning.".to_string()
                    } else {
                        summary.lines.join("\n")
                    };
                    self.clean.status = Some(Status::success(format!(
                        "Freed {}.\n{detailed}",
                        crate::core::format::bytes(summary.freed)
                    )));
                    self.clean.phase = CleanPhase::Scanning;
                    tasks::scan_cleaners(self.clean.days)
                }
                Err(error) => {
                    self.clean.phase = CleanPhase::Ready;
                    self.clean.status = Some(Status::error(error));
                    Task::none()
                }
            },
            Message::LoadPackages => self.begin_packages(),
            Message::PackagesLoaded(result) => {
                self.packages.phase = PackagePhase::Ready;
                match result {
                    Ok(packages) => self.packages.packages = packages,
                    Err(error) => self.packages.status = Some(Status::error(error)),
                }
                Task::none()
            }
            Message::SearchChanged(query) => {
                self.packages.query = query;
                Task::none()
            }
            Message::ManagerSelected(manager) => {
                self.packages.manager = manager;
                Task::none()
            }
            Message::TogglePurge(purge) => {
                self.packages.purge = purge;
                Task::none()
            }
            Message::RequestUninstall(package) => {
                self.packages.confirm = Some(package);
                self.packages.status = None;
                Task::none()
            }
            Message::CancelUninstall => {
                self.packages.confirm = None;
                Task::none()
            }
            Message::ConfirmUninstall => {
                let Some(package) = self.packages.confirm.take() else {
                    return Task::none();
                };
                let purge = self.packages.purge;

                self.packages.phase = PackagePhase::Uninstalling;
                self.packages.status =
                    Some(Status::info(format!("Uninstalling {}...", package.name)));
                tasks::uninstall_package(package.manager, package.name, purge)
            }
            Message::Uninstalled(result) => match result {
                Ok(message) => {
                    self.packages.status = Some(Status::success(message));
                    self.begin_packages()
                }
                Err(error) => {
                    self.packages.phase = PackagePhase::Ready;
                    self.packages.status = Some(Status::error(error));
                    Task::none()
                }
            },
            Message::LoadSystem => self.begin_system(),
            Message::SystemLoaded(result) => {
                self.system.phase = PackagePhase::Ready;
                match result {
                    Ok(info) => self.system.info = Some(info),
                    Err(error) => self.system.status = Some(Status::error(error)),
                }
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        views::shell::view(self)
    }

    fn begin_scan(&mut self) -> Task<Message> {
        self.clean.phase = CleanPhase::Scanning;
        self.clean.confirm = false;
        self.clean.status = None;
        tasks::scan_cleaners(self.clean.days)
    }

    fn begin_packages(&mut self) -> Task<Message> {
        self.packages.phase = PackagePhase::Loading;
        self.packages.confirm = None;
        tasks::load_packages()
    }

    fn begin_system(&mut self) -> Task<Message> {
        self.system.phase = PackagePhase::Loading;
        self.system.status = None;
        tasks::load_system()
    }
}
