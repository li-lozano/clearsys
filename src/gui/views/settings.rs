use iced::widget::{button, column, container, radio, row, text, toggler};
use iced::{Element, Fill, Length};

use crate::gui::app::App;
use crate::gui::i18n::{self, Language};
use crate::gui::message::Message;
use crate::gui::state::{Status, StatusKind};
use crate::gui::{theme, views};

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

    let lang_english = radio(
        Language::English.label(),
        Language::English,
        if lang == Language::English {
            Some(Language::English)
        } else {
            None
        },
        Message::LanguageChanged,
    )
    .text_size(13);

    let lang_spanish = radio(
        Language::Spanish.label(),
        Language::Spanish,
        if lang == Language::Spanish {
            Some(Language::Spanish)
        } else {
            None
        },
        Message::LanguageChanged,
    )
    .text_size(13);

    let lang_row = row![
        text(i18n::t("settings_language", lang))
            .size(13)
            .width(Length::Fixed(140.0)),
        column![lang_english, lang_spanish].spacing(8),
    ]
    .spacing(10)
    .align_y(iced::Center);

    let theme_toggle = toggler(dark)
        .text_size(13)
        .on_toggle(|_| Message::ToggleTheme);

    let theme_row = row![
        text(i18n::t("settings_theme", lang))
            .size(13)
            .width(Length::Fixed(140.0)),
        theme_toggle,
        text(if dark {
            i18n::t("settings_theme_dark", lang)
        } else {
            i18n::t("settings_theme_light", lang)
        })
        .size(13),
    ]
    .spacing(10)
    .align_y(iced::Center);

    let save_btn = button(text(i18n::t("settings_save", lang)).size(13))
        .padding([8, 16])
        .style(button::primary)
        .on_press(Message::SettingsSaved);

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
        column![save_btn].width(Fill),
    ]
    .spacing(24)
    .width(Fill);

    let mut content = column![body].spacing(12).width(Fill);

    let settings_status = app.settings_message.as_ref().map(|message| Status {
        kind: StatusKind::Success,
        text: message.clone(),
    });

    if let Some(status) = settings_status {
        content = content.push(views::components::status_banner(status));
    }

    container(content)
        .width(Fill)
        .height(Fill)
        .padding(24)
        .into()
}
