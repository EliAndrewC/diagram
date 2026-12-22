// A PREFIX RED IN ANOTHER TEST THAN THE SNAPSHOT'S (501 T59; the round arbiter's `ask:501-tier-51ae244124-stuck`, 2026-12-21):
// check-3488's shape. Its first change, the notes edit 51ae244124, failed `land_carry`'s notes test alone, which a later change mended;
// the snapshot failed `run_state`'s stall test, 499 T90's, and `checks`' regex test, 499 T46's. The search read the first change's red
// as the snapshot's and ended on it. Here it goes past that change, and the two that turned the snapshot red are ejected.

use std::fmt::Write as _;

use super::*;

const NOTES: (&str, &str) = (
    "carry::tests::notes::itself",
    "gate/crates/land_carry/src/carry/tests/notes.rs",
);
const STALL: (&str, &str) = (
    "stall_watchdog_hooks::tests::each_mode",
    "guard/run_state/src/guards/stall_watchdog_hooks/tests.rs",
);
const REGEX: (&str, &str) = (
    "regex_scans::every_scan_ends",
    "gate/crates/checks/src/checks/documents/regex_scans.rs",
);

// The tests `tree` fails: the notes test from the notes edit to its mend, the stall and the regex test from the change that broke each.
fn failing(tree: &Path) -> Vec<(&'static str, &'static str)> {
    let has = |f: &str| tree.join(f).exists();
    let mut out = Vec::new();
    for (red, test) in [
        (has("notes.txt") && !has("mend.txt"), NOTES),
        (has("stall.txt"), STALL),
        (has("regex.txt"), REGEX),
    ] {
        if red {
            out.push(test);
        }
    }
    out
}

// One step of the tier, its `rust-test` failing as [`failing`] says; `silent`, a prefix lacking `mend.txt` names no test it fails.
fn stepped(w: &World, silent: bool) -> bool {
    let checks = checks();
    let make = |tree: &Path, target: &str, attempt: &Path| {
        if target != "rust-test" {
            return 0;
        }
        let mut text = std::fs::read_to_string(attempt).unwrap_or_default();
        let red = failing(tree);
        for (test, file) in &red {
            if !silent || tree.join("mend.txt").exists() {
                let _ = writeln!(text, "thread '{test}' panicked at {file}:158:5:");
            }
        }
        std::fs::write(attempt, text).unwrap();
        i32::from(!red.is_empty()) * 2
    };
    let t = |c: &str| tree(&w.common, c);
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
    };
    step(&tier, &mut None).unwrap()
}

fn ejected(w: &World) -> Vec<String> {
    of(w, "eject")
        .iter()
        .map(|l| l["change"].as_str().unwrap().to_owned())
        .collect()
}

// The batch of check-3488, its changes in their order.
fn batch(tag: &str) -> (World, Vec<String>) {
    let w = World::new(tag);
    let files = [
        "notes.txt",
        "b.txt",
        "stall.txt",
        "d.txt",
        "mend.txt",
        "regex.txt",
    ];
    let shas = files.iter().map(|f| w.hand_in(f)).collect();
    (w, shas)
}

#[test]
fn a_change_whose_own_red_the_batch_cures_is_passed_and_the_snapshot_s_two_reds_are_ejected() {
    let (w, shas) = batch("check-another");
    let before = develop_at(&w);
    for _ in 0..4 {
        stepped(&w, false);
    }
    assert_eq!(ejected(&w), [shas[2].as_str(), shas[5].as_str()]);
    // the prefixes of the notes edit alone and of the change after it: red, in another test, `develop` moved to neither
    let runs = prefix_runs(&w, "check-1");
    let read: Vec<(u64, bool)> = runs
        .iter()
        .map(|r| (r["k"].as_u64().unwrap(), r["another"] == true))
        .collect();
    assert_eq!(read, [(3, false), (1, true), (2, true)], "{runs:?}");
    assert!(runs.iter().all(|r| r["code"] == 2));
    let moved = of(&w, "moved");
    assert!(moved.iter().all(|m| m["id"] != "check-1"), "{moved:?}");
    // then the batch, without the two, is promoted
    assert_ne!(develop_at(&w), before);
    assert_eq!(develop_at(&w), staging_at(&w));
    assert!(holds(&w, DEVELOP, "notes.txt"));
    assert!(!holds(&w, DEVELOP, "stall.txt"));
}

// A prefix red with no test named may hide the snapshot's red (a crate that did not build): red as before, the search ends on it.
#[test]
fn a_prefix_red_in_no_named_test_is_read_as_the_snapshot_s_red() {
    let (w, shas) = batch("check-another-silent");
    stepped(&w, true);
    assert_eq!(ejected(&w)[0], shas[0]);
    let runs = prefix_runs(&w, "check-1");
    assert!(runs.iter().all(|r| r["another"] == false), "{runs:?}");
}
