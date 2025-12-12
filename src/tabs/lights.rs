use iced::{
    widget::{container, column, text, Space},
    Element, Length, Color, Theme,
};

use crate::tabs::Tab;

#[derive(Debug, Clone)]
pub enum Message {
    // Add lights-specific messages here
}

pub struct LightsTab {
    // Add lights tab state here
}

impl Tab for LightsTab {
    type Message = Message;

    fn new() -> Self {
        Self {}
    }

    fn update(&mut self, message: Self::Message) {
        match message {
            // Handle lights tab messages
        }
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let title = text("Lights")
            .size(48)
            .style(Color::from_rgb8(0, 255, 255)); // Cyan

        let subtitle = text("Lighting control and effects")
            .size(24)
            .style(Color::from_rgb8(255, 0, 255)); // Magenta

        // Magenta square outline - 50% width and height
        let square = container(Space::new(Length::Fill, Length::Fill))
            .width(Length::FillPortion(50))
            .height(Length::FillPortion(50))
            .style(|_theme: &Theme| {
                container::Appearance {
                    background: Some(iced::Background::Color(Color::BLACK)),
                    border: iced::Border {
                        color: Color::from_rgb8(255, 0, 255),
                        width: 2.0,
                        radius: 0.0.into(),
                    },
                    ..Default::default()
                }
            });

        let content = column![
            Space::with_height(Length::FillPortion(10)),
            title,
            Space::with_height(Length::FillPortion(5)),
            subtitle,
            Space::with_height(Length::FillPortion(10)),
            square,
            Space::with_height(Length::FillPortion(70)),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .align_items(iced::Alignment::Center);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(20)
            .style(|_theme: &Theme| {
                container::Appearance {
                    background: Some(iced::Background::Color(Color::BLACK)),
                    ..Default::default()
                }
            })
            .into()
    }

    fn title(&self) -> String {
        String::from("Lights")
    }
}
