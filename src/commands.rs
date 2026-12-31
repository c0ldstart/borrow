use crate::lab::Lab;

impl Lab {
    pub(crate) fn run(&mut self, line: &str) -> String {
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
            ("history", []) => Ok(self.history()),
            ("help", []) => Ok(HELP.into()),
            _ => Err("Unknown command or wrong arguments. Type 'help' for usage.".into()),
        };
        if matches!(
            op,
            "set" | "move" | "borrow" | "borrow_mut" | "write" | "drop"
        ) {
            if let Ok(message) = &result {
                // The first line describes the action; a move may also print Rust code.
                if let Some(description) = message.lines().next() {
                    self.record_action(description);
                }
            }
        }
        result.unwrap_or_else(|error| format!("Error: {error}"))
    }
}

const HELP: &str = "Commands:\n  set <name> <text>          Create an owned string\n  move <owner> <new>         Move a value\n  borrow <owner> <ref>       Create a shared reference\n  borrow_mut <owner> <ref>   Create a mutable reference\n  write <ref> <text>         Change a value through a mutable reference\n  show <name>                Read a value\n  drop <name>                Remove a binding or end a borrow\n  state                      Display all bindings\n  history                    Show successful actions\n  lesson                     Explore guided lessons\n  challenge                  Explore interactive challenges\n  hint                       Get a clue during a challenge\n  help                       Show commands\n  exit                       Quit";
