use iced::{
    widget::{
        button, container,
        text::Shaping,
        text_input::{self, State},
        Button, Column, Text, TextInput,
    },
    Alignment, Application, Command, Element, Settings,
};

pub fn main() -> iced::Result {
    LoginApp::run(Settings::default())
}

struct LoginApp {
    username: String,
    password: String,

    login_button: button::State,
}

impl Default for LoginApp {
    fn default() -> Self {
        Self {
            username: String::new(),
            password: String::new(),

            login_button: button::State::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    UsernameChanged(String),
    PasswordChanged(String),
    LoginPressed,
}

impl Application for LoginApp {
    type Message = Message;
    type Executor = iced::executor::Default;
    type Theme = iced::theme::Theme;
    type Flags = ();

    fn new(_flags: Self::Flags) -> (Self, Command<Self::Message>) {
        (LoginApp::default(), Command::none())
    }

    fn title(&self) -> String {
        String::from("Login Page")
    }

    fn update(&mut self, message: Self::Message) -> Command<Self::Message> {
        match message {
            Message::UsernameChanged(username) => {
                self.username = username;
            }
            Message::PasswordChanged(password) => {
                self.password = password;
            }
            Message::LoginPressed => {
                // 在这里处理登录逻辑，例如验证用户名和密码
                println!(
                    "Attempting to login with {}: {}",
                    self.username, self.password
                );
            }
        }
        Command::none()
    }

    fn view(&self) -> Element<Self::Message> {
        let username_input = container(
            TextInput::new("Username", &self.username)
                .on_input(Message::UsernameChanged)
                .width(600)
                
                .size(20),
        )
        .padding(20)
        .center_x()
        .center_y();

        let password_input = container(
            TextInput::new("Password", &self.password)
                .on_input(Message::PasswordChanged)
               
                .width(600)
                .size(20),
        )
        .padding(20)
        .center_x()
        .center_y();

        let login_button = Button::new(Text::new("登录").shaping(Shaping::Advanced).size(20))
            .on_press(Message::LoginPressed);

        let content = Column::new()
            .padding(20)
            .align_items(Alignment::Center)
            .spacing(20)
            .push(username_input)
            .push(password_input)
            .push(login_button);

        content.into()
    }
}
