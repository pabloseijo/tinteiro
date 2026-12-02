//! Project-relative paths. `RelPath` is the only path type that crosses the IPC boundary, so
//! "never touch anything outside the project folder" holds by construction.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};
use thiserror::Error;
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PathError {
    #[error("the path is empty")]
    Empty,
    #[error("absolute paths are not allowed")]
    Absolute,
    #[error("the path leaves the project folder")]
    EscapesRoot,
    #[error("`{0}` is not a valid file name on every platform")]
    InvalidComponent(String),
}

/// A normalised path relative to a project root: `/` separators, no `.` or `..` components,
/// and file names that are valid on Windows, macOS and Linux alike.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, TS)]
#[ts(export, type = "string")]
pub struct RelPath(String);

impl RelPath {
    /// Parses and normalises `input`. Backslashes count as separators, so a path typed on
    /// Windows and one typed on Unix end up identical.
    pub fn new(input: &str) -> Result<Self, PathError> {
        if input.is_empty() {
            return Err(PathError::Empty);
        }
        let unified = input.replace('\\', "/");
        if is_absolute(&unified) {
            return Err(PathError::Absolute);
        }

        let mut parts: Vec<&str> = Vec::new();
        for part in unified.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    if parts.pop().is_none() {
                        return Err(PathError::EscapesRoot);
                    }
                }
                other => {
                    validate_component(other)?;
                    parts.push(other);
                }
            }
        }
        if parts.is_empty() {
            return Err(PathError::Empty);
        }
        Ok(Self(parts.join("/")))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn components(&self) -> impl Iterator<Item = &str> {
        self.0.split('/')
    }

    pub fn file_name(&self) -> &str {
        self.0.rsplit('/').next().unwrap_or(&self.0)
    }

    /// The text after the last dot of the file name. A leading dot alone (`.gitignore`) is
    /// not an extension.
    pub fn extension(&self) -> Option<&str> {
        match self.file_name().rsplit_once('.') {
            Some((stem, extension)) if !stem.is_empty() => Some(extension),
            _ => None,
        }
    }

    pub fn parent(&self) -> Option<RelPath> {
        self.0
            .rsplit_once('/')
            .map(|(parent, _)| Self(parent.to_owned()))
    }

    pub fn join(&self, other: &str) -> Result<RelPath, PathError> {
        // Checked before concatenating: after the join, a leading `/` would look relative.
        if is_absolute(&other.replace('\\', "/")) {
            return Err(PathError::Absolute);
        }
        Self::new(&format!("{}/{}", self.0, other))
    }
}

impl fmt::Display for RelPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

// Written by hand because ts-rs cannot read serde's `try_from`/`into` attributes. The path is
// a plain string on the wire, and deserialising runs the same validation as `RelPath::new`.
impl Serialize for RelPath {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for RelPath {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::new(&text).map_err(de::Error::custom)
    }
}

/// Expects `\` already replaced by `/`.
fn is_absolute(path: &str) -> bool {
    path.starts_with('/') || has_drive_prefix(path)
}

fn has_drive_prefix(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

fn validate_component(component: &str) -> Result<(), PathError> {
    let invalid = || PathError::InvalidComponent(component.to_owned());

    let has_forbidden_char = component
        .chars()
        .any(|c| c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'));
    // Windows silently drops trailing dots and spaces, which would make two names collide.
    if has_forbidden_char || component.ends_with('.') || component.ends_with(' ') {
        return Err(invalid());
    }
    if is_reserved_device_name(component) {
        return Err(invalid());
    }
    Ok(())
}

/// Windows reserves these names with or without an extension (`NUL.txt` is still the device).
fn is_reserved_device_name(component: &str) -> bool {
    let stem = component.split('.').next().unwrap_or(component).trim_end();
    let upper = stem.to_ascii_uppercase();
    matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ["COM", "LPT"].iter().any(|prefix| {
            upper
                .strip_prefix(prefix)
                .is_some_and(|digit| matches!(digit.as_bytes(), [b'1'..=b'9']))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(input: &str) -> String {
        RelPath::new(input).unwrap().as_str().to_owned()
    }

    #[test]
    fn normalises_separators_dots_and_repeated_slashes() {
        assert_eq!(ok("a/b.tex"), "a/b.tex");
        assert_eq!(ok("./a//b.tex"), "a/b.tex");
        assert_eq!(ok("a\\b\\c.tex"), "a/b/c.tex");
    }

    #[test]
    fn resolves_parent_components_that_stay_inside() {
        assert_eq!(ok("a/../b.tex"), "b.tex");
        assert_eq!(ok("a/b/../../c.tex"), "c.tex");
    }

    #[test]
    fn rejects_paths_that_escape_the_root() {
        assert_eq!(RelPath::new("../x.tex"), Err(PathError::EscapesRoot));
        assert_eq!(RelPath::new("a/../../x.tex"), Err(PathError::EscapesRoot));
        assert_eq!(RelPath::new("..\\x.tex"), Err(PathError::EscapesRoot));
    }

    #[test]
    fn rejects_absolute_paths_of_every_style() {
        for input in [
            "/etc/passwd",
            "\\\\server\\share\\x.tex",
            "C:\\x.tex",
            "c:/x.tex",
            "C:x.tex",
        ] {
            assert_eq!(RelPath::new(input), Err(PathError::Absolute), "{input}");
        }
    }

    #[test]
    fn rejects_empty_results() {
        for input in ["", ".", "./", "a/.."] {
            assert_eq!(RelPath::new(input), Err(PathError::Empty), "{input}");
        }
    }

    #[test]
    fn rejects_windows_device_names_with_or_without_extension() {
        for input in [
            "CON",
            "nul.txt",
            "a/Aux.tex",
            "COM1",
            "lpt9.log",
            "con .txt",
        ] {
            assert!(
                matches!(RelPath::new(input), Err(PathError::InvalidComponent(_))),
                "{input}"
            );
        }
        assert!(RelPath::new("COM0.tex").is_ok());
        assert!(RelPath::new("console.tex").is_ok());
    }

    #[test]
    fn rejects_characters_and_endings_that_break_on_some_platform() {
        for input in [
            "a?.tex",
            "x/a:b.tex",
            "a|b",
            "a\u{0}b",
            "name.",
            "name ",
            "tab\t.tex",
        ] {
            assert!(
                matches!(RelPath::new(input), Err(PathError::InvalidComponent(_))),
                "{input:?}"
            );
        }
    }

    #[test]
    fn keeps_spaces_and_non_ascii_names() {
        assert_eq!(ok("1º Cuatri/Año.tex"), "1º Cuatri/Año.tex");
        assert_eq!(ok("Ñandú\\main.tex"), "Ñandú/main.tex");
    }

    #[test]
    fn exposes_name_extension_and_parent() {
        let path = RelPath::new("seccions/03-m1.tex").unwrap();
        assert_eq!(path.file_name(), "03-m1.tex");
        assert_eq!(path.extension(), Some("tex"));
        assert_eq!(path.parent(), Some(RelPath::new("seccions").unwrap()));
        assert_eq!(RelPath::new("main.tex").unwrap().parent(), None);
        assert_eq!(RelPath::new(".gitignore").unwrap().extension(), None);
        assert_eq!(
            RelPath::new("archive.tar.gz").unwrap().extension(),
            Some("gz")
        );
    }

    #[test]
    fn join_cannot_escape() {
        let base = RelPath::new("a").unwrap();
        assert_eq!(base.join("b.tex").unwrap().as_str(), "a/b.tex");
        assert_eq!(base.join("../../x").unwrap_err(), PathError::EscapesRoot);
    }

    #[test]
    fn join_rejects_absolute_paths_like_new_does() {
        let base = RelPath::new("a").unwrap();
        for other in ["/etc/passwd", "\\\\server\\share", "C:x.tex", "c:/x.tex"] {
            assert_eq!(base.join(other), Err(PathError::Absolute), "{other}");
        }
    }

    #[test]
    fn deserialisation_validates() {
        assert!(serde_json::from_str::<RelPath>("\"a/b.tex\"").is_ok());
        assert!(serde_json::from_str::<RelPath>("\"../b.tex\"").is_err());
    }
}
