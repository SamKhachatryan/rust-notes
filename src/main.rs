mod cli;
mod persist;

use std::env;

use persist::Persist;

fn handle_unknown_command() {
    cli::show_message("Unknown command please ues one of the available commands.");
    cli::list_commands();
}

fn handle_help_command() {
    cli::list_commands();
}

fn handle_add_command(name: Option<&String>, store: &mut persist::Persist) {
    let name = match name {
        Some(n) => n.clone(),
        None => {
            cli::show_message("Error: 'add' command requires a name argument.");
            return;
        }
    };

    let content = cli::read_text_content();

    store.insert(name, content);

    cli::show_message("Note added successfully.");
}

fn handle_delete_command(name: Option<&String>, store: &mut persist::Persist) {
    let name = match name {
        Some(n) => n,
        None => {
            cli::show_message("Error: 'delete' command requires a name argument.");
            return;
        }
    };

    if store.delete(name.to_string()) {
        cli::show_message(&format!("Note '{}' deleted successfully.", name));
    } else {
        cli::show_message(&format!("No note found with the name '{}'.", name));
    }

    cli::separate_ui();
}

fn handle_list_command(store: &persist::Persist) {
    store.list_keys().iter().enumerate().for_each(|(index, key)| {
        cli::show_message(&format!("{} {}", index + 1, key));
    });
}

fn handle_get_command(name: Option<&String>, store: &mut persist::Persist) {
    let name = match name {
        Some(n) => n,
        None => {
            cli::show_message("Error: 'get' command requires a name argument.");
            return;
        }
    };

    match store.get(name.to_string()) {
        Some(content) => {
            cli::show_message(&format!("Content for '{}':\n{}", name, content));
        }
        None => {
            cli::show_message(&format!("No note found with the name '{}'.", name));
        }
    }

    cli::separate_ui();
}

fn watch_command(store: &mut persist::Persist) {
    let (command, arguments) = cli::read_command();

    match command {
        cli::CLICommand::Add => handle_add_command(arguments.get(0), store),
        cli::CLICommand::Get => handle_get_command(arguments.get(0), store),
        cli::CLICommand::List => handle_list_command(store),
        cli::CLICommand::Delete => handle_delete_command(arguments.get(0), store),
        cli::CLICommand::Help => handle_help_command(),
        cli::CLICommand::Unknown => handle_unknown_command(),
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let adapter_name = match args.get(1) {
        Some(n) => n.clone(),
        None => {
            cli::show_message("Info: No adapter name speficied using in memory hashmap.");
            String::from("hashmap")
        }
    };

    let mut store = Persist::adapt(Persist::get_adapter(adapter_name));

    cli::list_commands();

    loop {
        watch_command(&mut store);
    }
}
