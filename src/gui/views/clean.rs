use iced::widget::{button, checkbox, column, container, row, scrollable, space, text};
use iced::{Element, Fill, Font};

use crate::core::format;
use crate::gui::message::Message;
use crate::gui::state::{CategoryReport, CleanPhase, CleanState};
use crate::gui::{theme, views};

pub fn view(state: &CleanState) -> Element<'_, Message> {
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
            text("Clean up").size(26),
            text("Free disk space without breaking your system.")
                .size(12)
                .style(theme::muted),
        ]
        .spacing(2)
        .width(Fill),
        button(text("Scan again").size(13))
            .padding([8, 14])
            .on_press_maybe((!scanning && !cleaning).then_some(Message::ScanRequested)),
    ]
    .align_y(iced::Center);

    let hero = container(
        row![
            column![
                text("RECLAIMABLE").size(10),
                text(format::bytes(selected_bytes)).size(38),
                text(format!(
                    "{selected_items} item(s) in {selected_categories} selected categories"
                ))
                .size(12),
            ]
            .spacing(2)
            .width(Fill),
            column![
                text(format!(
                    "Total found: {}",
                    format::bytes(state.total_bytes())
                ))
                .size(12),
                text(if scanning {
                    "Scanning..."
                } else if cleaning {
                    "Cleaning..."
                } else {
                    "Ready"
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
        text("Show details").size(12),
        space().width(Fill),
        button(text(format!("Delete selected ({selected_categories})")).size(13))
            .padding([8, 14])
            .style(button::danger)
            .on_press_maybe(can_delete.then_some(Message::RequestClean)),
    ]
    .spacing(8)
    .align_y(iced::Center);

    let confirm = state.confirm.then(|| {
        views::components::confirm_banner(
            format!(
                "Permanently delete {} from {selected_categories} categories? This cannot be undone.",
                format::bytes(selected_bytes)
            ),
            "Delete",
            Message::ConfirmClean,
            Message::CancelClean,
        )
    });

    let status = state.status.as_ref().map(views::components::status_banner);

    let cards: Vec<Element<'_, Message>> = state
        .reports
        .iter()
        .map(|report| category_card(report, state.show_details))
        .collect();

    let list: Element<'_, Message> = if cards.is_empty() {
        views::components::empty_state(if scanning {
            "Scanning disk usage..."
        } else {
            "No categories scanned yet. Press \"Scan again\"."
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

fn category_card(report: &CategoryReport, show_details: bool) -> Element<'_, Message> {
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
            text(format!("{} item(s)", report.items))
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
