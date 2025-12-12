use iced::{Application, Settings};
use log::info;

mod app;
mod theme;
mod tabs;
mod widgets;
mod utils;

use app::RicksControlSystem;

fn main() -> iced::Result {
    // Initialize logging
    env_logger::init();
    info!("Starting Ricks Control System...");

    // Configure application settings
    let settings = Settings {
        window: iced::window::Settings {
            size: iced::Size::new(1280.0, 1024.0),
            min_size: Some(iced::Size::new(800.0, 600.0)),
            position: iced::window::Position::Centered,
            ..Default::default()
        },
        antialiasing: true,
        ..Default::default()
    };

    // Run the application
    RicksControlSystem::run(settings)
}
