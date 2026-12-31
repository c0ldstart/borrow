use crate::{challenges, lab::Lab, lessons};

#[derive(Default)]
pub(crate) struct App {
    lab: Lab,
    lesson: Option<lessons::Lesson>,
    challenge: Option<challenges::Challenge>,
}

impl App {
    pub(crate) fn run(&mut self, input: &str) -> String {
        let normalized = input.split_whitespace().collect::<Vec<_>>().join(" ");
        if normalized.is_empty() {
            return String::new();
        }
        if normalized == "challenge" {
            return challenges::GUIDE.into();
        }
        if normalized == "challenge stop" {
            return if self.challenge.take().is_some() {
                "Challenge stopped. Your regular workspace is unchanged.".into()
            } else {
                "No challenge is active. Type 'challenge' to see the list.".into()
            };
        }
        if let Some(topic) = normalized.strip_prefix("challenge ") {
            if self.challenge.is_some() {
                return "A challenge is already active. Type 'challenge stop' before starting another.".into();
            }
            if self.lesson.is_some() {
                return "A lesson is active. Type 'lesson stop' before starting a challenge."
                    .into();
            }
            return match challenges::Challenge::start(topic) {
                Some(challenge) => {
                    let greeting = challenge.greeting();
                    self.challenge = Some(challenge);
                    greeting
                }
                None => format!("Unknown challenge '{topic}'. Type 'challenge' to see the list."),
            };
        }
        if normalized == "hint" {
            return match &self.challenge {
                Some(challenge) => challenge.hint().into(),
                None => "No challenge is active. Type 'challenge' to see the list.".into(),
            };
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
            if self.challenge.is_some() {
                return "A challenge is active. Type 'challenge stop' before starting a lesson."
                    .into();
            }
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
        if let Some(challenge) = &mut self.challenge {
            let (output, finished) = challenge.run(input);
            if finished {
                self.challenge = None;
            }
            return output;
        }
        if let Some(lesson) = &mut self.lesson {
            if normalized == "state" {
                return lesson.state();
            }
            if normalized == "history" {
                return lesson.history();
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
    fn history_follows_the_active_workspace_without_advancing_lessons() {
        let mut app = App::default();
        app.run("set personal value");
        app.run("lesson ownership");
        assert_eq!(app.run("history"), "No actions yet.");
        app.run("set book rust");
        assert!(app.run("history").contains("'book' owns"));
        assert!(app.run("show book").contains("Lesson complete"));
        assert!(app.run("history").contains("'personal' owns"));
        assert!(!app.run("history").contains("'book' owns"));

        app.run("challenge mutable");
        assert_eq!(app.run("history"), "No actions yet.");
        app.run("borrow_mut message editor");
        assert!(app.run("history").contains("'editor'"));
        app.run("challenge stop");
        assert!(app.run("history").contains("'personal' owns"));
        assert!(!app.run("history").contains("'editor'"));
    }

    #[test]
    fn challenge_is_isolated_from_regular_workspace() {
        let mut app = App::default();
        app.run("set a personal");
        assert!(app.run("challenge shared").contains("Challenge:"));
        assert!(app.run("state").contains("hello"));
        assert!(app.run("hint").contains("shared"));
        assert!(app.run("borrow a reader").contains("Challenge complete"));
        assert_eq!(app.run("show a"), "a owns \"personal\"");
        assert!(app.run("show reader").contains("does not exist"));
    }

    #[test]
    fn challenge_and_lesson_cannot_replace_each_other() {
        let mut app = App::default();
        app.run("challenge move");
        assert!(app.run("lesson ownership").contains("challenge is active"));
        assert!(app.run("challenge stop").contains("stopped"));
        app.run("lesson ownership");
        assert!(app.run("challenge move").contains("lesson is active"));
        assert!(app.run("lesson stop").contains("stopped"));
    }

    #[test]
    fn challenge_errors_and_unknown_topics_are_handled() {
        let mut app = App::default();
        assert!(app.run("challenge nope").contains("Unknown challenge"));
        assert!(app.run("hint").contains("No challenge"));
        app.run("challenge shared");
        assert!(app.run("borrow missing x").starts_with("Error:"));
        assert!(app.run("borrow a x").contains("Challenge complete"));
    }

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
