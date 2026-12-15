//! 477 T328: a filing rolls a plan.md past the md-size bar over into its `plan/` parts (477 T238's `plan_parts`) and files them, and
//! takes a plan `make task-add` rolled over itself as that filing's own.

use std::fmt::Write as _;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_shared::speckit::archive::{plan_parts, MD_BOUND};

use super::super::super::branches::STAGING;
use super::super::file;
use super::{the_draft_stands, with_a_foreign_draft};

const PLAN_MD: &str = "specs/451-x/plan.md";
const TASKS_MD: &str = "specs/451-x/tasks.md";

/// The open sections of `ids`, each about 2,500 bytes, after a plan's head.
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

/// The boxes of `ids`.
fn tasks_of(ids: std::ops::RangeInclusive<usize>) -> String {
    ids.fold(String::new(), |mut s, n| {
        let _ = writeln!(s, "- [ ] T{n:02} open");
        s
    })
}

/// RED FIRST (477 T328): a plan.md whose only change is `make task-add`'s sections was filed onto `staging` whole whatever its size,
/// so one past the bar stood for the next lane gate's md-size red (477's at 48,580 bytes on staging, 2026-12-09). The filing now rolls
/// it over first - its oldest open sections into plan/ parts, plan.md within the bar, all in the filing's commit, said; one within
/// the bar is filed as it stands. Old code: filed whole, no line.
#[test]
fn a_filing_rolls_a_plan_past_the_md_size_bar_over_into_its_parts_and_files_them() {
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
    assert!(!said.stdout.contains("plan-split"), "{}", said.stdout);
    assert!(!w.root.join("specs/451-x/plan").exists());
    // one past it: rolled over, plan.md and every part in the one commit, staging at it
    let whole = plan_of(2..=10);
    assert!(whole.len() > MD_BOUND, "{}", whole.len());
    put(&w.root, TASKS_MD, &tasks_of(2..=10));
    put(&w.root, PLAN_MD, &whole);
    let said = file(&w.root, "451 T08-T10 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains(&format!("file-staged: {PLAN_MD} was past the 20000-byte md-size bar, so it rolled over (make plan-split, 477 T328) and was filed with its parts: specs/451-x/plan/01-")), "{}", said.stdout);
    let shown = git(&w.root, &["show", "--format=", "--name-only", "HEAD"]);
    assert!(shown.contains("specs/451-x/plan/01-"), "{shown}");
    assert!(
        shown.contains(PLAN_MD) && shown.contains(TASKS_MD),
        "{shown}"
    );
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
    let size = git(&w.root, &["cat-file", "-s", &format!("HEAD:{PLAN_MD}")]);
    assert!(size.parse::<usize>().unwrap() <= MD_BOUND, "{size}");
    assert_eq!(plan_parts::full(&w.root.join("specs/451-x")), whole);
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
    the_draft_stands(&w);
}

/// RED FIRST (477 T328): `make task-add` rolls a plan near the bar over before its section goes in (staged), then writes the section
/// (unstaged). The filing reads the plan whole on both sides, so its only change is still that section, and files it with the parts.
/// Old code: plan.md compared as one file was no task-add's, left uncommitted beside the staged split.
#[test]
fn a_plan_task_add_rolled_over_is_filed_as_its_own_with_its_parts() {
    let w = with_a_foreign_draft("file-staged-plan-rolled");
    put(&w.root, TASKS_MD, &tasks_of(2..=10));
    let was = plan_of(2..=10);
    put(&w.root, PLAN_MD, &was);
    git(&w.root, &["add", "--", TASKS_MD, PLAN_MD]);
    git(&w.root, &["commit", "-qm", "the plan"]);
    // task-add's own steps: the roll-over first (staged by plan_parts), then the box and the section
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

/// The boxes of `ids`, each about 900 bytes, after a tasks.md's head.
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

/// RED FIRST (477 T330): a tasks.md the filing commits past the md-size bar was filed whole; it now rolls over into its `tasks/`
/// parts as the plan does, every part in the filing's commit, said. And a roll-over `make task-add` made first (staged) is spared as
/// its own, the tasks read whole on both sides. Old code: filed whole, no line; the staged roll-over refused as unfinished work.
#[test]
fn a_filing_rolls_a_tasks_md_past_the_bar_over_and_files_a_task_add_roll_over_as_its_own() {
    use l7r_shared::speckit::archive::tasks_parts;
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
    assert!(said.stdout.contains(&format!("file-staged: {TASKS_MD} was past the 20000-byte md-size bar, so it rolled over (477 T330) and was filed with its parts: specs/451-x/tasks/01-")), "{}", said.stdout);
    let size = git(&w.root, &["cat-file", "-s", &format!("HEAD:{TASKS_MD}")]);
    assert!(size.parse::<usize>().unwrap() <= MD_BOUND, "{size}");
    let d = w.root.join("specs/451-x");
    assert_eq!(tasks_parts::full(&d), whole);
    // task-add's own steps on the rolled file: the roll-over again near the bar (staged), then its box (unstaged)
    let more = long_tasks_of(26..=40).replace("# Tasks\n\n## Tasks\n\n", "");
    let now = std::fs::read_to_string(w.root.join(TASKS_MD)).unwrap();
    put(&w.root, TASKS_MD, &format!("{now}{more}"));
    git(&w.root, &["add", "--", TASKS_MD]);
    git(&w.root, &["commit", "-qm", "more tasks"]);
    assert!(!tasks_parts::write_room(&d, 1_000).unwrap().is_empty());
    let rolled = std::fs::read_to_string(w.root.join(TASKS_MD)).unwrap();
    put(&w.root, TASKS_MD, &format!("{rolled}- [ ] T41 a new box\n"));
    let said = file(&w.root, "451 T41 filed", &[], None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert_eq!(
        git(
            &w.root,
            &["status", "--porcelain", "--", TASKS_MD, "specs/451-x/tasks"]
        ),
        ""
    );
    assert!(tasks_parts::full(&d).ends_with("- [ ] T41 a new box\n"));
    the_draft_stands(&w);
}

/// 477 T411 through the plain door: a plan.md a commit of the clone carried past the bar, with a hand edit the filing leaves (not
/// `make task-add`'s sections), cannot be rolled under that edit and would stand whole on `staging` - the filing is refused,
/// `staging` unmoved and the edit kept, as `COMMITTED=1` refuses it.
#[test]
fn a_plain_filing_under_an_edit_to_a_carried_plan_past_the_bar_is_refused() {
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
    let tip = w.rev(STAGING);
    let said = file(&w.root, "451 T11 filed", &[], None);
    assert_eq!(said.code, 2, "{}{}", said.stdout, said.stderr);
    let why = format!("file-staged: refused - {STAGING} unmoved: {PLAN_MD} stands past the {MD_BOUND}-byte md-size bar in a commit the clone's HEAD carries and holds an uncommitted edit");
    assert!(said.stderr.starts_with(&why), "{}", said.stderr);
    assert_eq!(w.rev(STAGING), tip);
    assert_eq!(std::fs::read_to_string(w.root.join(PLAN_MD)).unwrap(), edit);
}

const BACKFILL_MD: &str = "specs/413-money-tooltip-on-the-record/backfill.md";

/// A backfill.md of feature 413: its head and `n` passed-over lines, each about 600 bytes.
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

/// RED FIRST (487 T08): feature 413's backfill.md, which every money write session appends to, past the md-size bar was filed whole
/// (refused by md-size at 108,952 bytes, 487's queue run-ead0cd69); the filing now rolls it over into its `backfill/` parts as it does
/// a tasks.md - the file it commits, and one a commit of the clone carried in a commit of its own - its lines read back whole. Old
/// code: filed whole, no line.
#[test]
fn a_filing_rolls_the_money_backfill_past_the_bar_over_into_its_parts() {
    use l7r_shared::speckit::archive::backfill_parts;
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
