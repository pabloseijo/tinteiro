use std::collections::BTreeMap;

use tinteiro_core::index::{FileIndex, ProjectIndex};
use tinteiro_core::paths::RelPath;

#[test]
fn an_opening_bracket_in_a_short_heading_is_literal() {
    let index = index(
        "main.tex",
        &[(
            "main.tex",
            r"\section[Array [A]{Long title}
\section{Next section}",
        )],
    );
    assert_eq!(
        index
            .outline
            .iter()
            .map(|entry| entry.title.as_str())
            .collect::<Vec<_>>(),
        ["Long title", "Next section"],
    );
}

#[test]
fn counts_words_per_section_through_includes_from_the_fixture() {
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/projects/wordcount");
    let read = |name: &str| std::fs::read_to_string(root.join(name)).unwrap();
    let (main, inner) = (read("main.tex"), read("chapters/inner.tex"));
    let index = index(
        "main.tex",
        &[("main.tex", &main), ("chapters/inner.tex", &inner)],
    );
    assert_eq!(index.words, 11);
    assert_eq!(
        index
            .outline
            .iter()
            .map(|entry| (entry.title.as_str(), entry.words))
            .collect::<Vec<_>>(),
        [("One", 6), ("Two", 2)],
    );
}

fn index(main: &str, sources: &[(&str, &str)]) -> ProjectIndex {
    let files = sources
        .iter()
        .map(|(name, source)| (RelPath::new(name).unwrap(), FileIndex::parse(source)))
        .collect::<BTreeMap<_, _>>();
    ProjectIndex::build(Some(&RelPath::new(main).unwrap()), &files.iter().collect())
}

#[test]
fn outline_follows_root_relative_includes_in_document_order_once() {
    let index = index(
        "main.tex",
        &[
            (
                "main.tex",
                r"\part{Start}
\input{other.early}
\include{chapters/first}
\input chapters/second
\input{chapters/first}
\input{missing}
\input{../outside}
\section{End}
\end{document}
\section{Ignored after end}",
            ),
            (
                "chapters/first.tex",
                r"\chapter{First}
\input{shared}
\subsection{First section}",
            ),
            (
                "chapters/second.tex",
                r"\chapter{Second}
\input{main}",
            ),
            ("other.early.tex", r"\chapter{Before the first}"),
            ("shared.tex", r"\section*{Shared}"),
            ("chapters/shared.tex", r"\section{Wrong relative path}"),
            ("unrelated.tex", r"\section{Unrelated file}"),
        ],
    );
    let outline: Vec<_> = index
        .outline
        .iter()
        .map(|entry| {
            (
                entry.title.as_str(),
                entry.file.as_str(),
                entry.line,
                entry.level,
            )
        })
        .collect();
    assert_eq!(
        outline,
        [
            ("Start", "main.tex", 1, 0),
            ("Before the first", "other.early.tex", 1, 1),
            ("First", "chapters/first.tex", 1, 1),
            ("Shared", "shared.tex", 1, 2),
            ("First section", "chapters/first.tex", 3, 3),
            ("Second", "chapters/second.tex", 1, 1),
            ("End", "main.tex", 8, 2),
        ]
    );
    assert_eq!(
        index
            .includes
            .iter()
            .filter(|entry| entry.target.is_none())
            .count(),
        2
    );
}

#[test]
fn indexes_arguments_while_ignoring_comments_literals_and_macro_bodies() {
    let source = r#"\newcommand{\fake}{\section{Macro}}
% \section{Comment}
\begin{verbatim}
\label{not-real}
\end{verbatim}
\section*[Short {[note]}]{A {nested} % hidden
title}
\label{sec:example}
\parencite[compare][p. 7]{alpha, beta}
\includegraphics*[width=2cm]{img/example.png}
\input "capítulos/with space"
\endinput
\label{after}"#;
    let index = index(
        "main.tex",
        &[
            ("main.tex", source),
            ("capítulos/with space.tex", r"\subsubsection{Included}"),
        ],
    );
    assert_eq!(index.outline.len(), 2);
    assert_eq!(index.outline[0].title, "A {nested} title");
    assert_eq!(index.outline[0].line, 6);
    assert_eq!(index.outline[1].title, "Included");
    assert_eq!(index.labels.len(), 1);
    assert_eq!(index.labels[0].value, "sec:example");
    assert_eq!(
        index
            .citations
            .iter()
            .map(|reference| reference.value.as_str())
            .collect::<Vec<_>>(),
        ["alpha", "beta"]
    );
    assert_eq!(index.graphics[0].value, "img/example.png");
}
