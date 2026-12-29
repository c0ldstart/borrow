use std::io;

fn main() {
    println!("Welcome to Borrow!");
    println!("Type 'help' to see available commands.");

    loop {
        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        let command = input.trim();

        match command {
            "help" => {
                println!("Available commands:");
                println!("  help  - Show this message");
                println!("  exit  - Close Borrow");
            }
            "exit" => {
                println!("See you later!");
                break;
            }
            _ => {
                println!("Unknown command: {}", command);
                println!("Type 'help' to see available commands.");
            }
        }
    }
}
