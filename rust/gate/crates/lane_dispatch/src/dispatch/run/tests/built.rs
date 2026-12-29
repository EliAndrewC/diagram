// A run-list task whose brief is refused because it is built already (its line names a guard message key recorded PASS) is passed
// over by the runner's walk. It is said once a run list, waking the session, with its two ways on, or it would be passed over in
// silence; a designated task likewise. A ticked task, a lane repair's id and a task naming no evidence are never said.

use std::path::PathBuf;

use karo_gate_core::ci::fixtures::put;
use karo_lane::lane_wake::owes;

use super::super::built::{said, BUILT};
use super::{designate, git, moves_named, repo, run_list, Stand};

const NOW: &str = "2026-12-21T05:00:00Z";
const KEY: &str = "ff8983905809d86d";

// A clone whose feature 451 holds T1 (its title naming a key the record holds PASS), T2 (naming none) and T3 ticked (naming it too).
fn world(tag: &str) -> (Stand, PathBuf) {
    let (t, common) = repo(tag);
    let one = format!("T1 a refusal renders unreviewed: red on key {KEY}; bundle it");
    let three = format!("T3 the same key {KEY}");
    let spec = "specs/open/features/451-x";
    karo_gate_core::ci::fixtures::tasks(t.path(), spec, &[&one, "T2 more"]);
    karo_gate_core::ci::fixtures::tasks_done(t.path(), spec, &[&three]);
    put(
        t.path(),
        ".tooling/logs/guard-messages.tsv",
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
    assert!(said(&common, NOW, false).is_empty());
    run_list(&common, &["451 T1", "451 T2", "451 T3", "r9"], "u1");
    let made = said(&common, NOW, false);
    assert_eq!(made.len(), 2, "{made:?}");
    let line = made[0]["line"].as_str().unwrap_or_default();
    assert!(line.starts_with("lane: the runner passes over the run list's 451 T1 and briefs the next - make builder-brief refuses it as built already (451 T1: its line names guard message key"), "{line}");
    assert!(
        line.ends_with("withdraw it (make task-withdraw F=451 T=T1) or brief it on BUILT_OK"),
        "{line}"
    );
    assert!(
        made[0].get(karo_lane::lane_wake::INFO).is_none(),
        "{:?}",
        made[0]
    );
    assert!(owes(&common));
    assert_eq!(made[1]["task"], "451 T1");
    assert_eq!(made[1]["run"], "u1");
    // said once a list
    assert!(said(&common, NOW, false).is_empty());
    assert_eq!(moves_named(&common, BUILT).len(), 1);
    // a list set again says it again
    run_list(&common, &["451 T1"], "u2");
    assert_eq!(said(&common, NOW, false).len(), 2);
}

// Would catch: a designated task passed over as built with nobody told, one outside the designation said, or one said again at each
// sweep or never again under the next designation.
// Asserts POOL_TREES_KEPT_BUSY.oversized_set_aside.
#[test]
fn a_designated_task_passed_over_as_built_is_said_once_a_designation_and_wakes() {
    let (t, common) = world("t03-built");
    let tree = |held: &str| {
        let at = t.path().join("b1");
        std::fs::create_dir_all(&at).unwrap();
        let b1 = karo_text::builder_pool::Tree {
            tree: at,
            feature: if held.is_empty() { "" } else { "451" }.to_owned(),
            tasks: held.split_whitespace().map(str::to_owned).collect(),
            since: String::new(),
        };
        karo_text::builder_pool::write(&common, &[b1]).unwrap();
    };
    tree("");
    designate(&common, &["451 T2"], "d0");
    assert!(said(&common, NOW, true).is_empty());
    designate(&common, &["451"], "d1");
    // every tree at work and nothing written by the sweep: not read
    tree("T50");
    assert!(said(&common, NOW, false).is_empty());
    tree("");
    let made = said(&common, NOW, false);
    assert_eq!(made.len(), 2, "{made:?}");
    let line = made[0]["line"].as_str().unwrap_or_default();
    assert!(line.starts_with("lane: the runner passes over the designated 451 T1 and briefs the next - make builder-brief refuses it as built already"), "{line}");
    assert!(owes(&common));
    assert_eq!(
        (&made[1]["task"], &made[1]["run"]),
        (&"451 T1".into(), &"d1".into())
    );
    assert!(said(&common, NOW, true).is_empty());
    designate(&common, &["451"], "d2");
    assert_eq!(said(&common, NOW, true).len(), 2);
    assert_eq!(moves_named(&common, BUILT).len(), 2);
}
