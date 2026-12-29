# Borrow

An interactive Rust program for exploring ownership and borrowing.

## Run

Install Rust and Cargo, then run `cargo run`. Type `help` for commands.

```text
borrow> set a hello
borrow> borrow a r
borrow> move a b
Error: Cannot move 'a' while it is borrowed.
borrow> drop r
borrow> move a b
borrow> state
a: moved
b: owner of "hello"
```

Try `borrow_mut b ref`, `write ref new value`, `show ref`, and `drop ref` to explore mutable borrowing.

## How it works

The `Lab` stores named bindings in a map. Each binding owns a string, is marked moved, or represents a shared or mutable reference. Commands check the model's rules before updating the map; `drop` explicitly ends a reference. Values are text after the name, with whitespace normalized.

This is a simplified teaching model, not a Rust interpreter or compiler. Rust checks borrowing at compile time and supports scopes, non-lexical lifetimes, and other behavior outside this model. `state` is a diagnostic view, so it can show values during mutable borrows.

Run `cargo test` to check the core behavior.
