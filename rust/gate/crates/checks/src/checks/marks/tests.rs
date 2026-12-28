use super::marks;

// The lines each mark `M` of `text` covers, counted from 1.
fn covered(rust: bool, text: &str) -> Vec<(usize, usize)> {
    let lines: Vec<&str> = text.lines().collect();
    let found = marks(rust, &lines, "M");
    let spans = found.iter().map(|m| (m.covers.start + 1, m.covers.end));
    spans.collect()
}

// Would catch a mark that covers the code beside its own, so that a second place is passed in silence, or that stops short of its end.
#[test]
fn a_mark_covers_the_statement_or_item_below_it_and_no_more() {
    let text = "use a;\n// M: item\n// more\n#[inline]\nfn f(\n    a: A,\n) -> B {\n    x();\n}\nfn g() {\n    // M: call\n    let v = git(\n        \"a\",\n    )?;\n    // M: arm\n    b,\n    // M: tail\n    c()\n}\n";
    let want = [(4, 9), (12, 14), (16, 16), (18, 19)];
    assert_eq!(covered(true, text), want);
    // one line, and a mark that nothing follows
    assert_eq!(
        covered(true, "x;\n// M: a\nfn f() {}\nfn g() {}\n"),
        [(3, 3)]
    );
    assert_eq!(covered(true, "x;\n// M: a\n"), [(3, 2)]);
}

// Would catch the header's mark read as the first item's, or the first item's as the file's.
#[test]
fn a_mark_in_the_comment_that_opens_a_file_covers_the_file() {
    assert_eq!(
        covered(true, "// It does.\n// M: all\n\na;\nb;\n"),
        [(1, 5)]
    );
    assert_eq!(covered(true, "// M: a\na;\nb;\n"), [(2, 2)]);
    assert_eq!(covered(false, "#!/bin/sh\n# M: all\na\nb\n"), [(1, 4)]);
    assert_eq!(covered(false, "a\n# M: b\nb \\\n  c\nd\n"), [(3, 4)]);
    let recipe = "V = 1\n# M: t\nt: ## help\n\ta \\\n\t  b\n\tc\nu:\n\td\n";
    assert_eq!(covered(false, recipe), [(3, 6)]);
}

#[test]
fn a_mark_is_a_comment_s_first_words_and_says_what_follows() {
    let lines = [
        "x;",
        "    // M: why, so  ",
        "y;",
        "// an M: b",
        "f(\"M: c\");",
        "// Mb: d",
    ];
    let found = marks(true, &lines, "M");
    let said: Vec<(usize, &str)> = found.iter().map(|m| (m.line, m.says)).collect();
    assert_eq!(said, [(2, "why, so")]);
}
