use iced::{
    widget::{container, column, row, text, Space},
    Element, Length, Color, Border, Background,
};
use sysinfo::System;

use crate::tabs::Tab;
use crate::widgets::system_arcs::SystemArcs;

#[derive(Debug, Clone)]
pub enum Message {
    #[allow(dead_code)]
    SettingChanged,
    Tick,
}

fn magenta_border_style(_theme: &iced::Theme) -> container::Appearance {
    container::Appearance {
        background: Some(Background::Color(Color::BLACK)),
        border: Border {
            color: Color::from_rgb8(255, 0, 255),
            width: 2.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    }
}

pub struct HomeTab {
    system: System,
    cpu_usage: f32,
    ram_usage: f32,
    gpu_usage: f32,
    temp: f32,
    arcs: SystemArcs,
    arcs_right: SystemArcs,
}

impl Tab for HomeTab {
    type Message = Message;

    fn new() -> Self {
        let mut system = System::new_all();
        system.refresh_all();
        
        let cpu_usage = system.global_cpu_usage() / 100.0;
        let ram_usage = system.used_memory() as f32 / system.total_memory() as f32;
        
        // GPU usage placeholder (sysinfo doesn't provide GPU, so simulate or use 0)
        let gpu_usage = 0.0;
        
        // Temperature placeholder - will be updated in update()
        let temp = 0.0;
        
        let arcs = SystemArcs::new(cpu_usage, ram_usage);
        let arcs_right = SystemArcs::with_labels(
            gpu_usage,
            temp,
            "GPU".to_string(),
            "Temp".to_string(),
            Color::from_rgb8(255, 0, 255),  // Magenta for GPU
            Color::from_rgb8(0, 255, 255),  // Cyan for Temp
        );
        
        Self {
            system,
            cpu_usage,
            ram_usage,
            gpu_usage,
            temp,
            arcs,
            arcs_right,
        }
    }

    fn update(&mut self, message: Self::Message) {
        match message {
            Message::SettingChanged => {}
            Message::Tick => {
                self.system.refresh_cpu_all();
                self.system.refresh_memory();
                
                self.cpu_usage = self.system.global_cpu_usage() / 100.0;
                self.ram_usage = self.system.used_memory() as f32 / self.system.total_memory() as f32;
                
                self.gpu_usage = 0.0; // Placeholder
                self.temp = 0.5; // Placeholder - showing 50% as example
                
                self.arcs = SystemArcs::new(self.cpu_usage, self.ram_usage);
                self.arcs_right = SystemArcs::with_labels(
                    self.gpu_usage,
                    self.temp,
                    "GPU".to_string(),
                    "Temp".to_string(),
                    Color::from_rgb8(255, 0, 255),
                    Color::from_rgb8(0, 255, 255),
                );
            }
        }
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let title = text("Home")
            .size(48)
            .style(Color::from_rgb8(255, 0, 255));

        let arcs_left = container(self.arcs.view().map(|_| Message::SettingChanged))
            .width(Length::FillPortion(50))
            .height(Length::FillPortion(50))
            .padding(0);

        let arcs_right = container(self.arcs_right.view().map(|_| Message::SettingChanged))
            .width(Length::FillPortion(50))
            .height(Length::FillPortion(50))
            .padding(0);

        let gauges = row![
            arcs_left,
            arcs_right,
        ]
        .spacing(0)
        .width(Length::Fill)
        .height(Length::FillPortion(40));

        let square = container(Space::new(Length::Fill, Length::Fill))
            .width(Length::FillPortion(50))
            .height(Length::FillPortion(30))
            .style(magenta_border_style);

        column![
            Space::with_height(Length::FillPortion(2)),
            title,
            Space::with_height(Length::FillPortion(3)),
            gauges,
            Space::with_height(Length::FillPortion(3)),
            square,
            Space::with_height(Length::FillPortion(22)),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .align_items(iced::Alignment::Start)
        .padding(20)
        .into()
    }

    fn title(&self) -> String {
        String::from("Home")
    }
}
