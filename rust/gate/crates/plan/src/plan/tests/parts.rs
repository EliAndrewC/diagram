//! 477 T238: a plan rolled over into `plan/` parts (`l7r_shared::speckit::archive::plan_parts`) is read whole by `make plan-section`,
//! `make plan-delta`, `make decide` and the verdict's record, and the tick's archive takes a finished section from the part holding it.

use std::fmt::Write as _;

use l7r_shared::speckit::archive::plan_parts;

use super::{current, feature_at, repo, run, write_json};

/// A plan past the md-size bar: a decision, then sections T05 to T16 of about 2,000 bytes each.
fn big() -> String {
    let mut t = String::from("# plan\n\n**D1 - a decision.** Each tub by a door.\n\n## Tasks\n\n");
    for n in 5..=16 {
        let _ = write!(
            t,
            "### T{n:02} (thing {n})\n\n- {}\n\n",
            "a word ".repeat(285)
        );
    }
    t
}

/// Feature 375-x holding [`big`] reviewed CLEAR whole, its tasks `tasks`, then rolled over: (root, dir, the plan as it stood).
fn rolled(tasks: &str) -> (l7r_shared::tempdir::TempDir, std::path::PathBuf, String) {
    let root = repo();
    let text = big();
    let dir = feature_at(&root, Some(&text), None, "375-x");
    std::fs::write(dir.join("tasks.md"), tasks).unwrap();
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", &text));
    assert_eq!(
        run(&root, &["record", "375", &src, "--as", "spec-fidelity"]).code,
        0
    );
    assert_eq!(plan_parts::write(&dir).unwrap()[0], "plan/01-t05-to-t08.md");
    let now = std::fs::read_to_string(dir.join("plan.md")).unwrap();
    assert!(!now.contains("### T05") && now.contains("### T16"));
    (root, dir, text)
}

#[test]
fn a_rolled_over_plan_is_read_whole_by_its_readers() {
    let (root, dir, text) = rolled("- [ ] T05 a\n- [ ] T16 b\n");
    assert_eq!(plan_parts::full(&dir), text);
    // the blocks moved, unchanged: nothing owed
    let delta = run(&root, &["delta", "375"]);
    assert!(
        delta.stdout.contains("no block of 375-x's plan is owed"),
        "{} {}",
        delta.stdout,
        delta.stderr
    );
    let shown = run(&root, &["section", "375", "T05"]);
    assert!(
        shown
            .stdout
            .starts_with("==> T05 (plan.md)\n### T05 (thing 5)\n"),
        "{} {}",
        shown.stdout,
        shown.stderr
    );
    assert_eq!(run(&root, &["section-sha", "375", "T05"]).code, 0);
}

#[test]
fn plan_split_rolls_a_plan_over_and_says_what_it_wrote() {
    let root = repo();
    let dir = feature_at(&root, Some(&big()), None, "375-x");
    let said = run(&root, &["plan-split", "375"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("part(s) written") && said.stdout.contains("plan/01-t05-to-t08.md"),
        "{}",
        said.stdout
    );
    assert_eq!(plan_parts::full(&dir), big());
    // a second run has nothing to move
    assert!(run(&root, &["plan-split", "375"])
        .stdout
        .contains("stands as it is"));
    assert_eq!(run(&root, &["plan-split", "999"]).code, 2);
    std::fs::write(dir.join("plan.md"), big()).unwrap();
    std::fs::remove_dir_all(dir.join("plan")).unwrap();
    std::fs::write(dir.join("plan"), "in the way").unwrap();
    assert_eq!(run(&root, &["plan-split", "375"]).code, 1);
}

#[test]
fn the_archive_takes_a_finished_section_from_the_part_holding_it() {
    let (root, dir, _) = rolled("- [x] T05 a\n- [ ] T06 b\n");
    let said = run(&root, &["archive", "375"]).stdout;
    assert!(
        said.contains("1 task section(s) moved to 375-x/plan-done.md: T05"),
        "{said}"
    );
    let part = std::fs::read_to_string(dir.join("plan/01-t05-to-t08.md")).unwrap();
    assert!(!part.contains("### T05") && part.contains("### T06"));
    assert!(std::fs::read_to_string(dir.join("plan-done.md"))
        .unwrap()
        .contains("### T05 (thing 5)"));
    let whole = plan_parts::full(&dir);
    assert!(!whole.contains("### T05") && whole.contains("<!-- plan-archive: T05 to T05"));
    assert!(!std::fs::read_to_string(dir.join("plan.md"))
        .unwrap()
        .contains("### T05"));
}

/// 477 T384: a plan whose head alone is past the bar (483's of 2026-12-11, its `## Decisions` 16,609 bytes) rolls its oldest
/// decisions into `plan/` parts, and `make plan-section T=D<n>` and the plan review read them there, nothing owed for the move.
#[test]
fn plan_split_rolls_an_over_bar_head_s_decisions_and_its_readers_read_them() {
    let mut text = format!(
        "# plan\n\n## Summary\n\n{}\n\n## Decisions\n\n",
        "a word ".repeat(600)
    );
    for n in 1..=14 {
        let _ = write!(text, "**D{n} - choice {n}.** {}\n\n", "a word ".repeat(170));
    }
    text += "## Tasks\n\n### T18 (the stub)\n\n- stub\n";
    assert!(text.len() > l7r_shared::speckit::archive::MD_BOUND);
    let root = repo();
    let dir = feature_at(&root, Some(&text), None, "375-x");
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", &text));
    assert_eq!(
        run(&root, &["record", "375", &src, "--as", "spec-fidelity"]).code,
        0
    );
    let said = run(&root, &["plan-split", "375"]);
    assert!(
        said.stdout.contains("plan/decisions-01-d1-to-d"),
        "{} {}",
        said.stdout,
        said.stderr
    );
    assert_eq!(plan_parts::full(&dir), text);
    assert!(!std::fs::read_to_string(dir.join("plan.md"))
        .unwrap()
        .contains("**D2 - choice 2.**"));
    let shown = run(&root, &["section", "375", "D2"]);
    assert!(
        shown.stdout.contains("**D2 - choice 2.**"),
        "{} {}",
        shown.stdout,
        shown.stderr
    );
    let delta = run(&root, &["delta", "375"]);
    assert!(
        delta.stdout.contains("no block of 375-x's plan is owed"),
        "{} {}",
        delta.stdout,
        delta.stderr
    );
}
