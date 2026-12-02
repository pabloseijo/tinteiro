//! Line-ending handling. The editor works with `\n` only; files keep the endings they had.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnding {
    Lf,
    Crlf,
}

impl LineEnding {
    /// The ending most of the lines use. A file with no line break counts as `Lf`.
    pub fn detect(text: &str) -> Self {
        let crlf = text.matches("\r\n").count();
        let lf = text.matches('\n').count() - crlf;
        if crlf > lf { Self::Crlf } else { Self::Lf }
    }

    /// Converts text that uses `\n` only (as the editor does) to this ending.
    pub fn apply(self, text: &str) -> String {
        match self {
            Self::Lf => text.to_owned(),
            Self::Crlf => text.replace('\n', "\r\n"),
        }
    }
}

/// Converts every `\r\n` to `\n`. A lone `\r` is kept: it is content, not a line break.
pub fn to_lf(text: &str) -> String {
    text.replace("\r\n", "\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_the_majority_ending() {
        assert_eq!(LineEnding::detect("a\r\nb\r\nc"), LineEnding::Crlf);
        assert_eq!(LineEnding::detect("a\nb\nc"), LineEnding::Lf);
        assert_eq!(LineEnding::detect("a\r\nb\nc\nd"), LineEnding::Lf);
        assert_eq!(LineEnding::detect("no break"), LineEnding::Lf);
        assert_eq!(LineEnding::detect(""), LineEnding::Lf);
    }

    #[test]
    fn a_crlf_file_round_trips_through_the_editor_form() {
        let on_disk = "one\r\ntwo\r\n";
        let in_editor = to_lf(on_disk);
        assert_eq!(in_editor, "one\ntwo\n");
        assert_eq!(LineEnding::detect(on_disk).apply(&in_editor), on_disk);
    }

    #[test]
    fn a_lone_carriage_return_is_not_a_line_break() {
        assert_eq!(to_lf("a\rb\r\nc"), "a\rb\nc");
    }
}
