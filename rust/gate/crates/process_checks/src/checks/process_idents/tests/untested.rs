// An ident's `untested_by_design` list folded and merged.

use std::path::Path;

use super::super::{merge_ident_json, DIR};
use super::layouts::new_ident;
use super::{cite, run};
use crate::checks::tests::{held as repo, put};

// The test ident's name, which no real ident has, so no real ident's `named_by` lists this file for it.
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

// An `ident.json` whose triggers are written as `list`.
fn looks(list: &str) -> String {
    format!("{{\n  \"summary\": \"s\",\n  \"triggers\": [{list}]\n}}\n")
}

fn look(task: &str, works: &str) -> String {
    format!(r#"{{"kind": "looks", "task": "{task}", "rule": "bites", "figures": "{works}"}}"#)
}

#[test]
fn a_look_each_side_added_is_kept_and_one_both_changed_stops() {
    let [a, b, c] = ["S1", "S2", "S3"].map(|t| look(t, "w"));
    let event = r#"{"kind": "event", "case": "it breaks"}"#;
    let lines = |of: &[&str]| looks(&format!("\n    {}\n  ", of.join(",\n    ")));
    // each side put its own look first, on the line of the first one that stood: as text, both sides changed that line
    let base = looks(&format!("{a}, {event}"));
    let ours = looks(&format!("{b}, {a}, {event}"));
    let theirs = looks(&format!("{c}, {a}, {event}"));
    assert_eq!(met(&base, &ours, &theirs), Ok(lines(&[&b, &a, event, &c])));
    // a look one side took out, answered, stays out
    assert_eq!(met(&base, &looks(event), &theirs), Ok(lines(&[event, &c])));
    // one look both sides changed, differently, and one list holding two looks nothing tells apart, are left to a hand
    let [x, y] = ["x", "y"].map(|w| look("S1", w));
    assert_eq!(
        met(&base, &looks(&x), &looks(&y)),
        Err("both sides changed the triggers entry looks S1 bites, differently".to_owned())
    );
    assert_eq!(
        met(&base, &looks(&format!("{x}, {y}")), &base),
        Err("its triggers list holds looks S1 bites twice, differently".to_owned())
    );
}

// Two figures of one look, each reworded by one side, are both taken; one figure both changed, or a field with no figure, is left to a hand.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn a_look_both_sides_changed_in_different_figures_takes_both() {
    let of = |works: &str, used: &str, past: &str| {
        looks(&format!(
            "\n    {{\"kind\": \"looks\", \"task\": \"S1\", \"rule\": \"bites\"{past}, \"figures\": {{\"works\": {{\"by_hand\": \"{works}\"}}{used}}}}}\n  "
        ))
    };
    let used = |w: &str| format!(", \"used\": {{\"by_hand\": \"{w}\"}}");
    let base = of("w", &used("u"), "");
    let past = ", \"past_cases\": \"none\"";
    assert_eq!(
        met(
            &base,
            &of("new", &used("u"), past),
            &of("w", &used("other"), "")
        ),
        Ok(of("new", &used("other"), past))
    );
    // one side took a figure out where the other reworded another
    assert_eq!(
        met(&base, &of("new", &used("u"), ""), &of("w", "", "")),
        Ok(of("new", "", ""))
    );
    let differently =
        Err("both sides changed the triggers entry looks S1 bites, differently".to_owned());
    for (ours, theirs) in [
        (of("x", &used("u"), ""), of("y", &used("u"), "")),
        (of("w", "", ""), of("w", &used("y"), "")),
        (
            of("w", &used("u"), ", \"past_cases\": \"one\""),
            of("w", &used("u"), past),
        ),
        (looks(&look("S1", "x")), of("w", &used("y"), "")),
    ] {
        assert_eq!(met(&base, &ours, &theirs), differently);
    }
}

// The lists that say how a rule is enforced and judged, and its numbers, are merged by entry too: a line one side added beside one the
// other reworded is no conflict (S2292). An object of the same key, a bracket in its words, stays text.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn every_list_of_an_ident_is_merged_by_entry() {
    let of = |key: &str, list: &[&str]| {
        format!(
            "{{\n  \"summary\": \"s\",\n  \"{key}\": [\n    {}\n  ]\n}}\n",
            list.join(",\n    ")
        )
    };
    let [a, b, new] = ["a", "b", "new"].map(|w| format!(r#"{{"kind": "tool", "what": "{w}"}}"#));
    for key in ["enforcement", "self_assessment", "triggers"] {
        let base = of(key, &[&a]);
        assert_eq!(
            met(&base, &of(key, &[&b]), &of(key, &[&a, &new])),
            Ok(of(key, &[&b, &new]))
        );
        // each side reworded the one line: which of the two stands is a choice
        assert_eq!(
            met(&base, &of(key, &[&b]), &of(key, &[&new])),
            Err(format!(
                "both sides took one {key} entry out and each wrote another"
            ))
        );
        // reworded alike, one side adding another
        assert_eq!(
            met(&base, &of(key, &[&b]), &of(key, &[&b, &new])),
            Ok(of(key, &[&b, &new]))
        );
    }
    let value =
        |name: &str, n: u8| format!(r#"{{"name": "{name}", "value": {n}, "date": "d{n}"}}"#);
    // two files may each hold a constant of one name
    let [one, two, more] = [value("ONE", 1), value("ONE", 2), value("ONE", 9)];
    let base = of("values", &[&one]);
    assert_eq!(
        met(&base, &of("values", &[&two]), &of("values", &[&one, &more])),
        Ok(of("values", &[&two, &more]))
    );
    assert_eq!(
        met(
            &base,
            &of("values", &[&two]),
            &of("values", &[&value("ONE", 3)])
        ),
        Err("both sides took one values entry out and each wrote another".to_owned())
    );
    let object = "{\n  \"enforcement\": {\"kind\": \"agent\", \"what\": \"reads [it]\"}\n}\n";
    assert_eq!(met(object, object, object), Ok(object.to_owned()));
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
