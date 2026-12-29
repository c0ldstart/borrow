use std::io;

fn main() {
    println!("Welcome to Borrow!");
    println!("Type a command:");

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    println!("You entered: {}", input.trim());
}
