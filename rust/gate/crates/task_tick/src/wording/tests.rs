// The wording-only check: a declared wording-only task is refused when a commit since its start changed what runs, a `.py` file's comment
// among it.

mod e2e;

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, plan_files, put};
use serde_json::json;

use super::{hand_in_refusal, refusal, started};
use crate::tests::{held_repo, root_of};

const SECTION: &str = "## T01 x\n\n#### T01 Decisions\n\n**Wording only.** the words\n";

fn start(root: &Path, utc: &serde_json::Value) {
    let row = json!({"feature": "9001-x", "task": "T01", "utc": utc});
    let other = json!({"feature": "9001-x", "task": "T02", "utc": "later"});
    std::fs::write(
        root.join(".git/task-starts.jsonl"),
        format!("{row}\nnot json\n{other}\n"),
    )
    .unwrap();
}

// `rel` committed at the first second of 2030.
fn commit_at(root: &Path, rel: &str, text: &str) {
    put(root, rel, text);
    git(root, &["add", "-A"]);
    let done = karo_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["commit", "-qm", "c"])
            .env("GIT_COMMITTER_DATE", "@1893456000 +0000")
            .env("GIT_AUTHOR_DATE", "@1893456000 +0000"),
    )
    .unwrap()
    .status;
    assert!(done.success());
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_wording_only_task_is_refused_only_for_a_change_in_what_runs() {
    let dir = held_repo("wording");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    let ask = |section: Option<&str>| refusal(&root, &d, "T01", section).unwrap();
    assert_eq!(ask(None), "");
    assert_eq!(ask(Some("## T01 x\n")), "");
    assert!(ask(Some(SECTION)).contains("has no `make task-start`"));
    start(&root, &json!(null));
    assert!(ask(Some(SECTION)).contains("has no `make task-start`"));
    for falsy in [json!(0), json!([]), json!({})] {
        start(&root, &falsy);
        assert!(ask(Some(SECTION)).contains("has no `make task-start`"));
    }
    std::fs::write(
        root.join(".git/task-starts.jsonl"),
        "{\"feature\": \"9001-x\", \"task\": \"T01\"}\n",
    )
    .unwrap();
    assert!(ask(Some(SECTION)).contains("has no `make task-start`"));
    start(&root, &json!("2029-12-31T00:00:00Z"));
    assert_eq!(ask(Some(SECTION)), "");
}

// A repository whose wording-only task T01 started before the commits the test makes. The cases of the commits since a start are tests of
// their own, because one test holding them all is slow.
fn started_before(tag: &str) -> (karo_os::tempdir::TempDir, std::path::PathBuf) {
    let dir = held_repo(tag);
    let root = root_of(&dir);
    start(&root, &json!("2029-12-31T00:00:00Z"));
    (dir, root)
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn the_feature_s_records_and_a_glossary_entry_change_nothing_that_runs() {
    let (_dir, root) = started_before("wording-calm");
    let d = root.join("specs/open/features/9001-x");
    let ask = |section: Option<&str>| refusal(&root, &d, "T01", section).unwrap();
    // the feature's records and a glossary entry change nothing that runs
    commit_at(&root, "specs/open/features/9001-x/notes.md", "n\n");
    commit_at(
        &root,
        "map-data/interactive/assets/glossary/20000/20700-w.json",
        "{}\n",
    );
    // a saved measurement is a record, whichever home it stands in
    commit_at(
        &root,
        "docs/process/NO_POLLING/measurements/2026-12-22/a/results.md",
        "n\n",
    );
    assert_eq!(ask(Some(SECTION)), "");
}

// `dev/` holds no records now, so a file there is as any other.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_file_under_dev_changes_what_runs() {
    let (_dir, root) = started_before("wording-dev");
    let d = root.join("specs/open/features/9001-x");
    commit_at(&root, "dev/r.md", "n\n");
    let said = refusal(&root, &d, "T01", Some(SECTION)).unwrap();
    assert!(said.contains("but dev/r.md changed in what runs"), "{said}");
}

// A `.py` file's comment is a change in what runs, because every file a commit changed is, but for the few kinds `wording_free` names.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_python_comment_changes_what_runs() {
    let (_dir, root) = started_before("wording-comment");
    let d = root.join("specs/open/features/9001-x");
    commit_at(&root, "scripts/a.py", "x = 1 # a comment\n");
    let said = refusal(&root, &d, "T01", Some(SECTION)).unwrap();
    assert!(said.contains("but scripts/a.py changed in what runs"));
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn code_a_new_file_and_anything_else_change_what_runs_until_a_later_start() {
    let (_dir, root) = started_before("wording-moved");
    let d = root.join("specs/open/features/9001-x");
    let ask = |section: Option<&str>| refusal(&root, &d, "T01", section).unwrap();
    // code does, and a new file, and anything else
    commit_at(&root, "docs/x.md", "d\n");
    commit_at(&root, "scripts/a.py", "x = 2\n");
    let said = ask(Some(SECTION));
    assert!(said.contains("but scripts/a.py changed in what runs"));
    // a start after the commits reads none of them
    start(&root, &json!("2031-01-01T00:00:00Z"));
    assert_eq!(ask(Some(SECTION)), "");
    // a start's time not text is read as Python's `str` of it, `True`, a date git takes for the time it is asked: the commits of 2030 are
    // after it
    start(&root, &json!(true));
    let was = karo_os::spawn::answering(Some(std::rc::Rc::new(|cmd, _| {
        cmd.get_args().find(|a| *a == "--since=True")?;
        let words = cmd.get_args().map(|a| match a.to_str() {
            Some("--since=True") => "--since=2029-12-31T00:00:00Z".as_ref(),
            _ => a,
        });
        karo_gate_core::spawn::output(std::process::Command::new("git").args(words)).ok()
    })));
    let said = ask(Some(SECTION));
    karo_os::spawn::answering(was);
    assert!(said.contains("changed in what runs"), "{said}");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn what_python_raised_raises() {
    let dir = held_repo("wording-raise");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    std::fs::write(root.join(".git/task-starts.jsonl"), "[1]\n").unwrap();
    assert!(refusal(&root, &d, "T01", Some(SECTION)).is_err());
    std::fs::write(root.join(".git/task-starts.jsonl"), [0xff]).unwrap();
    assert!(refusal(&root, &d, "T01", Some(SECTION)).is_err());
    // outside a repository there is no start log
    assert_eq!(started(&dir, "9001-x", "T01").unwrap(), json!(""));
}

// At the hand-in the tree's changed paths stand in for the commits since the start: a path beyond wording refuses with no start asked, the
// records and a glossary entry pass, and no start is owed for them, since no commit is read (494 T13, handed in under T12).
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn at_the_hand_in_the_tree_s_changed_paths_are_read_in_place_of_the_commits() {
    let dir = held_repo("wording-hand-in");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    let paths = |p: &[&str]| p.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let ask = |section: Option<&str>, changed: &[String]| {
        hand_in_refusal(&root, &d, "T01", section, changed)
    };
    let runs = paths(&[
        "specs/open/features/9001-x/plan.md",
        "docs/process/X/history.md",
    ]);
    assert_eq!(ask(None, &runs), "");
    let said = ask(Some(SECTION), &runs);
    let off = "but docs/process/X/history.md changed in what runs";
    assert!(said.contains(off), "{said}");
    assert!(said.ends_with("then run make builder-done again"), "{said}");
    let words = paths(&[
        "specs/open/features/9001-x/plan.md",
        "map-data/interactive/assets/glossary/w.json",
        "map-data/interactive/assets/glossary/w.json",
    ]);
    assert_eq!(ask(Some(SECTION), &words), "");
    // the tick by hand has commits to find, so it still asks for one
    let said = refusal(&root, &d, "T01", Some(SECTION)).unwrap();
    let start_it = "has no `make task-start` to read its commits from - start it (make task-start F=9001-x T=T01), then tick";
    assert!(said.contains(start_it), "{said}");
    // but not where its own hand-in names them
    commit_at(&root, "specs/open/features/9001-x/plan.md", "words\n");
    let own = git(&root, &["rev-parse", "HEAD"]);
    handed(&root, &[("9001 T01", &own)]);
    assert_eq!(refusal(&root, &d, "T01", Some(SECTION)).unwrap(), "");
}

// The pool's log at `root` holding a hand-in `done` line naming `detail` with `commit`, beside a brief line and a fix-up's line.
fn handed(root: &Path, lines: &[(&str, &str)]) {
    let mut text = String::from(
        "{\"event\": \"brief\", \"tree\": \"/b\", \"detail\": \"9001 T01\"}\nnot json\n",
    );
    for (detail, commit) in lines {
        let row = json!({"event": "done", "tree": "/b", "detail": detail, "commit": commit, "handed_in": true});
        text.push_str(&row.to_string());
        text.push('\n');
    }
    let fix_up = json!({"event": "done", "tree": "/b", "detail": "main r1", "commit": "0", "repair_of": "r1"});
    text.push_str(&fix_up.to_string());
    text.push('\n');
    std::fs::write(root.join(".git/builder-pool.log"), text).unwrap();
}

// A handed-in task's own done commits are read, never the window since its start: another task's hand-in committed after it changes nothing
// of its own, its own commit beyond wording refuses, and a repair's done line for it is read beside the first.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_handed_in_task_is_read_by_its_own_done_commits_not_the_window() {
    let (_dir, root) = started_before("wording-own");
    let d = root.join("specs/open/features/9001-x");
    let ask = || refusal(&root, &d, "T01", Some(SECTION)).unwrap();
    commit_at(&root, "specs/open/features/9001-x/plan.md", "words\n");
    let own = git(&root, &["rev-parse", "HEAD"]);
    commit_at(&root, "scripts/b.rs", "fn other() {}\n");
    let other = git(&root, &["rev-parse", "HEAD"]);
    handed(&root, &[("9001 T01", &own), ("9001 T02", &other)]);
    assert_eq!(ask(), "");
    // a hand-in of several tasks, and another feature's task named as its own, read as T01's
    handed(&root, &[("9001 T05,T01", &own), ("9002 T01", &other)]);
    assert_eq!(ask(), "");
    handed(&root, &[("9002 T03,9001:T01", &own)]);
    assert_eq!(ask(), "");
    // its own hand-in, or its repair's, beyond wording refuses
    handed(&root, &[("9001 T01", &own), ("9001 T01", &other)]);
    assert!(ask().contains("but scripts/b.rs changed in what runs"));
    // no done line names it: the commits since its start
    handed(&root, &[("9001 T02", &own)]);
    assert!(ask().contains("but scripts/b.rs changed in what runs"));
}

// A tick asked with the tree's changed paths (`Ask::changed`, the hand-in's own tick) reads them in place of the commits since the start,
// which at a hand-in hold every hand-in on `staging` since, so a wording-only task is judged by its own work.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_tick_given_the_tree_s_changed_paths_reads_them_in_place_of_the_commits() {
    let (_dir, root) = started_before("wording-tick-changed");
    let d = root.join("specs/open/features/9001-x");
    plan_files(&root.join("specs/open/features/9001-x"), SECTION);
    commit_at(&root, "scripts/b.rs", "fn other() {}\n");
    let mut ask = crate::ask::ask(&root, &d, "T01", "n");
    let why = |ask: &crate::tick::Ask| crate::tick::refusal::refusal(ask, false, false).unwrap().0;
    let said = why(&ask);
    let off = said.contains("but scripts/b.rs changed in what runs");
    assert!(off, "{said}");
    ask.changed = Some(vec![
        "specs/open/features/9001-x/tasks/F9001.T01.md".to_owned()
    ]);
    let said = why(&ask);
    assert!(!said.contains("changed in what runs"), "{said}");
}

// Catches a standalone task, whose section stands in its own file and whose home has no plan.md, ticked with its section unread.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_standalone_task_s_section_is_read_from_its_own_file() {
    let (_dir, root) = started_before("wording-tick-standalone");
    let d = root.join("specs/open/standalone-tasks");
    let section = SECTION.replace("T01", "S1");
    let text = format!("---\nid: S1\ntitle: a\ntype: Lane\n---\n\n{section}");
    put(&root, "specs/open/standalone-tasks/S1.md", &text);
    let mut ask = crate::ask::ask(&root, &d, "S1", "n");
    ask.changed = Some(vec!["scripts/b.rs".to_owned()]);
    let said = crate::tick::refusal::refusal(&ask, false, false).unwrap().0;
    let off = said.contains("but scripts/b.rs changed in what runs");
    assert!(off, "{said}");
}

const CHECKLIST: &str = "## T01 x\n\n### T01 Filing checklist (in place of the plan review)\n\n1. **Every figure the line names.** Both, in results.md.\n2. **The population and the share sampled.** All of it, none sampled.\n3. **What it must run before.** Nothing waits on it.\n4. **What is left and where filed.** Nothing left.\n";

// A task whose filing checklist stands in place of its plan review is refused, at its hand-in and its tick, for code its work changed;
// documents, records and measurement scripts pass.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_checklist_s_task_is_refused_for_code_and_not_for_a_document() {
    karo_project::testkit::shop();
    let (_dir, root) = started_before("checklist");
    let d = root.join("specs/open/features/9001-x");
    let paths = |p: &[&str]| p.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let ask =
        |changed: &[&str]| hand_in_refusal(&root, &d, "T01", Some(CHECKLIST), &paths(changed));
    let free = [
        "specs/open/features/9001-x/plan.md",
        "docs/process/NO_POLLING/measurements/2026-12-18/x/count.py",
        "docs/process/X/history.md",
        // a page read for the work appends to it
        karo_project::here().file("attempts-log").unwrap(),
    ];
    assert_eq!(ask(&free), "");
    for code in [
        "rust/a.rs",
        "Makefile",
        ".settings/switches.toml",
        ".claude/agents/b.md",
        "docs/instructions/builder/common.md",
        "rust/gate/crates/plan/CLAUDE.md",
    ] {
        let said = ask(&["specs/open/features/9001-x/plan.md", code]);
        let words =
            format!("T01's filing checklist is for work that lands no code, but {code} changed");
        assert!(said.contains(&words), "{said}");
        assert!(said.ends_with("then run make builder-done again"), "{said}");
    }
    commit_at(&root, "docs/process/X/history.md", "words\n");
    assert_eq!(refusal(&root, &d, "T01", Some(CHECKLIST)).unwrap(), "");
    commit_at(&root, "rust/a.rs", "fn a() {}\n");
    let said = refusal(&root, &d, "T01", Some(CHECKLIST)).unwrap();
    assert!(said.contains("but rust/a.rs changed"), "{said}");
    assert!(said.ends_with("then tick"), "{said}");
}

// Catches a change of comments alone refused as code: at the hand-in the tree is read against its HEAD, at the tick each commit against
// its own parent.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_checklist_s_task_may_change_comments_alone() {
    let (_dir, root) = started_before("checklist-comments");
    let d = root.join("specs/open/features/9001-x");
    commit_at(&root, "rust/a.rs", "fn a() {}\n");
    let ticked = |text: &str| {
        commit_at(&root, "rust/a.rs", text);
        let own = git(&root, &["rev-parse", "HEAD"]);
        handed(&root, &[("9001 T01", &own)]);
        refusal(&root, &d, "T01", Some(CHECKLIST)).unwrap()
    };
    let changed = ["rust/a.rs".to_owned()];
    let ask = || hand_in_refusal(&root, &d, "T01", Some(CHECKLIST), &changed);
    put(&root, "rust/a.rs", "// why\nfn a() {}\n");
    assert_eq!(ask(), "");
    assert_eq!(ticked("// why\nfn a() {}\n"), "");
    put(&root, "rust/a.rs", "// why\nfn b() {}\n");
    assert!(ask().contains("but rust/a.rs changed"));
    assert!(ticked("// why\nfn b() {}\n").contains("but rust/a.rs changed"));
}

// A task its builder's brief handed out and never started is read from that brief at the tick, whose commits are then those since
// the brief: no brief names `make task-start`, so a builder cannot be refused for the want of one. A brief of another task or
// feature, and a brief line with no time, are no start; the task's own start is read before its brief.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn a_briefed_task_never_started_is_read_from_its_brief() {
    let dir = held_repo("wording-briefed");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    let brief = |detail: &str, utc: &serde_json::Value| {
        let row =
            json!({"utc": utc, "event": "brief", "tree": "/b", "detail": detail, "kind": "fix"});
        let take = json!({"utc": "2029-01-01T00:00:00Z", "event": "take", "tree": "/b", "detail": "9001 T01"});
        std::fs::write(
            root.join(".git/builder-pool.log"),
            format!("{take}\n{row}\n"),
        )
        .unwrap();
    };
    let tick = || refusal(&root, &d, "T01", Some(CHECKLIST)).unwrap();
    let at = json!("2029-12-31T00:00:00Z");
    for (detail, utc) in [
        ("9001 T02", &at),
        ("9002 T01", &at),
        ("9001 T01", &json!(null)),
    ] {
        brief(detail, utc);
        assert!(tick().contains("has no `make task-start`"), "{detail}");
    }
    brief("9001 T01", &at);
    assert_eq!(tick(), "");
    // a bundle's member too
    brief("9001 T05,T01", &at);
    assert_eq!(tick(), "");
    // it writes no start of its own
    assert!(!root.join(".git/task-starts.jsonl").exists());
    // the tick reads the commits since the brief...
    commit_at(&root, "rust/a.rs", "fn a() {}\n");
    let said = tick();
    assert!(said.contains("but rust/a.rs changed"), "{said}");
    // ...and since the task's own start where it has one
    start(&root, &json!("2031-01-01T00:00:00Z"));
    assert_eq!(tick(), "");
}
