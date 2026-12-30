# Contributing to Borrow

Thanks for helping make Rust ownership easier to learn! Bug fixes, documentation improvements, and ideas are welcome.

## Get started

1. Fork the repository on GitHub and clone your fork:

   ```bash
   git clone https://github.com/YOUR-USERNAME/borrow.git
   cd borrow
   ```

2. Create a branch for your change:

   ```bash
   git switch -c your-branch-name
   ```

3. Make your changes. The Rust code and its tests are in `src/`. See the project structure in the README for a guide to the modules.

You'll need [Rust and Cargo](https://www.rust-lang.org/tools/install) installed. Run the program with `cargo run`.

## Check your changes

Before opening a pull request, format the code and run the tests:

```bash
cargo fmt
cargo test
```

GitHub Actions also checks formatting and runs the tests for pull requests and pushes to `main`. To check formatting without changing files, run `cargo fmt --all -- --check`.

For changes to commands or ownership rules, add or update tests where useful. Update the README if the way people use Borrow changes.

Borrow is a simplified teaching model, so describe any differences from real Rust behavior clearly.

## Open a pull request

Push your branch to your fork, then open a pull request against `c0ldstart/borrow`. Describe what you changed, why you changed it, and how you tested it.

For bugs, include the steps to reproduce the problem and what you expected to happen. For larger ideas, consider opening an issue first so we can discuss them.
