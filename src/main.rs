mod lessons;

use std::collections::BTreeMap;
use std::io::{self, BufRead, Write};

#[derive(Debug, PartialEq)]
enum Binding {
    Owner(String),
    Moved,
    Shared(String),
    Mutable(String),
}

#[derive(Default)]
struct Lab {
    bindings: BTreeMap<String, Binding>,
}

// Borrow allows some names that are Rust keywords. Avoid presenting those as valid Rust code.
fn is_rust_identifier(name: &str) -> bool {
    name != "_"
        && !matches!(
            name,
            "as" | "break"
                | "const"
                | "continue"
                | "crate"
                | "else"
                | "enum"
                | "extern"
                | "false"
                | "fn"
                | "for"
                | "if"
                | "impl"
                | "in"
                | "let"
                | "loop"
                | "match"
                | "mod"
                | "move"
                | "mut"
                | "pub"
                | "ref"
                | "return"
                | "self"
                | "Self"
                | "static"
                | "struct"
                | "super"
                | "trait"
                | "true"
                | "type"
                | "unsafe"
                | "use"
                | "where"
                | "while"
                | "async"
                | "await"
                | "dyn"
                | "abstract"
                | "become"
                | "box"
                | "do"
                | "final"
                | "macro"
                | "override"
                | "priv"
                | "typeof"
                | "unsized"
                | "virtual"
                | "yield"
                | "try"
                | "gen"
        )
}

impl Lab {
    fn new_name(&self, name: &str) -> Result<(), String> {
        let mut chars = name.chars();
        if !matches!(chars.next(), Some(c) if c.is_ascii_alphabetic() || c == '_')
            || !chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err("Names must start with a letter or underscore and contain only letters, numbers, or underscores.".into());
        }
        if self.bindings.contains_key(name) {
            return Err(format!("'{name}' already exists. Drop it first."));
        }
        Ok(())
    }

    fn owner(&self, name: &str) -> Result<&str, String> {
        match self.bindings.get(name) {
            Some(Binding::Owner(value)) => Ok(value),
            Some(Binding::Moved) => Err(format!("'{name}' was moved and no longer owns a value.")),
            Some(_) => Err(format!("'{name}' is a reference, not an owner.")),
            None => Err(format!("'{name}' does not exist.")),
        }
    }

    fn loans(&self, owner: &str) -> (usize, bool) {
        let mut shared = 0;
        let mut mutable = false;
        for binding in self.bindings.values() {
            match binding {
                Binding::Shared(target) if target == owner => shared += 1,
                Binding::Mutable(target) if target == owner => mutable = true,
                _ => {}
            }
        }
        (shared, mutable)
    }

    fn run(&mut self, line: &str) -> String {
        let mut words = line.split_whitespace();
        let Some(op) = words.next() else {
            return String::new();
        };
        let args: Vec<&str> = words.collect();
        let result = match (op, args.as_slice()) {
            ("set", [name, rest @ ..]) if !rest.is_empty() => self.set(name, &rest.join(" ")),
            ("move", [from, to]) => self.move_value(from, to),
            ("borrow", [owner, name]) => self.borrow(owner, name, false),
            ("borrow_mut", [owner, name]) => self.borrow(owner, name, true),
            ("write", [name, rest @ ..]) if !rest.is_empty() => self.write(name, &rest.join(" ")),
            ("drop", [name]) => self.drop_binding(name),
            ("show", [name]) => self.show(name),
            ("state", []) => Ok(self.state()),
            ("help", []) => Ok(HELP.into()),
            _ => Err("Unknown command or wrong arguments. Type 'help' for usage.".into()),
        };
        result.unwrap_or_else(|error| format!("Error: {error}"))
    }

    fn set(&mut self, name: &str, value: &str) -> Result<String, String> {
        self.new_name(name)?;
        self.bindings
            .insert(name.into(), Binding::Owner(value.into()));
        Ok(format!("'{name}' owns {value:?}."))
    }

    fn move_value(&mut self, from: &str, to: &str) -> Result<String, String> {
        self.new_name(to)?;
        self.owner(from)?;
        let references: Vec<(&str, &str)> = self
            .bindings
            .iter()
            .filter_map(|(name, binding)| match binding {
                Binding::Shared(owner) if owner == from => Some((name.as_str(), "shared")),
                Binding::Mutable(owner) if owner == from => Some((name.as_str(), "mutable")),
                _ => None,
            })
            .collect();
        if !references.is_empty() {
            let active = references
                .iter()
                .map(|(name, kind)| format!("'{name}' ({kind})"))
                .collect::<Vec<_>>()
                .join(", ");
            let steps = references
                .iter()
                .map(|(name, _)| format!("drop {name}"))
                .collect::<Vec<_>>()
                .join(", then ");
            return Err(format!(
                "Cannot move '{from}' while it is borrowed.\nActive references: {active}.\nReferences must end before the owner can move. Run {steps}, then try again."
            ));
        }
        let value = self.bindings.insert(from.into(), Binding::Moved).unwrap();
        self.bindings.insert(to.into(), value);
        let explanation = if is_rust_identifier(from) && is_rust_identifier(to) {
            format!("Rust equivalent: let {to} = {from};")
        } else {
            "Rust equivalent unavailable: use names that are valid Rust identifiers.".to_string()
        };
        Ok(format!(
            "Moved ownership from '{from}' to '{to}'.\n{explanation}"
        ))
    }

    fn borrow(&mut self, owner: &str, name: &str, mutable: bool) -> Result<String, String> {
        self.new_name(name)?;
        self.owner(owner)?;
        let (shared, exclusive) = self.loans(owner);
        if exclusive || (mutable && shared > 0) {
            return Err(format!(
                "Cannot borrow '{owner}' while conflicting references exist."
            ));
        }
        let binding = if mutable {
            Binding::Mutable(owner.into())
        } else {
            Binding::Shared(owner.into())
        };
        self.bindings.insert(name.into(), binding);
        Ok(format!(
            "'{name}' is a {} reference to '{owner}'.",
            if mutable { "mutable" } else { "shared" }
        ))
    }

    fn write(&mut self, name: &str, value: &str) -> Result<String, String> {
        let owner = match self.bindings.get(name) {
            Some(Binding::Mutable(owner)) => owner.clone(),
            Some(_) => return Err(format!("'{name}' is not a mutable reference.")),
            None => return Err(format!("'{name}' does not exist.")),
        };
        self.bindings
            .insert(owner.clone(), Binding::Owner(value.into()));
        Ok(format!("Updated '{owner}' through '{name}'."))
    }

    fn drop_binding(&mut self, name: &str) -> Result<String, String> {
        if !self.bindings.contains_key(name) {
            return Err(format!("'{name}' does not exist."));
        }
        if self.loans(name) != (0, false) {
            return Err(format!("Cannot drop '{name}' while it is borrowed."));
        }
        self.bindings.remove(name);
        Ok(format!("Dropped '{name}'."))
    }

    fn show(&self, name: &str) -> Result<String, String> {
        match self.bindings.get(name) {
            Some(Binding::Owner(value)) => {
                if self.loans(name).1 {
                    return Err(format!(
                        "Cannot read '{name}' directly while it is mutably borrowed."
                    ));
                }
                Ok(format!("{name} owns {value:?}"))
            }
            Some(Binding::Moved) => Err(format!("'{name}' was moved and no longer owns a value.")),
            Some(Binding::Shared(owner)) | Some(Binding::Mutable(owner)) => Ok(format!(
                "{name} refers to {owner}: {:?}",
                self.owner(owner)?
            )),
            None => Err(format!("'{name}' does not exist.")),
        }
    }

    fn state(&self) -> String {
        if self.bindings.is_empty() {
            return "No bindings yet. Try: set a hello".into();
        }

        let mut lines = Vec::new();
        let owners: Vec<_> = self
            .bindings
            .iter()
            .filter_map(|(name, binding)| {
                if let Binding::Owner(value) = binding {
                    Some((name, value))
                } else {
                    None
                }
            })
            .collect();

        if !owners.is_empty() {
            lines.push("Owners:".to_string());
            for (name, value) in owners {
                lines.push(format!("  {name} = {value:?}"));
                for (reference, binding) in &self.bindings {
                    let kind = match binding {
                        Binding::Shared(owner) if owner == name => "shared",
                        Binding::Mutable(owner) if owner == name => "mutable",
                        _ => continue,
                    };
                    lines.push(format!("    - {reference} ({kind} reference)"));
                }
            }
        }

        let moved: Vec<_> = self
            .bindings
            .iter()
            .filter_map(|(name, binding)| {
                if matches!(binding, Binding::Moved) {
                    Some(name)
                } else {
                    None
                }
            })
            .collect();
        if !moved.is_empty() {
            if !lines.is_empty() {
                lines.push(String::new());
            }
            lines.push("Moved:".to_string());
            for name in moved {
                lines.push(format!("  {name} (no longer owns a value)"));
            }
        }
        lines.join("\n")
    }
}

const HELP: &str = "Commands:\n  set <name> <text>          Create an owned string\n  move <owner> <new>         Move a value\n  borrow <owner> <ref>       Create a shared reference\n  borrow_mut <owner> <ref>   Create a mutable reference\n  write <ref> <text>         Change a value through a mutable reference\n  show <name>                Read a value\n  drop <name>                Remove a binding or end a borrow\n  state                      Display all bindings\n  lesson                     Explore guided lessons\n  help                       Show commands\n  exit                       Quit";

#[derive(Default)]
struct App {
    lab: Lab,
    lesson: Option<lessons::Lesson>,
}

impl App {
    fn run(&mut self, input: &str) -> String {
        let normalized = input.split_whitespace().collect::<Vec<_>>().join(" ");
        if normalized.is_empty() {
            return String::new();
        }
        if normalized == "lesson" {
            return lessons::GUIDE.into();
        }
        if normalized == "lesson stop" {
            return if self.lesson.take().is_some() {
                "Lesson stopped. Your regular practice space is unchanged.".into()
            } else {
                "No lesson is active. Type 'lesson' to see the list.".into()
            };
        }
        if let Some(topic) = normalized.strip_prefix("lesson ") {
            if self.lesson.is_some() {
                return "A lesson is already active. Type 'lesson stop' before starting another."
                    .into();
            }
            return match lessons::Lesson::start(topic) {
                Some(lesson) => {
                    let greeting = lesson.greeting();
                    self.lesson = Some(lesson);
                    greeting
                }
                None => format!("Unknown lesson '{topic}'. Type 'lesson' to see the list."),
            };
        }
        if let Some(lesson) = &mut self.lesson {
            if normalized == "state" {
                return lesson.state();
            }
            let (output, finished) = lesson.run(&normalized);
            if finished {
                self.lesson = None;
            }
            return output;
        }
        self.lab.run(input)
    }
}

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
            println!("{output}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lesson_practice_preserves_regular_state_and_can_be_stopped() {
        let mut app = App::default();
        app.run("set saved hello");
        assert!(app.run("lesson ownership").contains("Step 1/2"));
        app.run("set book rust");
        assert!(app.run("state").contains("book"));
        assert!(app.run("lesson stop").contains("stopped"));
        assert_eq!(app.run("show saved"), "saved owns \"hello\"");
        assert!(app.run("show book").contains("does not exist"));
    }

    #[test]
    fn completed_lesson_returns_to_the_regular_lab() {
        let mut app = App::default();
        app.run("set saved hello");
        app.run("lesson ownership");
        app.run("set book rust");
        assert!(app.run("show book").contains("Lesson complete"));
        assert_eq!(app.run("show saved"), "saved owns \"hello\"");
    }

    #[test]
    fn state_groups_multiple_references_with_their_owner() {
        let mut lab = Lab::default();
        lab.run("set a hello");
        lab.run("set other world");
        lab.run("borrow a first");
        lab.run("borrow a second");
        lab.run("borrow_mut other edit");
        assert_eq!(
            lab.run("state"),
            "Owners:\n  a = \"hello\"\n    - first (shared reference)\n    - second (shared reference)\n  other = \"world\"\n    - edit (mutable reference)"
        );
    }

    #[test]
    fn state_displays_moved_bindings_and_current_owners() {
        let mut lab = Lab::default();
        lab.run("set a hello");
        lab.run("move a b");
        assert_eq!(
            lab.run("state"),
            "Owners:\n  b = \"hello\"\n\nMoved:\n  a (no longer owns a value)"
        );
    }

    #[test]
    fn empty_state_suggests_a_starting_command() {
        assert_eq!(Lab::default().state(), "No bindings yet. Try: set a hello");
    }

    #[test]
    fn moves_disable_old_owner() {
        let mut lab = Lab::default();
        lab.run("set a hello");
        lab.run("move a b");
        assert!(lab.run("show a").contains("was moved"));
        assert_eq!(lab.run("show b"), "b owns \"hello\"");
    }
    #[test]
    fn loans_block_conflicts_and_end_when_dropped() {
        let mut lab = Lab::default();
        lab.run("set a hello");
        lab.run("borrow a r");
        assert!(lab.run("move a b").starts_with("Error:"));
        assert!(lab.run("borrow_mut a m").starts_with("Error:"));
        lab.run("drop r");
        lab.run("borrow_mut a m");
        assert!(lab.run("show a").starts_with("Error:"));
        lab.run("write m updated");
        assert!(lab.run("show m").contains("updated"));
        lab.run("drop m");
        assert!(lab.run("show a").contains("updated"));
    }
    #[test]
    fn move_error_names_every_shared_reference_and_explains_how_to_continue() {
        let mut lab = Lab::default();
        lab.run("set a hello");
        lab.run("borrow a first");
        lab.run("borrow a second");
        let error = lab.run("move a b");
        assert!(error.contains("'first' (shared), 'second' (shared)"));
        assert!(error.contains("drop first, then drop second"));
        lab.run("drop first");
        assert!(lab.run("move a b").contains("'second' (shared)"));
        lab.run("drop second");
        assert_eq!(
            lab.run("move a b"),
            "Moved ownership from 'a' to 'b'.\nRust equivalent: let b = a;"
        );
    }

    #[test]
    fn successful_move_explains_rust_code_and_preserves_ownership() {
        let mut lab = Lab::default();
        lab.run("set message hello");
        assert_eq!(
            lab.run("move message greeting"),
            "Moved ownership from 'message' to 'greeting'.\nRust equivalent: let greeting = message;"
        );
        assert!(lab.run("show message").contains("was moved"));
        assert_eq!(lab.run("show greeting"), "greeting owns \"hello\"");
    }

    #[test]
    fn keyword_names_do_not_produce_invalid_rust_code() {
        let mut lab = Lab::default();
        lab.run("set type hello");
        let output = lab.run("move type result");
        assert!(output.contains("Rust equivalent unavailable"));
        assert!(!output.contains("let result = type;"));
    }

    #[test]
    fn move_error_identifies_mutable_reference() {
        let mut lab = Lab::default();
        lab.run("set a hello");
        lab.run("borrow_mut a editor");
        let error = lab.run("move a b");
        assert!(error.contains("'editor' (mutable)"));
        assert!(error.contains("drop editor"));
        assert_eq!(lab.run("show editor"), "editor refers to a: \"hello\"");
    }

    #[test]
    fn failed_move_preserves_both_values() {
        let mut lab = Lab::default();
        lab.run("set a one");
        lab.run("set b two");
        assert!(lab.run("move a b").starts_with("Error:"));
        assert!(lab.run("show a").contains("one"));
        assert!(lab.run("show b").contains("two"));
    }
}
