// The filing is the one writer of a feature's roll-overs and of a tick's archive moves - on the commit `staging` takes, never in the clone
// - so a `plan/<n>-` or `tasks/<n>-` part is never made on two sides.

use std::fmt::Write as _;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_records::features::archive::MD_BOUND;

use super::super::super::branches::STAGING;
use super::super::file;
use super::{the_draft_stands, with_a_foreign_draft};

const PLAN_MD: &str = "specs/open/features/451-x/plan.md";
const TASKS_MD: &str = "specs/open/features/451-x/tasks.md";

// A finished T01 section and the open sections of `ids`, each about 2,500 bytes, after a plan's head.
fn plan_of(ids: std::ops::RangeInclusive<usize>) -> String {
    std::iter::once("# Plan\n\n### T01 (a finished section)\n\nDone.\n\n".to_owned())
        .chain(ids.map(|n| {
            format!(
                "### T{n:02} (an open section)\n\n{}\n",
                "An open section's line, its task not yet built.\n".repeat(48)
            )
        }))
        .collect()
}

// T01 ticked and the open boxes of `ids`.
fn tasks_of(ids: std::ops::RangeInclusive<usize>) -> String {
    ids.fold("- [x] T01 done\n".to_owned(), |mut s, n| {
        let _ = writeln!(s, "- [ ] T{n:02} open");
        s
    })
}

// What `rev` holds at `path`, "" for nothing.
fn at(w: &super::World, rev: &str, path: &str) -> String {
    let (code, out) =
        super::super::super::unfinished::git(&w.root, &["show", &format!("{rev}:{path}")]).unwrap();
    if code == 0 {
        out
    } else {
        String::new()
    }
}

// The clone's commit holds plan.md and tasks.md as it wrote them, and the commit `staging` takes, on the clone's commit laid on a hand-in
// that moved it meanwhile, rolls the plan over and moves the section of the finished T01 to the archive. Rolled over in the clone, its parts would meet
// those of a hand-in's own roll-over as add/add conflicts.
// Asserts MARKDOWN_SIZE_CAPPED.one_writer_rolls.
#[test]
fn the_filing_rolls_over_and_archives_on_the_merged_commit_and_the_clone_keeps_its_own() {
    let w = with_a_foreign_draft("file-staged-one-writer");
    put(&w.root, TASKS_MD, &tasks_of(2..=4));
    put(&w.root, PLAN_MD, &plan_of(2..=4));
    git(&w.root, &["add", "--", TASKS_MD, PLAN_MD]);
    git(&w.root, &["commit", "-qm", "the plan"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    // a hand-in moves staging meanwhile, so the filing replays
    w.hand_in(&[("docs/a-hand-in.md", "a hand-in's own file\n")]);
    let whole = plan_of(2..=10);
    assert!(whole.len() > MD_BOUND, "{}", whole.len());
    put(&w.root, TASKS_MD, &tasks_of(2..=10));
    put(&w.root, PLAN_MD, &whole);
    let said = file(&w.root, "451 T05-T10 filed", &[], None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(
        said.stdout.contains("(replayed, 1 commit(s))"),
        "{}",
        said.stdout
    );
    assert!(
        said.stdout.contains(&format!("file-staged: on the commit {STAGING} took, after its merge (477 T588): archived the plan sections of T01 to plan-done.md; specs/open/features/451-x/plan.md was past the 20000-byte md-size bar, so it rolled over (make plan-split, 477 T328): ")),
        "{}",
        said.stdout
    );
    // the clone's commit, replayed onto the hand-in, as it wrote it: no part, nothing archived; the one writer's commit on it is the one
    // staging takes, and the clone is moved onto that
    let own = format!("{}^", w.rev(STAGING));
    assert_eq!(w.rev("HEAD"), w.rev(STAGING));
    assert_eq!(at(&w, &own, PLAN_MD), whole);
    assert!(at(&w, &own, TASKS_MD).starts_with("- [x] T01 done\n"));
    let parts = git(
        &w.root,
        &["ls-tree", "--name-only", &own, "specs/open/features/451-x/"],
    );
    assert!(
        !parts.contains("specs/open/features/451-x/plan\n") && !parts.contains("tasks-done"),
        "{parts}"
    );
    assert!(w.root.join("specs/open/features/451-x/plan").is_dir());
    // staging's: rolled over and archived, the clone's commit below it
    let plan = at(&w, STAGING, PLAN_MD);
    assert!(
        plan.len() <= MD_BOUND && !plan.contains("### T01 ("),
        "{plan}"
    );
    let listed = git(
        &w.root,
        &[
            "ls-tree",
            "-r",
            "--name-only",
            STAGING,
            "specs/open/features/451-x/",
        ],
    );
    assert!(
        listed.contains("specs/open/features/451-x/plan/01-"),
        "{listed}"
    );
    assert!(at(&w, STAGING, "specs/open/features/451-x/plan-done.md")
        .contains("### T01 (a finished section)"));
    // the ticked line stays in tasks.md: only the plan's sections are archived
    assert!(at(&w, STAGING, TASKS_MD).contains("- [x] T01 done"));
    assert!(!listed.contains("tasks-done"), "{listed}");
    assert!(at(&w, STAGING, "docs/a-hand-in.md").contains("a hand-in"));
    let below = super::super::super::unfinished::git(
        &w.root,
        &["merge-base", "--is-ancestor", "HEAD", STAGING],
    )
    .unwrap()
    .0;
    assert_eq!(below, 0);
    the_draft_stands(&w);
}
