use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Element, Fill, Length};

use crate::gui::message::Message;
use crate::gui::state::{PackagePhase, SystemInfo, SystemState};
use crate::gui::{theme, views};

pub fn view(state: &SystemState) -> Element<'_, Message> {
    let header = row![
        column![
            text("System").size(26),
            text("Distribution, package managers and available helpers.")
                .size(12)
                .style(theme::muted),
        ]
        .spacing(2)
        .width(Fill),
        button(text("Refresh").size(13))
            .padding([8, 14])
            .on_press_maybe((state.phase != PackagePhase::Loading).then_some(Message::LoadSystem)),
    ]
    .align_y(iced::Center);

    let status = state.status.as_ref().map(views::components::status_banner);

    let body: Element<'_, Message> = match &state.info {
        Some(info) => scrollable(column(cards(info)).spacing(10).width(Fill))
            .height(Fill)
            .into(),
        None => views::components::empty_state(if state.phase == PackagePhase::Loading {
            "Reading system information..."
        } else {
            "No system information loaded yet."
        }),
    };

    let mut content = column![header].spacing(12);

    if let Some(status) = status {
        content = content.push(status);
    }

    content.push(body).spacing(10).height(Fill).into()
}

fn cards(info: &SystemInfo) -> Vec<Element<'_, Message>> {
    vec![
        card("Distribution", distribution_rows(info)),
        card("Package managers", manager_rows(info)),
        card("Helpers", helper_rows(info)),
        card("About", about_rows()),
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

fn distribution_rows(info: &SystemInfo) -> Vec<Element<'_, Message>> {
    vec![
        info_row(
            "Name",
            format!("{} {}", info.distro.name, info.distro.version),
        ),
        info_row("ID", info.distro.id.clone()),
        info_row("Base", format!("{:?}", info.distro.base)),
        info_row(
            "Running as",
            if info.is_root { "root" } else { "user" }.to_string(),
        ),
    ]
}

fn manager_rows(info: &SystemInfo) -> Vec<Element<'_, Message>> {
    if info.managers.is_empty() {
        return vec![
            text("No supported package manager detected.")
                .size(12)
                .style(theme::muted)
                .into(),
        ];
    }

    info.managers
        .iter()
        .map(|manager| info_row(manager.id, manager.version.clone()))
        .collect()
}

fn helper_rows(info: &SystemInfo) -> Vec<Element<'_, Message>> {
    info.helpers
        .iter()
        .map(|helper| {
            let state = if helper.available {
                text("available").size(12).style(theme::success_text)
            } else {
                text("missing").size(12).style(theme::danger_text)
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

fn about_rows() -> Vec<Element<'static, Message>> {
    vec![
        info_row("Version", env!("CARGO_PKG_VERSION").to_string()),
        info_row("License", "MIT".to_string()),
        info_row(
            "CLI",
            "clearsys doctor · list · clean · uninstall".to_string(),
        ),
        text("Clears temporary data and uninstalls APT, Snap and Flatpak applications.")
            .size(11)
            .style(theme::muted)
            .into(),
    ]
}

fn info_row(label: &'static str, value: String) -> Element<'static, Message> {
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
