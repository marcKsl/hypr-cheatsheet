use iced::Element;

mod config;
mod parser;

#[derive(Default)]
struct App {
    keybinds: Vec<parser::Keybind>,
}

impl App {
    fn update(&mut self, message: Message) {
        // Leer fürs erste
    }

    fn view(&self) -> iced::Columt {
        Element<Message>
    }
}

#[derive(Debug, Clone)]
enum Message {}

fn main() -> iced::Result {
    let mut config = config::read_config();
    let home = std::env::var("HOME").expect("Could not find $HOME");
    if config.keybinds_path.starts_with("~") {
        config.keybinds_path = config.keybinds_path.replace("~", &home);
    }
    let content = std::fs::read_to_string(&config.keybinds_path)
        .expect("Could not read keybinds file. Check keybinds_path in hypr-cheatsheet config.toml");
    let binds = parser::parse_keybinds(&content);
    println!("{:?}", binds);

    iced::run(App::update, App::view)
}
