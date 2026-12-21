// An ident's `untested_by_design` list folded and merged (495 T29, `untested.rs`).

use std::path::Path;

use super::super::{merge_ident_json, DIR};
use super::layouts::new_ident;
use super::{cite, run};
use crate::checks::tests::{put, repo};

// The ident's name, joined so this file is not among a real ident's `named_by` (it names no real ident).
const ID: &str = "NEW_RULE";
const Q: &str = "rust/gate/crates/y/src/q";

// `NEW_RULE`, its card naming `bites`, cited by `q.rs`, whose tests are `files`, its list `entries` (tests, why).
fn listed(root: &Path, files: &[(&str, &str)], entries: &[(&str, &str)]) {
    new_ident(root, ID);
    put(
        root,
        &format!("{DIR}/{ID}/CLAUDE.md"),
        "the rule's summary\n\n- `bites`: it bites.\n",
    );
    put(
        root,
        &format!("{Q}.rs"),
        &format!("fn q() {{}}\n{}", cite("//", ID)),
    );
    for (rel, text) in files {
        put(root, &format!("{Q}/{rel}"), text);
    }
    let at = format!("{DIR}/{ID}/ident.json");
    let mut v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root.join(&at)).unwrap()).unwrap();
    let list: Vec<serde_json::Value> = entries
        .iter()
        .map(|(t, why)| serde_json::json!({"tests": format!("{Q}/{t}"), "why": why}))
        .collect();
    v["untested_by_design"] = list.into();
    put(
        root,
        &at,
        &(serde_json::to_string_pretty(&v).unwrap() + "\n"),
    );
    assert_eq!(run(root, &["--refs", ID]).code, 0);
}

// The list as it stands: each entry's tests, its path cut to what follows the module's, and why.
fn stands(root: &Path) -> Vec<(String, String)> {
    let text = std::fs::read_to_string(root.join(format!("{DIR}/{ID}/ident.json"))).unwrap();
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    v["untested_by_design"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            let tests = e["tests"].as_str().unwrap();
            let rel = tests.strip_prefix(&format!("{Q}/")).unwrap();
            (rel.to_owned(), e["why"].as_str().unwrap().to_owned())
        })
        .collect()
}

const ONE: &str = "#[test]\nfn one() {}\n";
const TWO: &str = "#[test]\nfn one() {}\n#[test]\nfn two() {}\n";

#[test]
fn the_fold_names_a_file_and_a_test_directory_once() {
    let root = repo("pf-fold");
    let cites = format!("{TWO}// Asserts {ID}.bites.\n#[test]\nfn three() {{}}\n");
    let files = [
        ("tests.rs", cites.as_str()),
        ("tests/a.rs", TWO),
        ("tests/deep/b.rs", ONE),
        ("tests/deep/c.rs", ONE),
        ("more/tests.rs", TWO),
    ];
    put(&root, "rust/gate/crates/y/src/q/more.rs", &cite("//", ID));
    listed(
        &root,
        &files,
        &[
            ("tests.rs::one", "plumbing"),
            ("tests.rs::two", "plumbing"),
            ("tests/a.rs::one", "plumbing"),
            ("more/tests.rs::one", "a \"seam\""),
            ("tests/a.rs::two", "plumbing"),
            ("tests/deep/b.rs", "plumbing"),
            ("tests/deep/c.rs", "plumbing"),
            ("more/tests.rs::two", "a \"seam\""),
        ],
    );
    assert_eq!(run(&root, &[]).code, 0, "{}", run(&root, &[]).stderr);
    let out = run(&root, &["--fold-untested", ID]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stdout.contains("8 entries, 3 after the fold"),
        "{}",
        out.stdout
    );
    // tests.rs has a test that cites a rule, and one why for every other
    let want = [
        ("tests.rs", "plumbing"),
        ("tests/", "plumbing"),
        ("more/tests.rs", "a \"seam\""),
    ];
    assert_eq!(
        stands(&root),
        want.map(|(t, w)| (t.to_owned(), w.to_owned()))
    );
    // the folded list passes the check, its refs.json current, and a second run changes nothing
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let again = run(&root, &["--fold-untested", ID]);
    assert!(
        again.stdout.contains("nothing to fold - 3 entries"),
        "{}",
        again.stdout
    );
}

#[test]
fn the_fold_keeps_apart_what_one_why_does_not_cover_whole() {
    let root = repo("pf-fold-apart");
    let entries = [
        ("tests/a.rs::one", "plumbing"),
        ("tests/a.rs::two", "a seam"),
        ("tests/b.rs::one", "plumbing"),
        ("tests/c/d.rs", "plumbing"),
        ("tests/c/e.rs", "plumbing"),
        ("tests/m/g.rs", "plumbing"),
        ("tests/m/h.rs::one", "plumbing"),
    ];
    let cites = format!("{ONE}// Asserts {ID}.bites.\n#[test]\nfn two() {{}}\n");
    let files = [
        ("tests/a.rs", TWO),
        ("tests/b.rs", TWO),
        ("tests/c/d.rs", ONE),
        ("tests/c/e.rs", ONE),
        ("tests/m/g.rs", ONE),
        ("tests/m/h.rs", &cites),
    ];
    listed(&root, &files, &entries);
    let out = run(&root, &["--fold-untested", ID]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    // a.rs has two whys, b.rs a test no entry covers, m/ a test that cites a rule and h.rs one entry alone: only c/ is folded
    let [a1, a2, b, _, _, g, h] = entries;
    let want = [a1, a2, b, ("tests/c/", "plumbing"), g, h];
    assert_eq!(
        stands(&root),
        want.map(|(t, w)| (t.to_owned(), w.to_owned()))
    );
}

#[test]
fn the_fold_never_names_a_directory_above_the_tests() {
    let root = repo("pf-fold-above");
    put(&root, "rust/gate/crates/y/src/q/more.rs", &cite("//", ID));
    let entries = [("more/tests.rs", "plumbing"), ("tests.rs", "plumbing")];
    listed(
        &root,
        &[("tests.rs", ONE), ("more/tests.rs", ONE)],
        &entries,
    );
    let out = run(&root, &["--fold-untested", ID]);
    assert!(
        out.stdout.contains("nothing to fold - 2 entries"),
        "{}",
        out.stdout
    );
}

#[test]
fn the_fold_of_an_ident_it_cannot_read_or_write_says_so() {
    let root = repo("pf-fold-none");
    let gone = run(&root, &["--fold-untested", "NO_SUCH"]);
    assert_eq!(gone.code, 2);
    assert!(
        gone.stderr
            .contains("docs/process/NO_SUCH/ident.json cannot be read"),
        "{}",
        gone.stderr
    );
    listed(
        &root,
        &[("tests.rs", TWO)],
        &[("tests.rs::one", "p"), ("tests.rs::two", "p")],
    );
    let at = root.join(format!("{DIR}/{ID}/ident.json"));
    let mut mode = std::fs::metadata(&at).unwrap().permissions();
    mode.set_readonly(true);
    std::fs::set_permissions(&at, mode).unwrap();
    let said = run(&root, &["--fold-untested", ID]);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(said.stderr.contains("was not written"), "{}", said.stderr);
}

// An `ident.json` of `summary` and the list lines `entries`, none a file with no list.
fn json(summary: &str, entries: Option<&[&str]>) -> String {
    let list = entries.map_or(String::new(), |e| {
        format!(
            ",\n  \"untested_by_design\": [\n    {}\n  ]",
            e.join(",\n    ")
        )
    });
    format!("{{\n  \"summary\": \"{summary}\"{list}\n}}\n")
}

const A: &str = r#"{"tests": "t/a.rs", "why": "w"}"#;
const B: &str = r#"{"tests": "t/b.rs", "why": "w"}"#;
const C: &str = r#"{"tests": "t/c.rs", "why": "w"}"#;

// The three sides merged, the rest of the file taken from the side that changed it.
fn met(base: &str, ours: &str, theirs: &str) -> Result<String, String> {
    merge_ident_json([base, ours, theirs], &|[b, o, t]| {
        Ok(if o == b { t } else { o }.clone())
    })
}

#[test]
fn two_sides_lists_are_merged_by_whole_entry_and_a_covered_one_is_left_out() {
    let base = json("s", Some(&[A, B]));
    // one side took B out, the other added C and changed the summary
    let got = met(
        &base,
        &json("s", Some(&[A])),
        &json("new", Some(&[A, B, C])),
    );
    assert_eq!(got, Ok(json("new", Some(&[A, C]))));
    // one side changed A's why
    let why = r#"{"tests": "t/a.rs", "why": "another"}"#;
    let got = met(&base, &base, &json("s", Some(&[why, B])));
    assert_eq!(got, Ok(json("s", Some(&[why, B]))));
    // one side folded the list: an entry the other added under it for the same why is left out, one for another why kept
    let dir = r#"{"tests": "t/", "why": "w"}"#;
    let other = r#"{"tests": "t/d.rs", "why": "a seam"}"#;
    let got = met(
        &base,
        &json("s", Some(&[dir])),
        &json("s", Some(&[A, B, C, other])),
    );
    assert_eq!(got, Ok(json("s", Some(&[dir, other]))));
    // every entry gone, and a list only one side has
    let none = "{\n  \"summary\": \"s\",\n  \"untested_by_design\": []\n}\n";
    assert_eq!(met(&json("s", Some(&[A])), none, none), Ok(none.to_owned()));
    let bare = json("s", None);
    assert_eq!(met(&bare, &bare, &base), Ok(base.clone()));
    // one side took the list out whole, every entry of it, where the other added one: the added one stays, either way round
    let more = json("s", Some(&[A, B, C]));
    let added = json("s", Some(&[C]));
    assert_eq!(met(&base, &bare, &more), Ok(added.clone()));
    assert_eq!(met(&base, &more, &bare), Ok(added));
}

#[test]
fn a_list_the_merge_cannot_settle_stops_saying_why() {
    let base = json("s", Some(&[A]));
    let [x, y] = ["x", "y"].map(|w| {
        json(
            "s",
            Some(&[&format!(r#"{{"tests": "t/a.rs", "why": "{w}"}}"#)]),
        )
    });
    assert_eq!(
        met(&base, &x, &y),
        Err("both sides changed the untested_by_design entry t/a.rs, differently".to_owned())
    );
    // an entry naming no tests is told by its whole value
    let odd = r#"{"why": "names none"}"#;
    assert_eq!(
        met(&base, &base, &json("s", Some(&[A, odd]))),
        Ok(json("s", Some(&[A, odd])))
    );
    let broken = met(&base, &base, &json("s", Some(&["{\"tests\""]))).unwrap_err();
    assert!(
        broken.starts_with("its untested_by_design list does not parse: "),
        "{broken}"
    );
    let open = met(&base, &base, "{\n  \"untested_by_design\": [\n").unwrap_err();
    assert_eq!(open, "its untested_by_design list has no end");
    let bad = merge_ident_json([&base, &base, &base], &|_| {
        Ok("{\n  \"untested_by_design\": []\n".to_owned())
    });
    assert!(bad
        .unwrap_err()
        .starts_with("the two sides' merge is no JSON: "));
    let stop = merge_ident_json([&base, &base, &base], &|_| Err("a stop".to_owned()));
    assert_eq!(stop, Err("a stop".to_owned()));
}

// A guard's suite is a test file outside every crate's `src/`: its cases fold into it, and no directory of suites is named.
#[test]
fn the_fold_names_a_guard_s_suite_and_never_the_suites_directory() {
    let root = repo("pf-fold-suite");
    for guard in ["x", "y"] {
        put(
            &root,
            &format!("rust/guard/src/guards/{guard}_hooks.rs"),
            &format!("fn f() {{}}\n{}", cite("//", ID)),
        );
        put(
            &root,
            &format!("tests/hooks/test-{guard}-hooks.sh"),
            "#!/usr/bin/env bash\necho \"1. WHAT PASSES\"\ncheck \"a read\" ok \"$(e)\"\ncheck \"a list\" ok \"$(e)\"\n",
        );
    }
    listed(&root, &[], &[]);
    let at = format!("{DIR}/{ID}/ident.json");
    let read = || -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(root.join(&at)).unwrap()).unwrap()
    };
    let mut v = read();
    v["untested_by_design"] = serde_json::json!([
        {"tests": "tests/hooks/test-x-hooks.sh::a read", "why": "plumbing"},
        {"tests": "tests/hooks/test-x-hooks.sh::a list", "why": "plumbing"},
        {"tests": "tests/hooks/test-y-hooks.sh", "why": "plumbing"},
    ]);
    put(
        &root,
        &at,
        &(serde_json::to_string_pretty(&v).unwrap() + "\n"),
    );
    let out = run(&root, &["--fold-untested", ID]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert_eq!(
        read()["untested_by_design"],
        serde_json::json!([
            {"tests": "tests/hooks/test-x-hooks.sh", "why": "plumbing"},
            {"tests": "tests/hooks/test-y-hooks.sh", "why": "plumbing"},
        ])
    );
}
