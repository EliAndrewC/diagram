// The push's rows a filing brings, each held at the filing onto `staging` and, where `staging` holds what `develop` lacks, at
// the lay onto `develop`.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put, tasks, tick};
use karo_os::tempdir::TempDir;
use karo_records::features::task_view::set_field;

use crate::held::bare as repo;

use super::super::{held, newly};

const DIR: &str = "specs/open/features/451-x";
const PAGES: &str = "pages";
// The project's `spec-rows` of these tests, in place of its program: each line of a plan that names a page the copy's names hold not. The
// copy must hold the file the project asks for whole.
const ROWS: &str = "#!/bin/sh
cd \"$1\" && [ -f index.json ] || { echo 'no index' >&2; exit 2; }
tr '\\0' '\\n' < \"$3\" > listed
grep -Hno 'pages/[a-z/]*.html' \"$2/plan.md\" | grep -vFf listed && exit 1
exit 0
";
const SPEC: &str = "# Feature\n\n**Status**: Draft\n**Affects**: tooling\n\n## Review history\n\n- Round 1: spec-fidelity FAITHFUL.\n";

// `files` committed on the tree's HEAD; the commit.
fn on(root: &Path, files: &[(&str, &str)]) -> String {
    for (rel, text) in files {
        put(root, rel, text);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "a commit"]);
    git(root, &["rev-parse", "HEAD"])
}

// A repository at review-tier `builder` whose feature 451 has a FAITHFUL spec, an open task and no plan review; its commit.
fn world(tag: &str) -> (TempDir, String) {
    let root = repo(tag);
    tasks(&root, DIR, &["T8 eight", "T9 nine"]);
    let at = on(
        &root,
        &[
            (
                ".settings/switches.toml",
                "[review-tier]\nstate = \"builder\"\n",
            ),
            (
                ".settings/project/checks.toml",
                "spec-rows = \"sh rows.sh\"\n",
            ),
            (
                ".settings/project/names.toml",
                "[lists]\nspec-rows-files = [\"index.json\"]\nspec-rows-names = [\"pages/\"]\n",
            ),
            ("rows.sh", ROWS),
            ("index.json", "{}\n"),
            (&format!("{PAGES}/here.html"), "x\n"),
            (&format!("{PAGES}/deep/er/there.html"), "x\n"),
            (&format!("{DIR}/spec.md"), SPEC),
            (&format!("{DIR}/plan.md"), "# Plan\n"),
        ],
    );
    (root, at)
}

// The one why `root`'s move `from` -> `to` is held for.
fn why(root: &Path, from: &str, to: &str) -> String {
    let mut all = held(root, from, to).unwrap();
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(newly(root, from, to).unwrap(), all);
    let one = all.remove(0);
    assert_eq!(one.dir, DIR);
    one.why
}

// Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
#[test]
fn a_tick_with_no_plan_review_is_held_and_a_withdrawal_is_not() {
    let (root, tip) = world("held-rows-tick");
    tick(&root, DIR, &["T9"]);
    let nine = format!("{DIR}/tasks/closed/F451.T9.md");
    let text = std::fs::read_to_string(root.join(&nine)).unwrap();
    set_field(
        &root.join(&nine),
        "withdrawn",
        "2026-12-21: measured elsewhere",
    )
    .unwrap();
    let to = on(&root, &[]);
    assert_eq!(held(&root, &tip, &to).unwrap(), []);
    let ticked = on(&root, &[(&nine, &text)]);
    let said = why(&root, &tip, &ticked);
    let gate = "the plan gate refuses it: no plan review recorded";
    assert!(said.starts_with(gate), "{said}");
    // the feature stands refused there: the next filing in it brings nothing
    tasks(&root, DIR, &["T10 ten"]);
    let next = on(&root, &[]);
    assert_eq!(held(&root, &ticked, &next).unwrap(), []);
}

// Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
#[test]
fn a_spec_lint_finding_and_a_pointer_are_held_each_named() {
    let (root, tip) = world("held-rows-each");
    let plan =
        format!("# Plan\n\n{PAGES}/here.html\n{PAGES}/deep/er/there.html\n{PAGES}/gone.html\n");
    let to = on(
        &root,
        &[
            (&format!("{DIR}/plan.md"), &plan),
            (&format!("{DIR}/tasks.md"), "# Tasks\n\n- [ ] T9 again\n"),
        ],
    );
    let said = why(&root, &tip, &to);
    for part in [
        "specs/open/features/451-x/tasks/F451.T9.md:1: task id T9 is taken",
        &format!("specs/open/features/451-x/plan.md:5:{PAGES}/gone.html"),
    ] {
        assert!(said.contains(part), "{part}\n{said}");
    }
    // a page is known by its name, however deep it stands
    assert!(!said.contains("here.html"), "{said}");
    // both stood before the next filing, which is held for none
    let next = on(&root, &[(&format!("{DIR}/note.md"), "a note\n")]);
    assert_eq!(held(&root, &to, &next).unwrap(), []);
}

// Catches a filing let through, or stopped whole, where the project's program judged nothing.
// Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn a_directory_the_project_s_program_gives_no_answer_on_is_held() {
    let (root, tip) = world("held-rows-no-answer");
    let list = ".settings/project/checks.toml";
    put(&root, list, "spec-rows = \"no-such-program\"\n");
    let to = on(&root, &[(&format!("{DIR}/note.md"), "a note\n")]);
    let said = why(&root, &tip, &to);
    let none = "the project's `spec-rows` gave no answer: ";
    assert!(said.starts_with(none), "{said}");
}

// Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
#[test]
fn a_move_of_develop_is_not_held_for_a_spec_develop_refuses_already() {
    let (root, _) = world("held-rows-stood");
    let spec = format!("{DIR}/spec.md");
    let draft = on(&root, &[(&spec, "# Feature\n\n**Status**: Draft\n")]);
    let to = on(&root, &[(&format!("{DIR}/note.md"), "a note\n")]);
    assert_eq!(held(&root, &draft, &to).unwrap().len(), 1);
    assert_eq!(newly(&root, &draft, &to).unwrap(), []);
    // refused there for its Affects line alone, the verdict then taken out: another reason, the move's own
    let no_line = SPEC.replace("**Affects**: tooling\n", "");
    put(
        &root,
        ".tooling/affects.json",
        "{\"tags\": {\"tooling\": {\"stage\": \"hamlet\"}}}\n",
    );
    let bare = on(&root, &[(&spec, &no_line)]);
    let worse = on(&root, &[(&spec, &no_line.replace("FAITHFUL", "BLOCKED"))]);
    let held = newly(&root, &bare, &worse).unwrap();
    let ok = held.len() == 1 && held[0].why.contains("records no FAITHFUL");
    assert!(ok, "{held:?}");
}
