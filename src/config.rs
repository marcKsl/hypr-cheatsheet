#[derive(Debug, serde::Deserialize)]

pub struct Config {
    pub keybinds_path: String,
}

pub fn read_config() -> Config {
    let home = std::env::var("HOME").expect("Could not find home directory under $HOME.");
    let config_path = format!("{}/.config/hypr-cheatsheet/config.toml", home);
    let config_file = std::fs::read_to_string(config_path).expect("Could not read config file.");
    toml::from_str(&config_file).expect("Could not parse config file.")
}
