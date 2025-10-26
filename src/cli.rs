use std::io::{self, Write};

pub enum CLICommand {
    Add,
    Get,
    List,
    Delete,
    Help,
    Unknown,
}

pub fn list_commands() {
    show_message("Available commands:");
    show_message("1. add [name] - Add a new note");
    show_message("2. get [name] - Get a particular note");
    show_message("3. delete [name] - Delete a particular note");
    show_message("4. list - List all notes");
    show_message("5. help - Show this help message");
    separate_ui();
}

pub fn separate_ui() {
    println!("------------------------------");
}

pub fn read_text_content() -> String {
    let mut buffer = String::new();
    println!("Enter text content (end with a single ':done' on a new line):");

    loop {
        let mut line = String::new();
        io::stdin().read_line(&mut line).expect("Error reading line");
        if line.trim() == ":done" {
            break;
        }
        buffer.push_str(&line);
    }

    buffer.trim().to_string()
}

pub fn show_message(message: &str) {
    println!("{}", message);
}

pub fn read_command() -> (CLICommand, Vec<String>) {
    let mut buffer = String::new();
    print!("Enter command: ");
    io::stdout().flush().expect("Failed to flush stdout");
    io::stdin().read_line(&mut buffer).ok().expect("Error reading line"); // Reads the line into 'buffer'

    separate_ui();

    let command = match buffer.trim() {
        s if s.starts_with("add") => CLICommand::Add,
        s if s.starts_with("get") => CLICommand::Get,
        s if s.starts_with("list") => CLICommand::List,
        s if s.starts_with("delete") => CLICommand::Delete,
        s if s.starts_with("help") => CLICommand::Help,
        _ => CLICommand::Unknown,
    };

    let arguments = buffer.trim().split_whitespace().skip(1).map(|each| String::from(each)).collect::<Vec<String>>();

    (command, arguments)
}