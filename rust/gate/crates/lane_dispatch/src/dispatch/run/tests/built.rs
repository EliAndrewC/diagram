// A run-list task whose brief is refused because it is built already (its line names a guard message key recorded PASS) is passed
// over by the runner's walk. It is said once a run list, waking the session, with its two ways on, or it would be passed over in
// silence. A ticked task, a lane repair's id and a task naming no evidence are never said.

use std::path::PathBuf;

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::put;
use l7r_lane::lane_wake::owes;

use super::super::built::{said, BUILT};
use super::{git, moves_named, repo, run_list};

const NOW: &str = "2026-12-21T05:00:00Z";
const KEY: &str = "ff8983905809d86d";

// A clone whose feature 451 holds T1 (its line naming a key the record holds PASS), T2 (naming none) and T3 ticked (naming it too).
fn world(tag: &str) -> (TempDir, PathBuf) {
    let (t, common) = repo(tag);
    let tasks = format!("- [ ] T1 a refusal renders unreviewed: red on key {KEY}; bundle it\n- [ ] T2 more\n- [x] T3 the same key {KEY}\n");
    put(t.path(), "specs/451-x/tasks.md", &tasks);
    put(
        t.path(),
        "docs/records/guard-messages.tsv",
        &format!("key\tverdict\tchars\tguard\tkind\tby\tover\thead\n{KEY}\tPASS\t387\tx\trefuse\tad2f28\t\tBLOCKED\n"),
    );
    git(t.path(), &["add", "-A"]);
    git(t.path(), &["commit", "-qm", "tasks"]);
    git(t.path(), &["branch", "-f", "staging"]);
    (t, common)
}

#[test]
fn a_listed_task_passed_over_as_built_is_said_once_a_list_and_wakes() {
    // Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
    let (_t, common) = world("t04-built");
    // no run list: nothing said
    assert!(said(&common, NOW).is_empty());
    run_list(&common, &["451 T1", "451 T2", "451 T3", "r9"], "u1");
    let made = said(&common, NOW);
    assert_eq!(made.len(), 2, "{made:?}");
    let line = made[0]["line"].as_str().unwrap_or_default();
    assert!(line.starts_with("lane: the runner passes over the run list's 451 T1 and briefs the next - make builder-brief refuses it as built already (451 T1: its line names guard message key"), "{line}");
    assert!(
        line.ends_with("withdraw it (make task-withdraw F=451 T=T1) or brief it on BUILT_OK"),
        "{line}"
    );
    assert!(
        made[0].get(l7r_lane::lane_wake::INFO).is_none(),
        "{:?}",
        made[0]
    );
    assert!(owes(&common));
    assert_eq!(made[1]["task"], "451 T1");
    assert_eq!(made[1]["run"], "u1");
    // said once a list
    assert!(said(&common, NOW).is_empty());
    assert_eq!(moves_named(&common, BUILT).len(), 1);
    // a list set again says it again
    run_list(&common, &["451 T1"], "u2");
    assert_eq!(said(&common, NOW).len(), 2);
}
