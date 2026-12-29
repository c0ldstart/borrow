use std::io;

fn main() {
    println!("Welcome to Borrow!");
    println!("Type a command, or type 'exit' to quit.");

    loop {
        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        let command = input.trim();

        if command == "exit" {
            println!("See you later!");
            break;
        }

        println!("You entered: {}", command);
    }
}
