// Custom widgets module
// Add custom reusable widgets here

#![allow(dead_code)]

pub mod system_arcs;

use iced::{Element, widget::{container, text}, Color, Theme, Length};

/// Create a styled container with the theme colors
pub fn themed_container<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
) -> container::Container<'a, Message, Theme> {
    container(content)
        .style(|_theme: &Theme| {
            container::Appearance {
                background: Some(iced::Background::Color(Color::BLACK)),
                border: iced::Border {
                    color: Color::from_rgb8(255, 0, 255), // Magenta border
                    width: 2.0,
                    radius: 5.0.into(),
                },
                ..Default::default()
            }
        })
}

/// Create themed text with magenta color
pub fn magenta_text<'a>(content: impl ToString) -> text::Text<'a, Theme> {
    text(content.to_string())
        .style(Color::from_rgb8(255, 0, 255))
}

/// Create themed text with cyan color
pub fn cyan_text<'a>(content: impl ToString) -> text::Text<'a, Theme> {
    text(content.to_string())
        .style(Color::from_rgb8(0, 255, 255))
}

/// Create a percentage-based spacer
pub fn percentage_spacer(percent: u16) -> iced::widget::Space {
    iced::widget::Space::with_height(Length::FillPortion(percent))
}
