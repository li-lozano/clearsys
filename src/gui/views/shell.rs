use iced::widget::{button, column, container, row, space, text};
use iced::{Element, Fill, Length};

use crate::gui::app::App;
use crate::gui::message::Message;
use crate::gui::state::Tab;
use crate::gui::{theme, views};

const SIDEBAR_WIDTH: f32 = 232.0;

pub fn view(app: &App) -> Element<'_, Message> {
    let sidebar = container(
        column![
            column![
                text("ClearSys").size(28).style(theme::brand),
                text("Clean. Reclaim. Refresh.")
                    .size(12)
                    .style(theme::muted),
            ]
            .spacing(2),
            container(text("WORKSPACE").size(10).style(theme::muted)).padding([18, 4]),
            nav_button("Clean up", Tab::Clean, app.tab),
            nav_button("Applications", Tab::Packages, app.tab),
            nav_button("System", Tab::System, app.tab),
            space().height(Fill),
            button(text(if app.dark { "Light mode" } else { "Dark mode" }).size(13))
                .width(Fill)
                .padding([9, 12])
                .style(button::text)
                .on_press(Message::ToggleTheme),
            text(format!("v{}", env!("CARGO_PKG_VERSION")))
                .size(11)
                .style(theme::muted),
        ]
        .spacing(6)
        .height(Fill)
        .padding(18),
    )
    .width(Length::Fixed(SIDEBAR_WIDTH))
    .height(Fill)
    .style(theme::sidebar);

    let body = match app.tab {
        Tab::Clean => views::clean::view(&app.clean),
        Tab::Packages => views::packages::view(&app.packages),
        Tab::System => views::system::view(&app.system),
    };

    let content = container(body).width(Fill).height(Fill).padding(24);

    row![sidebar, content].height(Fill).into()
}

fn nav_button(label: &'static str, tab: Tab, current: Tab) -> Element<'static, Message> {
    let active = tab == current;

    button(text(label).size(14))
        .width(Fill)
        .padding([9, 12])
        .style(if active {
            button::primary
        } else {
            button::text
        })
        .on_press(Message::TabSelected(tab))
        .into()
}
