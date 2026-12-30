use crate::lab::Lab;

pub(crate) const GUIDE: &str = "Interactive challenges:\n  challenge ownership  Create an owned value\n  challenge move       Transfer ownership\n  challenge shared     Create a shared reference\n  challenge mutable    Update through a mutable reference\n  challenge stop       Leave the current challenge\nUse 'hint' for a clue and 'state' to inspect your practice space.";

#[derive(Clone, Copy)]
enum Goal {
    Ownership,
    Move,
    Shared,
    Mutable,
}

pub(crate) struct Challenge {
    goal: Goal,
    lab: Lab,
}

impl Challenge {
    pub(crate) fn start(topic: &str) -> Option<Self> {
        let goal = match topic {
            "ownership" => Goal::Ownership,
            "move" => Goal::Move,
            "shared" => Goal::Shared,
            "mutable" => Goal::Mutable,
            _ => return None,
        };
        let mut lab = Lab::default();
        match goal {
            Goal::Move | Goal::Shared => {
                lab.set("a", "hello").expect("fixed challenge setup");
            }
            Goal::Mutable => {
                lab.set("message", "hello").expect("fixed challenge setup");
            }
            Goal::Ownership => {}
        }
        Some(Self { goal, lab })
    }

    pub(crate) fn greeting(&self) -> String {
        let goal = match self.goal {
            Goal::Ownership => "Create an owned value named 'book' containing 'rust'.",
            Goal::Move => "Move the value from owner 'a' to a new owner named 'b'.",
            Goal::Shared => "Create a shared reference to owner 'a'. Choose any reference name.",
            Goal::Mutable => "Use a mutable reference to change 'message' to 'hello Rust'. Choose any reference name.",
        };
        format!(
            "Challenge: {goal}\n\n{}\n\nType 'hint' for a clue or 'challenge stop' to leave. Your regular workspace stays unchanged.",
            self.lab.state()
        )
    }

    pub(crate) fn hint(&self) -> &'static str {
        match self.goal {
            Goal::Ownership => "Hint: Which command creates a named value? See 'help' if you need the command list.",
            Goal::Move => "Hint: Transfer ownership from the current owner to a new name.",
            Goal::Shared => "Hint: Use the command for a shared borrow and choose a new name for the reference.",
            Goal::Mutable => "Hint: First create an exclusive reference. Then change the value through that reference.",
        }
    }

    pub(crate) fn run(&mut self, input: &str) -> (String, bool) {
        let words: Vec<&str> = input.split_whitespace().collect();
        let output = self.lab.run(input);

        if output.starts_with("Error:") {
            return (output, false);
        }

        let completed = match self.goal {
            Goal::Ownership => self.lab.owns_value("book", "rust"),
            Goal::Move => self.lab.was_moved("a") && self.lab.owns_value("b", "hello"),
            Goal::Shared => self.lab.has_shared_reference("a"),
            Goal::Mutable => {
                matches!(words.as_slice(), ["write", name, ..] if self.lab.is_mutable_reference_to(name, "message"))
                    && self.lab.owns_value("message", "hello Rust")
            }
        };
        if completed {
            (
                format!("{output}\n\nChallenge complete! Your regular workspace is unchanged. Type 'challenge' to choose another."),
                true,
            )
        } else {
            (output, false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ownership_challenge_checks_the_actual_value() {
        let mut challenge = Challenge::start("ownership").unwrap();
        assert!(!challenge.run("set book wrong").1);
        assert!(!challenge.run("drop book").1);
        assert!(challenge.run("set book rust").1);
    }

    #[test]
    fn move_challenge_checks_both_owners() {
        let mut challenge = Challenge::start("move").unwrap();
        assert!(!challenge.run("set b hello").1);
        assert!(!challenge.run("drop b").1);
        assert!(challenge.run("move a b").1);
    }

    #[test]
    fn shared_challenge_accepts_any_reference_name() {
        for name in ["reader", "other"] {
            let mut challenge = Challenge::start("shared").unwrap();
            assert!(challenge.run(&format!("borrow a {name}")).1);
        }
    }

    #[test]
    fn mutable_challenge_requires_a_write_through_the_reference() {
        let mut challenge = Challenge::start("mutable").unwrap();
        assert!(!challenge.run("borrow_mut message editor").1);
        assert!(!challenge.run("write editor wrong").1);
        assert!(challenge.run("write editor hello Rust").1);
    }

    #[test]
    fn mutable_challenge_does_not_accept_replacing_the_owner() {
        let mut challenge = Challenge::start("mutable").unwrap();
        assert!(!challenge.run("drop message").1);
        assert!(!challenge.run("set message hello Rust").1);
        assert!(!challenge.run("borrow_mut message editor").1);
        assert!(challenge.run("write editor hello Rust").1);
    }

    #[test]
    fn errors_do_not_complete_a_challenge() {
        let mut challenge = Challenge::start("shared").unwrap();
        let (output, complete) = challenge.run("borrow missing reader");
        assert!(output.starts_with("Error:"));
        assert!(!complete);
    }

    #[test]
    fn unknown_challenge_is_not_started() {
        assert!(Challenge::start("unknown").is_none());
    }
}
