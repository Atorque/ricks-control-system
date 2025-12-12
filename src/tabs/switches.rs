use iced::{
    widget::{container, column, text, Space},
    Element, Length, Color, Theme,
};

use crate::tabs::Tab;

#[derive(Debug, Clone)]
pub enum Message {
    // Add switches-specific messages here
}

pub struct SwitchesTab {
    // Add switches tab state here
}

impl Tab for SwitchesTab {
    type Message = Message;

    fn new() -> Self {
        Self {}
    }

    fn update(&mut self, message: Self::Message) {
        match message {
            // Handle switches tab messages
        }
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let title = text("Switches")
            .size(48)
            .style(Color::from_rgb8(255, 0, 255)); // Magenta

        let subtitle = text("Switch and relay control")
            .size(24)
            .style(Color::from_rgb8(0, 255, 255)); // Cyan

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
        String::from("Switches")
    }
}
