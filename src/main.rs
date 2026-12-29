use std::io;

fn main() {
    println!("Welcome to Borrow!");
    println!("Type 'help' to see available commands.");

    // Our two simulated owners start without values.
    let mut a: Option<String> = None;
    let mut b: Option<String> = None;

    loop {
        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        let command = input.trim();

        match command {
            "help" => {
                println!("Available commands:");
                println!("  set <text> - Store a value in a");
                println!("  show       - Show a and b");
                println!("  move       - Move the value from a to b");
                println!("  help       - Show this message");
                println!("  exit       - Close Borrow");
            }

            "show" => {
                println!("a: {:?}", a);
                println!("b: {:?}", b);
            }

            "move" => {
                if a.is_some() {
                    b = a.take();
                    println!("Moved the value from a to b.");
                } else {
                    println!("Nothing to move: a is empty.");
                }
            }

            "exit" => {
                println!("See you later!");
                break;
            }

            _ => {
                if let Some(text) = command.strip_prefix("set ") {
                    a = Some(text.to_string());
                    println!("Value stored in a!");
                } else {
                    println!("Unknown command: {}", command);
                    println!("Type 'help' to see available commands.");
                }
            }
        }
    }
}
