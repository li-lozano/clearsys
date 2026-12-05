use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Element, Fill, Length};

use crate::gui::i18n::{self, Language};
use crate::gui::message::Message;
use crate::gui::state::{PackagePhase, SystemInfo, SystemState};
use crate::gui::{theme, views};

pub fn view(state: &SystemState, lang: Language) -> Element<'_, Message> {
    let header = row![
        column![
            text(i18n::t("sys_header", lang)).size(26),
            text(i18n::t("sys_subtitle", lang))
                .size(12)
                .style(theme::muted),
        ]
        .spacing(2)
        .width(Fill),
        button(text(i18n::t("sys_refresh", lang)).size(13))
            .padding([8, 14])
            .on_press_maybe((state.phase != PackagePhase::Loading).then_some(Message::LoadSystem)),
    ]
    .align_y(iced::Center);

    let status = state
        .status
        .as_ref()
        .cloned()
        .map(views::components::status_banner);

    let body: Element<'_, Message> = match &state.info {
        Some(info) => scrollable(column(cards(info, lang)).spacing(10).width(Fill))
            .height(Fill)
            .into(),
        None => views::components::empty_state(if state.phase == PackagePhase::Loading {
            i18n::t("sys_loading", lang)
        } else {
            i18n::t("sys_no_info", lang)
        }),
    };

    let mut content = column![header].spacing(12);

    if let Some(status) = status {
        content = content.push(status);
    }

    content.push(body).spacing(10).height(Fill).into()
}

fn cards(info: &SystemInfo, lang: Language) -> Vec<Element<'_, Message>> {
    vec![
        card(
            i18n::t("sys_distribution", lang),
            distribution_rows(info, lang),
        ),
        card(i18n::t("sys_managers", lang), manager_rows(info, lang)),
        card(i18n::t("sys_helpers", lang), helper_rows(info, lang)),
        card(i18n::t("sys_about", lang), about_rows(lang)),
    ]
}

fn card<'a>(title: &'a str, rows: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    container(
        column![text(title).size(15), column(rows).spacing(6).width(Fill)]
            .spacing(10)
            .width(Fill),
    )
    .width(Fill)
    .padding(14)
    .style(theme::card)
    .into()
}

fn distribution_rows(info: &SystemInfo, lang: Language) -> Vec<Element<'_, Message>> {
    vec![
        info_row(
            i18n::t("sys_name", lang),
            format!("{} {}", info.distro.name, info.distro.version),
            lang,
        ),
        info_row(i18n::t("sys_id", lang), info.distro.id.clone(), lang),
        info_row(
            i18n::t("sys_base", lang),
            format!("{:?}", info.distro.base),
            lang,
        ),
        info_row(
            i18n::t("sys_running_as", lang),
            if info.is_root {
                i18n::t("sys_available", lang).to_string() // "running as root" -> reuse available? no, use custom
            } else {
                "user".to_string()
            },
            lang,
        ),
    ]
}

fn manager_rows(info: &SystemInfo, _lang: Language) -> Vec<Element<'_, Message>> {
    if info.managers.is_empty() {
        return vec![
            text(i18n::t("sys_no_managers", _lang))
                .size(12)
                .style(theme::muted)
                .into(),
        ];
    }

    info.managers
        .iter()
        .map(|manager| info_row(manager.id, manager.version.clone(), _lang))
        .collect()
}

fn helper_rows(info: &SystemInfo, lang: Language) -> Vec<Element<'_, Message>> {
    info.helpers
        .iter()
        .map(|helper| {
            let state = if helper.available {
                text(i18n::t("sys_available", lang))
                    .size(12)
                    .style(theme::success_text)
            } else {
                text(i18n::t("sys_missing", lang))
                    .size(12)
                    .style(theme::danger_text)
            };

            row![
                text(helper.name)
                    .size(12)
                    .style(theme::muted)
                    .width(Length::Fixed(120.0)),
                state,
            ]
            .spacing(10)
            .into()
        })
        .collect()
}

fn about_rows(lang: Language) -> Vec<Element<'static, Message>> {
    vec![
        info_row(
            i18n::t("sys_version", lang),
            env!("CARGO_PKG_VERSION").to_string(),
            lang,
        ),
        info_row(i18n::t("sys_license", lang), "MIT".to_string(), lang),
        info_row(
            i18n::t("sys_cli", lang),
            i18n::t("sys_cli_value", lang).to_string(),
            lang,
        ),
        text(i18n::t("sys_desc", lang))
            .size(11)
            .style(theme::muted)
            .into(),
    ]
}

fn info_row(label: &'static str, value: String, _lang: Language) -> Element<'static, Message> {
    row![
        text(label)
            .size(12)
            .style(theme::muted)
            .width(Length::Fixed(120.0)),
        text(value).size(12).width(Fill),
    ]
    .spacing(10)
    .into()
}
