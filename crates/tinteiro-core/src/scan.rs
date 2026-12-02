//! A small LaTeX lexer shared by every analysis. It only decides what is a comment, a command,
//! an environment marker, a brace or verbatim text, so all analyses agree on those boundaries.
//! The tokens cover the whole source: each byte belongs to exactly one token.

/// Environments whose body is plain text and must not be scanned for commands.
const VERBATIM_ENVIRONMENTS: &[&str] = &[
    "verbatim",
    "verbatim*",
    "Verbatim",
    "lstlisting",
    "minted",
    "comment",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind<'a> {
    /// `\name` or a control symbol such as `\%`; the payload is the name without the backslash.
    Command(&'a str),
    /// `\begin{name}`
    Begin(&'a str),
    /// `\end{name}`
    End(&'a str),
    BraceOpen,
    BraceClose,
    /// From `%` to the end of the line, newline excluded.
    Comment,
    /// `$` or `$$`
    MathShift,
    /// The body of a verbatim environment, or a whole `\verb|...|`.
    Verbatim,
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token<'a> {
    pub kind: TokenKind<'a>,
    /// Byte offsets into the source, `start` inclusive and `end` exclusive.
    pub start: usize,
    pub end: usize,
    /// 1-based line of `start`.
    pub line: u32,
}

pub fn scan(source: &str) -> Vec<Token<'_>> {
    let mut lexer = Lexer {
        source,
        bytes: source.as_bytes(),
        tokens: Vec::new(),
        line: 1,
        counted: 0,
    };
    lexer.run();
    lexer.tokens
}

struct Lexer<'a> {
    source: &'a str,
    bytes: &'a [u8],
    tokens: Vec<Token<'a>>,
    line: u32,
    /// Offset up to which newlines have been added to `line`.
    counted: usize,
}

impl<'a> Lexer<'a> {
    fn run(&mut self) {
        let mut pos = 0;
        while pos < self.bytes.len() {
            pos = match self.bytes[pos] {
                b'\\' => self.command(pos),
                b'%' => {
                    let end = self.line_end(pos);
                    self.push(TokenKind::Comment, pos, end)
                }
                b'{' => self.push(TokenKind::BraceOpen, pos, pos + 1),
                b'}' => self.push(TokenKind::BraceClose, pos, pos + 1),
                b'$' => {
                    let width = if self.bytes.get(pos + 1) == Some(&b'$') {
                        2
                    } else {
                        1
                    };
                    self.push(TokenKind::MathShift, pos, pos + width)
                }
                _ => {
                    let end = self.text_end(pos);
                    self.push(TokenKind::Text, pos, end)
                }
            };
        }
    }

    fn push(&mut self, kind: TokenKind<'a>, start: usize, end: usize) -> usize {
        let newlines = self.bytes[self.counted..start]
            .iter()
            .filter(|&&b| b == b'\n')
            .count();
        self.line += newlines as u32;
        self.counted = start;
        self.tokens.push(Token {
            kind,
            start,
            end,
            line: self.line,
        });
        end
    }

    fn line_end(&self, from: usize) -> usize {
        self.bytes[from..]
            .iter()
            .position(|&b| b == b'\n')
            .map_or(self.bytes.len(), |i| from + i)
    }

    fn text_end(&self, from: usize) -> usize {
        let special = |b: &u8| matches!(b, b'\\' | b'%' | b'{' | b'}' | b'$');
        self.bytes[from..]
            .iter()
            .position(special)
            .map_or(self.bytes.len(), |i| from + i)
    }

    /// Lexes the token that starts with the backslash at `pos` and returns where it ends.
    fn command(&mut self, pos: usize) -> usize {
        let name_start = pos + 1;
        let Some(&first) = self.bytes.get(name_start) else {
            return self.push(TokenKind::Command(""), pos, pos + 1);
        };

        if !first.is_ascii_alphabetic() {
            let width = self.source[name_start..]
                .chars()
                .next()
                .map_or(1, char::len_utf8);
            let end = name_start + width;
            return self.push(TokenKind::Command(&self.source[name_start..end]), pos, end);
        }

        let name_end = name_start
            + self.bytes[name_start..]
                .iter()
                .take_while(|b| b.is_ascii_alphabetic())
                .count();
        let name = &self.source[name_start..name_end];

        match name {
            "begin" | "end" => {
                if let Some((environment, after)) = self.group_name(name_end) {
                    return if name == "begin" {
                        self.begin(environment, pos, after)
                    } else {
                        self.push(TokenKind::End(environment), pos, after)
                    };
                }
            }
            "verb" => {
                if let Some(end) = self.verb_end(name_end) {
                    return self.push(TokenKind::Verbatim, pos, end);
                }
            }
            _ => {}
        }
        self.push(TokenKind::Command(name), pos, name_end)
    }

    /// Reads `{name}` after optional spaces or tabs, returning the name and the end offset.
    fn group_name(&self, from: usize) -> Option<(&'a str, usize)> {
        let skipped = self.bytes[from..]
            .iter()
            .take_while(|&&b| b == b' ' || b == b'\t')
            .count();
        let open = from + skipped;
        if self.bytes.get(open) != Some(&b'{') {
            return None;
        }
        let close = open + self.bytes[open..].iter().position(|&b| b == b'}')?;
        let name = &self.source[open + 1..close];
        let name = name.trim();
        let valid = !name.is_empty() && !name.contains(['{', '\\', '\n']);
        valid.then_some((name, close + 1))
    }

    fn begin(&mut self, environment: &'a str, start: usize, after: usize) -> usize {
        self.push(TokenKind::Begin(environment), start, after);
        if !VERBATIM_ENVIRONMENTS.contains(&environment) {
            return after;
        }
        let closing = format!("\\end{{{environment}}}");
        let body_end = self.source[after..]
            .find(&closing)
            .map_or(self.bytes.len(), |i| after + i);
        if body_end > after {
            self.push(TokenKind::Verbatim, after, body_end);
        }
        body_end
    }

    /// For `\verb|text|`: the end offset just after the closing delimiter, on the same line.
    fn verb_end(&self, from: usize) -> Option<usize> {
        let star = usize::from(self.bytes.get(from) == Some(&b'*'));
        let delimiter_at = from + star;
        let delimiter = *self.bytes.get(delimiter_at)?;
        if !delimiter.is_ascii()
            || delimiter.is_ascii_alphabetic()
            || delimiter.is_ascii_whitespace()
        {
            return None;
        }
        let line_end = self.line_end(delimiter_at + 1);
        let close = self.bytes[delimiter_at + 1..line_end]
            .iter()
            .position(|&b| b == delimiter)?;
        Some(delimiter_at + 1 + close + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<TokenKind<'_>> {
        scan(source).into_iter().map(|t| t.kind).collect()
    }

    fn text_of<'a>(source: &'a str, kind: TokenKind<'a>) -> Vec<&'a str> {
        scan(source)
            .iter()
            .filter(|t| t.kind == kind)
            .map(|t| &source[t.start..t.end])
            .collect()
    }

    fn assert_covers_source(source: &str) {
        let mut expected_start = 0;
        for token in scan(source) {
            assert_eq!(
                token.start, expected_start,
                "gap or overlap before {token:?}"
            );
            assert!(token.end > token.start, "empty token {token:?}");
            expected_start = token.end;
        }
        assert_eq!(expected_start, source.len(), "source not fully covered");
    }

    #[test]
    fn splits_commands_braces_and_text() {
        use TokenKind::*;
        assert_eq!(
            kinds("a \\textbf{b} c"),
            vec![Text, Command("textbf"), BraceOpen, Text, BraceClose, Text]
        );
    }

    #[test]
    fn a_percent_starts_a_comment_to_the_end_of_the_line() {
        let source = "text % \\documentclass{x}\nnext";
        assert_eq!(
            text_of(source, TokenKind::Comment),
            vec!["% \\documentclass{x}"]
        );
        assert!(!kinds(source).contains(&TokenKind::Command("documentclass")));
    }

    #[test]
    fn an_escaped_percent_is_not_a_comment() {
        let source = "50\\% sure";
        assert!(kinds(source).contains(&TokenKind::Command("%")));
        assert!(text_of(source, TokenKind::Comment).is_empty());
    }

    #[test]
    fn a_double_backslash_is_a_command_and_does_not_escape_the_next_percent() {
        let source = "a\\\\% comment";
        assert!(kinds(source).contains(&TokenKind::Command("\\")));
        assert_eq!(text_of(source, TokenKind::Comment), vec!["% comment"]);
    }

    #[test]
    fn reads_environment_markers_with_their_names() {
        use TokenKind::*;
        assert_eq!(
            kinds("\\begin{itemize}x\\end{itemize}"),
            vec![Begin("itemize"), Text, End("itemize")]
        );
        assert!(kinds("\\begin {figure*}").contains(&Begin("figure*")));
    }

    #[test]
    fn a_begin_without_a_group_stays_a_plain_command() {
        assert_eq!(kinds("\\begin"), vec![TokenKind::Command("begin")]);
    }

    #[test]
    fn a_blank_environment_name_is_not_an_environment() {
        for source in ["\\begin{}", "\\begin{   }", "\\end{\t}"] {
            let found = kinds(source);
            assert!(
                found
                    .iter()
                    .all(|k| !matches!(k, TokenKind::Begin(_) | TokenKind::End(_))),
                "{source:?} gave {found:?}"
            );
        }
    }

    #[test]
    fn verbatim_bodies_are_not_scanned() {
        let source = "\\begin{verbatim}\\documentclass{x} % {\n\\end{verbatim}after";
        let found = kinds(source);
        assert!(found.contains(&TokenKind::Verbatim));
        assert!(!found.contains(&TokenKind::Command("documentclass")));
        assert!(!found.contains(&TokenKind::Comment));
        assert!(found.contains(&TokenKind::End("verbatim")));
    }

    #[test]
    fn an_unclosed_verbatim_runs_to_the_end_of_the_file() {
        let source = "\\begin{lstlisting}\\foo{";
        assert_eq!(kinds(source).last(), Some(&TokenKind::Verbatim));
        assert_covers_source(source);
    }

    #[test]
    fn verb_takes_its_delimited_text_on_one_line() {
        let source = "\\verb|%{x}| \\foo";
        assert_eq!(text_of(source, TokenKind::Verbatim), vec!["\\verb|%{x}|"]);
        assert!(kinds(source).contains(&TokenKind::Command("foo")));
        assert!(!kinds("\\verb|open\nline|").contains(&TokenKind::Verbatim));
    }

    #[test]
    fn math_shifts_pair_single_and_double_dollars() {
        assert_eq!(
            text_of("$x$ $$y$$", TokenKind::MathShift),
            vec!["$", "$", "$$", "$$"]
        );
    }

    #[test]
    fn nested_braces_produce_balanced_tokens() {
        let found = kinds("{a{b}c}");
        let opens = found.iter().filter(|k| **k == TokenKind::BraceOpen).count();
        let closes = found
            .iter()
            .filter(|k| **k == TokenKind::BraceClose)
            .count();
        assert_eq!((opens, closes), (2, 2));
    }

    #[test]
    fn tracks_byte_offsets_and_lines_across_unix_and_windows_newlines() {
        let source = "a\n\\x\r\n% c\n\\y";
        let tokens = scan(source);
        let line_of = |name: &str| {
            tokens
                .iter()
                .find(|t| t.kind == TokenKind::Command(name))
                .map(|t| (t.start, t.line))
        };
        assert_eq!(line_of("x"), Some((2, 2)));
        assert_eq!(line_of("y"), Some((10, 4)));
        let comment = tokens
            .iter()
            .find(|t| t.kind == TokenKind::Comment)
            .unwrap();
        assert_eq!((comment.start, comment.line), (6, 3));
    }

    #[test]
    fn handles_non_ascii_text_and_control_symbols() {
        let source = "Año \\'e ñandú \\ñ";
        assert_covers_source(source);
        assert!(kinds(source).contains(&TokenKind::Command("'")));
        assert!(kinds(source).contains(&TokenKind::Command("ñ")));
    }

    #[test]
    fn covers_every_byte_even_for_malformed_input() {
        for source in [
            "", "\\", "{", "}}", "%", "$$$", "\\begin{", "\\end{x", "a\\", "\\verb",
        ] {
            assert_covers_source(source);
        }
    }
}
