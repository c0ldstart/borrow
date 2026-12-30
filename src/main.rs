mod app;
mod challenges;
mod commands;
mod lab;
mod lessons;
mod terminal;

use std::io::{self, BufRead, Write};

use app::App;

fn main() -> io::Result<()> {
    println!("Borrow - explore ownership, one command at a time.\nType 'help' to get started.");
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let mut app = App::default();
    loop {
        print!("borrow> ");
        io::stdout().flush()?;
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            println!();
            break;
        }
        if line.trim() == "exit" {
            println!("See you later!");
            break;
        }
        let output = app.run(&line);
        if !output.is_empty() {
            println!("{}", terminal::escape_controls(&output));
        }
    }
    Ok(())
}
