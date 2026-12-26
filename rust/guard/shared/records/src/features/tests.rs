// The state rule, the tags and the holding box over scratch feature directories.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::*;
use l7r_os::tempdir::TempDir;
use l7r_os::tool::ask;

// Where the vocabulary stands in a tree.
const VOCAB_AT: &str = ".tooling/affects.json";

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// A scratch git repository, its path canonical.
fn repo(tag: &str) -> (TempDir, PathBuf) {
    let d = TempDir::new(&format!("guard-features-{tag}"));
    let at = d.canonicalize().unwrap();
    assert!(l7r_os::testkit::git::run(&at.to_string_lossy(), &["init", "-q"]).ok());
    (d, at)
}

fn vocab() -> Vocabulary {
    Vocabulary {
        stage: vec![
            ("hamlet".to_owned(), Some("now".to_owned())),
            ("village".to_owned(), Some("village".to_owned())),
            ("town".to_owned(), Some("town".to_owned())),
            ("odd".to_owned(), None),
        ],
        aliases: vec![(
            "every tier".to_owned(),
            vec!["town".to_owned(), "village".to_owned(), "nope".to_owned()],
        )],
        placeholders: vec![("village".to_owned(), json!("380-v"))],
    }
}

#[test]
fn a_path_reads_as_python_reads_it() {
    assert_eq!(py_path(""), PathBuf::from("."));
    assert_eq!(py_path("./a//b/./c/"), PathBuf::from("a/b/c"));
    assert_eq!(py_parent(Path::new("a/b")), PathBuf::from("a"));
    assert_eq!(py_parent(Path::new("a")), PathBuf::from("."));
    assert_eq!(py_parent(Path::new("/")), PathBuf::from("/"));
    assert_eq!(py_name(Path::new("specs/open/features/9-x")), "9-x");
    assert_eq!(py_name(Path::new("/")), "");
}

#[test]
fn lines_split_where_python_splits_them() {
    assert_eq!(
        splitlines("a\r\nb\rc\x0bd\u{2028}e\n"),
        ["a", "b", "c", "d", "e"]
    );
    assert_eq!(splitlines("a\n\nb"), ["a", "", "b"]);
    assert!(splitlines("").is_empty());
}

#[test]
fn a_file_is_read_with_its_line_ends_translated_and_bad_bytes_replaced() {
    let (_d, at) = repo("read");
    std::fs::write(at.join("f"), b"a\r\nb\rc\xff").unwrap();
    assert_eq!(read_text(&at.join("f")).unwrap(), "a\nb\nc\u{fffd}");
    assert!(read_text(&at.join("missing")).is_err());
    assert_eq!(text_if_file(&at.join("missing")).unwrap(), "");
}

#[test]
fn the_vocabulary_is_read_in_the_files_order() {
    let (_d, at) = repo("vocab");
    assert_eq!(vocabulary(&at).unwrap(), Vocabulary::default());
    put(
        &at,
        VOCAB_AT,
        r#"{"tags": {"b": {"stage": "now"}, "a": {"stage": 3}}, "aliases": {"x": ["a", 1], "y": "ab"}, "placeholders": {"village": "380-v"}}"#,
    );
    let v = vocabulary(&at).unwrap();
    assert_eq!(
        v.stage,
        [
            ("b".to_owned(), Some("now".to_owned())),
            ("a".to_owned(), None)
        ]
    );
    assert_eq!(v.aliases[0].1, ["a", "1"]);
    assert_eq!(v.aliases[1].1, ["a", "b"]);
    assert_eq!(v.placeholder("village"), Some(&json!("380-v")));
    assert_eq!(v.placeholder("town"), None);
    for (bad, says) in [
        ("{\"aliases\": {\"x\": 3}}", "TypeError"),
        ("{\"tags\": {\"a\": {}}}", "KeyError"),
        ("[]", "AttributeError"),
        ("not json", "JSONDecodeError"),
    ] {
        put(&at, VOCAB_AT, bad);
        assert!(vocabulary(&at).unwrap_err().contains(says), "{bad}");
    }
    std::fs::write(at.join(VOCAB_AT), b"\xff").unwrap();
    assert!(vocabulary(&at).unwrap_err().contains("UnicodeDecodeError"));
    std::fs::remove_file(at.join(VOCAB_AT)).unwrap();
    std::fs::create_dir_all(at.join(VOCAB_AT)).unwrap();
    assert_eq!(vocabulary(&at).unwrap(), Vocabulary::default());
}

#[test]
fn an_unreadable_vocabulary_raises() {
    let (_d, at) = repo("vocab-unreadable");
    put(&at, VOCAB_AT, "{}");
    std::os::unix::fs::symlink(at.join("nowhere"), at.join("dangling")).unwrap();
    std::fs::remove_file(at.join(VOCAB_AT)).unwrap();
    std::os::unix::fs::symlink("/proc/self/mem", at.join(VOCAB_AT)).unwrap();
    assert!(vocabulary(&at).is_err());
}

#[test]
fn the_tags_expand_aliases_once_each_and_name_the_unknown() {
    let v = vocab();
    let (known, unknown) = affects("# T\n\n**Affects**: Hamlet, every tier, town, , NOPE\n", &v);
    assert_eq!(known, ["hamlet", "town", "village"]);
    assert_eq!(unknown, ["nope"]);
    assert_eq!(affects("**Affects:** odd\n", &v).0, ["odd"]);
    assert_eq!(affects("no line\n", &v), (Vec::new(), Vec::new()));
    assert_eq!(derived_stage(&known, &v), "now");
    assert_eq!(
        derived_stage(&["town".to_owned(), "village".to_owned()], &v),
        "village"
    );
    assert_eq!(derived_stage(&["odd".to_owned()], &v), "");
}

#[test]
fn an_owed_at_line_names_a_stage_or_nothing() {
    assert_eq!(owed_at("**Owed at**: Town - the GM said so\n"), "town");
    assert_eq!(owed_at("**Owed at:** village, then\n"), "village");
    assert_eq!(owed_at("**Owed at**: capital\n"), "capital");
    assert_eq!(owed_at("**Owed at**: someday\n"), "");
    assert_eq!(owed_at("nothing\n"), "");
}

// A landed feature whose one open box is the GM's review, with no gm-review.jsonl row left unreviewed, has nothing for the GM to
// review and reads closed, or it would stand under IN PROGRESS for good. An unreviewed row keeps it `done - GM review pending`.
// Asserts GM_REVIEW_AFTER_LANDING.pending_state.
#[test]
fn a_feature_whose_one_open_box_is_the_gm_review_with_no_row_to_review_is_closed() {
    let (_d, at) = repo("gm-box");
    let d = at.join("specs/open/features/431-x");
    let pending = |d: &Path| {
        let f = feature(d, &vocab()).unwrap();
        (f.state, f.why)
    };
    let want = || {
        (
            "closed".to_owned(),
            "every task ticked; no GM row to review".to_owned(),
        )
    };
    l7r_os::testkit::tasks::put(
        &d,
        "- [x] T01 a\n- [ ] GM review (make gm-reviewed F=431) [lands-open]\n",
    );
    // no gm-review.jsonl at all
    assert_eq!(pending(&d), want());
    // every row reviewed
    put(&d, "gm-review.jsonl", "{\"row\": 1, \"reviewed\": 1}\n\n");
    assert_eq!(pending(&d), want());
    // the ticked tasks archived, the GM's box left in tasks.md
    l7r_os::testkit::tasks::put(&d, "- [ ] GM review (make gm-reviewed F=431)\n");
    put(&d, "tasks-done.md", "# done\n\n- [x] T01 a\n");
    assert_eq!(pending(&d), want());
    // the box twice is no more to do than the box once
    let twice = "- [ ] GM review (make gm-reviewed F=431)\n- [ ] GM review\n";
    l7r_os::testkit::tasks::put(&d, twice);
    assert_eq!(pending(&d), want());
    assert_eq!(
        gm_boxes_ticked(twice),
        "- [x] GM review (make gm-reviewed F=431)\n- [x] GM review\n"
    );
    // a row the GM has not reviewed: his review is pending
    put(
        &d,
        "gm-review.jsonl",
        "{\"row\": 1, \"reviewed\": 1}\n{\"row\": 2}\n",
    );
    assert_eq!(
        pending(&d),
        (
            "done - GM review pending".to_owned(),
            "make gm-reviewed F=431".to_owned()
        )
    );
    std::fs::remove_file(d.join("gm-review.jsonl")).unwrap();
    // a task beside the GM's box is still work
    l7r_os::testkit::tasks::put(
        &d,
        "- [ ] T02 b\n- [ ] GM review (make gm-reviewed F=431)\n",
    );
    assert_eq!(state(&d).unwrap(), "in progress");
    // one open box that is not the GM's, no row: in progress
    l7r_os::testkit::tasks::put(&d, "- [ ] T02 b\n");
    assert_eq!(state(&d).unwrap(), "in progress");
    assert!(gm_box_open("- [ ] GM review\n"));
    assert!(!gm_box_open(
        "- [x] GM review\n- [ ] GM reviewer\n  - [ ] GM review\n"
    ));
}

// Catches the GM's box counted as a feature's task: with no other the feature would read done while the box is open and closed once it is
// ticked, though no work was ever filed.
// Asserts GM_REVIEW_AFTER_LANDING.pending_state.
#[test]
fn a_feature_with_no_task_but_the_gms_box_stays_filed() {
    let (_d, at) = repo("gm-alone");
    let d = at.join("specs/open/features/432-y");
    put(&d, "gm-review.jsonl", "{\"row\": 1}\n");
    for mark in [" ", "x", "X"] {
        let text = format!("# Tasks\n\n- [{mark}] GM review (make gm-reviewed F=432)\n");
        l7r_os::testkit::tasks::put(&d, &text);
        assert!(gm_box_alone(&text) && gm_box_alone(&text.repeat(2)));
        assert_eq!(state(&d).unwrap(), "filed");
    }
    for tasks in ["", "- [x] T01 a\n", "- [x] T01 a\n- [x] GM review\n"] {
        assert!(!gm_box_alone(tasks), "{tasks}");
    }
}

// The close check's stand-in for these tests: the lines of the directory's `close-owed` (none where it is absent), or a raise where
// it says `raise`. Handed in once for the test process, as the gate's entry hands in the real one.
fn owed_in_fixture(d: &Path) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(d.join("close-owed")).unwrap_or_default();
    if text == "raise" {
        return Err("ValueError: the claims are unreadable\nimpl_check.missing raised".to_owned());
    }
    Ok(text.lines().map(str::to_owned).collect())
}

// A feature whose one open box is the GM review reads closed only when its close check passes too: read closed while it still owed
// implementation-check entries, a feature would have every push touching it refused. One that owes reads in progress, its why
// naming what it owes.
// Asserts FEATURE_CLOSES_WITH_REPORT.every_route_asks.
#[test]
fn a_feature_whose_one_open_box_is_the_gm_review_reads_closed_only_when_its_close_check_passes() {
    ask_close_check(owed_in_fixture);
    let (_d, at) = repo("gm-close");
    let d = at.join("specs/open/features/385-x");
    let read = |d: &Path| {
        let f = feature(d, &vocab()).unwrap();
        (f.state, f.why)
    };
    let said = |state: &str, why: &str| (state.to_owned(), why.to_owned());
    l7r_os::testkit::tasks::put(
        &d,
        "- [x] T01 a\n- [ ] GM review (make gm-reviewed F=385) [lands-open]\n",
    );
    // the check passes: closed
    assert_eq!(
        read(&d),
        said("closed", "every task ticked; no GM row to review")
    );
    // one implementation-check entry owed
    let entry =
        "385-x owes its implementation check (feature 378): 0123 changed, no claim cites it\n";
    put(&d, "close-owed", entry);
    // the check handed in is the one asked for by name
    let handed = close_check().expect("a check was handed in");
    assert_eq!(handed(&d), Ok(vec![entry.trim_end().to_owned()]));
    assert_eq!(
        read(&d),
        said(
            "in progress",
            "owes 1 implementation-check entry (l7r-gate close-check specs/open/features/385-x)"
        )
    );
    assert_eq!(state(&d).unwrap(), "in progress");
    // three, and a reason of another kind
    let more = format!("385-x has no report.md - `make feature-report F=385 WRITE=1` writes it (FR-009)\n{entry}{entry}{entry}");
    put(&d, "close-owed", &more);
    assert_eq!(
        read(&d),
        said(
            "in progress",
            "owes 3 implementation-check entries, 1 other close-check reason (l7r-gate close-check specs/open/features/385-x)"
        )
    );
    put(&d, "close-owed", "385-x has no report.md\n");
    assert_eq!(
        read(&d).1,
        "owes 1 other close-check reason (l7r-gate close-check specs/open/features/385-x)"
    );
    // a check that raises closes nothing
    put(&d, "close-owed", "raise");
    assert_eq!(
        read(&d),
        said(
            "in progress",
            "its close check raised: impl_check.missing raised (l7r-gate close-check specs/open/features/385-x)"
        )
    );
    // every task ticked, or an unreviewed row: the check is not this rule's to ask
    l7r_os::testkit::tasks::put(&d, "- [x] T01 a\n- [x] GM review\n");
    assert_eq!(read(&d), said("closed", "every task ticked"));
    l7r_os::testkit::tasks::put(&d, "- [x] T01 a\n- [ ] GM review\n");
    put(&d, "gm-review.jsonl", "{\"row\": 1}\n");
    assert_eq!(read(&d).0, "done - GM review pending");
}

#[test]
fn the_state_rule_reads_the_status_line_and_the_column_zero_boxes() {
    let (_d, at) = repo("state");
    let d = at.join("specs/open/features/9-x");
    std::fs::create_dir_all(&d).unwrap();
    assert_eq!(state(&d).unwrap(), "filed");
    l7r_os::testkit::tasks::put(&d, "- [ ] T9001 a\n  - [x] nested\n");
    assert_eq!(state(&d).unwrap(), "planned");
    l7r_os::testkit::tasks::put(&d, "- [X] T9001 a\n- [ ] T9002 b\n- [ ] T9003 c\n");
    assert_eq!(state(&d).unwrap(), "in progress");
    l7r_os::testkit::tasks::put(&d, "- [x] T9001 a\n");
    assert_eq!(state(&d).unwrap(), "closed");
    l7r_os::testkit::tasks::put(&d, "- [x] T9001 a\n- [ ] T9002 b\n");
    assert_eq!(state(&d).unwrap(), "in progress");
    put(&d, "gm-review.jsonl", "{\"reviewed\": 1}\n\n{\"row\": 1}\n");
    // a row waits for the GM, but the one open box is a work task: only with his box as the one open is his review what is left
    assert_eq!(state(&d).unwrap(), "in progress");
    l7r_os::testkit::tasks::put(&d, "- [x] T9001 a\n- [ ] GM review\n");
    let f = feature(&d, &vocab()).unwrap();
    assert_eq!(
        (f.state.as_str(), f.why.as_str()),
        ("done - GM review pending", "make gm-reviewed F=9")
    );
    assert_eq!(
        (f.ticked, f.total, f.no_spec, f.title.as_str()),
        (1, 2, true, "x")
    );
    put(
        &d,
        "spec.md",
        "# Feature 9: The Title\n\n**Status**: Superseded by 10\n**Affects**: village\n",
    );
    let f = feature(&d, &vocab()).unwrap();
    assert_eq!(
        (f.state.as_str(), f.why.as_str()),
        ("closed", "Superseded by 10")
    );
    assert_eq!(
        (f.title.as_str(), f.owed.as_str()),
        ("The Title", "village")
    );
    assert!(closed_by_status(&d).unwrap());
    put(
        &d,
        "spec.md",
        "# T\n**Status:** Implemented\n**Owed at**: town\n**Affects**: hamlet\n",
    );
    assert!(!closed_by_status(&d).unwrap());
    assert_eq!(feature(&d, &vocab()).unwrap().owed, "town");
    assert!(!closed_by_status(&at.join("specs/none")).unwrap());
    std::fs::remove_file(d.join("spec.md")).unwrap();
    std::os::unix::fs::symlink("/proc/self/mem", d.join("spec.md")).unwrap();
    assert!(closed_by_status(&d).is_err());
    assert!(state(&d).is_err());
    assert!(state_given_vocabulary(&d).is_err());
    assert!(feature(&d, &vocab()).is_err());
}

#[test]
fn a_json_value_reads_as_python_prints_it() {
    for (v, text, truthy) in [
        (json!(null), "None", false),
        (json!(true), "True", true),
        (json!(false), "False", false),
        (json!("T1"), "T1", true),
        (json!(""), "", false),
        (json!(5), "5", true),
        (json!(0.0), "0.0", false),
        (json!([1]), "[1]", true),
        (json!({}), "{}", false),
    ] {
        assert_eq!(py_str(&v), (text.to_owned(), truthy), "{v}");
    }
}

#[test]
fn the_active_task_is_the_marks_when_it_names_this_feature() {
    let (_d, at) = repo("active");
    let d = at.join("specs/open/features/9-x");
    std::fs::create_dir_all(&d).unwrap();
    assert_eq!(active_task(&d).unwrap(), "");
    assert_eq!(active_task(Path::new("/no/such/dir")).unwrap(), "");
    for (mark, want) in [
        (r#"{"feature": "9-x", "task": "T9001"}"#, "T9001"),
        (r#"{"feature": "9-x", "task": 7}"#, "7"),
        (r#"{"feature": "9-x", "task": 0}"#, ""),
        (r#"{"feature": "8-y", "task": "T9001"}"#, ""),
        (r#"{"feature": "9-x"}"#, ""),
        ("not json", ""),
    ] {
        put(&at, ".git/active-task", mark);
        assert_eq!(active_task(&d).unwrap(), want, "{mark}");
    }
    std::fs::write(at.join(".git/active-task"), b"\xff").unwrap();
    assert_eq!(active_task(&d).unwrap(), "");
    put(&at, ".git/active-task", "[1]");
    assert!(active_task(&d).is_err());
    std::fs::remove_file(at.join(".git/active-task")).unwrap();
    std::os::unix::fs::symlink("/proc/self/mem", at.join(".git/active-task")).unwrap();
    assert!(active_task(&d).is_err());
}

// `git <args>` in `at`, its stdout; the test fails where git does.
fn git(at: &Path, args: &[&str]) -> String {
    let said = l7r_os::testkit::git::run(&at.to_string_lossy(), args);
    assert!(said.ok(), "git {args:?}: {}", said.err);
    said.out
}

// A task's edit of `tree`/`rel`, half a second after `at`'s HEAD was committed: what the event log writer files for an Edit.
fn edited(at: &Path, tree: &Path, feature: &str, task: &str, rel: &str) {
    let secs: u64 = git(at, &["log", "-1", "--format=%ct"])
        .trim()
        .parse()
        .unwrap();
    let (y, m, d, h, mi, sec) = l7r_os::log::civil(secs);
    let line = json!({"ev": "PostToolUse", "cat": "edit", "task": task,
        "t": format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{sec:02}.500Z"), "path": tree.join(rel).to_string_lossy()});
    let log = at.join(format!(".git/l7r-events/{feature}.jsonl"));
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    text.push_str(&serde_json::to_string(&line).unwrap());
    text.push('\n');
    std::fs::write(log, text).unwrap();
}

// A mark as `make task-start` writes it, in `tree`.
fn mark(at: &Path, tree: &Path, feature: &str, task: &str, utc: &str) {
    marks::write(
        &at.join(".git"),
        tree,
        json!({"feature": feature, "task": task}),
        utc,
    )
    .unwrap();
}

// A commit of what is staged in `at`, by a fixed author.
fn commit_all(at: &Path, message: &str) {
    git(
        at,
        &[
            "-c",
            "user.email=t@t",
            "-c",
            "user.name=t",
            "commit",
            "-qm",
            message,
        ],
    );
}

// A landing of several features tells each feature's ready ruling by the feature's own name.
#[test]
fn a_ruling_that_names_the_feature_itself_exempts_its_hold() {
    // Asserts LANDING_TAKES_FINISHED_WORK.ready_beside.
    // a landing of several features names another in `SPECIFY_FEATURE` and tells this one's ruling as `<feature>:<task>` - its hold
    // is exempt, whatever the ticks; another feature's token, or a bare id, exempts nothing
    let (_d, at) = repo("holding-told");
    let d = at.join("specs/open/features/007-x");
    std::fs::create_dir_all(&d).unwrap();
    l7r_os::testkit::tasks::put(&d, "- [ ] T7701 the open one\n");
    git(&at, &["add", "-A"]);
    commit_all(&at, "base");
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    mark(&at, &at, "007-x", "T7701", "2026-11-25T10:00:00Z");
    l7r_text::env::set("SPECIFY_FEATURE", "008-y");
    l7r_text::env::set("L7R_LAND_READY", "T9 008-y:T7703 0070-x:T7703");
    assert_eq!(holding(&d).unwrap().len(), 1);
    l7r_text::env::set("L7R_LAND_READY", "T9 007-x:T7703");
    assert!(holding(&d).unwrap().is_empty());
    assert!(holding_with(&d, "").unwrap().is_empty());
    l7r_text::env::unset("L7R_LAND_READY");
    l7r_text::env::unset("SPECIFY_FEATURE");
}

// This tree's STARTED task holds its push whatever the delta carries, another worktree's holds it only where the push carries a
// file that task edited, and a landing that ticks a task, or rules its tasks ready, is not held by it.
#[test]
fn this_trees_started_task_holds_and_another_trees_only_by_the_edits_the_push_carries() {
    // Asserts LANDING_TAKES_FINISHED_WORK.active_task_holds.
    let (_d, at) = repo("holding");
    let d = at.join("specs/open/features/007-x");
    std::fs::create_dir_all(&d).unwrap();
    assert!(holding(&d).unwrap().is_empty());
    l7r_os::testkit::tasks::put(
        &d,
        "- [ ] T7701 the open one\n- [ ] T7707 the other tree's\n",
    );
    // ticked tasks that are lines, whose boxes under them a tick left open: a task's own file is open or finished whole
    put(&d, "tasks.md", "- [x] T7702 ticked\n  some text\n  - [ ] a pass under it\n- [x] T7703 ticked\n\n  - [ ] after a blank\n- [x] T7704 last\n  - [x] done under it\n");
    git(&at, &["add", "-A"]);
    commit_all(&at, "base");
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    // THIS TREE'S started task holds its push though the delta holds none of its files
    mark(&at, &at, "007-x", "T7701", "2026-11-25T10:00:00Z");
    assert_eq!(active_task(&d).unwrap(), "T7701");
    let own = ["T7701 [touches: none] the open one  <- the active task (make task-start), open: hand it in with make builder-done F=7 T=T7701"];
    assert_eq!(holding(&d).unwrap(), own);
    put(&at, "a.rs", "fn a() {}\n");
    git(&at, &["add", "-A"]);
    commit_all(&at, "its work");
    assert_eq!(holding(&d).unwrap(), own);
    // ...and with its edit of a file the delta carries, held the same way
    edited(&at, &at, "007-x", "T7701", "a.rs");
    assert_eq!(holding(&d).unwrap(), own);
    l7r_text::env::set("L7R_LAND_TICKS", "T7700 T7701");
    l7r_text::env::set("SPECIFY_FEATURE", "007-x");
    assert!(holding(&d).unwrap().is_empty());
    l7r_text::env::unset("SPECIFY_FEATURE");
    l7r_text::env::unset("L7R_LAND_TICKS");
    // a landing of another task is held by it, unless the landing ruled every task it ticks ready beside it
    assert_eq!(holding_with(&d, "T7703").unwrap().len(), 1);
    l7r_text::env::set("L7R_LAND_READY", "T7703");
    // the ruling exempts the LANDED feature's hold alone (`SPECIFY_FEATURE`, which make land exports beside it): another feature's
    // ready landing, or one naming no feature, is held by this one's started task
    l7r_text::env::set("SPECIFY_FEATURE", "008-y");
    assert_eq!(holding_with(&d, "T7703").unwrap().len(), 1);
    l7r_text::env::unset("SPECIFY_FEATURE");
    assert_eq!(holding_with(&d, "T7703").unwrap().len(), 1);
    l7r_text::env::set("SPECIFY_FEATURE", "007-x");
    assert!(holding_with(&d, "T7703").unwrap().is_empty());
    assert_eq!(holding_with(&d, "T7703 T7704").unwrap().len(), 1);
    assert_eq!(holding_with(&d, "").unwrap().len(), 1);
    l7r_text::env::unset("L7R_LAND_READY");
    l7r_text::env::unset("SPECIFY_FEATURE");
    // a ticked task with an open box under it is still in progress; one with none, or no box, holds nothing
    for (task, want) in [("T7702", 1), ("T7703", 0), ("T7704", 0), ("T7799", 0)] {
        marks::remove(&at.join(".git"), "007-x", &["T7701".to_owned()]);
        mark(&at, &at, "007-x", task, "2026-11-25T11:00:00Z");
        edited(&at, &at, "007-x", task, "a.rs");
        assert_eq!(holding(&d).unwrap().len(), want, "{task}");
        marks::remove(&at.join(".git"), "007-x", &[task.to_owned()]);
    }
    mark(&at, &at, "007-x", "T7702", "2026-11-25T11:00:00Z");
    assert_eq!(
        holding(&d).unwrap(),
        ["a pass under it (open under T7702)  <- the active task (make task-start), open: hand it in with make builder-done F=7 T=T7702"]
    );
    marks::remove(&at.join(".git"), "007", &["T7702".to_owned()]);
    // ANOTHER WORKTREE'S started task: its start moves no mark of this tree, and it holds this push only by its own files, its edit
    // lines naming its own tree's paths
    let other = at.join("other");
    git(
        &at,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &other.to_string_lossy(),
        ],
    );
    mark(&at, &other, "007-x", "T7707", "2026-11-25T12:00:00Z");
    assert_eq!(
        active_task(&other.join("specs/open/features/007-x")).unwrap(),
        "T7707"
    );
    assert_eq!(active_task(&d).unwrap(), "");
    assert!(holding(&d).unwrap().is_empty());
    put(&at, "b.rs", "fn b() {}\n");
    git(&at, &["add", "b.rs"]);
    commit_all(&at, "carried over");
    edited(&at, &other, "007-x", "T7707", "b.rs");
    assert_eq!(
        holding(&d).unwrap(),
        ["T7707 [touches: none] the other tree's  <- started (make task-start), its edit of b.rs in this push: hand it in with make builder-done F=7 T=T7707"]
    );
    // once that worktree is removed its mark holds nothing - nor once its path is a plain directory again, a tree of this
    // repository no more
    git(
        &at,
        &["worktree", "remove", "--force", &other.to_string_lossy()],
    );
    assert!(holding(&d).unwrap().is_empty());
    std::fs::create_dir_all(&other).unwrap();
    assert!(holding(&d).unwrap().is_empty());
    // a mark naming no tree is read as this tree's: the hold fails closed
    let bare = at.join(".git/task-marks/007-x/T7701.json");
    std::fs::write(
        &bare,
        r#"{"feature": "007-x", "task": "T7701", "utc": "2026-11-25T12:30:00Z"}"#,
    )
    .unwrap();
    assert_eq!(holding(&d).unwrap().len(), 1);
    std::fs::remove_file(bare).unwrap();
    let e = at.join("specs/open/features/000-y");
    l7r_os::testkit::tasks::put(&e, "- [ ] T7705 x\n");
    mark(&at, &at, "000-y", "T7705", "2026-11-25T13:00:00Z");
    edited(&at, &at, "000-y", "T7705", "b.rs");
    assert!(holding(&e).unwrap()[0].ends_with("F=0 T=T7705"));
    let n = at.join("specs/draft-y");
    // a directory with no number can hold no task file, so its task is a line
    put(&n, "tasks.md", "- [ ] T7706 x\n");
    mark(&at, &at, "draft-y", "T7706", "2026-11-25T13:00:00Z");
    edited(&at, &at, "draft-y", "T7706", "b.rs");
    assert!(holding(&n).unwrap()[0].ends_with("F=draft-y T=T7706"));
}

// A landing's ticks are the LANDED feature's alone (`SPECIFY_FEATURE`, which make land exports beside `L7R_LAND_TICKS`), so feature
// 008's landing of T7708 leaves feature 007's started T7708 holding; a push naming no feature exempts none.
#[test]
fn a_landings_ticks_exempt_no_other_features_started_task_of_the_same_id() {
    // Asserts LANDING_TAKES_FINISHED_WORK.landing_own_tasks.
    let (_d, at) = repo("colliding-tick");
    let (seven, eight) = (
        at.join("specs/open/features/007-x"),
        at.join("specs/open/features/008-y"),
    );
    l7r_os::testkit::tasks::put(&seven, "- [ ] T7708 seven's\n");
    l7r_os::testkit::tasks::put(&eight, "- [ ] T7708 eight's\n");
    git(&at, &["add", "-A"]);
    commit_all(&at, "base");
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    mark(&at, &at, "007-x", "T7708", "2026-11-27T10:00:00Z");
    mark(&at, &at, "008-y", "T7708", "2026-11-27T10:00:01Z");
    l7r_text::env::set("L7R_LAND_TICKS", "T7708");
    l7r_text::env::set("SPECIFY_FEATURE", "008-y");
    let held = (
        holding(&seven).unwrap().len(),
        holding(&eight).unwrap().len(),
    );
    l7r_text::env::unset("SPECIFY_FEATURE");
    let unnamed = (
        holding(&seven).unwrap().len(),
        holding(&eight).unwrap().len(),
    );
    l7r_text::env::unset("L7R_LAND_TICKS");
    assert_eq!((held, unnamed), ((1, 0), (1, 1)));
    // in process: the ticks handed in are the named feature's, and `holding_with` the directory's own
    assert_eq!(holding_for(&seven, "T7708", "008-y").unwrap().len(), 1);
    assert!(holding_for(&seven, "T7708", "007-x").unwrap().is_empty());
    assert!(holding_with(&eight, "T7708").unwrap().is_empty());
}

// Catches a started standalone task that holds nothing, its home having no `tasks.md`: this tree's own holds, another tree's where the push
// carries its edit, and neither where the landing ticks it, rules it ready, or its file is closed.
#[test]
fn a_started_standalone_task_holds_as_a_features_does() {
    // Asserts LANDING_TAKES_FINISHED_WORK.active_task_holds.
    const HOME: &str = "standalone-tasks";
    let (_d, at) = repo("holding-standalone");
    let d = at.join("specs/open/standalone-tasks");
    let own = |id: &str| format!("---\nid: {id}\ntitle: the {id} one\ntype: Lane\n---\n\nWhy.\n");
    for id in ["S2", "S3"] {
        put(&d, &format!("{id}.md"), &own(id));
    }
    git(&at, &["add", "-A"]);
    commit_all(&at, "base");
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    assert!(holding(&d).unwrap().is_empty());
    mark(&at, &at, HOME, "S2", "2026-12-24T10:00:00Z");
    let held = holding(&d).unwrap();
    assert_eq!(held.len(), 1, "{held:?}");
    assert!(held[0].starts_with("S2 ") && held[0].contains("the S2 one"));
    assert!(held[0].ends_with("make builder-done F=standalone T=S2"));
    // a file that cannot be read as a task's still holds, by its name
    put(&d, "S2.md", "no header\n");
    assert_eq!(holding(&d).unwrap().len(), 1);
    put(&d, "S2.md", &own("S2"));
    assert!(holding_with(&d, "S2").unwrap().is_empty());
    l7r_text::env::set("L7R_LAND_READY", "standalone-tasks:S3");
    assert!(holding(&d).unwrap().is_empty());
    l7r_text::env::unset("L7R_LAND_READY");
    // S3, started in another tree
    let other = at.join("other");
    let there = other.to_string_lossy().into_owned();
    git(&at, &["worktree", "add", "-q", "--detach", &there]);
    mark(&at, &other, HOME, "S3", "2026-12-24T11:00:00Z");
    assert!(holding_with(&d, "S2").unwrap().is_empty());
    put(&at, "b.rs", "fn b() {}\n");
    git(&at, &["add", "b.rs"]);
    commit_all(&at, "carried over");
    edited(&at, &other, HOME, "S3", "b.rs");
    let held = holding_with(&d, "S2").unwrap();
    assert_eq!(held.len(), 1, "{held:?}");
    assert!(held[0].starts_with("S3 ") && held[0].contains("its edit of b.rs in this push"));
    // closed, it holds nothing
    std::fs::remove_file(d.join("S3.md")).unwrap();
    put(&at, "specs/closed/standalone-tasks/S3.md", &own("S3"));
    assert!(holding_with(&d, "S2").unwrap().is_empty());
}

#[test]
fn every_feature_directory_is_read_in_name_order() {
    let (_d, at) = repo("features");
    assert!(features(&at.join("specs")).unwrap().is_empty());
    put(&at, "specs/open/features/2-b/spec.md", "# B\n");
    l7r_os::testkit::tasks::put(&at.join("specs/open/features/1-a"), "- [ ] T1 x\n");
    put(&at, "specs/README", "a file\n");
    let names: Vec<String> = features(&at.join("specs"))
        .unwrap()
        .into_iter()
        .map(|f| f.name)
        .collect();
    assert_eq!(names, ["1-a", "2-b"]);
    assert_eq!(feature_dirs(&at.join("specs")).len(), 2);
    assert_eq!(gm_rows(&at.join("specs/open/features/1-a")).unwrap(), 0);
    // an old question row waits on no review of the feature's, which may close with one asked
    let rows =
        "{\"kind\": \"accepted\"}\n{\"kind\": \"question\", \"status\": \"kept\"}\nno json\n";
    std::fs::write(at.join("specs/open/features/1-a/gm-review.jsonl"), rows).unwrap();
    assert_eq!(gm_rows(&at.join("specs/open/features/1-a")).unwrap(), 2);
    assert_eq!(number_of("12-ab-c"), "12");
}

#[test]
fn a_broken_vocabulary_above_the_directory_fails_its_state() {
    // `state` reads the vocabulary first and fails on a broken one
    let (_d, at) = repo("state-vocab");
    let d = at.join("specs/open/features/9-x");
    l7r_os::testkit::tasks::put(&d, "- [x] T9001 a\n");
    assert_eq!(state(&d).unwrap(), "closed");
    put(&at, VOCAB_AT, "not json");
    assert!(state(&d).unwrap_err().contains("JSONDecodeError"));
    assert_eq!(state_given_vocabulary(&d).unwrap(), "closed");
}

// The edges of the hold: a feature outside any repository holds nothing, another tree's started task holds nothing where git cannot
// say what the push carries (no `origin/main`), and the starts file's rows name trees the edit lines are read against.
#[test]
fn the_hold_outside_a_repository_and_without_a_delta_is_none() {
    let outside = TempDir::new("guard-features-no-repo");
    l7r_os::testkit::tasks::put(&outside.join("specs/open/features/7-x"), "- [ ] T1 x\n");
    assert!(holding(&outside.join("specs/open/features/7-x"))
        .unwrap()
        .is_empty());
    let (_d, at) = repo("hold-no-delta");
    let d = at.join("specs/open/features/7-x");
    l7r_os::testkit::tasks::put(&at.join("specs/open/features/7-x"), "- [ ] T1 x\n");
    let other = at.join("other");
    // a worktree that still stands: a mark of a tree gone would hold nothing before the delta is asked
    let id = ["-c", "user.email=t@t", "-c", "user.name=t"];
    git(
        &at,
        &[&id[..], &["commit", "-q", "--allow-empty", "-m", "b"]].concat(),
    );
    git(
        &at,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &other.to_string_lossy(),
        ],
    );
    mark(&at, &other, "7-x", "T1", "2026-11-25T10:00:00Z");
    put(
        &at,
        ".git/task-starts.jsonl",
        "{\"feature\": \"7-x\", \"task\": \"T1\", \"tree\": \"/gone\"}\nnot json\n",
    );
    assert!(holding(&d).unwrap().is_empty());
    git(
        &at,
        &[
            "-c",
            "user.email=t@t",
            "-c",
            "user.name=t",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "a",
        ],
    );
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    assert!(holding(&d).unwrap().is_empty());
}

// The box of a withdrawn task is a ticked one carrying ` Withdrawn YYYY-MM-DD: ` - at any indent, either case of the tick - and
// nothing else is: an open box, the word with no date, a date that is no date, or a line cut short of its why.
#[test]
fn a_withdrawn_box_is_ticked_and_dated() {
    for yes in [
        "- [x] T06 the wells Withdrawn 2026-11-26: a duplicate of T05",
        "  - [X] T06 said 'Withdrawn: <why>' Withdrawn 2026-11-26: no defect",
    ] {
        assert!(withdrawn_box(yes), "{yes}");
    }
    for no in [
        "- [ ] T06 the wells Withdrawn 2026-11-26: a duplicate of T05",
        "- [x] T06 the wells",
        "- [x] T06 ticked with 'Withdrawn: <why>'",
        "- [x] T06 the wells Withdrawn 2026-11-26",
        "- [x] T06 the wells Withdrawn 2026/11/26: a duplicate",
        "- [x] T06 the wells Withdrawn 2026-1a-26: a duplicate",
        "- [x] T06 the wells Withdrawn 20261-1-26: a duplicate",
        "- [x] T06 the wells Withdrawn 2026-11-26 - a duplicate",
    ] {
        assert!(!withdrawn_box(no), "{no}");
    }
}

// The `**Successors**:` line's features, in order; none without the line.
// Asserts FEATURE_TASK_CAP.task_cap.
#[test]
fn a_spec_s_successors_are_read_from_its_line() {
    let spec = "# X\n\n**Status**: Open\n**Successors**: 489, 490 and 512\n";
    assert_eq!(successors(spec), ["489", "490", "512"]);
    assert!(successors("# X\n\n**Status**: Open\n").is_empty());
    assert_eq!(TASK_CAP, 100);
}

// A status line's closing word, over text already read.
#[test]
fn a_spec_s_text_closes_by_its_status_line_s_first_word() {
    let spec = |status: &str| format!("# A feature\n\n**Status**: {status}\n");
    for closing in CLOSING {
        assert!(closed_text(&spec(closing)), "{closing}");
    }
    assert!(!closed_text(&spec("in progress")));
    assert!(!closed_text("# A feature\n"));
}

// Catches the hold read against main: another tree's started task, its edit in a commit `develop` holds, does not hold the landing of
// `develop`'s own tip, though main lacks that commit. The same edit in a commit past `develop` holds.
#[test]
fn another_tree_s_edit_holds_past_develop_and_not_on_it() {
    // Asserts LANDING_TAKES_FINISHED_WORK.active_task_holds.
    let (_d, at) = repo("holding-landing");
    let d = at.join("specs/open/features/007-x");
    std::fs::create_dir_all(&d).unwrap();
    l7r_os::testkit::tasks::put(&d, "- [ ] T7709 another tree's\n");
    git(&at, &["add", "-A"]);
    commit_all(&at, "base");
    git(&at, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&at, &["update-ref", "refs/heads/develop", "HEAD"]);
    let other = at.join("other");
    let there = other.to_string_lossy().into_owned();
    git(&at, &["worktree", "add", "-q", "--detach", &there]);
    mark(&at, &other, "007-x", "T7709", "2026-12-24T11:00:00Z");
    put(&at, "b.rs", "fn b() {}\n");
    git(&at, &["add", "b.rs"]);
    commit_all(&at, "carried");
    edited(&at, &other, "007-x", "T7709", "b.rs");
    let held = holding(&d).unwrap();
    assert_eq!(held.len(), 1, "{held:?}");
    assert!(held[0].contains("its edit of b.rs in this push"));
    git(&at, &["update-ref", "refs/heads/develop", "HEAD"]);
    assert!(holding(&d).unwrap().is_empty());
}
