use iced::widget::{button, column, container, row, text};
use iced::{Element, Fill, Length};

use crate::gui::app::App;
use crate::gui::i18n::{self, Language};
use crate::gui::message::Message;
use crate::gui::theme;

pub fn view(app: &App) -> Element<'_, Message> {
    let lang = app.language;
    let dark = app.dark;

    let header = row![
        column![
            text(i18n::t("settings_header", lang)).size(26),
            text(i18n::t("settings_appearance", lang))
                .size(12)
                .style(theme::muted),
        ]
        .spacing(2)
        .width(Fill),
    ]
    .align_y(iced::Center);

    let lang_row = row![
        text(i18n::t("settings_language", lang))
            .size(13)
            .width(Length::Fixed(140.0)),
        button(
            text(format!(
                "{} {}",
                if lang == Language::English { "✓" } else { "" },
                i18n::t("settings_lang_en", lang)
            ))
            .size(13)
        )
        .padding([6, 12])
        .style(if lang == Language::English {
            button::primary
        } else {
            button::secondary
        })
        .on_press(Message::LanguageSelected(Language::English)),
        button(
            text(format!(
                "{} {}",
                if lang == Language::Spanish { "✓" } else { "" },
                i18n::t("settings_lang_es", lang)
            ))
            .size(13)
        )
        .padding([6, 12])
        .style(if lang == Language::Spanish {
            button::primary
        } else {
            button::secondary
        })
        .on_press(Message::LanguageSelected(Language::Spanish)),
    ]
    .spacing(10)
    .align_y(iced::Center);

    let theme_row = row![
        text(i18n::t("settings_theme", lang))
            .size(13)
            .width(Length::Fixed(140.0)),
        button(
            text(format!(
                "{} {}",
                if dark { "✓" } else { "" },
                i18n::t("settings_theme_dark", lang)
            ))
            .size(13)
        )
        .padding([6, 12])
        .style(if dark {
            button::primary
        } else {
            button::secondary
        })
        .on_press(Message::ToggleTheme),
        button(
            text(format!(
                "{} {}",
                if !dark { "✓" } else { "" },
                i18n::t("settings_theme_light", lang)
            ))
            .size(13)
        )
        .padding([6, 12])
        .style(if !dark {
            button::primary
        } else {
            button::secondary
        })
        .on_press(Message::ToggleTheme),
    ]
    .spacing(10)
    .align_y(iced::Center);

    let body = column![
        header,
        container(column![lang_row, theme_row].spacing(16))
            .padding(24)
            .style(theme::card)
            .width(Fill),
        column![
            text(i18n::t("settings_language", lang))
                .size(12)
                .style(theme::muted),
            text(format!("{} ({})", lang.label(), lang.code()))
                .size(11)
                .style(theme::muted),
        ]
        .spacing(2),
    ]
    .spacing(24)
    .width(Fill);

    container(body).width(Fill).height(Fill).padding(24).into()
}
