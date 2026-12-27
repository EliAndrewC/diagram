// A filing settles a feature only where it leaves something to settle in it (`owed` in `settled.rs`): one that changes a line of an old
// feature leaves the rest as it stands, and one that takes the plan past the md-size bar rolls it over, the rows of the files it removes
// taken out of the md-size baseline.

use l7r_gate_core::ci::fixtures::{git, put, task_file, tasks};
use l7r_records::features::archive::{size_row::BASELINE, MD_BOUND};

use super::super::super::branches::{DEVELOP, STAGING};
use super::super::file;
use super::{own, with_a_foreign_draft, with_task, World, HOME, TASKS_MD};

const PLAN_MD: &str = "specs/open/features/451-x/plan.md";
const DONE: [&str; 2] = [
    "specs/open/features/451-x/plan-done.md",
    "specs/open/features/451-x/tasks-done.md",
];

// A row of the size baseline.
fn row(file: &str) -> String {
    format!("{{\"file\":\"{file}\",\"bytes\":90000}}\n")
}

// An old feature's shape in feature 451: flat archives past the bar with their baseline rows, a plan.md past the bar, its sections of tasks with no file, open tasks,
// and a finished box that stands in tasks.md on `develop` too.
fn world(tag: &str) -> World {
    let w = with_a_foreign_draft(tag);
    let long = "An archived line of a finished task.\n".repeat(700);
    assert!(long.len() > MD_BOUND);
    let plan = (32..=40).fold("# Plan\n\n".to_owned(), |s, n| {
        let body = "A section's line, its task no file of its own.\n".repeat(48);
        format!("{s}### T{n:02} (a section)\n\n{body}\n")
    });
    let list = "# Tasks\n\n- [x] T12 finished long ago\n";
    put(&w.root, TASKS_MD, list);
    tasks(&w.root, HOME, &["T02 (waits: R0) open", "T03 open"]);
    put(&w.root, PLAN_MD, &plan);
    put(
        &w.root,
        DONE[0],
        &format!("# done\n\n### T01 done\n\n{long}"),
    );
    put(
        &w.root,
        DONE[1],
        &format!("# done\n\n- [x] T01 done\n{long}"),
    );
    let other = row("docs/other.md");
    put(
        &w.root,
        "docs/other.md",
        "a file over the bar when the check armed\n",
    );
    put(
        &w.root,
        BASELINE,
        &format!("{}{other}{}", row(DONE[0]), row(DONE[1])),
    );
    git(
        &w.root,
        &[
            "add",
            "--",
            "specs/open/features/451-x/plan.md",
            "specs/open/features/451-x/tasks.md",
            "specs/open/features/451-x/tasks",
            DONE[0],
            DONE[1],
            "docs/other.md",
            BASELINE,
        ],
    );
    git(&w.root, &["commit", "-qm", "an old feature"]);
    for at in [STAGING, DEVELOP] {
        git(&w.root, &["update-ref", at, "HEAD"]);
    }
    w
}

fn listed(w: &World) -> String {
    git(
        &w.root,
        &[
            "ls-tree",
            "-r",
            "--name-only",
            STAGING,
            "specs/open/features/451-x/",
        ],
    )
}

// Catches a filing of one line that splits the feature's whole archive and plan into parts.
#[test]
fn a_filing_of_one_line_a_few_bytes_longer_leaves_an_old_feature_as_it_stands() {
    let w = world("file-staged-line-back");
    let was = listed(&w);
    let two = task_file(HOME, "T02");
    let was_two = std::fs::read_to_string(w.root.join(&two)).unwrap();
    let back = was_two.replace("(waits: R0)", "once R0 lands:");
    assert!(back.len() > was_two.len());
    put(&w.root, &two, &back);
    let said = file(&w.root, "451 T02's title put back", &own("T02"), None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(!said.stdout.contains("477 T588"), "{}", said.stdout);
    assert_eq!(listed(&w), was);
    let changed = git(
        &w.root,
        &["diff", "--name-only", &format!("{STAGING}^"), STAGING],
    );
    assert_eq!(changed, two);
}

// Catches rows of the folded files left standing, naming no file.
#[test]
fn a_roll_over_takes_the_rows_of_the_files_it_removes_out_of_the_size_baseline() {
    let w = world("file-staged-size-rows");
    let plan = std::fs::read_to_string(w.root.join(PLAN_MD)).unwrap();
    with_task(&w.root, "T11");
    put(
        &w.root,
        PLAN_MD,
        &format!("{plan}### T41 (a new section)\n\nNew.\n"),
    );
    let named = [PLAN_MD.to_owned(), task_file(HOME, "T11")];
    let said = file(&w.root, "451 T11 filed", &named, None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    let now = listed(&w);
    assert!(!now.contains("-done.md"), "{now}");
    assert!(
        now.contains("specs/open/features/451-x/archive/plan-done/001-"),
        "{now}"
    );
    let rows = git(&w.root, &["show", &format!("{STAGING}:{BASELINE}")]);
    assert_eq!(rows, row("docs/other.md").trim_end());
}

// Catches a filing that writes a review record into git: a new feature's verdicts stand in the git common directory.
#[test]
fn a_feature_s_first_filing_writes_no_review_record() {
    let w = with_a_foreign_draft("file-staged-record");
    git(&w.root, &["checkout", "-q", "--", "."]);
    let spec = std::fs::read_to_string(w.root.join(super::SPEC_MD)).unwrap();
    put(&w.root, "specs/open/features/452-y/spec.md", &spec);
    tasks(&w.root, "specs/open/features/452-y", &["T01 open"]);
    let said = file(
        &w.root,
        "a new feature",
        &["specs/open/features/452-y".to_owned()],
        None,
    );
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    let held = git(&w.root, &["ls-tree", "-r", "--name-only", STAGING]);
    assert!(
        held.contains("specs/open/features/452-y/tasks/F452.T01.md"),
        "{held}"
    );
    assert!(
        !held.contains("specs/open/features/452-y/plan-review.json"),
        "{held}"
    );
}
