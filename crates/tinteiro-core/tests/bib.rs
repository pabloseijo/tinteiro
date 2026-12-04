use tinteiro_core::bib::parse;

#[test]
fn reads_bibtex_strings_braces_and_quoted_fields() {
    let entries = parse(
        r#"
@string{prefix = "Notes "}
@article{garcia2025,
    title = prefix # {on {LaTeX}},
    author = "María García",
    year = 2025,
}
@book{dated, title = {Document}, date = {2024-06-07}}
"#,
    );
    assert_eq!(entries.len(), 2);
    assert_eq!(
        (
            &entries[0].key[..],
            &entries[0].author[..],
            &entries[0].year[..],
            &entries[0].title[..]
        ),
        ("garcia2025", "María García", "2025", "Notes on LaTeX")
    );
    assert_eq!(entries[1].year, "2024");
}

#[test]
fn keeps_surrounding_entries_when_the_middle_entry_is_incomplete() {
    let entries = parse(
        r#"
@string{series = "Work "}
@misc{first, title = {Complete}}
@article{broken, title = {Unclosed
@book{last, title = series # {after the error}, year = {2026}}
"#,
    );
    assert_eq!(
        entries
            .iter()
            .map(|entry| entry.key.as_str())
            .collect::<Vec<_>>(),
        ["first", "last"]
    );
    assert_eq!(entries[1].title, "Work after the error");
}
