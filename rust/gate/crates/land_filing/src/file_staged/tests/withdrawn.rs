// A withdrawn task's move and a deleted path that FILES names, each filed in one run, on the real git: its refusals are the question.

use karo_gate_core::ci::fixtures::{git, put, task_file};
use karo_gate_task_add::task_withdraw;

use super::super::super::branches::STAGING;
use super::super::file;
use super::{with_task, World, HOME, UNSET};

const OPEN: &str = "specs/open/standalone-tasks/S5.md";
const CLOSED: &str = "specs/closed/standalone-tasks/S5.md";
const TASK: &str = "---\nid: S5\ntitle: five\ntype: Lane\n---\n";

// A clone whose `staging` and HEAD hold the open standalone tasks S5 and S6.
fn world(tag: &str) -> World {
    let w = World::on_git(tag, UNSET);
    put(&w.root, OPEN, TASK);
    put(
        &w.root,
        &OPEN.replace("S5", "S6"),
        &TASK.replace("S5", "S6"),
    );
    git(&w.root, &["add", "specs/open/standalone-tasks"]);
    git(&w.root, &["commit", "-qm", "S5 and S6 filed"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    w
}

fn withdraw(w: &World, feature: &str, task: &str) {
    let args = [feature.to_owned(), task.to_owned()];
    let said = task_withdraw::cli(&args, &w.root, "a duplicate of another task");
    assert_eq!(said.code, 0, "{}", said.stderr);
}

// The paths HEAD's commit changed, a move said as its two ends.
fn changed(w: &World) -> String {
    let show = ["show", "--format=", "--name-status", "--no-renames", "HEAD"];
    git(&w.root, &show)
}

// Catches a filing that adds a kept path once as the clone's own and again as `FILES`': git refuses the second add of a deletion, "did not
// match any files", and leaves it staged, which stops the next filing too. Named by itself, by `./` and by its folder.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_deleted_path_files_names_is_filed_once() {
    for (n, named) in [
        OPEN,
        "./specs/open/standalone-tasks/S5.md",
        "specs/open/standalone-tasks",
    ]
    .iter()
    .enumerate()
    {
        let w = world(&format!("file-staged-deleted-{n}"));
        std::fs::remove_file(w.root.join(OPEN)).unwrap();
        let said = file(&w.root, "S5: its file gone", &[(*named).to_owned()], None);
        assert_eq!(said.code, 0, "{named}: {}", said.stderr);
        assert_eq!(changed(&w), format!("D\t{OPEN}"));
        assert_eq!(w.rev(STAGING), w.rev("HEAD"));
        assert_eq!(git(&w.root, &["status", "--porcelain"]), "");
    }
}

// Catches a withdrawal refused as unfinished work: the move `make task-withdraw` stages is filed with no path named, and with both named.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.filing_spares_tick.
#[test]
fn a_withdrawn_standalone_task_s_move_is_filed() {
    for (n, named) in [vec![], vec![OPEN.to_owned(), CLOSED.to_owned()]]
        .iter()
        .enumerate()
    {
        let w = world(&format!("file-staged-withdrawn-{n}"));
        withdraw(&w, "standalone", "S5");
        let said = file(&w.root, "S5 withdrawn: a duplicate", named, None);
        assert_eq!(said.code, 0, "{}", said.stderr);
        assert_eq!(changed(&w), format!("A\t{CLOSED}\nD\t{OPEN}"));
        assert_eq!(w.rev(STAGING), w.rev("HEAD"));
        assert_eq!(git(&w.root, &["status", "--porcelain"]), "");
    }
}

// A feature's withdrawn task moves within the feature's `tasks/`, and is filed the same way.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.filing_spares_tick.
#[test]
fn a_feature_s_withdrawn_task_s_move_is_filed() {
    let w = World::on_git("file-staged-withdrawn-feature", UNSET);
    with_task(&w.root, "T10");
    let open = task_file(HOME, "T10");
    git(&w.root, &["add", &open]);
    git(&w.root, &["commit", "-qm", "451: T10 filed"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    withdraw(&w, "451", "T10");
    let said = file(&w.root, "451: T10 withdrawn", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let closed = open.replace("/tasks/", "/tasks/closed/");
    assert_eq!(changed(&w), format!("D\t{open}\nA\t{closed}"));
    assert_eq!(git(&w.root, &["status", "--porcelain"]), "");
}

// Catches a sparing wider than that move: a staged deletion with no closed file, a closed file that says no withdrawal, a closed file
// edited once its move is committed, and paths of no task are each still unfinished work.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.filing_spares_tick.
#[test]
fn a_staged_change_that_is_no_withdrawal_s_move_still_refuses() {
    use super::super::withdrawn::only;
    let w = world("file-staged-no-withdrawal");
    git(&w.root, &["rm", "-q", OPEN]);
    assert!(!only(&w.root, OPEN));
    let said = file(&w.root, "S5: gone", &[], None);
    assert_eq!(said.code, 2, "{}", said.stdout);
    assert!(
        said.stderr.contains("1 staged path(s) stand uncommitted"),
        "{}",
        said.stderr
    );
    put(&w.root, CLOSED, TASK);
    git(&w.root, &["add", CLOSED]);
    assert!(!only(&w.root, OPEN) && !only(&w.root, CLOSED));
    put(
        &w.root,
        CLOSED,
        &TASK.replace("type:", "withdrawn: 2026-12-27: a duplicate\ntype:"),
    );
    git(&w.root, &["add", CLOSED]);
    assert!(only(&w.root, OPEN) && only(&w.root, CLOSED));
    git(&w.root, &["commit", "-qm", "S5 withdrawn"]);
    assert!(!only(&w.root, CLOSED));
    for none in [
        "S5.md",
        "rust/lib.rs",
        "specs/open/features/451-x/spec.md",
        "docs/a.md",
    ] {
        assert!(!only(&w.root, none), "{none}");
    }
}
