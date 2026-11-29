//! `make tiers` on a real repository (461 T130): the record shown; a set written in the clone with its `knob` line on the lane's
//! log; each refusal, nothing written.

use l7r_gate_core::ci::fixtures::{git, repo};
use serde_json::json;

use crate::lane::tests::ask;
use crate::log;

const NOW: &str = "2026-11-28T20:00:00Z";

#[test]
fn the_record_is_shown_and_a_set_writes_it_with_a_knob_line_on_the_lane_s_log() {
    let dir = repo("lane-tiers");
    let common = dir.path().join(".git");
    git(dir.path(), &["config", "user.name", "Tester"]);
    let shown = ask(&["tiers"], dir.path());
    assert_eq!(shown.code, 0);
    assert!(shown
        .stdout
        .contains("  hand-in-base       origin                 (default)\n"));
    let set = super::set(
        &common,
        dir.path(),
        "hand-in-base=clone",
        " phase 1 again ",
        NOW,
    );
    assert_eq!((set.code, set.stderr.as_str()), (0, ""));
    assert!(set
        .stdout
        .starts_with("tiers: hand-in-base origin -> clone\ntiers (the clone's dev/switches.json;"));
    assert!(set.stdout.contains("  hand-in-base       clone                  since 2026-11-28T20:00:00Z by Tester: phase 1 again\n"), "{}", set.stdout);
    assert_eq!(
        l7r_shared::tiers::hand_in_base(&common),
        Ok(l7r_shared::builder_pool::Base::Clone)
    );
    let line = log::read(&common).pop().unwrap();
    let want = json!({"utc": NOW, "event": "knob", "knob": "hand-in-base", "from": "origin", "to": "clone", "why": "phase 1 again", "who": "Tester"});
    assert_eq!(line, want);
    // the command line's own form, its time the clock's
    let staged = ask(
        &[
            "tiers",
            "set",
            "hand-in-base=staged",
            "--why",
            "the three branches",
        ],
        dir.path(),
    );
    assert_eq!(staged.code, 0);
    // built since 461 T133: no note (464 T05 took it out)
    assert!(
        staged
            .stdout
            .starts_with("tiers: hand-in-base clone -> staged\ntiers ("),
        "{}",
        staged.stdout
    );
    let develop = super::set(&common, dir.path(), "start-base=develop", "w", NOW);
    // built since 461 T134: no note
    assert!(
        develop
            .stdout
            .starts_with("tiers: start-base origin -> develop\ntiers ("),
        "{}",
        develop.stdout
    );
    assert_eq!(log::read(&common).len(), 3);
    // a knob line is no batch's and no hand-in's: the lane reads as it did
    assert!(log::batches(&log::read(&common)).is_empty());
}

#[test]
fn a_set_is_refused_with_nothing_written_outside_the_clone_and_on_a_pair_or_a_value_the_record_refuses(
) {
    let dir = repo("lane-tiers-refused");
    let common = dir.path().join(".git");
    let tree = dir.path().join("tree");
    git(
        dir.path(),
        &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
    );
    let nothing = |said: &l7r_gate_core::Reply, why: &str| {
        assert_eq!((said.code, said.stdout.as_str()), (2, ""));
        assert!(
            said.stderr
                .starts_with("tiers: refused - nothing written: ")
                && said.stderr.contains(why)
        );
        assert!(!dir.path().join("dev/switches.json").exists() && log::read(&common).is_empty());
    };
    let elsewhere = super::set(&common, &tree, "hand-in-base=clone", "w", NOW);
    nothing(
        &elsewhere,
        &format!(
            "and this tree is {} - run it in {}",
            tree.display(),
            dir.path().display()
        ),
    );
    nothing(
        &super::set(&common, dir.path(), "hand-in-base", "w", NOW),
        "SET=hand-in-base names no value - make tiers SET=<knob>=<value>",
    );
    nothing(
        &super::set(&common, dir.path(), "hand-in-base=soon", "w", NOW),
        "hand-in-base takes clone, origin, staged, not \"soon\"",
    );
    nothing(
        &super::set(&common, dir.path(), "base=clone", "w", NOW),
        "no knob \"base\": the knobs are hand-in-base, start-base",
    );
    nothing(
        &super::set(&common, dir.path(), "hand-in-base=clone", "", NOW),
        "a reason is required (REASON=...)",
    );
    nothing(
        &super::set(&common, dir.path(), "hand-in-base=origin", "w", NOW),
        "hand-in-base is origin already",
    );
    // no user.name: the record says unknown; a lane log that cannot be written is said, the record standing (exit 1)
    git(dir.path(), &["config", "user.name", ""]);
    std::fs::write(common.join(log::DIR), "").unwrap();
    let unlogged = super::set(&common, dir.path(), "land-tier-wait-s=60", "w", NOW);
    assert_eq!(unlogged.code, 1);
    assert!(unlogged
        .stdout
        .contains("since 2026-11-28T20:00:00Z by unknown: w"));
    assert!(unlogged.stderr.starts_with(
        "tiers: the record is written and the lane's log has no knob line for land-tier-wait-s"
    ));
    assert_eq!(
        l7r_shared::tiers::seconds(&common, "land-tier-wait-s"),
        Ok(60)
    );
}
