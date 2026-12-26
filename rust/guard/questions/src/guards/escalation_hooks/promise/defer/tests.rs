// The deferred-defect Stop rule, on the words a session puts a defect off in and on fixture trees.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{deferred, rule};
use l7r_hooks::protocol::Event;
use l7r_os::session::Session;

fn world(tag: &str) -> l7r_os::tempdir::Held<PathBuf> {
    l7r_os::log::quiet();
    let d = l7r_os::tempdir::TempDir::new(&format!("guard-defer-{tag}"));
    std::fs::create_dir_all(d.join(".git")).unwrap();
    for (dir, tasks) in [
        ("specs/open/features/461-landing-lane", "- [ ] T58 [bugfix] [kind: local/tooling] a lane bug\n- [ ] T90 [blocking] [bugfix] [kind: local/tooling] the lane is down\n- [x] T91 done\n- [ ] T95 [bugfix] [kind: local/tooling] briefed\n"),
        ("specs/open/features/464-tiers", "- [ ] T58 [P] [bugfix] [kind: local/tooling] lane-stop stops the wrong runner\n- [ ] T89 [bugfix] [kind: local/tooling] restart rule\n"),
        ("specs/open/features/462-other", "- [ ] T7 [bugfix] [kind: local/map] a road\n- [ ] T8 [kind: local/tooling] a new tool\n- [ ] T9 [bugfix] of no kind\n"),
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

// The words that put a defect off are read when they name an open bugfix of the tools.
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
    assert!(got.contains("specs/open/features/464-tiers/tasks.md"),);
    // the rank is a command, never a hand edit of the box
    let both = got.contains("make task-tag F=461 T=T58 TAG=blocking")
        && got.contains("make task-tag F=464 T=T58 TAG=blocking");
    assert!(both, "{got}");
}

// A task ranked blocking, briefed (held in a pool tree), ticked, absent or, by its own line, no bugfix of the tools is no deferral the rule holds; nor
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
        "462 T8 and 462 T9 are still open.",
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
    let said = l7r_os::testkit::git::run(&d.to_string_lossy(), args);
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
    l7r_os::log::quiet();
    let d = l7r_os::tempdir::TempDir::new("guard-defer-landed");
    git(&d, &["init", "-q", "-b", "main"]);
    std::fs::create_dir_all(d.join("specs/open/features/461-landing-lane")).unwrap();
    std::fs::create_dir_all(d.join("specs/open/features/464-tiers")).unwrap();
    std::fs::write(
        d.join("specs/open/features/461-landing-lane/tasks.md"),
        "- [ ] T237 [bugfix] [kind: local/tooling] on main\n- [ ] T92 [bugfix] [kind: local/tooling] a done ref on staging\n- [ ] T58 [bugfix] [kind: local/tooling] built, on no branch\n- [ ] T59 [bugfix] [kind: local/tooling] never built\n",
    )
    .unwrap();
    std::fs::write(
        d.join("specs/open/features/464-tiers/tasks.md"),
        "- [ ] T124 [bugfix] [kind: local/tooling] on staging\n",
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
    l7r_os::log::quiet();
    let base = l7r_os::tempdir::TempDir::new("guard-defer-layout");
    let (checkout, coord) = l7r_os::testkit::held_linked_worktree(&base);
    let common = checkout.join(".git");
    std::fs::create_dir_all(coord.join("specs/open/features/461-landing-lane")).unwrap();
    std::fs::write(
        coord.join("specs/open/features/461-landing-lane/tasks.md"),
        "- [ ] T58 [bugfix] [kind: local/tooling] a lane bug\n- [ ] T95 [bugfix] [kind: local/tooling] briefed\n- [ ] T237 [bugfix] [kind: local/tooling] on main\n",
    )
    .unwrap();
    let tree = |path: PathBuf, task: &str| l7r_text::builder_pool::Tree {
        tree: path,
        feature: "461-landing-lane".to_owned(),
        tasks: vec![task.to_owned()],
        since: String::new(),
    };
    let held = [
        tree(coord.clone(), l7r_text::builder_pool::COORDINATOR),
        tree(checkout.join(".worktrees/b1"), "T95"),
    ];
    l7r_text::builder_pool::write(&common, &held).unwrap();
    let layout = l7r_text::layout::Layout::of(&coord).unwrap();
    assert_eq!(layout.shape(), l7r_text::layout::Shape::Layout);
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
    l7r_os::log::quiet();
    let d = l7r_os::tempdir::TempDir::new("guard-defer-branch");
    git(&d, &["init", "-q", "-b", "main"]);
    std::fs::create_dir_all(d.join("specs/open/features/461-landing-lane")).unwrap();
    std::fs::create_dir_all(d.join("specs/open/features/464-tiers")).unwrap();
    std::fs::write(
        d.join("specs/open/features/461-landing-lane/tasks.md"),
        "- [ ] T92 [bugfix] [kind: local/tooling] on a branch on staging\n- [ ] T93 [bugfix] [kind: local/tooling] beside it\n- [ ] T58 [bugfix] [kind: local/tooling] on a branch off staging\n",
    )
    .unwrap();
    std::fs::write(
        d.join("specs/open/features/464-tiers/tasks.md"),
        "- [ ] T124 [bugfix] [kind: local/tooling] beside it\n",
    )
    .unwrap();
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

// An open defect of a feature whose directory moved under `specs/open/features/` is a deferral still.
// Asserts CRUCIAL_DEFECT_NOT_DEFERRED.lane_and_tools_only.
#[test]
fn a_deferral_is_held_where_its_feature_moved() {
    let d = world("moved");
    let open = d.join("specs/open/features");
    std::fs::create_dir_all(&open).unwrap();
    let from = d.join("specs/open/features/461-landing-lane");
    std::fs::rename(from, open.join("461-landing-lane")).unwrap();
    let got = stop(&d, "461 T58 should be fixed soon.").unwrap();
    assert!(got.contains("461 T58"), "{got}");
}

// A task's file: its id, its fields and its title.
fn file(d: &Path, rel: &str, id: &str, title: &str, fields: &str) {
    let path = d.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let text = format!("---\nid: {id}\ntitle: {title}\ntype: Hook\n{fields}---\n\nWords.\n");
    std::fs::write(path, text).unwrap();
}

const HOME: &str = "specs/open/standalone-tasks";
const TOOLS: &str = "bugfix: yes\nkind: local/tooling\n";

// A standalone task is a file of its own and of no feature: a bugfix of the tools is held, its commands and its file named; a bugfix of
// the maps, a tool's new work, a ranked one, a briefed one and a finished one pass.
// Asserts CRUCIAL_DEFECT_NOT_DEFERRED.lane_and_tools_only.
// Asserts CRUCIAL_DEFECT_NOT_DEFERRED.in_hand_passes.
#[test]
fn a_standalone_defect_of_the_tools_is_held() {
    let d = world("standalone");
    let put = |id: &str, fields: &str| file(&d, &format!("{HOME}/{id}.md"), id, "a fault", fields);
    put("S12", TOOLS);
    put("S13", "bugfix: yes\nkind: local/map\n");
    put("S14", "kind: local/tooling\n");
    put("S15", &format!("blocking: yes\n{TOOLS}"));
    put("S16", TOOLS);
    file(
        &d,
        "specs/closed/standalone-tasks/S17.md",
        "S17",
        "done",
        TOOLS,
    );
    let pool = json!({"trees": [{"tree": d.join(".worktrees/b1"), "feature": "standalone", "tasks": ["S16"], "since": "x"}]});
    std::fs::write(d.join(".git/builder-pool.json"), pool.to_string()).unwrap();
    for last in ["S12 is still open.", "It waits until S12 lands."] {
        let got = stop(&d, last).unwrap();
        for words in [
            "standalone S12: rank it",
            "make task-tag F=standalone T=S12 TAG=blocking",
            "make builder-brief T=S12 F=standalone KIND=fix",
            "specs/open/standalone-tasks/S12.md",
        ] {
            assert!(got.contains(words), "{words}: {got}");
        }
    }
    for id in ["S13", "S14", "S15", "S16", "S17", "S99", "T12"] {
        assert_eq!(stop(&d, &format!("{id} is still open.")), None, "{id}");
    }
}

// A standalone task whose hand-in stands on staging, by the pool's log or by its done ref, is built; one with neither is held.
// Asserts CRUCIAL_DEFECT_NOT_DEFERRED.in_hand_passes.
#[test]
fn a_standalone_task_built_is_not_deferred() {
    l7r_os::log::quiet();
    let d = l7r_os::tempdir::TempDir::new("guard-defer-standalone-built");
    git(&d, &["init", "-q", "-b", "main"]);
    for id in ["S12", "S13", "S14"] {
        file(&d, &format!("{HOME}/{id}.md"), id, "a fault", TOOLS);
    }
    commit(&d, "the base");
    git(&d, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let logged = commit(&d, "standalone S12: the fix");
    let kept = commit(&d, "standalone S13: the fix");
    git(&d, &["update-ref", "refs/heads/staging", "HEAD"]);
    git(&d, &["update-ref", "refs/l7r/done/standalone-S13", &kept]);
    std::fs::write(
        d.join(".git/builder-pool.log"),
        done("standalone S12", &logged),
    )
    .unwrap();
    let got = stop(&d, "S12, S13 and S14 are still open.").unwrap();
    assert!(got.contains("standalone S14: rank it"), "{got}");
    let passed = !got.contains("S12: rank") && !got.contains("S13: rank");
    assert!(passed, "{got}");
}

// A defect filed under any open feature, as a file of its own, is held by each form its id is written in; one of a closed feature is
// not, though its line says it is open.
// Asserts CRUCIAL_DEFECT_NOT_DEFERRED.lane_and_tools_only.
#[test]
fn a_defect_of_any_open_feature_is_held() {
    let d = world("any");
    let own = "specs/open/features/527-later/tasks/F527.T04.md";
    file(&d, own, "F527.T04", "a fault", TOOLS);
    let closed = d.join("specs/closed/features/470-over");
    std::fs::create_dir_all(&closed).unwrap();
    std::fs::write(
        closed.join("tasks.md"),
        "- [ ] T4 [bugfix] [kind: local/tooling] left\n",
    )
    .unwrap();
    for id in ["527 T04", "F527.T04", "527 T4", "T4"] {
        let got = stop(&d, &format!("It waits until {id} lands.")).unwrap();
        let named = got.contains("make task-tag F=527 T=T04") && got.contains(own);
        assert!(named, "{id}: {got}");
        assert!(!got.contains("470"), "{id}: {got}");
    }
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
            "until F464.T5 lands",
            "until S5 lands",
            "is still  open",
            "remains open",
            "stays open",
            "left to the queue",
            "waits on the  queue",
        ],
    );
    matched(&super::TASK, &["464 T58", "F464.T58", "T58", "S58"]);
}
