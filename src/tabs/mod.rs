pub mod home;
pub mod setup;
pub mod fans;
pub mod lights;
pub mod switches;
pub mod misc;

use iced::Element;

/// Trait for all tab implementations
pub trait Tab {
    type Message: Clone;

    fn new() -> Self;
    fn update(&mut self, message: Self::Message);
    fn view(&self) -> Element<'_, Self::Message>;
    #[allow(dead_code)]
    fn title(&self) -> String;
}
