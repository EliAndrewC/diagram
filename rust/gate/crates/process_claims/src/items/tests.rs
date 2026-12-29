// A Rust file's items, the lines as Python splits them, and a section's blocks.

use super::{items, rust_items, section_blocks, sha, splitlines, splitlines_keep};

#[test]
fn lines_split_as_python_splits_them() {
    assert_eq!(
        splitlines_keep("a\r\nb\rc\x0bd\ne"),
        vec!["a\r\n", "b\r", "c\x0b", "d\n", "e"]
    );
    assert_eq!(splitlines("a\r\nb\rc\u{2028}d\n"), vec!["a", "b", "c", "d"]);
    assert_eq!(splitlines("no end"), vec!["no end"]);
}

// A raw literal's inner quotes and backslashes do not end it, so the statics after one keep their own units. Read as a plain
// string, `r#"\sid="..."#` would close at its first inner quote and the next statics would run into its unit.
#[test]
fn a_raw_string_ends_at_its_own_close() {
    let text = "static A: &str = r#\"\\sid=\"([^\"]+)\"\"#;\nstatic B: &[u8] = br##\"a\"# \"##;\nstatic C: &str = r\"\\\";\nstatic D: u8 = 1;\nfn r#type() {}\nstatic E: &str = r#\"open";
    let names: Vec<(String, usize, usize)> = items(text, 0, "", false)
        .into_iter()
        .map(|(q, _, f, l, _, _)| (q, f, l))
        .collect();
    let want = [
        ("A", 1, 1),
        ("B", 2, 2),
        ("C", 3, 3),
        ("D", 4, 4),
        ("r", 5, 5),
        ("E", 6, 6),
    ];
    assert_eq!(names, want.map(|(q, f, l)| (q.to_owned(), f, l)).to_vec());
}

#[test]
fn only_a_line_that_can_open_an_item_is_asked_the_item_pattern() {
    // a blank line, a `use`, a comment or an expression line cannot match the pattern's opening words, so it is never asked
    let source = "use std::path::Path;\n\n// a comment\nuse super::x;\n\npub fn a() {}\n  \u{2003}const B: u8 = 1;\nlet x = 2;\nfnord();\nimpl A {\n    fn m() {}\n}\n";
    super::ITEM_ASKED.with(|n| n.set(0));
    let got: Vec<String> = items(source, 0, "", false)
        .into_iter()
        .map(|i| i.0)
        .collect();
    assert_eq!(got, ["a", "B", "A.m"]);
    // `pub fn a`, `const B`, `fnord();` (opens with `fn`), `impl A` and `fn m`: five, of twelve lines
    assert_eq!(super::ITEM_ASKED.with(std::cell::Cell::get), 5);
}

// Would catch an item with a wrong name, kind, line or doc: a decision's setting is found, and its citation placed, by them.
#[test]
fn a_file_s_items_have_their_names_kinds_lines_and_docs() {
    let text = "// The header.\n\n// A doc.\n#[allow(\n    dead_code\n)]\npub const A: [u8; 2] = [1, 2]; // said\n\nimpl<T> Show for Thing {\n    // Of m.\n    fn m(&self) -> char {\n        /* } */\n        let c = '}';\n        let s = \"a\\\"}\";\n        c\n    }\n}\n\nimpl Bare {\n    fn n() {}\n}\n\nimpl (u8, u8) {}\n\nstruct S(u8);\n\nmod inner {\n    fn unseen() {}\n}\n\n// Lost.\nlet x = 1;\nfn far() {}\n";
    let got: Vec<(String, String, usize, usize, String)> = rust_items(text)
        .into_iter()
        .map(|(name, kind, first, last, doc, _)| (name, kind, first, last, doc))
        .collect();
    let want = [
        ("A", "constant", 7, 7, "A doc."),
        ("Thing.m", "method", 11, 16, "Of m."),
        ("Bare.n", "method", 20, 20, ""),
        ("S", "class", 25, 25, ""),
        ("far", "function", 33, 33, ""),
    ];
    let want = want.map(|(n, k, f, l, d)| (n.to_owned(), k.to_owned(), f, l, d.to_owned()));
    assert_eq!(got, want);
    let open = rust_items("fn open() {\n    1\n");
    assert_eq!((open.len(), open[0].3), (1, 2));
}

#[test]
fn a_section_is_read_by_its_blocks() {
    let body = "Walls\nstand.\n\n- a list item\n  continued\n<!-- a comment -->\n| a | table |\n|---|---|\n| b | c |\n";
    assert_eq!(
        section_blocks(body),
        [
            "Walls stand.",
            "- a list item continued",
            "| a | table |",
            "| b | c |"
        ]
    );
    assert_eq!(sha("").len(), 16);
}
