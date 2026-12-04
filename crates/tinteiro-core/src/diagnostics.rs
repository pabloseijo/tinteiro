//! Compiler messages turned into data. Tectonic prints one message per stderr line, so parsing
//! is stateless: one line in, at most one diagnostic out.

use std::path::Path;

use serde::Serialize;
use ts_rs::TS;

use crate::paths::RelPath;
use crate::scan::{TokenKind, scan};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Diagnostic {
    pub severity: Severity,
    pub file: Option<RelPath>,
    pub line: Option<u32>,
    pub message: String,
    pub excerpt: Option<String>,
}

/// Lines Tectonic prints after the real error, which only repeat it.
const NOISE: [&str; 3] = [
    "something bad happened",
    "the XeTeX engine had an unrecoverable error",
    "halted on potentially-recoverable error",
];

/// Parses `error: main.tex:4: Undefined control sequence` and the `warning:` form. Messages
/// without a `file:line` prefix keep only the text.
pub fn parse_tectonic_line(line: &str) -> Option<Diagnostic> {
    let line = line.trim_end();
    let (severity, rest) = match line.strip_prefix("error: ") {
        Some(rest) => (Severity::Error, rest),
        None => match line.strip_prefix("warning: ") {
            Some(rest) => (Severity::Warning, rest),
            None => (Severity::Info, line.strip_prefix("note: ")?),
        },
    };
    if NOISE.iter().any(|noise| rest.starts_with(noise)) {
        return None;
    }
    if let Some((file, line, message)) = split_location(rest) {
        let file = RelPath::new(&file.replace('\\', "/")).ok();
        if file.is_some() {
            return Some(Diagnostic {
                severity,
                file,
                line: Some(line),
                message: message.to_owned(),
                excerpt: None,
            });
        }
    }
    Some(Diagnostic {
        severity,
        file: None,
        line: None,
        message: rest.to_owned(),
        excerpt: None,
    })
}

/// TeX output with `-file-line-error`, as emitted through latexmk.
pub fn parse_tex_line(line: &str, root: &Path) -> Option<Diagnostic> {
    let line = line.trim();
    let diagnostic = |severity, file, line, message: &str| Diagnostic {
        severity,
        file,
        line,
        message: message.to_owned(),
        excerpt: None,
    };
    if let Some((path, line, message)) = split_location(line) {
        let name = Path::new(path);
        let relative = if name.is_absolute() {
            name.strip_prefix(root).ok()
        } else {
            Some(name)
        };
        let file = relative
            .and_then(Path::to_str)
            .and_then(|path| RelPath::new(path).ok());
        return Some(diagnostic(
            Severity::Error,
            file.clone(),
            file.map(|_| line),
            message,
        ));
    }
    if let Some(message) = line.strip_prefix("! ") {
        if !message.starts_with("==>") {
            return Some(diagnostic(Severity::Error, None, None, message));
        }
    } else if line.starts_with("LaTeX Warning:") || line.starts_with("LaTeX Font Warning:") {
        return Some(diagnostic(Severity::Warning, None, None, line));
    }
    if (line.starts_with("Package ") || line.starts_with("Class ")) && line.contains(" Warning:")
        || line.starts_with("Overfull ")
        || line.starts_with("Underfull ")
    {
        return Some(diagnostic(Severity::Warning, None, None, line));
    }
    None
}

/// Extracts the opening line identified by LaTeX in an environment mismatch.
pub fn environment_origin(message: &str) -> Option<(&str, u32)> {
    let details = message.strip_prefix(r"LaTeX Error: \begin{")?;
    let (environment, tail) = details.split_once("} on input line ")?;
    let (line, _) = tail.split_once(r" ended by \end{")?;
    Some((environment, line.parse().ok()?))
}

/// Checks whether this file contains the specified opening with no matching closing command.
pub fn has_unclosed_environment(source: &str, environment: &str, line: u32) -> bool {
    let mut depth = 0;
    for token in scan(source) {
        match token.kind {
            TokenKind::Begin(name) if name == environment && (token.line == line || depth > 0) => {
                depth += 1;
            }
            TokenKind::End(name) if name == environment && depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth > 0
}

/// Splits `path:12: text`. A Windows drive colon (`C:\x.tex:3: text`) is not a separator.
fn split_location(text: &str) -> Option<(&str, u32, &str)> {
    let start = if text.as_bytes().get(1) == Some(&b':') {
        2
    } else {
        0
    };
    let colon = start + text[start..].find(':')?;
    let (file, rest) = (&text[..colon], &text[colon + 1..]);
    let digits = rest.find(|c: char| !c.is_ascii_digit())?;
    let line = rest[..digits].parse().ok()?;
    let message = rest[digits..].strip_prefix(": ")?;
    Some((file, line, message))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_an_error_with_its_location() {
        let found = parse_tectonic_line("error: main.tex:4: Undefined control sequence").unwrap();
        assert_eq!(found.severity, Severity::Error);
        assert_eq!(found.file, Some(RelPath::new("main.tex").unwrap()));
        assert_eq!(found.line, Some(4));
        assert_eq!(found.message, "Undefined control sequence");
    }

    #[test]
    fn reads_a_warning_in_a_subfolder() {
        let found = parse_tectonic_line("warning: chapters\\one.tex:12: Overfull \\hbox").unwrap();
        assert_eq!(found.severity, Severity::Warning);
        assert_eq!(found.file, Some(RelPath::new("chapters/one.tex").unwrap()));
        assert_eq!(found.line, Some(12));
    }

    #[test]
    fn keeps_only_the_text_without_a_location() {
        let found = parse_tectonic_line("error: no input file given").unwrap();
        assert_eq!((found.file, found.line), (None, None));
        assert_eq!(found.message, "no input file given");
    }

    #[test]
    fn an_absolute_path_is_not_a_project_file() {
        let found = parse_tectonic_line("error: C:\\other\\x.tex:3: Bad").unwrap();
        assert_eq!(found.file, None);
        assert_eq!(found.line, None);
    }

    #[test]
    fn parses_engine_notes_as_info() {
        let found = parse_tectonic_line("note: Running TeX ...").unwrap();
        assert_eq!(found.severity, Severity::Info);
        assert_eq!(found.message, "Running TeX ...");
    }

    #[test]
    fn ignores_noise_and_log_text() {
        for line in [
            "error: something bad happened inside XeTeX; its output follows:",
            "error: the XeTeX engine had an unrecoverable error",
            "! Undefined control sequence.",
            "",
        ] {
            assert_eq!(parse_tectonic_line(line), None, "{line:?}");
        }
    }
}
