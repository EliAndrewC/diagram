// The deferred-defect Stop rule, on the words a session puts a defect off in and on fixture trees.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{deferred, rule};
use l7r_base::session::Session;
use l7r_hooks::protocol::Event;

fn world(tag: &str) -> l7r_base::tempdir::Held<PathBuf> {
    l7r_base::log::quiet();
    let d = l7r_base::tempdir::TempDir::new(&format!("guard-defer-{tag}"));
    std::fs::create_dir_all(d.join(".git")).unwrap();
    for (dir, tasks) in [
        ("specs/461-landing-lane", "- [ ] T58 a lane bug\n- [ ] T90 [blocking] the lane is down\n- [x] T91 done\n- [ ] T95 briefed\n"),
        ("specs/464-tiers", "- [ ] T58 [P] [bugfix] lane-stop stops the wrong runner\n- [ ] T89 restart rule\n"),
        ("specs/462-other", "- [ ] T7 not the lane's\n"),
    ] {
        std::fs::create_dir_all(d.join(dir)).unwrap();
        std::fs::write(d.join(dir).join("tasks.md"), tasks).unwrap();
    }
    let pool = json!({"trees": [{"tree": d.join(".clones/p1"), "feature": "461-landing-lane", "tasks": ["T95"], "since": "x"}]});
    std::fs::write(d.join(".git/builder-pool.json"), pool.to_string()).unwrap();
    let held = d.canonicalize().unwrap();
    d.hold(held)
}

fn stop(d: &Path, last: &str) -> Option<String> {
    let event = Event {
        name: "Stop".to_owned(),
        input: json!({"session_id": "t", "last_assistant_message": last}),
    };
    let session = Session::from_input(&event.input);
    rule(&[], &super::super::read(&[]), &event, &session, d)
}

// The words that put a defect off are read when they name an open task of the lane's features.
// Asserts CRUCIAL_DEFECT_NOT_DEFERRED.deferral_held.
#[test]
fn a_deferred_open_defect_is_held() {
    let d = world("held");
    for last in [
        "T58 should be fixed soon; the queue has it.",
        "Waiting until 464 T89 lands.",
        "464 T58 is still open, so the restart waits.",
        "I left T89 to the queue.",
        "The lane bug (461 T58) remains open.",
    ] {
        let got = stop(&d, last).unwrap();
        assert!(got.starts_with("A KNOWN DEFECT, DEFERRED:"), "{got}");
        assert!(got.contains("[blocking]"), "{got}");
        assert!(got.contains("DEFER_OK: <why it is not blocking>"), "{got}");
        assert!(got.contains("make builder-brief T="), "{got}");
    }
    let got = stop(&d, "T58 should be fixed soon.").unwrap();
    assert!(got.contains("461 T58") && got.contains("464 T58"), "{got}");
    assert!(got.contains("specs/464-tiers/tasks.md"), "{got}");
    // the rank is a command, never a hand edit of the box
    let both = got.contains("make task-tag F=461 T=T58 TAG=blocking")
        && got.contains("make task-tag F=464 T=T58 TAG=blocking");
    assert!(both, "{got}");
}

// A task ranked blocking, briefed (held in a pool tree), ticked, absent or of another feature is no deferral the rule holds; nor
// words with no task, quoted words, a fenced block or a line the escape answers.
// Asserts CRUCIAL_DEFECT_NOT_DEFERRED.lane_and_tools_only.
// Asserts CRUCIAL_DEFECT_NOT_DEFERRED.in_hand_passes.
// Asserts CRUCIAL_DEFECT_NOT_DEFERRED.deferral_held.
#[test]
fn what_passes() {
    let d = world("passes");
    for last in [
        "T90 should be fixed soon.",
        "Waiting until T95 lands.",
        "461 T91 is still open.",
        "T400 is still open.",
        "462 T7 should be fixed soon.",
        "The lane should be fixed soon.",
        "T58 landed; the lane runs.",
        "The GM asked: \"why is T58 still open\"",
        "> T58 is still open",
        "```\nT58 is still open\n```",
        "T58 is still open.\nDEFER_OK: the lane routes around it today",
    ] {
        assert_eq!(stop(&d, last), None, "{last}");
    }
    let got = stop(&d, "T89 is still open.\nDEFER_OK: x").unwrap();
    assert!(got.contains("DEFER_OK WITH NO REASON"), "{got}");
}

// The phrases alone: what a final message says to put a defect off.
// Asserts CRUCIAL_DEFECT_NOT_DEFERRED.deferral_held.
#[test]
fn the_deferring_phrases() {
    for yes in [
        "should be fixed soon",
        "until T58 lands",
        "until 464 T58's fix lands",
        "is still open",
        "stays open",
        "left it to the queue",
        "waits for the queue",
        "should land soon",
    ] {
        assert!(deferred(yes), "{yes}");
    }
    for no in [
        "is open",
        "was fixed",
        "the queue is empty",
        "until the gate finishes",
    ] {
        assert!(!deferred(no), "{no}");
    }
}

// A git call in `d` that must succeed; its stdout, trimmed.
fn git(d: &Path, args: &[&str]) -> String {
    let said = l7r_base::testkit::git::run(&d.to_string_lossy(), args);
    assert!(said.ok(), "{args:?}: {}", said.err);
    said.out
}

// An empty commit with `message`; its sha.
fn commit(d: &Path, message: &str) -> String {
    git(d, &["commit", "-q", "--allow-empty", "-m", message]);
    git(d, &["rev-parse", "HEAD"])
}

fn done(detail: &str, sha: &str) -> String {
    format!("{{\"utc\": \"2026-11-30T09:00:00Z\", \"event\": \"done\", \"tree\": \"/t\", \"detail\": \"{detail}\", \"commit\": \"{sha}\", \"handed_in\": true, \"base\": \"staged\"}}\n")
}

// A final message that lists built tasks still owed their ticks defers no defect: a task whose hand-in commit (the pool log's `done`
// line) or done ref is on origin/main or staging is built and waits only on its tick or its landing. One whose hand-in is on neither,
// or that has none, is still held.
// Asserts CRUCIAL_DEFECT_NOT_DEFERRED.in_hand_passes.
#[test]
fn a_task_built_and_on_main_or_staging_is_not_deferred() {
    l7r_base::log::quiet();
    let d = l7r_base::tempdir::TempDir::new("guard-defer-landed");
    git(&d, &["init", "-q", "-b", "main"]);
    std::fs::create_dir_all(d.join("specs/461-landing-lane")).unwrap();
    std::fs::create_dir_all(d.join("specs/464-tiers")).unwrap();
    std::fs::write(
        d.join("specs/461-landing-lane/tasks.md"),
        "- [ ] T237 on main\n- [ ] T92 a done ref on staging\n- [ ] T58 built, on no branch\n- [ ] T59 never built\n",
    )
    .unwrap();
    std::fs::write(
        d.join("specs/464-tiers/tasks.md"),
        "- [ ] T124 on staging\n",
    )
    .unwrap();
    let on_main = commit(&d, "461 T237: the fix");
    git(&d, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let on_staging = commit(&d, "464 T124: the fix");
    let ref_only = commit(&d, "461 T92: the fix");
    git(&d, &["update-ref", "refs/heads/staging", "HEAD"]);
    git(&d, &["update-ref", "refs/l7r/done/461-T92", &ref_only]);
    git(&d, &["checkout", "-q", "--detach", &on_main]);
    let nowhere = commit(&d, "461 T58: the fix");
    std::fs::write(
        d.join(".git/builder-pool.log"),
        [
            done("461 T237", &on_main),
            done("464 T124", &on_staging),
            done("461 T58", &nowhere),
        ]
        .concat(),
    )
    .unwrap();
    for last in [
        "461 T237 is still open: it waits on its tick.",
        "464 T124 is still open, owed its landing.",
        "T92 is still open.",
        "464 T124, 461 T237 and 461 T92 are still open (owed ticks after repair r70).",
    ] {
        assert_eq!(stop(&d, last), None, "{last}");
    }
    let got = stop(&d, "T58 and T59 are still open; T237 too.").unwrap();
    assert!(got.contains("461 T58") && got.contains("461 T59"), "{got}");
    assert!(!got.contains("461 T237"), "{got}");
}

// In the develop branch layout the coordinator works in a linked worktree (its `.git` a FILE) whose tasks.md holds the boxes, while the
// pool's registry and log stand in the git common directory the resolver reads - the checkout's, where the registry names the
// coordinator's tree. A task a builder's tree holds, or whose hand-in is on origin/main, passes; one neither is held.
// Asserts CRUCIAL_DEFECT_NOT_DEFERRED.in_hand_passes.
#[test]
fn in_the_develop_branch_layout_the_registry_and_log_are_the_checkout_s() {
    l7r_base::log::quiet();
    let base = l7r_base::tempdir::TempDir::new("guard-defer-layout");
    let (checkout, coord) = l7r_base::testkit::held_linked_worktree(&base);
    let common = checkout.join(".git");
    std::fs::create_dir_all(coord.join("specs/461-landing-lane")).unwrap();
    std::fs::write(
        coord.join("specs/461-landing-lane/tasks.md"),
        "- [ ] T58 a lane bug\n- [ ] T95 briefed\n- [ ] T237 on main\n",
    )
    .unwrap();
    let tree = |path: PathBuf, task: &str| l7r_base::builder_pool::Tree {
        tree: path,
        feature: "461-landing-lane".to_owned(),
        tasks: vec![task.to_owned()],
        since: String::new(),
    };
    let held = [
        tree(coord.clone(), l7r_base::builder_pool::COORDINATOR),
        tree(checkout.join(".worktrees/b1"), "T95"),
    ];
    l7r_base::builder_pool::write(&common, &held).unwrap();
    let layout = l7r_base::layout::Layout::of(&coord).unwrap();
    assert_eq!(layout.shape(), l7r_base::layout::Shape::Layout);
    assert_eq!(layout.common(), common.canonicalize().unwrap());
    let on_main = commit(&coord, "461 T237: the fix");
    git(&coord, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    std::fs::write(common.join("builder-pool.log"), done("461 T237", &on_main)).unwrap();
    for last in [
        "T95 is still open.",
        "461 T237 is still open: it waits on its tick.",
    ] {
        assert_eq!(stop(&coord, last), None, "{last}");
    }
    let got = stop(&coord, "T58 is still open.").unwrap();
    assert!(got.contains("461 T58"), "{got}");
}

// A task kept on its handout's task branch (`refs/heads/task/<feature>-<T1>[+<T2>...]`), the branch on staging, is built as one under a
// done ref is - each of the branch's tasks, another feature's too; a branch off both is held.
// Asserts CRUCIAL_DEFECT_NOT_DEFERRED.in_hand_passes.
#[test]
fn a_task_kept_on_its_task_branch_on_staging_is_not_deferred() {
    l7r_base::log::quiet();
    let d = l7r_base::tempdir::TempDir::new("guard-defer-branch");
    git(&d, &["init", "-q", "-b", "main"]);
    std::fs::create_dir_all(d.join("specs/461-landing-lane")).unwrap();
    std::fs::create_dir_all(d.join("specs/464-tiers")).unwrap();
    std::fs::write(
        d.join("specs/461-landing-lane/tasks.md"),
        "- [ ] T92 on a branch on staging\n- [ ] T93 beside it\n- [ ] T58 on a branch off staging\n",
    )
    .unwrap();
    std::fs::write(d.join("specs/464-tiers/tasks.md"), "- [ ] T124 beside it\n").unwrap();
    let kept = commit(&d, "461 T92, T93, 464 T124: the fix");
    git(&d, &["update-ref", "refs/heads/staging", "HEAD"]);
    git(
        &d,
        &["update-ref", "refs/heads/task/461-T92+T93+464-T124", &kept],
    );
    let off = commit(&d, "461 T58: the fix");
    git(&d, &["update-ref", "refs/heads/task/461-T58", &off]);
    git(&d, &["checkout", "-q", "--detach", &kept]);
    for last in ["T92 is still open.", "461 T93 and 464 T124 are still open."] {
        assert_eq!(stop(&d, last), None, "{last}");
    }
    let got = stop(&d, "T58 is still open.").unwrap();
    assert!(got.contains("461 T58"), "{got}");
}

// An open task of a lane feature whose directory moved under `specs/open/features/` is a deferral still.
// Asserts CRUCIAL_DEFECT_NOT_DEFERRED.lane_and_tools_only.
#[test]
fn a_deferral_is_held_where_its_feature_moved() {
    let d = world("moved");
    let open = d.join("specs/open/features");
    std::fs::create_dir_all(&open).unwrap();
    let from = d.join("specs/461-landing-lane");
    std::fs::rename(from, open.join("461-landing-lane")).unwrap();
    let got = stop(&d, "461 T58 should be fixed soon.").unwrap();
    assert!(got.contains("461 T58"), "{got}");
}

// Each branch of each pattern still matches through its word check.
#[test]
fn each_branch_of_a_deferral_passes_its_word_check() {
    use crate::guards::escalation_hooks::builds::matched;
    matched(
        &super::DEFERS,
        &[
            "should be fixed soon",
            "will land shortly",
            "ought to be mended later",
            "will be resolved soon",
            "until 464 T5 lands",
            "until T5's review is fixed",
            "until T5 is  landed",
            "until T5 is mended",
            "is still  open",
            "remains open",
            "stays open",
            "left to the queue",
            "waits on the  queue",
        ],
    );
    matched(&super::TASK, &["464 T58", "T58"]);
}
