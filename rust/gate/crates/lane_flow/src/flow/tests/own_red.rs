// A RED THAT IS `develop`'S IN ONE CRATE AND A CHANGE'S IN ANOTHER (check-4203, 2026-12-26): `develop`'s is one repair, the change is found by its
// own crate's runs and put out, and no snapshot is run again until the mend of `develop`'s is on `staging`, which then goes through whole.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};
use serde_json::json;

use super::order::staged;
use super::promotion::onto_staging;
use super::repair::MENDED;
use super::{World, DEVELOP, STAGING};

// The change that breaks the crate `other`.
const BAD: &str = "other/bad.txt";

// The exit of `target` in `tree`: `notes` red while it lacks [`MENDED`], `other` red while it holds [`BAD`], a crate's own run in it alone. The
// snapshot's run writes each red Phase line.
fn red(w: &World, tree: &Path, target: &str) -> i32 {
    let has = |f: &str| tree.join(f).exists();
    let mut crates = Vec::new();
    crates.extend((!has(MENDED)).then_some("notes"));
    crates.extend(has(BAD).then_some("other"));
    if target != "rust-test" {
        crates.retain(|c| target.contains(&format!("CRATE={c} ")));
        return 2 * i32::from(!crates.is_empty());
    }
    phases(w, tree, &crates);
    2 * i32::from(!crates.is_empty())
}

// The red Phase lines of a run in `tree`, one for each of `crates`.
pub(super) fn phases(w: &World, tree: &Path, crates: &[&str]) {
    let at = karo_event_log::guards::event_log_hooks::now_stamp(std::time::SystemTime::now());
    let lines: String = crates
        .iter()
        .map(|c| {
            let line = json!({"ev": "Phase", "step": "test", "code": 1, "t0": at, "t1": at,
                "clone": tree.to_string_lossy(), "crates": [c]});
            format!("{line}\n")
        })
        .collect();
    // after those of the runs before, which the search reads the snapshot's red from
    let log = "karo-events/_unassigned.jsonl";
    let before = std::fs::read_to_string(w.common.join(log)).unwrap_or_default();
    put(&w.common, log, &(before + &lines));
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.develop_asked_first, RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again.
#[test]
fn a_change_s_red_beside_develop_s_own_is_put_out_and_develop_s_is_waited_for() {
    let w = World::new("flow-own-red");
    let base = onto_staging(&w, &["notes/a.txt", "other/a.txt"], "both crates");
    git(&w.root, &["update-ref", DEVELOP, &base]);
    onto_staging(&w, &["x/one.txt"], "a change of neither");
    let bad = onto_staging(&w, &[BAD], "a change that breaks other");
    onto_staging(&w, &["x/two.txt"], "another of neither");

    let code = |tree: &Path, target: &str| red(&w, tree, target);
    assert!(w.promote_by(&code));
    let count = |event: &str| {
        let log = crate::log::read(&w.common);
        log.iter().filter(|l| l["event"] == event).count()
    };
    let log = crate::log::read(&w.common).to_vec();
    let put_out: Vec<_> = log.iter().filter(|l| l["event"] == "eject").collect();
    assert_eq!(put_out.len(), 1, "{put_out:?}");
    assert_eq!(put_out[0]["change"], bad.as_str());
    assert_eq!((count("snapshot"), w.tip(DEVELOP)), (1, base));

    onto_staging(&w, &["x/three.txt"], "a third");
    assert!(!w.promote_by(&code));
    assert_eq!(count("snapshot"), 1);
    onto_staging(&w, &[MENDED], "develop's red mended");
    assert!(w.promote_by(&code));
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
}

// THE SAME, THE CHANGE'S REVERT NOT TO BE MADE (check-4441, 2026-12-28): its repair is asked on `staging`'s tip by the crate's tests, not by its
// unit given to `make`, which has nothing to do for a folder and passes. Red there, the repair stays open for a builder.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder.
#[test]
fn a_repair_of_a_part_of_a_red_stays_open_while_its_crate_is_red() {
    let w = World::new("flow-own-red-on-top");
    let recipes = "check-tier:\n\t@:\ntest:\n\t@:\n";
    staged(&w, &[("Makefile", recipes)], "900: the recipes");
    let base = onto_staging(&w, &["notes/a.txt", "other/a.txt"], "both crates");
    git(&w.root, &["update-ref", DEVELOP, &base]);
    onto_staging(&w, &["x/one.txt"], "a change of neither");
    let bad = onto_staging(&w, &[BAD], "a change that breaks other");
    // a later commit in the change's file and another: the revert would reach past the change's own files
    staged(
        &w,
        &[(BAD, "again\n"), ("x/swept.txt", "x\n")],
        "901: a sweep",
    );
    assert!(w.promote_by(&|tree: &Path, target: &str| red(&w, tree, target)));
    let log = crate::log::read(&w.common).to_vec();
    let put_out = log.iter().find(|l| l["event"] == "eject").unwrap();
    assert_eq!(
        (&put_out["change"], &put_out["on_top"]),
        (&json!(bad), &json!(true))
    );
    let open = karo_queue::builder_queue::repairs::open(&w.common);
    assert!(open.iter().any(|r| put_out["repair"] == r.id.as_str()));
}

// TWO CHANGES, EACH RED IN A CRATE OF ITS OWN (check-4217, 2026-12-27): both are put out in the one red, and what is left goes through whole.
// Asserts RED_CHARGED_TO_ITS_CAUSE.known_red_not_run_again.
#[test]
fn two_changes_red_in_a_crate_each_are_put_out_before_another_snapshot() {
    let w = World::new("flow-two-reds");
    let base = onto_staging(
        &w,
        &[MENDED, "rust/other/a.txt", "rust/third/a.txt"],
        "the crates",
    );
    git(&w.root, &["update-ref", DEVELOP, &base]);
    const BROKEN: [(&str, &str); 2] = [
        ("rust/other", "x/bad_other.txt"),
        ("rust/third", "x/bad_third.txt"),
    ];
    onto_staging(&w, &["x/one.txt"], "a change of neither");
    let first = onto_staging(&w, &[BROKEN[0].1], "a change that breaks other");
    let second = onto_staging(&w, &[BROKEN[1].1], "a change that breaks third");
    onto_staging(&w, &["x/two.txt"], "another of neither");
    let said = |tree: &Path, target: &str| {
        let here = BROKEN.iter().filter(|(c, bad)| {
            let asked = target == "rust-test" || target.contains(&format!("CRATE={c} "));
            asked && tree.join(bad).exists()
        });
        let crates: Vec<&str> = here.map(|(c, _)| *c).collect();
        if target == "rust-test" {
            phases(&w, tree, &crates);
        }
        // A panic's path stands under `rust/`, as cargo prints it.
        let cases = crates.iter().map(|c| {
            let name = c.trim_start_matches("rust/");
            format!("rust-checks: test FAILED on {c}\nthread '{name}::t' panicked at {name}/a.rs:1:1:\nbad\n\n")
        });
        (2 * i32::from(!crates.is_empty()), cases.collect())
    };
    assert!(w.promote_saying(&said));
    let log = crate::log::read(&w.common).to_vec();
    let of = |event: &str| -> Vec<_> { log.iter().filter(|l| l["event"] == event).collect() };
    let put_out: Vec<&str> = of("eject")
        .iter()
        .filter_map(|l| l["change"].as_str())
        .collect();
    assert_eq!(put_out, [first, second]);
    assert_eq!(of("snapshot").len(), 2);
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
}
