use iced::{
    Element,
    widget::{container, text},
};
mod led;

struct App;

enum Message {}

impl App {
    fn boot() -> Self {
        Self
    }

    fn update(_state: &mut App, _message: Message) {}

    fn view(_state: &App) -> Element<'_, Message> {
        container(text("Hello")).into()
    }
}

fn main() -> iced::Result {
    iced::application(App::boot, App::update, App::view).run()
}
