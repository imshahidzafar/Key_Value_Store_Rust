pub enum Command {
    Set { key: String, value: String },
    Get { key: String },
    Delete { key: String },
    Unknown,
}

impl Command {
    pub fn parse(input: &str) -> Command {
        let parts: Vec<&str> = input.trim().split_whitespace().collect();
        match parts.as_slice() {
            ["SET", key, value] => Command::Set {
                key: key.to_string(),
                value: value.to_string(),
            },
            ["GET", key] => Command::Get {
                key: key.to_string(),
            },
            ["DELETE", key] => Command::Delete {
                key: key.to_string(),
            },
            _ => Command::Unknown,
        }
    }
}
