use iced::{Element, Subscription, Task, Theme, system, theme::Mode, widget::row};

fn main() -> iced::Result {
    iced::application(SysThemeTest::new, SysThemeTest::update, SysThemeTest::view)
        .title(SysThemeTest::title)
        .theme(SysThemeTest::theme)
        .subscription(SysThemeTest::subscription)
        .run()
}

struct SysThemeTest {
    app_theme: Theme,
}

#[derive(Debug, Clone)]
pub enum Message {
    ThemeChanged(Mode),
}

impl SysThemeTest {
    pub fn new() -> Self {
        SysThemeTest {
            app_theme: Theme::Light,
        }
    }

    pub fn title(&self) -> String {
        "SysThemeTest".to_owned()
    }

    pub fn theme(&self) -> Theme {
        self.app_theme.clone()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        system::theme_changes().map(Message::ThemeChanged)
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ThemeChanged(mode) => {
                println!("THEME CHANGED");
                match mode {
                    Mode::Light | Mode::None => self.app_theme = Theme::Light,
                    Mode::Dark => self.app_theme = Theme::Dark,
                }
            }
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        row![].into()
    }
}
