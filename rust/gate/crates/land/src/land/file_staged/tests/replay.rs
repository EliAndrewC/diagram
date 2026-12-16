// 477 T591, RED FIRST on 2026-12-15's criss-cross stops (477 T577: C5, C7, R1, R3; C7 alone 42 messages and 29.3M cache-read
// tokens): the filing merged the clone's HEAD onto `staging` and left the clone where it stood, so the clone's next hand merge of
// `staging` made a second merge base and git's virtual base held a conflict of its own. The filing now replays the clone's own
// commits onto `staging`'s tip, each kept as a commit of its own, and moves the clone's detached HEAD there: `staging` never holds a
// merge of the clone's, and the clone stands on `staging`'s line.

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::super::carry::pick::filing_held;
use super::super::file;
use super::super::replay::nothing_own;
use super::{at_tip, with_task, World, STAGED, TASKS_MD};

// The merge commits `staging` holds past `since`.
fn merges_since(w: &World, since: &str) -> String {
    git(
        &w.root,
        &["rev-list", "--merges", &format!("{since}..{STAGING}")],
    )
}

#[test]
fn a_diverged_clone_is_replayed_onto_staging_commit_by_commit_and_moved_there() {
    let w = World::new("file-staged-replay", STAGED);
    let start = w.rev(STAGING);
    let handed = w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    put(&w.root, "docs/a.md", "a\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the clone's first"]);
    put(&w.root, TASKS_MD, &with_task("T10"));
    let said = file(&w.root, "451: T10 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("(replayed, 2 commit(s))"),
        "{}",
        said.stdout
    );
    // no merge on staging: the clone's two commits laid on the hand-in, in order, with their own subjects
    assert_eq!(merges_since(&w, &start), "");
    let tip = w.rev(STAGING);
    assert_eq!(w.rev(&format!("{tip}~2")), handed);
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s", &tip]),
        "451: T10 filed"
    );
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s", &format!("{tip}^")]),
        "the clone's first"
    );
    assert!(at_tip(&w, TASKS_MD).contains("T10 filed"));
    // the clone moved onto the tip, the hand-in's file with it
    assert_eq!(w.rev("HEAD"), tip);
    assert!(w.root.join("rust/handed.rs").exists());
    assert!(
        said.stdout.contains("the clone moved onto it"),
        "{}",
        said.stdout
    );
    // a second round, the clone's hand merge of staging between: one merge base, and still no merge on staging
    let second = w.hand_in(&[("rust/second.rs", "fn s() {}\n")]);
    put(&w.root, "docs/b.md", "b\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the clone's second"]);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(merges_since(&w, &start), "");
    assert_eq!(w.rev(&format!("{STAGING}^")), second);
    assert_eq!(w.rev("HEAD"), w.rev(STAGING));
    assert_eq!(
        git(&w.root, &["merge-base", "--all", "HEAD", STAGING])
            .lines()
            .count(),
        1
    );
}

// A commit of the clone's whose change a hand-in made too (one of several, so git's patch ids differ) is picked empty and skipped:
// the replay makes the others alone.
#[test]
fn a_commit_whose_change_the_tip_holds_is_skipped_by_the_replay() {
    let w = World::new("file-staged-replay-empty", STAGED);
    let handed = w.hand_in(&[("docs/x.md", "x\n"), ("rust/handed.rs", "fn h() {}\n")]);
    put(&w.root, "docs/x.md", "x\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the clone's x"]);
    put(&w.root, "docs/y.md", "y\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the clone's y"]);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("(replayed, 1 commit(s))"),
        "{}",
        said.stdout
    );
    assert_eq!(w.rev(&format!("{STAGING}^")), handed);
    assert_eq!(at_tip(&w, "docs/y.md"), "y");
}

// A pick that refuses to start - an untracked file in its way in the scratch tree, here a post-checkout hook's - stops the filing,
// `staging` unmoved, the commit and git's words named.
#[test]
fn a_pick_that_refuses_to_start_stops_the_filing_with_staging_unmoved() {
    let w = World::new("file-staged-replay-refused", STAGED);
    let handed = w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    put(&w.root, "docs/x.md", "x\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the clone's x"]);
    let hooks = w.dir.join("hooks");
    put(
        &hooks,
        "post-checkout",
        "#!/bin/sh\ngit ls-files --error-unmatch docs/x.md >/dev/null 2>&1 || echo x > docs/x.md\n",
    );
    {
        use std::os::unix::fs::PermissionsExt as _;
        let hook = hooks.join("post-checkout");
        std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    git(
        &w.root,
        &["config", "core.hooksPath", &hooks.to_string_lossy()],
    );
    let said = file(&w.root, "", &[], None);
    git(&w.root, &["config", "--unset", "core.hooksPath"]);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(
        said.stderr
            .contains("the replay onto refs/heads/staging stops on")
            && said.stderr.contains("docs/x.md"),
        "{}",
        said.stderr
    );
    assert_eq!(w.rev(STAGING), handed);
}

// One commit of the clone's laid on the tip a hand-in moved, the clone moved there and the reply saying so.
#[test]
fn a_tip_a_hand_in_moved_is_replayed_onto_and_the_clone_moves_there() {
    let w = World::new("file-staged-merge", STAGED);
    let handed = w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    put(&w.root, TASKS_MD, &with_task("T10"));
    let said = file(&w.root, "451: T10 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("(replayed, 1 commit(s))"),
        "{}",
        said.stdout
    );
    // replayed (477 T591): staging the clone's commit laid on the hand-in, no merge, and the clone moved onto it
    let tip = w.rev(STAGING);
    assert_eq!(w.rev(&format!("{tip}^")), handed);
    assert_eq!(
        git(&w.root, &["rev-list", "--count", "--merges", &tip]),
        "0"
    );
    assert_eq!(w.rev("HEAD"), tip);
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s"]),
        "451: T10 filed"
    );
    assert!(
        said.stdout.contains("the clone moved onto it (477 T591)"),
        "{}",
        said.stdout
    );
    assert!(w.root.join("rust/handed.rs").exists());
    assert_eq!(at_tip(&w, "rust/handed.rs"), "fn h() {}");
}

// The task lines of 477's tasks.md around 2026-12-16's doubling, each with its `research:` line: `ids` in order, then the GM's row.
fn boxes(ids: &[&str]) -> String {
    let mut out = String::from("# Tasks\n\n## Dependencies\n\n");
    for id in ids {
        out.push_str(&format!(
            "- [ ] {id} task {id}\n      research: rendering\n"
        ));
    }
    out + "- [ ] GM review (make gm-reviewed F=451)\n      research: rendering\n"
}

// A plan holding an unfilled stub for each of `ids`.
fn stubs(ids: &[&str]) -> String {
    let mut out = String::from("# Plan\n");
    for id in ids {
        out.push_str(&format!("\n### {id} task {id}\n\n**Files**: (to fill)\n"));
    }
    out
}

const PLAN_MD: &str = "specs/451-x/plan.md";

// The clone off `staging` at the tasks of `base`, one commit of its own filing T16 (its box and its stub) on it; then `staging`
// moved by a hand-in to `tip`'s tasks and `plan`'s stubs.
fn filed_beside(tag: &str, base: &[&str], tip: &[&str], plan: &[&str]) -> (World, String) {
    let w = World::new(tag, STAGED);
    w.hand_in(&[(TASKS_MD, &boxes(base)), (PLAN_MD, &stubs(&["T12"]))]);
    git(&w.root, &["checkout", "-q", "--detach", STAGING]);
    let mut mine = base.to_vec();
    mine.push("T16");
    put(&w.root, TASKS_MD, &boxes(&mine));
    put(&w.root, PLAN_MD, &stubs(&["T12", "T16"]));
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "T16 filed"]);
    let sha = w.rev("HEAD");
    w.hand_in(&[(TASKS_MD, &boxes(tip)), (PLAN_MD, &stubs(plan))]);
    (w, sha)
}

// 477 T619, RED FIRST on 2026-12-16's doubled T616 and T617 (the clone's 552c268571 replayed onto staging's 97f13fe059): a clone
// left off `staging` since an earlier filing replayed its task-add there replays it again - git's patch ids differ, staging having
// archived the two boxes above it since - and git's clean pick laid the box a second time with the same words, so `taken_ids`
// stopped every later filing (red: "task id T16 is on two task lines"). The replay skips a filing the tip holds whole, and the
// clone, with nothing of its own left, is moved onto the tip.
#[test]
fn a_task_filing_the_tip_holds_by_id_and_words_is_not_replayed_again() {
    let tip = ["T12", "T15", "T16", "T17"];
    let (w, _) = filed_beside(
        "file-staged-replay-again",
        &["T12", "T13", "T14"],
        &tip,
        &["T12", "T16"],
    );
    let before = w.rev(STAGING);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(said.stdout.contains("nothing to file"), "{}", said.stdout);
    assert!(
        said.stdout.contains("the clone moved onto"),
        "{}",
        said.stdout
    );
    assert_eq!(w.rev(STAGING), before);
    assert_eq!(at_tip(&w, TASKS_MD), boxes(&tip).trim_end());
    assert_eq!(w.rev("HEAD"), before);
}

// What is not held of a filing: its box under other words, a box it removes that the tip still holds, a plan line the tip lacks, or
// no box at all - each replayed, never skipped.
#[test]
fn a_filing_the_tip_does_not_hold_whole_is_not_held() {
    let base = ["T12", "T13", "T14"];
    // held: its box and its stub both on the tip
    let (w, sha) = filed_beside(
        "file-staged-held-yes",
        &base,
        &["T12", "T16"],
        &["T12", "T16"],
    );
    assert!(filing_held(&w.root, &sha, &w.rev(STAGING)).unwrap());
    // its stub not on the tip
    let (w, sha) = filed_beside("file-staged-held-plan", &base, &["T12", "T16"], &["T12"]);
    assert!(!filing_held(&w.root, &sha, &w.rev(STAGING)).unwrap());
    // its box not on the tip
    let (w, sha) = filed_beside("file-staged-held-box", &base, &["T12"], &["T12", "T16"]);
    assert!(!filing_held(&w.root, &sha, &w.rev(STAGING)).unwrap());
    // a box it removes still on the tip: T13 dropped beside T16 filed
    let (w, _) = filed_beside(
        "file-staged-held-gone",
        &base,
        &["T12", "T13", "T16"],
        &["T12", "T16"],
    );
    put(&w.root, TASKS_MD, &boxes(&["T12", "T14", "T16"]));
    git(&w.root, &["commit", "-qam", "T13 dropped"]);
    assert!(!filing_held(&w.root, &w.rev("HEAD"), &w.rev(STAGING)).unwrap());
    // a plan alone, no box: not a filing
    put(&w.root, PLAN_MD, &stubs(&["T12"]));
    git(&w.root, &["commit", "-qam", "a stub dropped"]);
    assert!(!filing_held(&w.root, &w.rev("HEAD"), &w.rev(STAGING)).unwrap());
}

// The held tree's door (`file_from`) never moves the clone: a "nothing to file" there says the clone was left where it stands.
#[test]
fn nothing_to_file_off_the_clone_s_own_head_says_the_clone_was_not_moved() {
    let (w, sha) = filed_beside(
        "file-staged-held-left",
        &["T12"],
        &["T12", "T16"],
        &["T12", "T16"],
    );
    let said = nothing_own(&w.root, &sha, false).unwrap().unwrap();
    assert!(
        said.stdout.contains("the clone left where it stands"),
        "{}",
        said.stdout
    );
    assert_eq!(w.rev("HEAD"), sha);
}
