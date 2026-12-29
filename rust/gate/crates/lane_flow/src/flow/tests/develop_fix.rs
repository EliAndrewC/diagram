// A FIX PUT ONTO `develop` AHEAD OF THE CHANGE BEFORE IT, by the command's own door: T01's hand-in waits on `staging`, a snapshot went red
// by chance, and the fix handed in after it goes to `develop` alone. Promotion's runner is stopped for the move, and the next snapshot
// takes T01 over a `develop` that holds the fix.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};
use serde_json::json;

use super::{handed, World, DEVELOP, STAGING, WORK};
use crate::run::bare::fake;

// Each check of the promotion a stand-in that passes and says its name.
const MAKEFILE: &str = "Makefile: ;\n%:\n\t@echo ran $@\n";

// `file` committed on `branch`'s tip and `branch` moved to it.
fn commit(w: &World, branch: &str, file: &str, text: &str) -> String {
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", branch]);
    put(&lane, file, text);
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", &format!("900: {file}")]);
    let sha = git(&lane, &["rev-parse", "HEAD"]);
    git(&lane, &["update-ref", branch, &sha]);
    sha
}

// Asserts EXPEDITE_BYPASSES_FULL_GATE.mends_what_stops_it.
#[test]
fn a_fix_of_a_chance_red_goes_to_develop_ahead_of_the_hand_in_before_it() {
    let w = World::new("flow-develop-fix");
    let makefile = commit(&w, STAGING, "Makefile", MAKEFILE);
    git(&w.root, &["update-ref", DEVELOP, &makefile]);
    handed(&w.hand_in());
    crate::tier::line(&w.common, "run", &json!({"id": "check-1", "code": 2})).unwrap();
    let fix = commit(&w, STAGING, "notes/steady.txt", "steady\n");
    fake(&w.common, karo_gate_lane_base::check_lock::LOCK);
    let env = |k: &str| {
        let v = match k {
            "C" => fix.as_str(),
            "BATCH" => "check-1",
            "CRATE" => "rust/x",
            "REASON" => "a test that fails by chance",
            _ => return None,
        };
        Some(v.to_owned())
    };
    let words = ["develop-fix".to_owned()];
    let r = crate::lane::cli(&words, &w.root, Path::new("/no/such/karo-gate"), &env);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    let files = |r: &str| git(&w.root, &["ls-tree", "-r", "--name-only", r]);
    assert!(files(DEVELOP).contains("notes/steady.txt"));
    assert!(!files(DEVELOP).contains(WORK), "T01 waits its turn");
    let all = crate::log::read(&w.common);
    let put = all.iter().find(|l| l["event"] == "develop-fix").unwrap();
    let ran = std::fs::read_to_string(put["attempt"].as_str().unwrap()).unwrap();
    assert!(ran.contains("ran rust-test"), "{ran}");
    // the fake runner was ended for the move
    assert!(all
        .iter()
        .any(|l| l["event"] == "stop" && l["tier"] == "check"));
    drop(all);
    // T01 promoted over it
    assert!(w.promote());
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    assert!(files(DEVELOP).contains(WORK) && w.ticked_at(DEVELOP, "T01"));
}

// A FIX OF A BROKEN CHECK, put onto `develop` without that check: promotion's own step runs it once the runner's tools hold the fix, and
// takes the fix back out of both branches where it is red.
// Asserts EXPEDITE_BYPASSES_FULL_GATE.skipped_check_run_after.
#[test]
fn a_fix_put_onto_develop_without_the_broken_check_is_taken_out_when_that_check_fails_it() {
    let w = World::new("flow-develop-fix-skip");
    let makefile = commit(&w, STAGING, "Makefile", MAKEFILE);
    git(&w.root, &["update-ref", DEVELOP, &makefile]);
    handed(&w.hand_in());
    let red = json!({"id": "check-1", "code": 2, "red": ["builder-steps"]});
    crate::tier::line(&w.common, "run", &red).unwrap();
    let fix = commit(&w, STAGING, "notes/steady.txt", "steady\n");
    let env = |k: &str| {
        let v = match k {
            "C" => fix.as_str(),
            "BATCH" => "check-1",
            "CRATE" => "rust/x",
            "REASON" => "a bug of the check itself",
            "SKIP_CHECK" => "builder-steps",
            _ => return None,
        };
        Some(v.to_owned())
    };
    let words = ["develop-fix".to_owned()];
    let r = crate::lane::cli(&words, &w.root, Path::new("/no/such/karo-gate"), &env);
    assert_eq!(r.code, 0, "{}{}", r.stdout, r.stderr);
    let files = |r: &str| git(&w.root, &["ls-tree", "-r", "--name-only", r]);
    assert!(files(DEVELOP).contains("notes/steady.txt"));
    let built = json!({"ok": true, "built": w.tip(DEVELOP)});
    crate::tier::line(&w.common, "rebuilt", &built).unwrap();
    w.promote_by(&|_, target| i32::from(target == "builder-steps"));
    assert!(!files(DEVELOP).contains("notes/steady.txt"));
    assert!(!files(STAGING).contains("notes/steady.txt"));
    assert!(files(STAGING).contains(WORK), "T01 is untouched");
    let all = crate::log::read(&w.common);
    let told = |l: &&serde_json::Value| {
        l["line"]
            .as_str()
            .is_some_and(|s| s.contains("TELL THE GM"))
    };
    assert_eq!(all.iter().filter(told).count(), 2);
}
