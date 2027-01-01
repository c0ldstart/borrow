<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/borrow-logo-white.svg">
    <source media="(prefers-color-scheme: light)" srcset="assets/borrow-logo-dark.svg">
    <img src="assets/borrow-logo-dark.svg" alt="Borrow logo" width="250">
  </picture>
</p>

<h1 align="center">Borrow</h1>


<p align="center"><em>Learn Rust ownership and borrowing.</em></p>

<p align="center">
  Experiment with values, references, and ownership rules directly in your terminal. Make a move, see what happens, and learn from the result.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-DEA584?style=plastic&logo=rust&logoColor=black" alt="Rust">
  <img src="https://img.shields.io/badge/MIT%20License-0078D4?style=plastic&logo=opensourceinitiative&logoColor=white" alt="MIT License">
</p>

## What you can do

- Explore ownership, moves, and references interactively.
- Learn through guided lessons and challenges.
- Visualize owners and their active references.
- Review your actions with the history command.

## Try it out

<p align="center">
  <img src="assets/borrow-demo.gif" alt="Animated terminal demo of borrowing and moving a value in Borrow" width="900">
</p>

Borrow is a learning simulator, so some behavior is simplified compared with Rust’s compiler.

Create a value, borrow it, and try to move it:

```text
borrow> set a hello
'a' owns "hello".

borrow> borrow a r
'r' is a shared reference to 'a'.

borrow> move a b
Error: Cannot move 'a' while it is borrowed.
Active references: 'r' (shared).
References must end before the owner can move. Run drop r, then try again.
```

The move is blocked because `r` still borrows `a`. Drop the reference, then try again:

```text
borrow> drop r
Dropped 'r'.

borrow> move a b
Moved ownership from 'a' to 'b'.
Rust equivalent: let b = a;

borrow> state
Owners:
  b = "hello"

Moved:
  a (no longer owns a value)
```

After the move, `b` owns the value and `a` is marked as moved. Borrow also shows the equivalent Rust statement. Some names accepted by Borrow are Rust keywords; for those, it won't display an invalid Rust statement.

## Get started

You'll need [Rust and Cargo](https://www.rust-lang.org/tools/install) installed.

```bash
git clone https://github.com/c0ldstart/borrow.git
cd borrow
cargo run
```

Type `help` to see the commands.

## Guided lessons

Type `lesson` to see the available lessons, then choose one:

```text
lesson ownership
lesson moves
lesson shared
lesson mutable
```

Each lesson guides you through short exercises in a separate practice space, so your regular values stay safe. Type `state` to inspect the lesson's current state or `lesson stop` to leave early. Progress is kept for the current lesson session only.

## Interactive challenges

Put what you've learned into practice without being told the answer first:

```text
challenge ownership
challenge move
challenge shared
challenge mutable
```

Type `challenge` to see the list. Each challenge starts with its own practice space and checks your actions. Use `hint` for a clue, `state` to inspect your workspace, or `challenge stop` to leave early. Your regular workspace stays unchanged.

## Visualize references

<details>
<summary>See reference visualization</summary>

The `state` command groups references under their owner. For example:

```text
borrow> set message hello
borrow> borrow message first
borrow> borrow message second
borrow> state
Owners:
  message = "hello"
    - first (shared reference)
    - second (shared reference)
```

Mutable references appear under their owner too. The display is a diagnostic view, so it can show a value while a mutable reference is active.

</details>

## Action history

<details>
<summary>See action history</summary>

Type `history` to see successful changes in order:

```text
borrow> set message hello
borrow> borrow message reader
borrow> drop reader
borrow> move message next
borrow> history
Action history:
1. 'message' owns "hello".
2. 'reader' is a shared reference to 'message'.
3. Dropped 'reader'.
4. Moved ownership from 'message' to 'next'.
```

Failed commands and read-only commands aren't added to the timeline. Each workspace has its own in-memory history: lessons and challenges use separate histories, which are discarded when they end. History is not saved after Borrow exits.

</details>

## Commands

| Command | What it does |
| --- | --- |
| `set <name> <text>` | Create a named string value. |
| `move <owner> <new>` | Move a value to a new owner. |
| `borrow <owner> <ref>` | Create a shared reference. |
| `borrow_mut <owner> <ref>` | Create a mutable reference. |
| `write <ref> <text>` | Update a value through a mutable reference. |
| `show <name>` | Show the value owned or referenced by a name. |
| `drop <name>` | Remove a binding or end a reference. |
| `state` | Show all bindings and their status. |
| `history` | Show successful actions in the current workspace. |
| `lesson` | List the guided lessons. |
| `lesson <topic>` | Start a lesson: `ownership`, `moves`, `shared`, or `mutable`. |
| `lesson stop` | Leave the current lesson. |
| `challenge` | List the interactive challenges. |
| `challenge <topic>` | Start an ownership, move, shared, or mutable challenge. |
| `challenge stop` | Leave the current challenge. |
| `hint` | Get a clue during a challenge. |
| `help` | Show the command list. |
| `exit` | Leave Borrow. |

Names start with a letter or underscore and can contain letters, numbers, and underscores. Values are text; extra whitespace between words is normalized.

## Try mutable borrowing

<details>
<summary>See mutable borrowing</summary>

```text
borrow> set message hello
borrow> borrow_mut message edit
borrow> write edit hello Rust
borrow> show edit
edit refers to message: "hello Rust"
borrow> drop edit
borrow> show message
message owns "hello Rust"
```

While the mutable reference exists, Borrow blocks direct reads through the owner and conflicting references.

</details>

## How close is this to Rust?

Borrow is a **simplified teaching model**, not a Rust compiler or interpreter. It checks its rules while you enter commands; Rust's borrow checker works at compile time and handles scopes, lifetimes, and many other cases.

In Borrow, references stay active until you explicitly `drop` them. The `state` command is a diagnostic view, so it can display values even when a mutable reference exists.

## Project structure

- `src/main.rs` starts the terminal interface.
- `src/app.rs` routes commands and manages lesson sessions.
- `src/commands.rs` parses commands for the simulator.
- `src/lab.rs` models values, ownership, and references.
- `src/lessons.rs` contains the guided lessons.
- `src/challenges.rs` contains the interactive challenges.
- `src/terminal.rs` escapes control characters before output is printed.

## Run the tests

```bash
cargo test
```

## Contributing

Found a bug or have an idea? Open an issue or submit a pull request. See [Contributing Guide](CONTRIBUTING.md) to get started.

## Security

Found a security issue? Please see our [Security Policy](SECURITY.md) for reporting instructions.

## License

Licensed under the [MIT License](LICENSE.md), so you can use, modify, and share Borrow with attribution.


<hr>

<p align="left"><em>Thanks for checking out Borrow.</em></p>
