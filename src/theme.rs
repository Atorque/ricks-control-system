use iced::{Color, Theme as IcedTheme};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme {
    pub background: RgbColor,
    pub primary: RgbColor,      // Magenta
    pub secondary: RgbColor,    // Cyan
    pub accent: RgbColor,
    pub text: RgbColor,
    pub border: RgbColor,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct RgbColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl RgbColor {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    #[allow(dead_code)]
    pub fn to_iced_color(&self) -> Color {
        Color::from_rgb8(self.r, self.g, self.b)
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            background: RgbColor::new(0, 0, 0),        // Black
            primary: RgbColor::new(255, 0, 255),       // Magenta
            secondary: RgbColor::new(0, 255, 255),     // Cyan
            accent: RgbColor::new(128, 0, 255),        // Purple
            text: RgbColor::new(255, 255, 255),        // White
            border: RgbColor::new(100, 100, 100),      // Gray
        }
    }
}

impl Theme {
    pub fn to_iced_theme(&self) -> IcedTheme {
        IcedTheme::Dark
    }

    #[allow(dead_code)]
    pub fn background_color(&self) -> Color {
        self.background.to_iced_color()
    }

    #[allow(dead_code)]
    pub fn primary_color(&self) -> Color {
        self.primary.to_iced_color()
    }

    #[allow(dead_code)]
    pub fn secondary_color(&self) -> Color {
        self.secondary.to_iced_color()
    }

    #[allow(dead_code)]
    pub fn accent_color(&self) -> Color {
        self.accent.to_iced_color()
    }

    #[allow(dead_code)]
    pub fn text_color(&self) -> Color {
        self.text.to_iced_color()
    }

    #[allow(dead_code)]
    pub fn border_color(&self) -> Color {
        self.border.to_iced_color()
    }
}
