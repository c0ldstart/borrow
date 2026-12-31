use crate::lab::Lab;

struct Step {
    prompt: &'static str,
    command: &'static str,
    explanation: &'static str,
    expected_error: bool,
}

struct Definition {
    title: &'static str,
    intro: &'static str,
    steps: &'static [Step],
}

const OWNERSHIP: &[Step] = &[
    Step {
        prompt: "Create a value named book.",
        command: "set book rust",
        explanation: "book owns the string. Its owner is responsible for the value.",
        expected_error: false,
    },
    Step {
        prompt: "Inspect its value.",
        command: "show book",
        explanation: "Reading the value does not transfer ownership.",
        expected_error: false,
    },
];
const MOVES: &[Step] = &[
    Step {
        prompt: "Create a value owned by a.",
        command: "set a hello",
        explanation: "a owns the string.",
        expected_error: false,
    },
    Step {
        prompt: "Move it from a to b.",
        command: "move a b",
        explanation:
            "Ownership moved to b. The original binding can no longer be used for this value.",
        expected_error: false,
    },
    Step {
        prompt: "Try to read the old owner.",
        command: "show a",
        explanation: "This error is expected: a was moved.",
        expected_error: true,
    },
    Step {
        prompt: "Read the new owner.",
        command: "show b",
        explanation: "b now owns the value.",
        expected_error: false,
    },
];
const SHARED: &[Step] = &[
    Step {
        prompt: "Create a value owned by a.",
        command: "set a hello",
        explanation: "a owns the string.",
        expected_error: false,
    },
    Step {
        prompt: "Create a shared reference r.",
        command: "borrow a r",
        explanation: "A shared reference can read a value without taking ownership.",
        expected_error: false,
    },
    Step {
        prompt: "Read through r.",
        command: "show r",
        explanation: "The reference reads the owner's value.",
        expected_error: false,
    },
    Step {
        prompt: "Try moving a while r is active.",
        command: "move a b",
        explanation: "This error is expected: Borrow keeps r active until you drop it.",
        expected_error: true,
    },
    Step {
        prompt: "End the reference.",
        command: "drop r",
        explanation: "The simulated shared borrow has ended.",
        expected_error: false,
    },
    Step {
        prompt: "Now move the value.",
        command: "move a b",
        explanation: "With no active reference in this model, the move succeeds.",
        expected_error: false,
    },
];
const MUTABLE: &[Step] = &[
    Step {
        prompt: "Create a value named message.",
        command: "set message hello",
        explanation: "message owns the string.",
        expected_error: false,
    },
    Step {
        prompt: "Create a mutable reference named edit.",
        command: "borrow_mut message edit",
        explanation:
            "A mutable reference permits changes and requires exclusive access while active.",
        expected_error: false,
    },
    Step {
        prompt: "Change the value through edit.",
        command: "write edit hello Rust",
        explanation: "The owner's value was updated through the mutable reference.",
        expected_error: false,
    },
    Step {
        prompt: "Read through edit.",
        command: "show edit",
        explanation: "The reference sees the updated value.",
        expected_error: false,
    },
    Step {
        prompt: "End the mutable reference.",
        command: "drop edit",
        explanation: "The simulated mutable borrow has ended.",
        expected_error: false,
    },
    Step {
        prompt: "Read the owner again.",
        command: "show message",
        explanation: "The owner can be read directly again.",
        expected_error: false,
    },
];

fn definition(topic: &str) -> Option<Definition> {
    match topic {
        "ownership" => Some(Definition {
            title: "Ownership",
            intro: "A value has an owner. Let's create and inspect one.",
            steps: OWNERSHIP,
        }),
        "moves" => Some(Definition {
            title: "Moves",
            intro: "A move transfers ownership of a string to another binding.",
            steps: MOVES,
        }),
        "shared" => Some(Definition {
            title: "Shared borrows",
            intro: "Shared references let you read a value without owning it.",
            steps: SHARED,
        }),
        "mutable" => Some(Definition {
            title: "Mutable borrows",
            intro: "A mutable reference lets you change a value with exclusive access.",
            steps: MUTABLE,
        }),
        _ => None,
    }
}

pub(crate) const GUIDE: &str = "Guided lessons:\n  lesson ownership  Learn about owners\n  lesson moves      Transfer ownership\n  lesson shared     Practice shared references\n  lesson mutable    Practice mutable references\n  lesson stop       Leave the current lesson\nLessons use a separate practice space. Your regular state is preserved.";

pub(crate) struct Lesson {
    definition: Definition,
    step: usize,
    lab: Lab,
}

impl Lesson {
    pub(crate) fn start(topic: &str) -> Option<Self> {
        Some(Self {
            definition: definition(topic)?,
            step: 0,
            lab: Lab::default(),
        })
    }

    pub(crate) fn greeting(&self) -> String {
        format!("Lesson: {}\n{}\nEach lesson uses a separate practice space. Type 'lesson stop' to leave.\n{}", self.definition.title, self.definition.intro, self.prompt())
    }

    fn prompt(&self) -> String {
        let step = &self.definition.steps[self.step];
        format!(
            "Step {}/{}: {}\nTry: {}",
            self.step + 1,
            self.definition.steps.len(),
            step.prompt,
            step.command
        )
    }

    pub(crate) fn state(&self) -> String {
        self.lab.state()
    }

    pub(crate) fn history(&self) -> String {
        self.lab.history()
    }

    // Returns the explanation and whether the lesson has finished.
    pub(crate) fn run(&mut self, input: &str) -> (String, bool) {
        let normalized = input.split_whitespace().collect::<Vec<_>>().join(" ");
        let step = &self.definition.steps[self.step];
        if normalized != step.command {
            return (
                format!("Not quite. {}\nTry: {}", step.prompt, step.command),
                false,
            );
        }
        let output = self.lab.run(&normalized);
        if output.starts_with("Error:") != step.expected_error {
            return (format!("The exercise could not continue:\n{output}\nType 'lesson stop' and restart the lesson."), false);
        }
        let explanation = step.explanation;
        self.step += 1;
        if self.step == self.definition.steps.len() {
            (format!("{output}\n{explanation}\nLesson complete! Your regular practice space is unchanged. Type 'lesson' to choose another."), true)
        } else {
            (format!("{output}\n{explanation}\n{}", self.prompt()), false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_lessons_run_to_completion() {
        for topic in ["ownership", "moves", "shared", "mutable"] {
            let mut lesson = Lesson::start(topic).unwrap();
            for index in 0..lesson.definition.steps.len() {
                let command = lesson.definition.steps[index].command;
                let (output, done) = lesson.run(command);
                assert!(!output.contains("could not continue"), "{topic}: {output}");
                assert_eq!(done, index + 1 == lesson.definition.steps.len());
            }
        }
    }

    #[test]
    fn wrong_answer_does_not_change_state_or_advance() {
        let mut lesson = Lesson::start("ownership").unwrap();
        let (output, done) = lesson.run("set wrong value");
        assert!(!done);
        assert!(output.contains("Try: set book rust"));
        assert_eq!(lesson.step, 0);
        assert_eq!(lesson.lab.state(), "No bindings yet. Try: set a hello");
    }
}
