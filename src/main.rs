use std::io;

fn main() {
    println!("Welcome to Borrow!");
    println!("Type 'help' to see available commands.");

    // Borrow starts without a stored value.
    let mut value: Option<String> = None;

    loop {
        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        let command = input.trim();

        match command {
            "help" => {
                println!("Available commands:");
                println!("  set <text> - Store a value");
                println!("  show       - Show the stored value");
                println!("  help       - Show this message");
                println!("  exit       - Close Borrow");
            }
            "show" => {
                match &value {
                    Some(text) => println!("Stored value: {}", text),
                    None => println!("No value stored yet."),
                }
            }
            "exit" => {
                println!("See you later!");
                break;
            }
            _ => {
                if let Some(text) = command.strip_prefix("set ") {
                    value = Some(text.to_string());
                    println!("Value stored!");
                } else {
                    println!("Unknown command: {}", command);
                }
            }
        }
    }
}
