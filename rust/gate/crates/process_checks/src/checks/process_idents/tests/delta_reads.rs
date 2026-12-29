// What a builder's check reads (`--delta`): the idents, settings and task lines its change can move, and no others, since every builder
// waits on it several times a task; and that what the change can move is still refused where its files name nothing.

use std::path::Path;

use super::super::settings::BASELINE;
use super::super::{changed_since, refs, ASKED, DIR};
use super::layouts::new_ident;
use super::{ident, run, with, GOOD};
use crate::checks::tests::{based, commit, git, held as repo, put};

const CODE: &str = "rust/gate/crates/y/src/q.rs";
const TESTS: &str = "rust/gate/crates/y/src/q/tests.rs";

// The delta form's answer, and the wide reads it asked: `log`, `settings` and `citations` (every file's), `task lines` (a feature's) and
// `own files` (an ident's).
fn reads(root: &Path) -> (crate::checks::Outcome, Vec<&'static str>) {
    ASKED.with(|a| a.borrow_mut().clear());
    let out = run(root, &["--delta"]);
    let mut wide = ASKED.with(|a| a.borrow().clone());
    wide.retain(|w| !["grep", "diff"].contains(w));
    (out, wide)
}

// Catches a small change's check reading develop's log for what is owed, every setting or every feature's task lines.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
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
    // a task file changed is read itself, and no feature's others
    put(&root, "specs/open/features/901-a/tasks.md", "- [x] T01 a\n");
    assert_eq!(reads(&root).1, Vec::<&str>::new());
}

// Catches a small change's check asking git of the whole tree once for each of its readers.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
#[test]
fn git_is_asked_once_what_changed() {
    let root = repo("pi-delta-once");
    new_ident(&root, "NEW_RULE");
    put(&root, CODE, "fn q() {}\n");
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    commit(&root);
    based(&root);
    put(&root, CODE, "fn q() { }\n");
    let _ = karo_base::untracked::scans();
    ASKED.with(|a| a.borrow_mut().clear());
    assert_eq!(run(&root, &["--delta"]).code, 0);
    assert_eq!(karo_base::untracked::scans(), 1);
    assert_eq!(ASKED.with(|a| a.borrow().clone()), ["diff"]);
}

// Catches a file told twice, or not at all, where the change is read from the tree that the checks hand on.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
#[test]
fn a_tree_handed_on_tells_the_same_change_as_the_disk() {
    let dir = repo("pi-delta-handed");
    put(&dir, CODE, "fn q() {}\n");
    put(&dir, "gone.rs", "fn g() {}\n");
    commit(&dir);
    based(&dir);
    put(&dir, CODE, "fn q() { }\n");
    put(&dir, "new.rs", "fn n() {}\n");
    std::fs::remove_file(dir.join("gone.rs")).unwrap();
    let change = || {
        let (mut changed, mut placed) = changed_since(&dir, "HEAD").unwrap();
        changed.sort();
        placed.sort();
        (changed, placed)
    };
    let by_disk = change();
    assert_eq!(by_disk.1, ["gone.rs", "new.rs"]);
    // the reading a builder's checks hand on, as `builder-green.sh tree` makes it
    git(&dir, &["add", "-A"]);
    let read = format!("{} {}", git(&dir, &["write-tree"]).trim(), dir.display());
    git(&dir, &["reset", "-q"]);
    assert_eq!(karo_base::untracked::given(&read, change), by_disk);
}

// Catches every ticked line of the tree read for an entry added to a history, which can turn none red; and one missed that a change does:
// its task's entry taken out, or its decision new to the layout.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
#[test]
fn every_task_line_is_read_only_where_a_history_loses_a_task() {
    let root = repo("pi-delta-history");
    new_ident(&root, "NEW_RULE");
    let history = format!("{DIR}/NEW_RULE/history.md");
    let named = "- 2026-12-08: weighed (S7).\n";
    put(&root, &history, named);
    let task = "specs/closed/standalone-tasks/S7.md";
    let text = "---\nid: S7\ntitle: a change that changes NEW_RULE.bites\ntype: Tool\ndone: 2026-12-08\n---\n";
    put(&root, task, text);
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    commit(&root);
    based(&root);
    put(
        &root,
        &history,
        &format!("{named}- 2026-12-09: another (S8).\n"),
    );
    let (out, wide) = reads(&root);
    assert!(!wide.contains(&"task lines"), "{wide:?} {}", out.stderr);
    put(&root, &history, "- 2026-12-09: another (S8).\n");
    let (out, wide) = reads(&root);
    assert!(wide.contains(&"task lines"), "{wide:?}");
    let said = format!("{task}:1: standalone S7 changes NEW_RULE.bites");
    assert!(out.stderr.contains(&said), "{}", out.stderr);
    // the task's own file changed, its decision not
    put(&root, &history, named);
    put(&root, &task.replace("S7", "S9"), &text.replace("S7", "S9"));
    let (out, wide) = reads(&root);
    assert!(
        out.stderr.contains("S9 changes NEW_RULE.bites"),
        "{}",
        out.stderr
    );
    assert!(!wide.contains(&"task lines"), "{wide:?}");
    std::fs::remove_file(root.join(task.replace("S7", "S9"))).unwrap();
    // the decision's card new since the base
    std::fs::remove_file(root.join(format!("{DIR}/NEW_RULE/why.md"))).unwrap();
    commit(&root);
    based(&root);
    put(&root, &format!("{DIR}/NEW_RULE/why.md"), "why\n");
    assert!(reads(&root).1.contains(&"task lines"));
}

// Catches a decision taken away with its citers unread, since its stored list, which names them, went with it.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
#[test]
fn every_citation_is_read_where_a_decision_goes() {
    let root = repo("pi-delta-gone");
    new_ident(&root, "NEW_RULE");
    put(
        &root,
        CODE,
        &format!("{}fn q() {{}}\n", super::cite("//", "NEW_RULE")),
    );
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    commit(&root);
    based(&root);
    std::fs::remove_dir_all(root.join(format!("{DIR}/NEW_RULE"))).unwrap();
    let (out, wide) = reads(&root);
    assert!(wide.contains(&"citations"), "{wide:?}");
    let said = format!("{CODE}:1 cites NEW_RULE, which has no directory");
    assert!(out.stderr.contains(&said), "{}", out.stderr);
}

// Catches a test added with no rule stated, in a file that names no ident, passing because no ident is named by the change.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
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
        let own = refs::moves(&root, "HEAD", &files, &[]).judged;
        own.into_iter().collect::<Vec<_>>()
    };
    assert_eq!(own(&[TESTS]), vec!["NEW_RULE".to_owned()]);
    // so too where the list is of another form than the tool writes, and has no lines to tell it by
    let list = root.join(format!("{DIR}/NEW_RULE/refs.json"));
    let ours = std::fs::read_to_string(&list).unwrap();
    let whole: serde_json::Value = serde_json::from_str(&ours).unwrap();
    std::fs::write(&list, whole.to_string()).unwrap();
    assert_eq!(own(&[TESTS]), vec!["NEW_RULE".to_owned()]);
    std::fs::write(&list, ours).unwrap();
    // another crate's test, a suite of no guard and a page reach none
    assert_eq!(
        own(&["rust/gate/crates/z/src/q/tests.rs"]),
        Vec::<String>::new()
    );
    assert_eq!(own(&["tests/hooks/test-q.sh"]), Vec::<String>::new());
    assert_eq!(own(&["docs/a.md"]), Vec::<String>::new());
    // a file added reaches the ident naming it or a directory it made, and none naming a directory that stood
    let page = |text: &str| put(&root, &format!("{DIR}/OTHER_RULE/why.md"), text);
    let placed = |file: &str| {
        put(&root, file, "a\n");
        let files = [file.to_owned()];
        refs::moves(&root, "HEAD", &files, &files).judged.len()
    };
    page("Why: `docs/made`, `rust/gate/crates/y` and `docs/named.md`.\n");
    assert_eq!(placed("docs/named.md"), 1);
    assert_eq!(placed("docs/made/a.md"), 1);
    assert_eq!(placed("rust/gate/crates/y/new.txt"), 0);
}

// Catches a changed setting left unread where only a decision the change does not touch states its value.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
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

// Catches every setting read for a new uncited one or a baseline line whose setting went, each refused still, and a changed baseline
// judged by less than all.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
#[test]
fn every_setting_is_read_where_the_baseline_itself_changed_alone() {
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
    assert_eq!(asks(CODE, &new, old), (1, vec![]));
    assert_eq!(asks(CODE, "fn q() {}\n", old), (1, vec![]));
    let both = row(4) + &row(9);
    assert_eq!(asks(BASELINE, &both, &row(4)), (1, vec!["settings"]));
}

// Catches every file of a decision judged again where a change only names it, edits the code citing it or holds the list the check itself
// wrote; and one passed over whose own files the change moves: by an edit there, by a path they name added, or with no list to tell it by.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
#[test]
fn a_decision_is_judged_whole_only_where_its_own_files_move() {
    let root = repo("pi-delta-inside");
    for name in ["NEW_RULE", "OTHER_RULE"] {
        new_ident(&root, name);
    }
    let own = |file: &str| format!("{DIR}/NEW_RULE/{file}");
    put(&root, &own("why.md"), "Why: `docs/made.md`.\n");
    let cited = super::cite("//", "NEW_RULE");
    put(&root, CODE, &format!("{cited}fn q() {{}}\n"));
    for name in ["NEW_RULE", "OTHER_RULE"] {
        assert_eq!(run(&root, &["--refs", name]).code, 0);
    }
    commit(&root);
    based(&root);
    let told = |files: &[&str], placed: &[&str]| {
        let owned = |files: &[&str]| files.iter().map(|f| (*f).to_owned()).collect::<Vec<_>>();
        let moves = refs::moves(&root, "HEAD", &owned(files), &owned(placed));
        assert!(moves.judged.contains("NEW_RULE"), "{files:?}");
        (moves.inside.contains("NEW_RULE"), moves.inside.len())
    };
    assert_eq!(told(&[CODE], &[]), (false, 0));
    assert_eq!(told(&[CODE, &own("refs.json")], &[]), (false, 0));
    assert_eq!(told(&[&own("why.md")], &[]), (true, 1));
    put(&root, "docs/made.md", "a\n");
    assert_eq!(told(&["docs/made.md"], &["docs/made.md"]), (true, 1));
    std::fs::remove_file(root.join(own("refs.json"))).unwrap();
    assert_eq!(told(&[CODE, &own("refs.json")], &[]), (true, 1));
}

// Catches a fault that a changed file makes of a decision passed over because the decision's own files stand: a rule named that it has
// not, the last test gone that an entry of its list covers, by its file or by a directory, and a value's comment that comes to say it was measured. A fault that stood in
// a file the change leaves alone stays the landing's.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
#[test]
fn what_a_changed_file_says_of_a_decision_left_alone_is_refused() {
    let root = repo("pi-delta-outside");
    new_ident(&root, "NEW_RULE");
    let at = format!("{DIR}/NEW_RULE/ident.json");
    let text = std::fs::read_to_string(root.join(&at)).unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&text).unwrap();
    let away = "rust/gate/crates/y/src/away/tests.rs";
    let under = "rust/gate/crates/y/src/q/tests/";
    v["untested_by_design"] = serde_json::json!([
        {"tests": format!("{TESTS}::older"), "why": "a seam"},
        {"tests": away, "why": "a seam"},
        {"tests": under, "why": "a seam"},
    ]);
    v["values"] = serde_json::json!([{"name": "keep", "value": 4, "date": "2026-12-08", "measurement": null, "at": format!("{CODE}:KEEP")}]);
    put(&root, &at, &v.to_string());
    let cited = super::cite("//", "NEW_RULE");
    let code = format!("// Kept.\n{cited}const KEEP: u32 = 4;\n");
    let tests = "#[test]\nfn older() {}\n";
    put(&root, CODE, &code);
    put(&root, TESTS, tests);
    let (one, two) = (format!("{under}one.rs"), format!("{under}two.rs"));
    for file in [&one, &two] {
        put(&root, file, tests);
    }
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    commit(&root);
    based(&root);
    let told = |file: &str, text: &str, back: &str| {
        put(&root, file, text);
        let out = run(&root, &["--delta"]);
        put(&root, file, back);
        assert!(!out.stderr.contains(away), "{}", out.stderr);
        (out.code, out.stderr)
    };
    assert_eq!(told(CODE, &format!("{code}\n"), &code), (0, String::new()));
    let said = told(CODE, &format!("{code}// NEW_RULE.lost\n"), &code).1;
    assert!(
        said.contains(&format!("{CODE}:4 names NEW_RULE.lost")),
        "{said}"
    );
    let said = told(CODE, &format!("// Measured 2026-12-08.\n{code}"), &code).1;
    assert!(said.contains("says it was measured"), "{said}");
    let said = told(TESTS, "// none\n", tests).1;
    assert!(
        said.contains(&format!("{TESTS}::older names no test")),
        "{said}"
    );
    // a directory's entry holds while one test of it stands, and falls with the last, or with the citation of the code they test
    let empty = format!("entry {under} names no test");
    assert_eq!(told(&one, "// none\n", tests), (0, String::new()));
    let bare = told(CODE, "// Kept.\nconst KEEP: u32 = 4;\n", &code).1;
    assert!(bare.contains(&empty), "{bare}");
    std::fs::remove_file(root.join(&one)).unwrap();
    assert_eq!(run(&root, &["--delta"]).code, 0);
    std::fs::remove_file(root.join(&two)).unwrap();
    let said = run(&root, &["--delta"]).stderr;
    assert!(said.contains(&empty), "{said}");
}
