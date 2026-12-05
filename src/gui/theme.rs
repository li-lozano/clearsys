use iced::widget::{container, text};
use iced::{Background, Border, Color, Shadow, Theme, Vector};

pub fn muted(theme: &Theme) -> text::Style {
    let palette = theme.extended_palette();
    let color = if palette.is_dark {
        Color::from_rgb(0.62, 0.66, 0.72)
    } else {
        Color::from_rgb(0.38, 0.42, 0.48)
    };

    text::Style { color: Some(color) }
}

pub fn danger_text(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(theme.extended_palette().danger.base.color),
    }
}

pub fn success_text(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(theme.extended_palette().success.base.color),
    }
}

pub fn brand(theme: &Theme) -> text::Style {
    text::Style {
        color: Some(theme.extended_palette().primary.base.color),
    }
}

pub fn card(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();

    container::Style {
        background: Some(Background::Color(palette.background.weaker.color)),
        border: Border {
            color: palette.background.strong.color,
            width: 1.0,
            radius: 12.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if palette.is_dark { 0.0 } else { 0.06 }),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 8.0,
        },
        ..Default::default()
    }
}

pub fn sidebar(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();

    container::Style {
        background: Some(Background::Color(palette.background.weaker.color)),
        ..Default::default()
    }
}

pub fn hero(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();

    container::Style {
        text_color: Some(theme.palette().text),
        background: Some(Background::Color(palette.primary.weak.color)),
        border: Border {
            color: palette.primary.base.color,
            width: 1.0,
            radius: 16.0.into(),
        },
        ..Default::default()
    }
}

pub fn success_banner(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();

    container::Style {
        text_color: Some(theme.palette().text),
        background: Some(Background::Color(palette.success.weak.color)),
        border: Border {
            color: palette.success.base.color,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn danger_banner(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();

    container::Style {
        text_color: Some(theme.palette().text),
        background: Some(Background::Color(palette.danger.weak.color)),
        border: Border {
            color: palette.danger.base.color,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn info_banner(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();

    container::Style {
        text_color: Some(theme.palette().text),
        background: Some(Background::Color(palette.background.weak.color)),
        border: Border {
            color: palette.background.strong.color,
            width: 1.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn badge(theme: &Theme) -> container::Style {
    let palette = theme.extended_palette();

    container::Style {
        text_color: Some(theme.palette().text),
        background: Some(Background::Color(palette.primary.weak.color)),
        border: Border {
            color: palette.primary.weak.color,
            width: 1.0,
            radius: 6.0.into(),
        },
        ..Default::default()
    }
}
