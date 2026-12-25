// What only deletes: a file's change by its lines, the lists a deletion cuts within, a file gone that code still names, the reason's form.

use super::{cut, read, reason, stops, Deletions};
use l7r_gate_core::ci::fixtures::{commit, git, put, repo};

// Catches a reason taken without what goes or why, or found nowhere but on the message's first line.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn the_reason_names_what_goes_and_why() {
    let line = "Deletion safe: old.sh - nothing names it";
    assert_eq!(reason(&format!("the work\n\n{line}\n")), Some(line));
    for bare in [
        "old.sh is unused",
        "Deletion safe: old.sh",
        "Deletion safe: old.sh - ",
        "Deletion safe:  - unused",
    ] {
        assert_eq!(reason(bare), None, "{bare}");
    }
}

const WAS: &str = "// top
use a::{b, c};
pub(crate) use d::{
    e,
    f,
};
mod gone;

const ALL: [&str; 3] = [
    \"b\",
    \"c\", // two
    \"e\",
];

fn kept(ready: bool) -> i8 {
    assert_eq!(said(\"NO_CUTOFF=1 make x\"), 7);
    call(
        ready,
        unused(),
    );
    if !ready {
        return -5; // one
    }
    1
}

fn unused() {
    c();
}
";

// What the deletion leaves behind is cut within its lines: a name imported, an array's length, an argument, a word a test pins.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_rust_file_may_lose_code_and_what_that_leaves_behind() {
    let left = "// another top
use a::b;
pub(crate) use d::e;

const ALL: [&str; 2] = [\"b\", \"e\"];

fn kept(ready: bool) -> i8 {
    assert_eq!(said(\"make x\"), 7);
    call(ready);
    if !ready {
        return -5; // why
    }
    1
}
";
    assert!(cut("a.rs", WAS, left));
}

// Each beside a deletion that would pass alone: a word or a mark added, one rewritten, one moved, a length grown, a sense turned by a
// mark, and a file the lexer cannot read.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn code_added_or_rewritten_beside_a_deletion_is_no_deletion() {
    let less = WAS.replace("mod gone;\n", "");
    assert!(cut("a.rs", WAS, &less));
    for (from, to) in [
        ("return -5", "return -6"),
        ("    1\n", "    1 + 1\n"),
        ("fn unused() {\n", "fn unused() {\n    d();\n"),
        ("use a::{b, c};", "use a::{c, b};"),
        ("[&str; 3]", "[&str; 4]"),
        ("if !ready", "if ready"),
        ("return -5", "return 5"),
        ("    c();\n}", "    \"c();\n}"),
    ] {
        let now = less.replace(from, to);
        assert_ne!(now, less, "{from}");
        assert!(!cut("a.rs", WAS, &now), "{to}");
    }
    // nothing taken out is no deletion
    assert!(!cut("a.rs", WAS, WAS));
}

// Read a line at a time the second line of the string is a comment; the lexer sees the string changed.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_string_of_several_lines_is_no_comment() {
    let was = "mod gone;\nconst S: &str = \"a\n// one\n\";\n";
    let left = &was[10..];
    assert!(cut("a.rs", was, left));
    assert!(!cut("a.rs", was, &left.replace("one", "two")));
}

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn any_other_file_may_lose_lines_and_words() {
    let make = ".PHONY: a b c\na:\n\techo a\n\n# why\nb:\n\techo b\n";
    assert!(cut("Makefile", make, ".PHONY: a c\na:\n\techo a\n"));
    assert!(!cut("Makefile", make, ".PHONY: a d\na:\n\techo a\n"));
    let json = "{\n  \"a\": 10,\n  \"b\": 2\n}\n";
    assert!(cut("docs/settings/x.json", json, "{\n  \"a\": 10\n}\n"));
    assert!(!cut("docs/settings/x.json", json, "{\n  \"a\": 1\n}\n"));
    assert!(cut("x.css", "a: -1;\nb\n", "a: -1;\n"));
    assert!(!cut("x.css", "a: -1;\nb\n", "a: 1;\n"));
}

// Each file gone is searched for: by its path in a script's code, by its module's line in its parent. A comment and a document that
// name one do not count. New files, rewritten ones and ones that are no text are more than a deletion.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_file_gone_is_searched_for_and_what_adds_is_named() {
    let root = repo("deletes-read");
    for (path, text) in [
        ("s/old.sh", "echo old\n"),
        ("s/used.sh", "echo used\n"),
        ("s/run.sh", "# s/old.sh went\nbash s/used.sh\n"),
        ("notes.md", "s/old.sh\n"),
        ("data.cfg", "s/used.sh\n"),
        ("c/src/lib.rs", "// mod free;\nmod held;\nmod dir;\n"),
        ("c/src/held.rs", "fn a() {}\n"),
        ("c/src/free.rs", "fn b() {}\n"),
        ("c/src/dir/mod.rs", "fn c() {}\n"),
        ("top.rs", "fn d() {}\n"),
        ("cut.toml", "a = 1\nb = 2\n"),
        ("said.toml", "a = 1\n"),
        ("bin.dat", "a\n"),
    ] {
        commit(&root, path, text);
    }
    let from = git(&root, &["rev-parse", "HEAD"]);
    let gone = [
        "s/old.sh",
        "s/used.sh",
        "c/src/held.rs",
        "c/src/free.rs",
        "c/src/dir/mod.rs",
        "top.rs",
    ];
    for path in gone {
        std::fs::remove_file(root.join(path)).unwrap();
    }
    put(&root, "cut.toml", "b = 2\n");
    let safe = ["s/old.sh", "c/src/free.rs", "top.rs", "cut.toml"].map(str::to_owned);
    assert_eq!(read(&root, &from, &safe), Ok(Deletions::default()));
    assert_eq!(stops(&root, &from, &safe), Ok(Vec::new()));
    // nothing gone asks no search
    assert_eq!(stops(&root, &from, &safe[3..]), Ok(Vec::new()));

    put(&root, "said.toml", "a = 2\n");
    put(&root, "new.toml", "a = 1\n");
    std::fs::write(root.join("bin.dat"), [0xff_u8, 0xfe]).unwrap();
    let more = ["said.toml", "new.toml", "bin.dat"];
    let code: Vec<String> = gone.iter().chain(&more).map(|p| (*p).to_owned()).collect();
    let got = read(&root, &from, &code).unwrap();
    assert_eq!(got.more, more);
    let by = |path: &str, by: &str| (path.to_owned(), by.to_owned());
    let named = [
        by("s/used.sh", "data.cfg"),
        by("c/src/held.rs", "c/src/lib.rs"),
        by("c/src/dir/mod.rs", "c/src/lib.rs"),
    ];
    assert_eq!(got.named, named);
    let said = stops(&root, &from, &code).unwrap();
    assert_eq!(said.len(), 6);
    assert_eq!(said[3], "s/used.sh, which data.cfg still names");
}

// Catches a search git could not make read as one that found nothing.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_search_that_fails_is_an_error() {
    let dir = l7r_base::tempdir::TempDir::new("deletes-no-git");
    let gone = ["old.sh".to_owned()];
    let said = stops(&dir.path().join("none"), "HEAD", &gone).unwrap_err();
    assert!(said.starts_with("git grep: "), "{said}");
}
