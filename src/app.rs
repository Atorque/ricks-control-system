use iced::{
    executor, Application, Command, Element, Length, Subscription,
    widget::{container, column, row, text, mouse_area},
    Theme as IcedTheme, Color, Background, Border,
};

use crate::theme::Theme;
use crate::tabs::{
    Tab, 
    home::HomeTab, 
    setup::SetupTab,
    fans::FansTab,
    lights::LightsTab,
    switches::SwitchesTab,
    misc::MiscTab,
};

#[derive(Debug, Clone)]
pub enum Message {
    TabSelected(TabType),
    HomeMessage(crate::tabs::home::Message),
    SetupMessage(crate::tabs::setup::Message),
    FansMessage(crate::tabs::fans::Message),
    LightsMessage(crate::tabs::lights::Message),
    SwitchesMessage(crate::tabs::switches::Message),
    MiscMessage(crate::tabs::misc::Message),
    Tick,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabType {
    Home,
    Setup,
    Fans,
    Lights,
    Switches,
    Misc,
}

pub struct RicksControlSystem {
    current_tab: TabType,
    theme: Theme,
    home_tab: HomeTab,
    setup_tab: SetupTab,
    fans_tab: FansTab,
    lights_tab: LightsTab,
    switches_tab: SwitchesTab,
    misc_tab: MiscTab,
}

impl Application for RicksControlSystem {
    type Executor = executor::Default;
    type Message = Message;
    type Theme = IcedTheme;
    type Flags = ();

    fn new(_flags: Self::Flags) -> (Self, Command<Self::Message>) {
        (
            Self {
                current_tab: TabType::Home,
                theme: Theme::default(),
                home_tab: HomeTab::new(),
                setup_tab: SetupTab::new(),
                fans_tab: FansTab::new(),
                lights_tab: LightsTab::new(),
                switches_tab: SwitchesTab::new(),
                misc_tab: MiscTab::new(),
            },
            Command::none(),
        )
    }

    fn title(&self) -> String {
        String::from("Ricks Control System")
    }

    fn update(&mut self, message: Self::Message) -> Command<Self::Message> {
        match message {
            Message::TabSelected(tab) => {
                self.current_tab = tab;
                Command::none()
            }
            Message::HomeMessage(msg) => {
                self.home_tab.update(msg);
                Command::none()
            }
            Message::SetupMessage(msg) => {
                self.setup_tab.update(msg);
                Command::none()
            }
            Message::FansMessage(msg) => {
                self.fans_tab.update(msg);
                Command::none()
            }
            Message::LightsMessage(msg) => {
                self.lights_tab.update(msg);
                Command::none()
            }
            Message::SwitchesMessage(msg) => {
                self.switches_tab.update(msg);
                Command::none()
            }
            Message::MiscMessage(msg) => {
                self.misc_tab.update(msg);
                Command::none()
            }
            Message::Tick => {
                self.home_tab.update(crate::tabs::home::Message::Tick);
                Command::none()
            }
        }
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        iced::time::every(std::time::Duration::from_secs(1)).map(|_| Message::Tick)
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let tab_bar = row![
            self.tab_button("Home", TabType::Home),
            self.tab_button("Fans", TabType::Fans),
            self.tab_button("Lights", TabType::Lights),
            self.tab_button("Switches", TabType::Switches),
            self.tab_button("Setup", TabType::Setup),
            self.tab_button("Misc", TabType::Misc),
        ]
        .spacing(10)
        .padding(10);

        let content = match self.current_tab {
            TabType::Home => self.home_tab.view().map(Message::HomeMessage),
            TabType::Setup => self.setup_tab.view().map(Message::SetupMessage),
            TabType::Fans => self.fans_tab.view().map(Message::FansMessage),
            TabType::Lights => self.lights_tab.view().map(Message::LightsMessage),
            TabType::Switches => self.switches_tab.view().map(Message::SwitchesMessage),
            TabType::Misc => self.misc_tab.view().map(Message::MiscMessage),
        };

        let main_view = column![
            tab_bar,
            content,
        ]
        .spacing(0)
        .width(Length::Fill)
        .height(Length::Fill);

        container(main_view)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_theme: &IcedTheme| {
                container::Appearance {
                    background: Some(iced::Background::Color(Color::BLACK)),
                    ..Default::default()
                }
            })
            .into()
    }

    fn theme(&self) -> Self::Theme {
        self.theme.to_iced_theme()
    }
}

impl RicksControlSystem {
    fn tab_button(&self, label: &str, tab_type: TabType) -> Element<'_, Message> {
        let is_active = self.current_tab == tab_type;
        let border_color = if is_active {
            Color::from_rgb8(255, 0, 255) // Magenta
        } else {
            Color::from_rgb8(0, 255, 255) // Cyan
        };
        
        let content = container(
            text(label)
                .size(20)
                .style(border_color)
        )
        .padding(15)
        .style(move |_theme: &IcedTheme| {
            container::Appearance {
                background: Some(Background::Color(Color::BLACK)),
                border: Border {
                    color: border_color,
                    width: 2.0,
                    radius: 5.0.into(),
                },
                ..Default::default()
            }
        });

        mouse_area(content)
            .on_press(Message::TabSelected(tab_type))
            .into()
    }
}
