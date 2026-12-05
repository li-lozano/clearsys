use iced::widget::{button, checkbox, column, container, row, scrollable, space, text};
use iced::{Element, Fill, Font};

use crate::core::format;
use crate::gui::i18n::{self, Language};
use crate::gui::message::Message;
use crate::gui::state::{CategoryReport, CleanPhase, CleanState};
use crate::gui::{theme, views};

pub fn view(state: &CleanState, lang: Language) -> Element<'_, Message> {
    let selected_bytes = state.selected_bytes();
    let selected_items = state.selected_items();
    let selected_categories = state
        .reports
        .iter()
        .filter(|report| report.selected)
        .count();
    let scanning = state.phase == CleanPhase::Scanning;
    let cleaning = state.phase == CleanPhase::Cleaning;

    let header = row![
        column![
            text(i18n::t("clean_up", lang)).size(26),
            text(i18n::t("clean_subtitle", lang))
                .size(12)
                .style(theme::muted),
        ]
        .spacing(2)
        .width(Fill),
        button(text(i18n::t("scan_again", lang)).size(13))
            .padding([8, 14])
            .on_press_maybe((!scanning && !cleaning).then_some(Message::ScanRequested)),
    ]
    .align_y(iced::Center);

    let hero = container(
        row![
            column![
                text(i18n::t("reclaimable", lang)).size(10),
                text(format::bytes(selected_bytes)).size(38),
                text(crate::sub!(
                    i18n::t("items_in_categories", lang),
                    "n" => selected_items.to_string(),
                    "m" => selected_categories.to_string()
                ))
                .size(12),
            ]
            .spacing(2)
            .width(Fill),
            column![
                text(crate::sub!(
                    i18n::t("total_found", lang),
                    "bytes" => format::bytes(state.total_bytes())
                ))
                .size(12),
                text(if scanning {
                    i18n::t("status_scanning", lang)
                } else if cleaning {
                    i18n::t("status_cleaning", lang)
                } else {
                    i18n::t("status_ready", lang)
                })
                .size(12),
            ]
            .spacing(4)
            .align_x(iced::Alignment::End),
        ]
        .align_y(iced::Center),
    )
    .width(Fill)
    .padding([16, 20])
    .style(theme::hero);

    let details_toggle = checkbox(state.show_details).on_toggle(|_| Message::ToggleDetails);
    let can_delete = selected_bytes > 0 && !scanning && !cleaning;

    let actions = row![
        details_toggle,
        text(i18n::t("show_details", lang)).size(12),
        space().width(Fill),
        button(
            text(crate::sub!(
                i18n::t("delete_selected", lang),
                "n" => selected_categories.to_string()
            ))
            .size(13)
        )
        .padding([8, 14])
        .style(button::danger)
        .on_press_maybe(can_delete.then_some(Message::RequestClean)),
    ]
    .spacing(8)
    .align_y(iced::Center);

    let confirm = state.confirm.then(|| {
        views::components::confirm_banner(
            crate::sub!(
                i18n::t("confirm_delete_q", lang),
                "bytes" => format::bytes(selected_bytes),
                "n" => selected_categories.to_string()
            ),
            i18n::t("confirm_delete", lang),
            Message::ConfirmClean,
            Message::CancelClean,
        )
    });

    let status = state
        .status
        .as_ref()
        .cloned()
        .map(views::components::status_banner);

    let cards: Vec<Element<'_, Message>> = state
        .reports
        .iter()
        .map(|report| category_card(report, state.show_details, lang))
        .collect();

    let list: Element<'_, Message> = if cards.is_empty() {
        views::components::empty_state(if scanning {
            i18n::t("empty_scanning", lang)
        } else {
            i18n::t("empty_no_categories", lang)
        })
    } else {
        scrollable(column(cards).spacing(8).width(Fill))
            .height(Fill)
            .into()
    };

    let mut content = column![header, hero].spacing(16);

    if let Some(status) = status {
        content = content.push(status);
    }
    if let Some(confirm) = confirm {
        content = content.push(confirm);
    }

    content
        .push(actions)
        .push(list)
        .spacing(12)
        .height(Fill)
        .into()
}

fn category_card(
    report: &CategoryReport,
    show_details: bool,
    lang: Language,
) -> Element<'_, Message> {
    let id = report.id;

    let mut title = column![text(report.title).size(14)].spacing(2);
    if let Some(note) = &report.note {
        title = title.push(text(note).size(11).style(theme::muted));
    }

    let heading = row![
        checkbox(report.selected).on_toggle(move |_| Message::ToggleCategory(id)),
        title.width(Fill),
        column![
            text(format::bytes(report.bytes)).size(15),
            text(crate::sub!(
                i18n::t("items_label", lang),
                "n" => report.items.to_string()
            ))
            .size(11)
            .style(theme::muted),
        ]
        .spacing(1)
        .align_x(iced::Alignment::End),
    ]
    .spacing(12)
    .align_y(iced::Center);

    let mut content = column![heading].spacing(10);

    if show_details && !report.details.is_empty() {
        let details: Vec<Element<'_, Message>> = report
            .details
            .iter()
            .map(|detail| {
                text(detail)
                    .size(11)
                    .font(Font::MONOSPACE)
                    .style(theme::muted)
                    .into()
            })
            .collect();

        content = content.push(column(details).spacing(3).width(Fill));
    }

    container(content)
        .width(Fill)
        .padding([12, 14])
        .style(theme::card)
        .into()
}
