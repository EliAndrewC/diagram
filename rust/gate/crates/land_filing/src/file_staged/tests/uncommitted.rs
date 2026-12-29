// The session's uncommitted lines under a filing taken by ref.

use karo_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::{at_tip, list, with_line, World, PLAN_MD, TASKS_MD, UNSET};

// Another agent's `COMMITTED=1` filing moves `staging` while the session holds uncommitted lines in a tasks.md and a plan.md the tip has
// also changed. The filing moves the clone onto the tip only by a plain checkout, which stops on those lines, so they stand exactly as they
// were, the clone at its own commit beside the tip and nothing laid onto the tip's text (a tree of the project's own, where no session runs, still
// carries them: `carried`). The next filing finds nothing of its own to file.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
// Asserts FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout.
#[test]
fn the_session_s_uncommitted_lines_stand_as_they_were_under_a_committed_filing() {
    let w = World::new("file-staged-carried-over", UNSET);
    put(&w.root, PLAN_MD, "# Plan\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the plan"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    put(&w.root, TASKS_MD, &with_line("T10"));
    git(&w.root, &["commit", "-qam", "the tier-cycle's carried T10"]);
    let own_commit = w.rev("HEAD");
    let tip_tasks = list("").replace("# Tasks\n", "# Tasks\n\nA hand-in's line.\n");
    w.hand_in(&[
        (TASKS_MD, &tip_tasks),
        (PLAN_MD, "# Plan\n\n## T11 handed\n"),
    ]);
    // the session's own lines, uncommitted, at the end of each file
    let own_box = "- [x] T12 the session's\n";
    let tasks_was = format!("{}{own_box}", with_line("T10"));
    put(&w.root, TASKS_MD, &tasks_was);
    put(&w.root, PLAN_MD, "# Plan\n\n## T12 the session's\n");
    let said = super::super::chosen(&w.root, "", "", &[], "1");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("(replayed, 1 commit(s))"),
        "{}",
        said.stdout
    );
    // the checkout onto the tip would overwrite the session's lines: the clone left at its own commit, its replay on staging
    assert!(
        said.stdout
            .contains("file-staged: the clone left at its commit"),
        "{}",
        said.stdout
    );
    assert_eq!(w.rev("HEAD"), own_commit);
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s", STAGING]),
        "the tier-cycle's carried T10"
    );
    assert_eq!(
        std::fs::read_to_string(w.root.join(TASKS_MD)).unwrap(),
        tasks_was
    );
    let plan = std::fs::read_to_string(w.root.join(PLAN_MD)).unwrap();
    assert_eq!(plan, "# Plan\n\n## T12 the session's\n");
    let tip = at_tip(&w, TASKS_MD);
    assert!(
        tip.contains("A hand-in's line.") && !tip.contains("T12"),
        "{tip}"
    );
    assert_eq!(git(&w.root, &["diff", "--cached", "--name-only"]), "");
    let said = super::super::chosen(&w.root, "", "", &[], "1");
    assert!(said.stdout.contains("nothing to file"), "{}", said.stdout);
}
