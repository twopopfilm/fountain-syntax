//! The README's first example is a hand copy of the crate-level doctest in `src/lib.rs`; this fails when they differ.

/// The lines of the first fenced block in `lines` whose opening fence is `open`, joined with `\n`.
fn first_block<'a>(lines: impl Iterator<Item = &'a str>, open: &str) -> String {
    lines
        .skip_while(|line| *line != open)
        .skip(1)
        .take_while(|line| *line != "```")
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn readme_parse_example_matches_the_lib_doctest() {
    // `lines()` drops a CRLF's `\r`, so a Windows checkout compares equal.
    let readme = include_str!("../README.md");
    let after_heading = readme
        .split_once("### Parse")
        .expect("README.md has a `### Parse` heading")
        .1;
    let readme_code = first_block(after_heading.lines(), "```rust");

    let lib = include_str!("../src/lib.rs");
    let doc = lib
        .lines()
        .map_while(|line| line.strip_prefix("//!"))
        .map(|line| line.strip_prefix(' ').unwrap_or(line));
    let lib_code = first_block(doc, "```");

    assert!(!readme_code.is_empty(), "no rust block under `### Parse`");
    assert_eq!(
        readme_code, lib_code,
        "the README `### Parse` example and the `//!` doctest in src/lib.rs differ: \
         update the README example and the lib.rs doctest together"
    );
}
