/// Escape terminal control characters while keeping intentional line breaks.
///
/// Application output may contain user-supplied text in error messages. Escape
/// controls at the final output boundary so those characters cannot be
/// interpreted as terminal instructions.
pub(crate) fn escape_controls(text: &str) -> String {
    let mut safe = String::with_capacity(text.len());

    for ch in text.chars() {
        if ch != '\n' && ch.is_control() {
            safe.extend(ch.escape_default());
        } else {
            safe.push(ch);
        }
    }

    safe
}

#[cfg(test)]
mod tests {
    use super::escape_controls;
    use crate::app::App;

    #[test]
    fn preserves_regular_text_and_line_breaks() {
        let text = "hello, Rust!\nSecond line: caf� ??";
        assert_eq!(escape_controls(text), text);
    }

    #[test]
    fn escapes_terminal_control_characters() {
        let safe = escape_controls("a\x1b[31m\r\t\x07\x7f\u{009b}b");
        assert_eq!(safe, "a\\u{1b}[31m\\r\\t\\u{7}\\u{7f}\\u{9b}b");
        assert!(!safe.chars().any(|ch| ch.is_control()));
    }

    #[test]
    fn escapes_control_characters_in_unknown_lesson_errors() {
        let mut app = App::default();
        let raw = app.run("lesson bad\x1b[31m");
        let displayed = escape_controls(&raw);

        assert!(displayed.contains("bad\\u{1b}[31m"));
        assert!(!displayed.contains('\x1b'));
    }

    #[test]
    fn escapes_control_characters_in_missing_name_errors() {
        let mut app = App::default();
        let raw = app.run("show missing\x1b[31m");
        let displayed = escape_controls(&raw);

        assert!(displayed.contains("missing\\u{1b}[31m"));
        assert!(!displayed.contains('\x1b'));
    }
}
