//! The conflict-kept form of the staged setting's integrate repairs (feature 464 T03) on a scratch repository: main merged in
//! uncommitted, its conflict left with git's merge in progress and a clean one left staged; a change reverted uncommitted, the record
//! put back as the tip has it and the code's stop left; and the refusals - a tree not clean, a form it does not know, a merge that
//! cannot start.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::unfinished::tests::{repo, TASKS};
use super::cli;

const TASKS_MD: &str = "specs/451-x/tasks.md";

/// `files` committed on `from`, the tree left there: the commit's sha.
fn commit_on(root: &Path, from: &str, files: &[(&str, &str)], subject: &str) -> String {
    git(root, &["checkout", "-q", "--detach", from]);
    for (rel, text) in files {
        put(root, rel, text);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", subject]);
    git(root, &["rev-parse", "HEAD"])
}

fn unmerged(root: &Path) -> String {
    git(root, &["diff", "--name-only", "--diff-filter=U"])
}

#[test]
fn a_main_conflict_is_merged_uncommitted_and_left_with_its_merge_in_progress() {
    let (_dir, root) = repo("keep-merge");
    let base = git(&root, &["rev-parse", "HEAD"]);
    let main = commit_on(
        &root,
        &base,
        &[
            ("rust/lib.rs", "fn main_side() {}\n"),
            ("rust/new.rs", "fn new() {}\n"),
        ],
        "main",
    );
    let clean = commit_on(
        &root,
        &base,
        &[("rust/other.rs", "fn other() {}\n")],
        "main 2",
    );
    let staging = commit_on(
        &root,
        &base,
        &[("rust/lib.rs", "fn staging_side() {}\n")],
        "staging",
    );
    // in conflict: the code's file left unmerged, main's new file staged, the merge in progress for the hand-in's commit
    let r = cli(&root, "merge", &main);
    assert_eq!(r.code, 3, "{}", r.stderr);
    assert_eq!(r.stdout, "rust/lib.rs\n");
    assert!(
        r.stderr
            .contains("merged uncommitted, IN CONFLICT - left unmerged: rust/lib.rs"),
        "{}",
        r.stderr
    );
    assert_eq!(unmerged(&root), "rust/lib.rs");
    assert_eq!(git(&root, &["rev-parse", "MERGE_HEAD"]), main);
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), staging);
    assert!(git(&root, &["diff", "--cached", "--name-only"]).contains("rust/new.rs"));
    // a tree not clean is refused
    let dirty = cli(&root, "merge", &main);
    assert_eq!(dirty.code, 2);
    assert!(
        dirty.stderr.starts_with("keep: refused - "),
        "{}",
        dirty.stderr
    );
    assert!(dirty.stderr.contains("is not clean"), "{}", dirty.stderr);
    git(&root, &["merge", "--abort"]);
    // clean: everything staged, nothing left, still uncommitted
    let r = cli(&root, "merge", &clean);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(r.stdout, "");
    assert!(
        r.stderr
            .contains("merged uncommitted, nothing left unmerged\n"),
        "{}",
        r.stderr
    );
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), staging);
    assert_eq!(git(&root, &["rev-parse", "MERGE_HEAD"]), clean);
    git(&root, &["merge", "--abort"]);
    // a merge that cannot start, and a form it does not know
    let none = cli(&root, "merge", &"0".repeat(40));
    assert_eq!(none.code, 2);
    assert!(none.stderr.contains("did not start"), "{}", none.stderr);
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), staging);
    let odd = cli(&root, "pick", &main);
    assert_eq!(odd.code, 2);
    assert!(odd
        .stderr
        .starts_with("usage: l7r-gate land --keep merge|revert|resolve <sha>"));
}

#[test]
fn a_revert_that_cannot_be_made_is_applied_uncommitted_its_record_put_back_and_its_stop_left() {
    let (_dir, root) = repo("keep-revert");
    let base = git(&root, &["rev-parse", "HEAD"]);
    let change = commit_on(
        &root,
        &base,
        &[
            ("rust/lib.rs", "fn changed() {}\n"),
            (TASKS_MD, "the change's record\n"),
        ],
        "the failing change",
    );
    let tip = commit_on(
        &root,
        &change,
        &[("rust/lib.rs", "fn later() {}\n")],
        "a later hand-in",
    );
    let r = cli(&root, "revert", &change);
    assert_eq!(r.code, 3, "{}", r.stderr);
    assert_eq!(r.stdout, "rust/lib.rs\n");
    assert!(
        r.stderr.contains("reverted uncommitted, IN CONFLICT"),
        "{}",
        r.stderr
    );
    assert_eq!(unmerged(&root), "rust/lib.rs");
    // the record as the tip has it: the revert covers the code, not the record
    assert_eq!(
        std::fs::read_to_string(root.join(TASKS_MD)).unwrap(),
        "the change's record\n"
    );
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), tip);
    git(&root, &["revert", "--quit"]);
    git(&root, &["reset", "-q", "--hard"]);
    // a clean revert: nothing left
    let r = cli(&root, "revert", &tip);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stderr
            .contains("reverted uncommitted, nothing left unmerged\n"),
        "{}",
        r.stderr
    );
    assert_eq!(
        std::fs::read_to_string(root.join("rust/lib.rs")).unwrap(),
        "fn changed() {}\n"
    );
}

#[test]
fn a_main_conflict_the_takings_rules_resolve_is_left_staged_and_named_and_no_tree_is_refused() {
    let (_dir, root) = repo("keep-resolved");
    let base = git(&root, &["rev-parse", "HEAD"]);
    let line = |t: &str| {
        TASKS.replace(
            "tooling only\n",
            &format!("tooling only\n- none: {t} - tooling only\n"),
        )
    };
    let main = commit_on(&root, &base, &[(TASKS_MD, &line("T8"))], "main");
    commit_on(&root, &base, &[(TASKS_MD, &line("T7"))], "staging");
    // through the gate's door: both sides' list lines kept, nothing left unmerged, the merge still uncommitted
    let r = super::super::cli(
        &["--keep".to_owned(), "merge".to_owned(), main.clone()],
        &root,
    );
    let said = format!("keep: {} merged uncommitted, nothing left unmerged; resolved {TASKS_MD} (both sides' list lines)\n", &main[..10]);
    assert_eq!((r.code, r.stdout.as_str(), r.stderr), (0, "", said));
    assert_eq!(unmerged(&root), "");
    assert_eq!(git(&root, &["rev-parse", "MERGE_HEAD"]), main);
    // outside any repository: refused, its words
    let nowhere = l7r_shared::tempdir::TempDir::new("keep-nowhere");
    let r = cli(nowhere.path(), "merge", &main);
    let refused =
        r.stderr.starts_with("keep: refused - ") && r.stderr.contains(" is no git tree: ");
    assert_eq!(r.code, 2);
    assert!(refused, "{}", r.stderr);
}

#[test]
fn a_stopped_pick_is_resolved_as_far_as_its_rules_go_and_the_rest_left_unmerged() {
    // RED FIRST (468 T51, r116 for 463 T069, 2026-12-02): the keep knew no `resolve`, so a repair's conflicting change had no door
    let (_dir, root) = repo("keep-resolve");
    let base = git(&root, &["rev-parse", "HEAD"]);
    let line = |t: &str| {
        TASKS.replace(
            "tooling only\n",
            &format!("tooling only\n- none: {t} - tooling only\n"),
        )
    };
    let change = commit_on(
        &root,
        &base,
        &[(TASKS_MD, &line("T7")), ("rust/lib.rs", "fn change() {}\n")],
        "the ejected change",
    );
    let tip = commit_on(
        &root,
        &base,
        &[(TASKS_MD, &line("T8")), ("rust/lib.rs", "fn tip() {}\n")],
        "staging's tip",
    );
    let stopped = std::process::Command::new("git")
        .args(["cherry-pick", "-n", &change])
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(!stopped.status.success());
    assert_eq!(unmerged(&root), format!("rust/lib.rs\n{TASKS_MD}"));
    // the tasks.md by its rule, staged; the code left unmerged and named, the tree at the tip
    let r = super::super::cli(
        &["--keep".to_owned(), "resolve".to_owned(), change.clone()],
        &root,
    );
    assert_eq!(r.code, 3, "{}", r.stderr);
    assert_eq!(r.stdout, "rust/lib.rs\n");
    let said = format!("keep: {} applied uncommitted, IN CONFLICT - left unmerged: rust/lib.rs; resolved {TASKS_MD} (both sides' list lines)\n", &change[..10]);
    assert_eq!(r.stderr, said);
    assert_eq!(unmerged(&root), "rust/lib.rs");
    let tasks = std::fs::read_to_string(root.join(TASKS_MD)).unwrap();
    let both = tasks.contains("T7 - ") && tasks.contains("T8 - ");
    assert!(both, "{tasks}");
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), tip);
    // the builder resolves the code and adds it: asked again, nothing is left
    put(&root, "rust/lib.rs", "fn both() {}\n");
    git(&root, &["add", "rust/lib.rs"]);
    let r = cli(&root, "resolve", &change);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stderr
            .contains("applied uncommitted, nothing left unmerged\n"),
        "{}",
        r.stderr
    );
}

/// lane-85's tier review, f134: a pass that resolves a feature's archive index and then stops on a code file has written and staged
/// that index; the next pass asks only what is still unmerged, so the index keeps its merge (never rewritten from stages gone, an
/// empty one) and is reported resolved beside the code left unmerged.
#[test]
fn an_archive_index_resolved_before_a_stop_is_kept_and_reported() {
    let (_dir, root) = repo("keep-resolve-archive");
    let index = "specs/451-x/archive/index.json";
    let base = commit_on(
        &root,
        "HEAD",
        &[(index, "{\"parts\": {}, \"v\": 0}\n")],
        "the archive",
    );
    let change = commit_on(
        &root,
        &base,
        &[
            (index, "{\"parts\": {}, \"v\": 1}\n"),
            ("rust/lib.rs", "fn change() {}\n"),
        ],
        "the ejected change",
    );
    commit_on(
        &root,
        &base,
        &[
            (index, "{\"parts\": {}, \"v\": 2}\n"),
            ("rust/lib.rs", "fn tip() {}\n"),
        ],
        "staging's tip",
    );
    let stopped = std::process::Command::new("git")
        .args(["cherry-pick", "-n", &change])
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(!stopped.status.success());
    assert_eq!(unmerged(&root), format!("rust/lib.rs\n{index}"));
    let r = cli(&root, "resolve", &change);
    assert_eq!(r.code, 3, "{}", r.stderr);
    assert_eq!(r.stdout, "rust/lib.rs\n");
    assert!(
        r.stderr.contains(&format!("; resolved {index} (")),
        "{}",
        r.stderr
    );
    assert_eq!(unmerged(&root), "rust/lib.rs");
    let kept = std::fs::read_to_string(root.join(index)).unwrap();
    assert!(kept.contains("\"v\""), "{kept}");
}

/// 468 T51's pairs: a Makefile no rule resolves sets the generated page aside with it, and a plan.md no rule resolves its feature's
/// review record - each rule reads the other - so all four are left unmerged, none asked again alone.
#[test]
fn a_page_and_a_record_are_set_aside_with_the_makefile_and_plan_they_read() {
    let (_dir, root) = repo("keep-resolve-aside");
    let files = |v: &str| {
        [
            ("Makefile", format!("X = {v}\n")),
            ("docs/generated/make-targets.html", format!("<p>{v}</p>\n")),
            ("specs/451-x/plan.md", format!("# Plan\n\n### T1\n\n{v}\n")),
            (
                "specs/451-x/plan-review.json",
                format!("{{\"v\": \"{v}\"}}\n"),
            ),
        ]
    };
    let commit = |from: &str, v: &str, subject: &str| {
        let texts = files(v);
        let borrowed: Vec<(&str, &str)> = texts.iter().map(|(p, t)| (*p, t.as_str())).collect();
        commit_on(&root, from, &borrowed, subject)
    };
    let base = commit("HEAD", "0", "the base");
    let change = commit(&base, "1", "the ejected change");
    commit(&base, "2", "staging's tip");
    let stopped = std::process::Command::new("git")
        .args(["cherry-pick", "-n", &change])
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(!stopped.status.success());
    let all = "Makefile\ndocs/generated/make-targets.html\nspecs/451-x/plan-review.json\nspecs/451-x/plan.md";
    assert_eq!(unmerged(&root), all);
    let r = cli(&root, "resolve", &change);
    assert_eq!(r.code, 3, "{}", r.stderr);
    assert_eq!(unmerged(&root), all);
}

/// 483 T32's pair: an ident's file no rule resolves sets its generated `refs.json` aside with it, since the refs read their own
/// directory - both left unmerged, the refs never asked again alone.
#[test]
fn an_ident_s_refs_are_set_aside_with_its_own_file() {
    let (_dir, root) = repo("keep-resolve-refs");
    let files = |v: &str| {
        [
            (
                "docs/process/NEW_RULE/ident.json",
                format!("{{\"v\": \"{v}\"}}\n"),
            ),
            (
                "docs/process/NEW_RULE/refs.json",
                format!("{{\"r\": \"{v}\"}}\n"),
            ),
        ]
    };
    let commit = |from: &str, v: &str, subject: &str| {
        let texts = files(v);
        let borrowed: Vec<(&str, &str)> = texts.iter().map(|(p, t)| (*p, t.as_str())).collect();
        commit_on(&root, from, &borrowed, subject)
    };
    let card = [
        ("docs/process/NEW_RULE/CLAUDE.md", "A rule.\n"),
        ("docs/process/NEW_RULE/why.md", "Why.\n"),
    ];
    // a new-layout ident, so its refs pass the first round, which the ident.json stops, and are set aside in the second
    let laid = commit_on(&root, "HEAD", &card, "the card");
    let base = commit(&laid, "0", "the base");
    let change = commit(&base, "1", "the ejected change");
    commit(&base, "2", "staging's tip");
    let stopped = std::process::Command::new("git")
        .args(["cherry-pick", "-n", &change])
        .current_dir(&root)
        .output()
        .unwrap();
    assert!(!stopped.status.success());
    let all = "docs/process/NEW_RULE/ident.json\ndocs/process/NEW_RULE/refs.json";
    assert_eq!(unmerged(&root), all);
    let r = cli(&root, "resolve", &change);
    assert_eq!(r.code, 3, "{}", r.stderr);
    assert_eq!(unmerged(&root), all);
}
