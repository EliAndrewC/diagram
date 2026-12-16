// 477 T591, RED FIRST on 2026-12-15's criss-cross stops (477 T577: C5, C7, R1, R3; C7 alone 42 messages and 29.3M cache-read
// tokens): the filing merged the clone's HEAD onto `staging` and left the clone where it stood, so the clone's next hand merge of
// `staging` made a second merge base and git's virtual base held a conflict of its own. The filing now replays the clone's own
// commits onto `staging`'s tip, each kept as a commit of its own, and moves the clone's detached HEAD there: `staging` never holds a
// merge of the clone's, and the clone stands on `staging`'s line.

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::file;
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
