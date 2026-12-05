use iced::widget::{button, checkbox, column, container, row, scrollable, space, text, text_input};
use iced::{Element, Fill};

use crate::gui::i18n::{self, Language};
use crate::gui::message::Message;
use crate::gui::state::{PackagePhase, PackagesState};
use crate::gui::{theme, views};
use crate::packages::Package;

const MAX_ROWS: usize = 400;

pub fn view(state: &PackagesState, lang: Language) -> Element<'_, Message> {
    let busy = matches!(
        state.phase,
        PackagePhase::Loading | PackagePhase::Uninstalling
    );

    let header = row![
        column![
            text(i18n::t("apps_header", lang)).size(26),
            text(i18n::t("apps_subtitle", lang))
                .size(12)
                .style(theme::muted),
        ]
        .spacing(2)
        .width(Fill),
        button(text(i18n::t("apps_refresh", lang)).size(13))
            .padding([8, 14])
            .on_press_maybe((!busy).then_some(Message::LoadPackages)),
    ]
    .align_y(iced::Center);

    let search = text_input(i18n::t("apps_search", lang), &state.query)
        .on_input(Message::SearchChanged)
        .padding(9)
        .width(Fill);

    let filters = row![
        filter_button(
            i18n::t("filter_all", lang),
            state.manager.is_none(),
            None,
            state.packages.len(),
        ),
        filter_button(
            i18n::t("filter_apt", lang),
            state.manager == Some("apt"),
            Some("apt"),
            state.matches_for("apt"),
        ),
        filter_button(
            i18n::t("filter_snap", lang),
            state.manager == Some("snap"),
            Some("snap"),
            state.matches_for("snap"),
        ),
        filter_button(
            i18n::t("filter_flatpak", lang),
            state.manager == Some("flatpak"),
            Some("flatpak"),
            state.matches_for("flatpak"),
        ),
        space().width(Fill),
        checkbox(state.purge).on_toggle(Message::TogglePurge),
        text(i18n::t("remove_config", lang)).size(12),
    ]
    .spacing(8)
    .align_y(iced::Center);

    let controls = container(column![search, filters].spacing(8))
        .width(Fill)
        .padding(12)
        .style(theme::card);

    let status = state
        .status
        .as_ref()
        .cloned()
        .map(views::components::status_banner);

    let confirm = state.confirm.as_ref().map(|package| {
        let key = if state.purge {
            i18n::t("uninstall_q_purge", lang)
        } else {
            i18n::t("uninstall_q_simple", lang)
        };
        let question = key
            .replace("{name}", &package.name)
            .replace("{mgr}", package.manager);
        views::components::confirm_banner(
            question,
            i18n::t("uninstall_btn", lang),
            Message::ConfirmUninstall,
            Message::CancelUninstall,
        )
    });

    let matches = state.filtered();
    let total = matches.len();
    let mut rows: Vec<Element<'_, Message>> = matches
        .into_iter()
        .take(MAX_ROWS)
        .map(|package| package_row(package, lang))
        .collect();

    let list: Element<'_, Message> = if rows.is_empty() {
        views::components::empty_state(match state.phase {
            PackagePhase::Loading => i18n::t("apps_loading", lang),
            _ => i18n::t("apps_no_matches", lang),
        })
    } else {
        if total > MAX_ROWS {
            rows.push(
                text(crate::sub!(
                    i18n::t("apps_showing", lang),
                    "max" => MAX_ROWS.to_string(),
                    "total" => total.to_string()
                ))
                .size(11)
                .style(theme::muted)
                .into(),
            );
        }

        scrollable(column(rows).spacing(6).width(Fill))
            .height(Fill)
            .into()
    };

    let footer = text(crate::sub!(
        i18n::t("apps_footer", lang),
        "n" => state.packages.len().to_string(),
        "m" => total.min(MAX_ROWS).to_string()
    ))
    .size(11)
    .style(theme::muted);

    let mut content = column![header, controls].spacing(12);

    if let Some(status) = status {
        content = content.push(status);
    }
    if let Some(confirm) = confirm {
        content = content.push(confirm);
    }

    content
        .push(list)
        .push(footer)
        .spacing(10)
        .height(Fill)
        .into()
}

fn filter_button(
    label: &'static str,
    active: bool,
    manager: Option<&'static str>,
    count: usize,
) -> Element<'static, Message> {
    button(text(format!("{} {}", label, count)).size(12))
        .padding([6, 10])
        .style(if active {
            button::primary
        } else {
            button::secondary
        })
        .on_press(Message::ManagerSelected(manager))
        .into()
}

fn package_row(package: &Package, lang: Language) -> Element<'_, Message> {
    let badge = container(text(package.manager).size(10))
        .padding([2, 6])
        .style(theme::badge);

    let mut description = column![
        text(crate::sub!(
            i18n::t("pkg_mgr_ver", lang),
            "mgr" => package.manager,
            "ver" => package.version
        ))
        .size(11)
        .style(theme::muted)
    ]
    .spacing(2);

    if let Some(summary) = &package.description
        && !summary.is_empty()
    {
        description = description.push(text(summary).size(11).style(theme::muted));
    }

    container(
        row![
            column![
                row![text(&package.name).size(14), badge]
                    .spacing(8)
                    .align_y(iced::Center),
                description,
            ]
            .spacing(3)
            .width(Fill),
            button(text(i18n::t("uninstall_btn", lang)).size(12))
                .padding([6, 12])
                .style(button::danger)
                .on_press(Message::RequestUninstall(package.clone())),
        ]
        .spacing(12)
        .align_y(iced::Center),
    )
    .width(Fill)
    .padding([10, 12])
    .style(theme::card)
    .into()
}
