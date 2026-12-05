pub mod app;
pub mod i18n;
pub mod message;
pub mod state;
mod tasks;
mod theme;
mod views;

pub fn run() -> iced::Result {
    iced::application(app::App::new, app::App::update, app::App::view)
        .title(app::App::title)
        .theme(app::App::theme)
        .window_size((1040.0, 720.0))
        .centered()
        .antialiasing(true)
        .run()
}
