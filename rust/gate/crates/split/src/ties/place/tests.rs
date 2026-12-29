use super::{document, Place, Places};

// Where the last letter of `text`'s last line stands, in the file at `path`.
fn place(path: &str, text: &str) -> Place {
    let mut places = Places::of(path, text);
    let last = text.lines().map(|l| places.next(l).at(l.len() - 1)).last();
    last.unwrap()
}

// Would catch a comment behind code taken for code, a mark inside a string taken for a comment, and a test or a record counted as either.
#[test]
fn each_line_is_told_as_code_comment_test_or_record() {
    let table = [
        ("a/x.rs", "let x = 1;", Place::Code),
        ("a/x.rs", "// a word", Place::Comment),
        ("a/x.rs", "let x = 1; // a word", Place::Comment),
        ("a/x.rs", "let x = \"http://a b // c\";", Place::Code),
        ("a/x.rs", "let x = \"a \\\" // c\";", Place::Code),
        ("a/x.sh", "echo a # word", Place::Comment),
        ("a/x.sh", "echo ${#word}", Place::Code),
        ("a/run", "#!/bin/sh\necho a # word", Place::Comment),
        ("a/x.js", "// a word", Place::Comment),
        ("a/x.json", "{\"a\": \"// b\"}", Place::Code),
        ("a/x.rs", "#[cfg(test)]\nmod tests {\n  // a", Place::Test),
        ("a/x.rs", "#[cfg(test)]\nmod tests;\nfn a", Place::Code),
        ("a/x.rs", "#[cfg(test)]\nuse a;\nmod b {", Place::Code),
        ("a/x/tests.rs", "// a word", Place::Test),
        ("a/kit_tests.rs", "a word", Place::Test),
        ("a/fixtures/x.txt", "a word", Place::Test),
        ("tests/hooks/test-x.sh", "a word", Place::Test),
        ("docs/a.md", "a word", Place::Code),
        ("specs/closed/a.md", "a word", Place::Record),
        ("docs/process/A/measurements/x.py", "a word", Place::Record),
        ("rust/measurements/x.rs", "a word", Place::Code),
        ("rust/logs/x.rs", "a word", Place::Code),
    ];
    for (path, text, wanted) in table {
        assert_eq!(place(path, text), wanted, "{path}: {text}");
    }
}

#[test]
fn a_document_is_what_people_read_or_a_program_records() {
    let table = [
        ("docs/process/A/ident.json", true),
        ("specs/open/a.txt", true),
        ("rust/CLAUDE.md", true),
        (".tooling/logs/a.jsonl", true),
        ("rust/a.json", false),
        ("scripts/a.sh", false),
    ];
    for (path, is) in table {
        assert_eq!(document(path), is, "{path}");
    }
}
