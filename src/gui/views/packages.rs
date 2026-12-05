use iced::widget::{button, checkbox, column, container, row, scrollable, space, text, text_input};
use iced::{Element, Fill};

use crate::gui::message::Message;
use crate::gui::state::{PackagePhase, PackagesState};
use crate::gui::{theme, views};
use crate::packages::Package;

const MAX_ROWS: usize = 400;

pub fn view(state: &PackagesState) -> Element<'_, Message> {
    let busy = matches!(
        state.phase,
        PackagePhase::Loading | PackagePhase::Uninstalling
    );

    let header = row![
        column![
            text("Applications").size(26),
            text("Search installed packages and uninstall them safely.")
                .size(12)
                .style(theme::muted),
        ]
        .spacing(2)
        .width(Fill),
        button(text("Refresh").size(13))
            .padding([8, 14])
            .on_press_maybe((!busy).then_some(Message::LoadPackages)),
    ]
    .align_y(iced::Center);

    let search = text_input("Search by name or description...", &state.query)
        .on_input(Message::SearchChanged)
        .padding(9)
        .width(Fill);

    let filters = row![
        filter_button("All", state.manager.is_none(), None, state.packages.len()),
        filter_button(
            "APT",
            state.manager == Some("apt"),
            Some("apt"),
            state.matches_for("apt"),
        ),
        filter_button(
            "Snap",
            state.manager == Some("snap"),
            Some("snap"),
            state.matches_for("snap"),
        ),
        filter_button(
            "Flatpak",
            state.manager == Some("flatpak"),
            Some("flatpak"),
            state.matches_for("flatpak"),
        ),
        space().width(Fill),
        checkbox(state.purge).on_toggle(Message::TogglePurge),
        text("Remove config/data").size(12),
    ]
    .spacing(8)
    .align_y(iced::Center);

    let controls = container(column![search, filters].spacing(8))
        .width(Fill)
        .padding(12)
        .style(theme::card);

    let status = state.status.as_ref().map(views::components::status_banner);

    let confirm = state.confirm.as_ref().map(|package| {
        views::components::confirm_banner(
            format!(
                "Uninstall {} from {}{}?",
                package.name,
                package.manager,
                if state.purge {
                    " and remove its data"
                } else {
                    ""
                }
            ),
            "Uninstall",
            Message::ConfirmUninstall,
            Message::CancelUninstall,
        )
    });

    let matches = state.filtered();
    let total = matches.len();
    let mut rows: Vec<Element<'_, Message>> = matches
        .into_iter()
        .take(MAX_ROWS)
        .map(package_row)
        .collect();

    let list: Element<'_, Message> = if rows.is_empty() {
        views::components::empty_state(match state.phase {
            PackagePhase::Loading => "Loading applications...",
            _ => "No applications match the current filter.",
        })
    } else {
        if total > MAX_ROWS {
            rows.push(
                text(format!(
                    "Showing first {MAX_ROWS} of {total} matches. Narrow the search to see more."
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

    let footer = text(format!(
        "{} package(s) installed · {} shown",
        state.packages.len(),
        total.min(MAX_ROWS)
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
    button(text(format!("{label} {count}")).size(12))
        .padding([6, 10])
        .style(if active {
            button::primary
        } else {
            button::secondary
        })
        .on_press(Message::ManagerSelected(manager))
        .into()
}

fn package_row(package: &Package) -> Element<'_, Message> {
    let badge = container(text(package.manager).size(10))
        .padding([2, 6])
        .style(theme::badge);

    let mut description = column![
        text(format!("{} · {}", package.manager, package.version))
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
            button(text("Uninstall").size(12))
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
