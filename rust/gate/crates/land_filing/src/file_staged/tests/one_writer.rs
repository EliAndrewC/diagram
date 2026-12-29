// The filing is the one writer of a feature's roll-overs and of a tick's archive moves - on the commit `staging` takes, never in the clone
// - so a `plan/<n>-` or `tasks/<n>-` part is never made on two sides.

use karo_gate_core::ci::fixtures::{git, put};
use karo_records::features::archive::MD_BOUND;

use super::super::super::branches::STAGING;
use super::super::file;
use super::{the_draft_stands, with_a_foreign_draft, HOME, SPEC_MD};

const PLAN_MD: &str = "specs/open/features/451-x/plan.md";
const TASKS_MD: &str = "specs/open/features/451-x/tasks.md";

// A finished T01 section and the sections of `ids`, tasks with no file of their own, each about 2,500 bytes, after a plan's head.
fn plan_of(ids: std::ops::RangeInclusive<usize>) -> String {
    std::iter::once("# Plan\n\n### T01 (a finished section)\n\nDone.\n\n".to_owned())
        .chain(ids.map(|n| {
            format!(
                "### T{n:02} (a section)\n\n{}\n",
                "A section's line, its task no file of its own.\n".repeat(48)
            )
        }))
        .collect()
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

// The clone's commit holds plan.md as it wrote it, and the commit `staging` takes, on the clone's commit laid on a hand-in
// that moved it meanwhile, rolls the plan over and moves the section of the finished T01 to the archive. Rolled over in the clone, its parts would meet
// those of a hand-in's own roll-over as add/add conflicts.
// Asserts MARKDOWN_SIZE_CAPPED.one_writer_rolls.
#[test]
fn the_filing_rolls_over_and_archives_on_the_merged_commit_and_the_clone_keeps_its_own() {
    let w = with_a_foreign_draft("file-staged-one-writer");
    // T01 ticked on a line
    put(&w.root, TASKS_MD, "- [x] T01 done\n");
    put(&w.root, PLAN_MD, &plan_of(32..=34));
    git(&w.root, &["add", "--", HOME]);
    git(&w.root, &["reset", "-q", "--", SPEC_MD]);
    git(&w.root, &["commit", "-qm", "the plan"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    // a hand-in moves staging meanwhile, so the filing replays
    w.hand_in(&[("docs/a-hand-in.md", "a hand-in's own file\n")]);
    let whole = plan_of(32..=40);
    assert!(whole.len() > MD_BOUND, "{}", whole.len());
    put(&w.root, PLAN_MD, &whole);
    let said = file(
        &w.root,
        "451 T35-T40's sections",
        &[PLAN_MD.to_owned()],
        None,
    );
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

// A decision's history the filing carries past the bar is rolled over on the commit `staging` takes, by the same one writer.
// Asserts MARKDOWN_SIZE_CAPPED.one_writer_rolls.
#[test]
fn the_filing_rolls_a_decision_s_history_over_on_the_commit_staging_takes() {
    const HISTORY: &str = "docs/process/A_B/history.md";
    let w = with_a_foreign_draft("file-staged-history");
    let entries = |n: usize| -> String {
        let one = |i| format!("## Entry {i}\n\n- **Taken**: {}\n", "x".repeat(3_000));
        (1..=n).map(one).collect::<Vec<_>>().join("\n")
    };
    put(&w.root, HISTORY, &entries(1));
    git(&w.root, &["add", "--", HISTORY]);
    git(&w.root, &["reset", "-q", "--", SPEC_MD]);
    git(&w.root, &["commit", "-qm", "the history"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    put(&w.root, HISTORY, &entries(7));
    let said = file(&w.root, "six entries", &[HISTORY.to_owned()], None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    let line = "docs/process/A_B/history.md was past the 20000-byte md-size bar, so it rolled over: its oldest entries moved whole into docs/process/A_B/history/01.md";
    assert!(said.stdout.contains(line), "{}", said.stdout);
    let part = at(&w, STAGING, "docs/process/A_B/history/01.md");
    assert!(part.starts_with("## Entry 1\n"), "{part}");
    assert!(at(&w, STAGING, HISTORY).starts_with("## Entry 5\n"));
}
