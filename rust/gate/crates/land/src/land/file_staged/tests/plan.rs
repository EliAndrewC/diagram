// 477 T328, T588: a plan.md or tasks.md the clone files past the md-size bar is rolled over into its parts on the commit `staging`
// takes, after its merge, never in the clone; a plan `make plan-split` rolled over by hand is filed as the filing's own.

use std::fmt::Write as _;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_records::features::archive::{plan_parts, MD_BOUND};

use super::super::super::branches::STAGING;
use super::super::file;
use super::{the_draft_stands, with_a_foreign_draft};

const PLAN_MD: &str = "specs/451-x/plan.md";
const TASKS_MD: &str = "specs/451-x/tasks.md";

// The open sections of `ids`, each about 2,500 bytes, after a plan's head.
fn plan_of(ids: std::ops::RangeInclusive<usize>) -> String {
    std::iter::once("# Plan\n\n".to_owned())
        .chain(ids.map(|n| {
            format!(
                "### T{n:02} (an open section)\n\n{}\n",
                "An open section's line, its task not yet built.\n".repeat(48)
            )
        }))
        .collect()
}

// The boxes of `ids`.
fn tasks_of(ids: std::ops::RangeInclusive<usize>) -> String {
    ids.fold(String::new(), |mut s, n| {
        let _ = writeln!(s, "- [ ] T{n:02} open");
        s
    })
}

// 477 T328, T588: a plan.md the clone files past the md-size bar is rolled over into its `plan/` parts on the commit `staging` takes,
// after its merge - the clone's own commit keeping plan.md whole - and one within the bar is filed as it stands, nothing said.
#[test]
fn a_filing_rolls_a_plan_past_the_md_size_bar_over_on_staging_s_commit() {
    let w = with_a_foreign_draft("file-staged-plan-roll");
    put(&w.root, TASKS_MD, &tasks_of(2..=6));
    put(&w.root, PLAN_MD, &plan_of(2..=6));
    git(&w.root, &["add", "--", TASKS_MD, PLAN_MD]);
    git(&w.root, &["commit", "-qm", "the plan"]);
    // a filing within the bar: filed as it stands
    put(&w.root, TASKS_MD, &tasks_of(2..=7));
    put(&w.root, PLAN_MD, &plan_of(2..=7));
    let said = file(&w.root, "451 T07 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("477 T588"), "{}", said.stdout);
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
    // one past it: plan.md whole in the clone's commit, rolled over in the commit on it that staging takes
    let whole = plan_of(2..=10);
    assert!(whole.len() > MD_BOUND, "{}", whole.len());
    put(&w.root, TASKS_MD, &tasks_of(2..=10));
    put(&w.root, PLAN_MD, &whole);
    let said = file(&w.root, "451 T08-T10 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains(&format!("after its merge (477 T588): {PLAN_MD} was past the 20000-byte md-size bar, so it rolled over (make plan-split, 477 T328): its oldest open sections moved whole into specs/451-x/plan/01-")), "{}", said.stdout);
    // the clone moved onto staging's tip (477 T591), its own commit below it
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
    let size = |rev: &str| {
        git(&w.root, &["cat-file", "-s", &format!("{rev}:{PLAN_MD}")])
            .parse::<usize>()
            .unwrap()
    };
    assert!(size(STAGING) <= MD_BOUND && size(&format!("{STAGING}^")) == whole.len());
    assert!(w.root.join("specs/451-x/plan").is_dir());
    the_draft_stands(&w);
}

// RED FIRST (477 T328): a plan rolled over by hand near the bar (`make plan-split`, staged - `make task-add`'s own step until 477
// T588), then a section written (unstaged). The filing reads the plan whole on both sides, so its only change is still that section,
// and files it with the parts. Old code: plan.md compared as one file was no task-add's, left uncommitted beside the staged split.
#[test]
fn a_plan_task_add_rolled_over_is_filed_as_its_own_with_its_parts() {
    let w = with_a_foreign_draft("file-staged-plan-rolled");
    put(&w.root, TASKS_MD, &tasks_of(2..=10));
    let was = plan_of(2..=10);
    put(&w.root, PLAN_MD, &was);
    git(&w.root, &["add", "--", TASKS_MD, PLAN_MD]);
    git(&w.root, &["commit", "-qm", "the plan"]);
    // the hand roll-over first (staged by plan_parts), then the box and the section
    let d = w.root.join("specs/451-x");
    assert!(!plan_parts::write(&d).unwrap().is_empty());
    put(&w.root, TASKS_MD, &tasks_of(2..=11));
    let section = "### T11 (a new section)\n\nNew.\n";
    let rolled = std::fs::read_to_string(w.root.join(PLAN_MD)).unwrap();
    put(&w.root, PLAN_MD, &format!("{rolled}{section}"));
    let said = file(&w.root, "451 T11 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(
            &w.root,
            &[
                "status",
                "--porcelain",
                "--",
                PLAN_MD,
                TASKS_MD,
                "specs/451-x/plan"
            ]
        ),
        ""
    );
    assert_eq!(plan_parts::full(&d), format!("{was}{section}"));
    the_draft_stands(&w);
}

// The boxes of `ids`, each about 900 bytes, after a tasks.md's head.
fn long_tasks_of(ids: std::ops::RangeInclusive<usize>) -> String {
    std::iter::once("# Tasks\n\n## Tasks\n\n".to_owned())
        .chain(ids.map(|n| {
            format!(
                "- [ ] T{n:02} open {}\n      research: rendering\n",
                "word ".repeat(170)
            )
        }))
        .collect()
}

// 477 T330, T588: a tasks.md the clone files past the md-size bar is rolled over into its `tasks/` parts on the commit `staging`
// takes (the tick's archive step, which rolls the open tasks), the clone's commit keeping it whole, its boxes read back whole.
#[test]
fn a_filing_rolls_a_tasks_md_past_the_bar_over_on_staging_s_commit() {
    use l7r_records::features::archive::tasks_parts;
    let w = with_a_foreign_draft("file-staged-tasks-roll");
    put(&w.root, TASKS_MD, &long_tasks_of(2..=6));
    put(&w.root, PLAN_MD, "# Plan\n");
    git(&w.root, &["add", "--", TASKS_MD, PLAN_MD]);
    git(&w.root, &["commit", "-qm", "the tasks"]);
    let whole = long_tasks_of(2..=25);
    assert!(whole.len() > MD_BOUND, "{}", whole.len());
    put(&w.root, TASKS_MD, &whole);
    let said = file(&w.root, "451 T07-T25 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("after its merge (477 T588): tasks.md ran past the md-size bar, so its oldest open tasks moved whole into tasks/01-"), "{}", said.stdout);
    let size = |rev: &str| {
        git(&w.root, &["cat-file", "-s", &format!("{rev}:{TASKS_MD}")])
            .parse::<usize>()
            .unwrap()
    };
    assert!(size(STAGING) <= MD_BOUND && size(&format!("{STAGING}^")) == whole.len());
    let at_staging = tasks_parts::full_with(&|rel: &str| {
        Some(git(&w.root, &["show", &format!("{STAGING}:specs/451-x/{rel}")]) + "\n")
    });
    assert_eq!(at_staging.trim_end(), whole.trim_end());
    the_draft_stands(&w);
}

// 477 T411, T588 through the plain door: a plan.md a commit of the clone carried past the bar, under a hand edit the filing leaves
// (not `make task-add`'s sections), is filed: the commit `staging` takes rolls it over, and the edit stands uncommitted. Before 477
// T588 the clone rolled it over itself, so the filing was refused under the edit.
#[test]
fn a_plain_filing_under_an_edit_to_a_carried_plan_past_the_bar_files_it_rolled_on_staging() {
    let w = with_a_foreign_draft("file-staged-plan-carried-edit");
    let whole = plan_of(2..=10);
    assert!(whole.len() > MD_BOUND, "{}", whole.len());
    put(&w.root, TASKS_MD, &tasks_of(2..=10));
    put(&w.root, PLAN_MD, &whole);
    git(&w.root, &["add", "--", TASKS_MD, PLAN_MD]);
    git(&w.root, &["commit", "-qm", "the plan past the bar"]);
    let edit = whole.replace(
        "### T02 (an open section)",
        "### T02 (an open section, edited by hand)",
    );
    put(&w.root, PLAN_MD, &edit);
    put(&w.root, TASKS_MD, &tasks_of(2..=11));
    let said = file(&w.root, "451 T11 filed", &[], None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(
        said.stdout
            .contains("so it rolled over (make plan-split, 477 T328)"),
        "{}",
        said.stdout
    );
    let size = git(
        &w.root,
        &["cat-file", "-s", &format!("{STAGING}:{PLAN_MD}")],
    );
    assert!(size.parse::<usize>().unwrap() <= MD_BOUND, "{size}");
    assert_eq!(std::fs::read_to_string(w.root.join(PLAN_MD)).unwrap(), edit);
}

const BACKFILL_MD: &str = "specs/413-money-tooltip-on-the-record/backfill.md";

// A backfill.md of feature 413: its head and `n` passed-over lines, each about 600 bytes.
fn backfill_of(n: usize) -> String {
    std::iter::once("# The passed-over amounts\n\n## Each on its own line\n\n".to_owned())
        .chain((1..=n).map(|k| {
            format!(
                "- {k:04}-a-question | {k} ryo | {}\n",
                "a reason it is passed over ".repeat(22)
            )
        }))
        .collect()
}

// RED FIRST (487 T08): feature 413's backfill.md, which every money write session appends to, past the md-size bar was filed whole
// (refused by md-size at 108,952 bytes, 487's queue run-ead0cd69); the filing now rolls it over into its `backfill/` parts as it does
// a tasks.md - the file it commits, and one a commit of the clone carried in a commit of its own - its lines read back whole. Old
// code: filed whole, no line.
#[test]
fn a_filing_rolls_the_money_backfill_past_the_bar_over_into_its_parts() {
    use l7r_records::features::archive::backfill_parts;
    let w = with_a_foreign_draft("file-staged-backfill-roll");
    put(&w.root, BACKFILL_MD, &backfill_of(3));
    let spec = "specs/413-money-tooltip-on-the-record/spec.md";
    put(
        &w.root,
        spec,
        &format!("{}- the spec\n", super::FAITHFUL_SPEC),
    );
    git(&w.root, &["add", "--", BACKFILL_MD, spec]);
    git(&w.root, &["commit", "-qm", "the backfill"]);
    let whole = backfill_of(40);
    assert!(whole.len() > MD_BOUND, "{}", whole.len());
    put(&w.root, BACKFILL_MD, &whole);
    let said = file(
        &w.root,
        "413 lines passed over",
        &[BACKFILL_MD.to_owned()],
        None,
    );
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(said.stdout.contains(&format!("file-staged: {BACKFILL_MD} was past the 20000-byte md-size bar, so it rolled over (487 T08) and was filed with its parts: specs/413-money-tooltip-on-the-record/backfill/01-0001-to-")), "{}", said.stdout);
    let size = git(&w.root, &["cat-file", "-s", &format!("HEAD:{BACKFILL_MD}")]);
    assert!(size.parse::<usize>().unwrap() <= MD_BOUND, "{size}");
    let d = w.root.join("specs/413-money-tooltip-on-the-record");
    assert_eq!(backfill_parts::full(&d), whole);
    // a commit of the clone carrying it past the bar again: rolled over in a commit of its own before the filing
    let now = std::fs::read_to_string(w.root.join(BACKFILL_MD)).unwrap();
    let more: String = backfill_of(80)
        .lines()
        .skip(44)
        .map(|l| [l, "\n"].concat())
        .collect();
    put(&w.root, BACKFILL_MD, &format!("{now}{more}"));
    git(&w.root, &["add", "--", BACKFILL_MD]);
    git(&w.root, &["commit", "-qm", "more lines"]);
    put(&w.root, TASKS_MD, &tasks_of(2..=3));
    let said = file(&w.root, "451 T02-T03 filed", &[], None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(said.stdout.contains(&format!("file-staged: {BACKFILL_MD} was past the 20000-byte md-size bar, so it rolled over (487 T08) in a commit of its own")), "{}", said.stdout);
    let size = git(&w.root, &["cat-file", "-s", &format!("HEAD:{BACKFILL_MD}")]);
    assert!(size.parse::<usize>().unwrap() <= MD_BOUND, "{size}");
    assert!(backfill_parts::full(&d).ends_with(&more));
    the_draft_stands(&w);
}

// 477 T411 through the `MSG=` door: a backfill.md a commit of the clone carried past the bar, edited since and so not committed by
// the filing (no kept path), is refused rolled under the edit - nothing filed, `staging` unmoved, the edit kept.
#[test]
fn a_carried_backfill_past_the_bar_with_an_uncommitted_edit_refuses_the_msg_filing() {
    let w = with_a_foreign_draft("file-staged-backfill-edited");
    let spec = "specs/413-money-tooltip-on-the-record/spec.md";
    put(
        &w.root,
        spec,
        &format!("{}- the spec\n", super::FAITHFUL_SPEC),
    );
    let whole = backfill_of(40);
    put(&w.root, BACKFILL_MD, &whole);
    git(&w.root, &["add", "--", BACKFILL_MD, spec]);
    git(&w.root, &["commit", "-qm", "the backfill past the bar"]);
    let edit = whole + backfill_of(41).lines().last().unwrap() + "\n";
    put(&w.root, BACKFILL_MD, &edit);
    put(&w.root, TASKS_MD, &tasks_of(2..=3));
    let tip = git(&w.root, &["rev-parse", STAGING]);
    let said = file(&w.root, "451 T02-T03 filed", &[], None);
    assert_eq!(said.code, 2, "{}{}", said.stdout, said.stderr);
    let why = format!("file-staged: refused - {STAGING} unmoved: {BACKFILL_MD} stands past the 20000-byte md-size bar in a commit the clone's HEAD carries and holds an uncommitted edit");
    assert!(said.stderr.starts_with(&why), "{}", said.stderr);
    assert_eq!(git(&w.root, &["rev-parse", STAGING]), tip);
    assert_eq!(
        std::fs::read_to_string(w.root.join(BACKFILL_MD)).unwrap(),
        edit
    );
}
