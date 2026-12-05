use iced::widget::{button, column, container, row, text};
use iced::{Element, Fill};

use crate::gui::message::Message;
use crate::gui::state::{Status, StatusKind};
use crate::gui::theme;

pub fn status_banner(status: Status) -> Element<'static, Message> {
    let style = match status.kind {
        StatusKind::Info => theme::info_banner,
        StatusKind::Success => theme::success_banner,
        StatusKind::Error => theme::danger_banner,
    };

    container(text(status.text).size(12))
        .width(Fill)
        .padding([10, 12])
        .style(style)
        .into()
}

pub fn confirm_banner(
    question: String,
    confirm_label: &'static str,
    confirm_message: Message,
    cancel_message: Message,
) -> Element<'static, Message> {
    container(
        row![
            text(question).size(12).width(Fill),
            button(text("Cancel").size(12))
                .padding([6, 12])
                .style(button::secondary)
                .on_press(cancel_message),
            button(text(confirm_label).size(12))
                .padding([6, 12])
                .style(button::danger)
                .on_press(confirm_message),
        ]
        .spacing(10)
        .align_y(iced::Center),
    )
    .width(Fill)
    .padding([10, 12])
    .style(theme::danger_banner)
    .into()
}

pub fn empty_state(message: &str) -> Element<'_, Message> {
    container(
        column![text(message).size(13).style(theme::muted)]
            .padding(24)
            .width(Fill),
    )
    .width(Fill)
    .style(theme::card)
    .into()
}
