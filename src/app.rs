use crate::{lab::Lab, lessons};

#[derive(Default)]
pub(crate) struct App {
    lab: Lab,
    lesson: Option<lessons::Lesson>,
}

impl App {
    pub(crate) fn run(&mut self, input: &str) -> String {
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
}
