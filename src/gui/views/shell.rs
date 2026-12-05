use iced::widget::{button, column, container, row, space, text};
use iced::{Element, Fill, Length};

use crate::gui::app::App;
use crate::gui::i18n::{self, Language};
use crate::gui::message::Message;
use crate::gui::state::Tab;
use crate::gui::{theme, views};

const SIDEBAR_WIDTH: f32 = 232.0;

pub fn view(app: &App) -> Element<'_, Message> {
    let lang = app.language;

    let sidebar = container(
        column![
            column![
                text(i18n::t("app_title", lang))
                    .size(28)
                    .style(theme::brand),
                text(i18n::t("tagline", lang)).size(12).style(theme::muted),
            ]
            .spacing(2),
            container(
                text(i18n::t("workspace", lang))
                    .size(10)
                    .style(theme::muted)
            )
            .padding([18, 4]),
            nav_button(i18n::t("clean_up", lang), Tab::Clean, app.tab, lang),
            nav_button(i18n::t("applications", lang), Tab::Packages, app.tab, lang,),
            nav_button(i18n::t("system", lang), Tab::System, app.tab, lang),
            nav_button(i18n::t("settings", lang), Tab::Settings, app.tab, lang),
            space().height(Fill),
            button(
                text(if app.dark {
                    i18n::t("light_mode", lang)
                } else {
                    i18n::t("dark_mode", lang)
                })
                .size(13)
            )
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

    let body: Element<'_, Message> = match app.tab {
        Tab::Clean => views::clean::view(&app.clean, lang),
        Tab::Packages => views::packages::view(&app.packages, lang),
        Tab::System => views::system::view(&app.system, lang),
        Tab::Settings => views::settings::view(app),
    };

    let content = container(body).width(Fill).height(Fill).padding(24);

    row![sidebar, content].height(Fill).into()
}

fn nav_button(
    label: &'static str,
    tab: Tab,
    current: Tab,
    _lang: Language,
) -> Element<'static, Message> {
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
