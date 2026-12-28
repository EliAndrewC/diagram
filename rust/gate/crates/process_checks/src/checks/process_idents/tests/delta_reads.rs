// What a builder's check reads (`--delta`): the idents, settings and task lines its change can move, and no others, since every builder
// waits on it several times a task; and that what the change can move is still refused where its files name nothing.

use std::path::Path;

use super::super::settings::BASELINE;
use super::super::{refs, tested, ASKED, DIR};
use super::layouts::new_ident;
use super::{ident, run, with, GOOD};
use crate::checks::tests::{based, commit, held as repo, put};

const CODE: &str = "rust/gate/crates/y/src/q.rs";
const TESTS: &str = "rust/gate/crates/y/src/q/tests.rs";

// The delta form's answer, and the wide reads it asked: `log`, `settings` (every file's) and `task lines` (a feature's).
fn reads(root: &Path) -> (crate::checks::Outcome, Vec<&'static str>) {
    ASKED.with(|a| a.borrow_mut().clear());
    let out = run(root, &["--delta"]);
    let mut wide = ASKED.with(|a| a.borrow().clone());
    wide.retain(|w| *w != "grep");
    (out, wide)
}

// Catches a small change's check reading develop's log for what is owed, every setting or every feature's task lines.
#[test]
fn a_small_change_reads_no_log_no_other_setting_and_no_task_line() {
    let root = repo("pi-delta-reads");
    let landings = "[{\"kind\": \"landings\", \"count\": 3, \"since\": \"2000-01-01\"}]";
    ident(&root, "SOME_RULE", &with("triggers", landings));
    put(&root, CODE, "fn q() {}\n");
    put(&root, "specs/open/features/901-a/tasks.md", "- [ ] T01 a\n");
    put(&root, "specs/open/features/902-b/tasks.md", "- [ ] T01 b\n");
    commit(&root);
    based(&root);
    put(&root, CODE, "fn q() { }\n");
    let (out, wide) = reads(&root);
    assert_eq!((out.code, wide), (0, vec![]), "{}", out.stderr);
    // a feature's own task file asks for that feature's lines and the standalone tasks', not the other feature's
    put(&root, "specs/open/features/901-a/tasks.md", "- [x] T01 a\n");
    assert_eq!(reads(&root).1, ["task lines", "task lines"]);
    // an ident's file asks for every feature's
    put(
        &root,
        &format!("{DIR}/SOME_RULE/history.md"),
        "- 2026-12-08: b.\n",
    );
    assert_eq!(reads(&root).1, ["task lines"; 3]);
}

// Catches a test added with no rule stated, in a file that names no ident, passing because no ident is named by the change.
#[test]
fn a_test_file_naming_no_ident_is_judged_by_the_ident_its_code_cites() {
    let root = repo("pi-delta-untold");
    for name in ["NEW_RULE", "OTHER_RULE"] {
        new_ident(&root, name);
        let card = "the rule's summary\n\n- `bites`: it bites.\n";
        put(&root, &format!("{DIR}/{name}/CLAUDE.md"), card);
    }
    let cited = super::cite("//", "NEW_RULE.bites");
    put(&root, CODE, &format!("{cited}fn q() {{}}\n"));
    put(&root, TESTS, "// none\n");
    for name in ["NEW_RULE", "OTHER_RULE"] {
        assert_eq!(run(&root, &["--refs", name]).code, 0);
    }
    commit(&root);
    based(&root);
    put(&root, TESTS, "#[test]\nfn untold() {}\n");
    let out = run(&root, &["--delta"]);
    assert_eq!(out.code, 1, "{}", out.stdout);
    let said = "names no rule of its card: untold";
    assert!(out.stderr.contains(said), "{}", out.stderr);
    let own = |files: &[&str]| {
        let files: Vec<String> = files.iter().map(|f| (*f).to_owned()).collect();
        refs::judged(&root, &files, &[]).map(|o| o.into_iter().collect::<Vec<_>>())
    };
    assert_eq!(own(&[TESTS]), Some(vec!["NEW_RULE".to_owned()]));
    // another crate's test, a suite of no guard and a page reach none; the tests' baseline may hold any ident's row
    assert_eq!(own(&["rust/gate/crates/z/src/q/tests.rs"]), Some(vec![]));
    assert_eq!(own(&["tests/hooks/test-q.sh"]), Some(vec![]));
    assert_eq!(own(&["docs/a.md"]), Some(vec![]));
    assert_eq!(own(&[tested::BASELINE]), None);
    // a file added reaches the ident naming it or a directory it made, and none naming a directory that stood
    let page = |text: &str| put(&root, &format!("{DIR}/OTHER_RULE/why.md"), text);
    let placed = |file: &str| {
        put(&root, file, "a\n");
        let files = [file.to_owned()];
        refs::judged(&root, &files, &files).unwrap().len()
    };
    page("Why: `docs/made`, `rust/gate/crates/y` and `docs/named.md`.\n");
    assert_eq!(placed("docs/named.md"), 1);
    assert_eq!(placed("docs/made/a.md"), 1);
    assert_eq!(placed("rust/gate/crates/y/new.txt"), 0);
}

// Catches a changed setting left unread where only a decision the change does not touch states its value.
#[test]
fn a_setting_changed_is_held_to_the_value_an_unchanged_decision_states() {
    let root = repo("pi-delta-value");
    let value = "[{\"value\": 4, \"at\": \"rust/gate/crates/y/src/q.rs:KEEP\"}]";
    ident(&root, "SOME_RULE", &with("values", value));
    let keep = |n: u32| format!("{}const KEEP: u32 = {n};\n", super::cite("//", "SOME_RULE"));
    put(&root, CODE, &keep(4));
    commit(&root);
    based(&root);
    put(&root, CODE, &keep(5));
    let (out, wide) = reads(&root);
    assert!(
        out.stderr.contains("differs from the literal 5"),
        "{}",
        out.stderr
    );
    assert!(wide.is_empty(), "{wide:?}");
    // the decision's own value changed, its code not
    put(&root, CODE, &keep(4));
    ident(
        &root,
        "SOME_RULE",
        &with("values", &value.replace('4', "6")),
    );
    let (out, wide) = reads(&root);
    assert!(
        out.stderr.contains("differs from the literal 4"),
        "{}",
        out.stderr
    );
    assert!(!wide.contains(&"settings"), "{wide:?}");
}

// Catches a partial reading judging what only the whole one settles: a new uncited setting, a baseline line whose setting went, and the
// baseline itself changed.
#[test]
fn every_setting_is_read_where_the_changed_files_do_not_settle_the_baseline() {
    let root = repo("pi-delta-settings");
    ident(&root, "SOME_RULE", GOOD);
    let row = |init: u32| {
        format!("{{\"file\":\"{CODE}\",\"name\":\"OLD\",\"kind\":\"rust\",\"init\":\"{init}\"}}\n")
    };
    put(&root, CODE, "const OLD: u32 = 4;\n");
    put(&root, BASELINE, &row(4));
    commit(&root);
    based(&root);
    let asks = |path: &str, text: &str, back: &str| {
        put(&root, path, text);
        let (out, wide) = reads(&root);
        put(&root, path, back);
        (out.code, wide)
    };
    let old = "const OLD: u32 = 4;\n";
    assert_eq!(asks(CODE, &format!("{old}\n"), old), (0, vec![]));
    let new = format!("{old}const NEW: u32 = 5;\n");
    assert_eq!(asks(CODE, &new, old), (1, vec!["settings"]));
    assert_eq!(asks(CODE, "fn q() {}\n", old), (1, vec!["settings"]));
    let both = row(4) + &row(9);
    assert_eq!(asks(BASELINE, &both, &row(4)), (1, vec!["settings"]));
}
