#[derive(Debug)]
pub struct Keybind {
    category: String,
    description: String,
    shortcut: String,
}

pub fn parse_keybinds(content: &str) -> Vec<Keybind> {
    let mut keybinds = Vec::new();
    let lines = content.lines();
    for line in lines {
        if line.starts_with("# CHEAT") {
            let line_parts: Vec<&str> = line.splitn(3, "|").collect();
            if line_parts.len() == 3 {
                let keybind = Keybind {
                    category: line_parts[0]
                        .trim_start_matches("# CHEAT:")
                        .trim()
                        .to_string(),
                    description: line_parts[1].trim().to_string(),
                    shortcut: line_parts[2].trim().to_string(),
                };
                keybinds.push(keybind);
            }
        }
    }
    keybinds
}
