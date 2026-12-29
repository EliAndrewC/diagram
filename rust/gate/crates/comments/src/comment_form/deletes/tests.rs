// What only deletes: a file's change by its lines, the lists a deletion cuts within, a file gone that code still names, the reason's form.

use super::named::patterns;
use super::{cut, read, reason, Deletions};
use karo_gate_core::ci::fixtures::{commit, git, put, repo};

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
    assert!(cut(".settings/x.json", json, "{\n  \"a\": 10\n}\n"));
    assert!(!cut(".settings/x.json", json, "{\n  \"a\": 1\n}\n"));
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
    let lost = Deletions {
        lost: true,
        ..Deletions::default()
    };
    assert_eq!(read(&root, &from, &safe).as_ref(), Ok(&lost));
    assert!(lost.stops().is_empty());
    // nothing gone asks no search
    assert_eq!(read(&root, &from, &safe[3..]), Ok(lost));

    put(&root, "said.toml", "a = 2\n");
    put(&root, "new.toml", "a = 1\n");
    std::fs::write(root.join("bin.dat"), [0xff_u8, 0xfe]).unwrap();
    let more = ["said.toml", "new.toml", "bin.dat"];
    let code: Vec<String> = gone.iter().chain(&more).map(|p| (*p).to_owned()).collect();
    // what adds settles it, so no search is made
    let got = read(&root, &from, &code).unwrap();
    assert_eq!(
        (&got.more[..], got.named.len()),
        (&more.map(str::to_owned)[..], 0)
    );
    assert_eq!(got.stops(), more);
    let got = read(&root, &from, &code[..gone.len()]).unwrap();
    let by = |path: &str, by: &str| (path.to_owned(), by.to_owned());
    let named = [
        by("s/used.sh", "data.cfg"),
        by("c/src/held.rs", "c/src/lib.rs"),
        by("c/src/dir/mod.rs", "c/src/lib.rs"),
    ];
    assert_eq!(got.named, named);
    let said = got.stops();
    assert_eq!(said.len(), 3);
    assert_eq!(said[0], "s/used.sh, which data.cfg still names");
}

const CITED: &str = "research/sources/010-works-cited";

// The tree at `root` with 20 works cited, each in its own words, and its commit.
fn cited(name: &str) -> (karo_os::tempdir::TempDir, String) {
    let root = repo(name);
    for n in 0..20 {
        put(
            &root,
            &format!("{CITED}/{n}.html"),
            &format!("<p>{n}</p>\n"),
        );
    }
    commit(
        &root,
        "research/log.jsonl",
        &format!("{{\"at\": \"{CITED}/1.html\"}}\n"),
    );
    let from = git(&root, &["rev-parse", "HEAD"]);
    (root, from)
}

// Moves work `n` of `root` into the folder `a`, and gives both its paths.
fn moved(root: &std::path::Path, n: usize) -> [String; 2] {
    let [old, new] = [format!("{CITED}/{n}.html"), format!("{CITED}/a/{n}.html")];
    let text = std::fs::read_to_string(root.join(&old)).unwrap();
    put(root, &new, &text);
    std::fs::remove_file(root.join(&old)).unwrap();
    [old, new]
}

// Catches a move of research data read as code added (S1627, 2026-12-25), and a log of past work read as code that names a file.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn research_data_moved_with_its_bytes_unchanged_is_neither_code_nor_a_deletion() {
    let (root, from) = cited("deletes-moved");
    let mut code: Vec<String> = (0..20).flat_map(|n| moved(&root, n)).collect();
    let got = read(&root, &from, &code).unwrap();
    assert_eq!((got.moved.len(), got.lost), (20, false));
    assert!(got.stops().is_empty(), "{got:?}");
    // a second copy of a moved file is one written
    put(&root, &format!("{CITED}/b/3.html"), "<p>3</p>\n");
    code.push(format!("{CITED}/b/3.html"));
    let got = read(&root, &from, &code).unwrap();
    assert_eq!((got.moved.len(), got.lost), (20, false));
    assert_eq!((got.record.len(), got.stops().len()), (1, 0));
    // a file that goes beside the moves is a deletion, whose reason is asked
    code.pop();
    std::fs::remove_file(root.join(&code[1])).unwrap();
    code.remove(1);
    let got = read(&root, &from, &code).unwrap();
    assert_eq!(
        (got.moved.len(), got.lost, got.stops().len()),
        (19, true, 0)
    );
}

// Each beside a move that would pass: a byte changed, so that the old file is one gone, a place outside the research folders, and a script that names an old path, found
// though the search was made by the folder.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_move_that_changes_a_file_leaves_the_folders_or_is_still_named_stops() {
    let (root, from) = cited("deletes-moved-not");
    let code: Vec<String> = (0..20).flat_map(|n| moved(&root, n)).collect();
    put(
        &root,
        "run.sh",
        &format!("cat {CITED}/99.html {CITED}/7.html\n"),
    );
    let said = read(&root, &from, &code).unwrap().stops();
    assert_eq!(said, [format!("{CITED}/7.html, which run.sh still names")]);
    put(&root, &code[1], "<p>other</p>\n");
    std::fs::remove_file(root.join("run.sh")).unwrap();
    let got = read(&root, &from, &code).unwrap();
    assert_eq!((got.moved.len(), got.lost), (19, true));
    assert_eq!((&got.record[..], got.stops().len()), (&code[1..2], 0));
    let away = ["scripts/0.html".to_owned()];
    put(&root, &away[0], "<p>0</p>\n");
    let code = [&code[..1], &away].concat();
    assert_eq!(read(&root, &from, &code).unwrap().stops(), away);
}

// Catches a page of the record, or a table or log that stands with it, read as code when its words change (S154, 2026-12-25), and a table
// emptied or gone, or a program among them, taken as one written.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn the_research_record_written_or_changed_is_a_document() {
    karo_project::testkit::shop();
    let root = repo("deletes-record");
    let [page, table] = ["research/questions/0001-a.html", "research/contents.json"];
    put(&root, page, "<p>a</p>\n");
    put(&root, "run.sh", "cat research/contents.json\n");
    commit(&root, table, "{}\n");
    let from = git(&root, &["rev-parse", "HEAD"]);
    put(&root, page, "<p>b</p>\n");
    put(&root, table, "{\"a\": 1}\n");
    let new = [
        "research/questions/0002-b.html",
        "research/questions/0002-b.notes.html",
        "research/source-attempts.jsonl",
        &format!("{}1-oban.json", super::super::only::terms()),
    ];
    for path in new {
        put(&root, path, "new\n");
    }
    let code: Vec<String> = [page, table]
        .iter()
        .chain(&new)
        .map(|p| (*p).to_owned())
        .collect();
    let got = read(&root, &from, &code).unwrap();
    assert_eq!((&got.record, got.lost), (&code, false));
    assert!(got.stops().is_empty(), "{got:?}");

    put(&root, table, "");
    let got = read(&root, &from, &code[1..2]).unwrap();
    assert_eq!((got.record.len(), got.lost), (0, true));
    std::fs::remove_file(root.join(table)).unwrap();
    let said = read(&root, &from, &code[1..2]).unwrap().stops();
    assert_eq!(said, [format!("{table}, which run.sh still names")]);

    let not = [
        "research/assets/a.js",
        "ledgers/interactive/assets/choices.json",
    ];
    let not = not.map(str::to_owned);
    for path in &not {
        put(&root, path, "new\n");
    }
    std::fs::write(root.join(page), [0xff_u8, 0xfe]).unwrap();
    let code = [&not[..], &code[..1]].concat();
    assert_eq!(read(&root, &from, &code).unwrap().stops(), code);
}

// Catches a search given a pattern for each of thousands of files, which took about 10 minutes, and one that loses a file at the root.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn many_files_are_searched_for_by_their_folders() {
    let paths = |dir: &str, n: usize| (0..n).map(|i| format!("{dir}{i}")).collect::<Vec<_>>();
    let asked = |paths: &[String]| {
        let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
        patterns(&paths)
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(asked(&paths("a/b/", 16)).len(), 16);
    let both = [paths("a/b/", 4000), paths("c/", 4000)].concat();
    assert_eq!(asked(&both), ["a/b/", "c/"]);
    let apart: Vec<String> = (0..99).map(|i| format!("a/{i}/x")).collect();
    assert_eq!(asked(&apart), ["a/"]);
    // files at the root have no folder
    assert_eq!(asked(&paths("x", 17)).len(), 17);
}

// Catches a search git could not make read as one that found nothing.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_search_that_fails_is_an_error() {
    let dir = karo_os::tempdir::TempDir::new("deletes-no-git");
    let gone = ["old.sh".to_owned()];
    let said = read(&dir.path().join("none"), "HEAD", &gone).unwrap_err();
    assert!(said.starts_with("git grep: "), "{said}");
}
