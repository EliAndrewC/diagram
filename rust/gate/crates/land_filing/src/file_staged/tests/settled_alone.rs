// A filing settles a feature only where it leaves something to settle in it (`owed` in `settled.rs`): one that changes a line of an old
// feature leaves the rest as it stands, and one that takes the plan past the md-size bar rolls it over, the rows of the files it removes
// taken out of the md-size baseline.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_records::features::archive::{size_row::BASELINE, MD_BOUND};

use super::super::super::branches::{DEVELOP, STAGING};
use super::super::file;
use super::{with_a_foreign_draft, World, TASKS_MD};

const PLAN_MD: &str = "specs/451-x/plan.md";
const DONE: [&str; 2] = ["specs/451-x/plan-done.md", "specs/451-x/tasks-done.md"];

// A row of the size baseline.
fn row(file: &str) -> String {
    format!("{{\"file\":\"{file}\",\"bytes\":90000}}\n")
}

// An old feature's shape in feature 451: flat archives past the bar with their baseline rows, a plan.md past the bar, an open task's line,
// and a finished box that stands in tasks.md on `develop` too.
fn world(tag: &str) -> World {
    let w = with_a_foreign_draft(tag);
    let long = "An archived line of a finished task.\n".repeat(700);
    assert!(long.len() > MD_BOUND);
    let plan = (2..=10).fold("# Plan\n\n".to_owned(), |s, n| {
        let body = "An open section's line, its task not yet built.\n".repeat(48);
        format!("{s}### T{n:02} (an open section)\n\n{body}\n")
    });
    let tasks =
        "# Tasks\n\n- [ ] T02 (waits: R0) open\n- [ ] T03 open\n- [x] T12 finished long ago\n";
    put(&w.root, TASKS_MD, tasks);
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
            "specs/451-x/plan.md",
            "specs/451-x/tasks.md",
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
        &["ls-tree", "-r", "--name-only", STAGING, "specs/451-x/"],
    )
}

// Catches a filing of one line that splits the feature's whole archive and plan into parts.
#[test]
fn a_filing_of_one_line_a_few_bytes_longer_leaves_an_old_feature_as_it_stands() {
    let w = world("file-staged-line-back");
    let was = listed(&w);
    let tasks = std::fs::read_to_string(w.root.join(TASKS_MD)).unwrap();
    let back = tasks.replace("(waits: R0)", "once R0 lands:");
    assert!(back.len() > tasks.len());
    put(&w.root, TASKS_MD, &back);
    let said = file(&w.root, "451 T02's line put back", &[], None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(!said.stdout.contains("477 T588"), "{}", said.stdout);
    assert_eq!(listed(&w), was);
    let changed = git(
        &w.root,
        &["diff", "--name-only", &format!("{STAGING}^"), STAGING],
    );
    assert_eq!(changed, TASKS_MD);
}

// Catches rows of the folded files left standing, naming no file.
#[test]
fn a_roll_over_takes_the_rows_of_the_files_it_removes_out_of_the_size_baseline() {
    let w = world("file-staged-size-rows");
    let plan = std::fs::read_to_string(w.root.join(PLAN_MD)).unwrap();
    let tasks = std::fs::read_to_string(w.root.join(TASKS_MD)).unwrap();
    put(&w.root, TASKS_MD, &format!("{tasks}- [ ] T11 filed\n"));
    put(
        &w.root,
        PLAN_MD,
        &format!("{plan}### T11 (a new section)\n\nNew.\n"),
    );
    let said = file(&w.root, "451 T11 filed", &[], None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    let now = listed(&w);
    assert!(!now.contains("-done.md"), "{now}");
    assert!(now.contains("specs/451-x/archive/plan-done/001-"), "{now}");
    let rows = git(&w.root, &["show", &format!("{STAGING}:{BASELINE}")]);
    assert_eq!(rows, row("docs/other.md").trim_end());
}

// Catches a new feature filed with no review record: each of its tasks' trees would add the file at its first review. A later filing
// writes nothing, and a feature filed with a record keeps it.
#[test]
fn a_feature_s_first_filing_opens_its_review_record() {
    let w = with_a_foreign_draft("file-staged-record");
    git(&w.root, &["checkout", "-q", "--", "."]);
    let spec = std::fs::read_to_string(w.root.join(super::SPEC_MD)).unwrap();
    let new = |feature: &str, record: Option<&str>| {
        let at = |name: &str| format!("specs/{feature}/{name}");
        put(&w.root, &at("spec.md"), &spec);
        put(&w.root, &at("tasks.md"), "# Tasks\n\n- [ ] T01 open\n");
        if let Some(text) = record {
            put(&w.root, &at("plan-review.json"), text);
        }
        let said = file(
            &w.root,
            "a new feature",
            &[format!("specs/{feature}")],
            None,
        );
        assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
        let held = git(
            &w.root,
            &["show", &format!("{STAGING}:{}", at("plan-review.json"))],
        );
        (held, said.stdout)
    };
    let (held, said) = new("452-y", None);
    assert_eq!(held, l7r_gate_plan::plan::opened("452-y").trim_end());
    assert!(
        said.contains("specs/452-y/plan-review.json opened"),
        "{said}"
    );
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
    put(
        &w.root,
        "specs/452-y/tasks.md",
        "# Tasks\n\n- [ ] T01 open\n- [ ] T02 open\n",
    );
    let said = file(&w.root, "452 T02 filed", &[], None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(!said.stdout.contains("opened"), "{}", said.stdout);
    let (held, said) = new("453-z", Some("{\"tasks\": {}}\n"));
    assert_eq!(held, "{\"tasks\": {}}");
    assert!(!said.contains("opened"), "{said}");
}
