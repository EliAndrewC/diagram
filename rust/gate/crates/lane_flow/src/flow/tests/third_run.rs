// A FAILURE WHOSE CAUSE IS GONE HOLDS NO WORK, THROUGH THE FLOW: T01's hand-in fails a test twice in promotion, `develop` passes that test
// and so does the hand-in when it is run once more, and it reaches `develop` with no repair filed. Catches work charged with a fault of
// the machine's.

use std::cell::Cell;
use std::path::Path;

use karo_gate_core::ci::fixtures::{commit, git};
use serde_json::json;

use super::{handed, World, DEVELOP, STAGING, WORK};

const DIR: &str = "rust/c";

// Asserts RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop.
#[test]
fn a_hand_in_whose_failed_test_passes_at_last_reaches_develop_with_no_repair() {
    let w = World::new("flow-third-run");
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    commit(&lane, "rust/c/lib.rs", "fn c() {}\n");
    let base = git(&lane, &["rev-parse", "HEAD"]);
    for branch in [STAGING, DEVELOP] {
        git(&w.root, &["update-ref", branch, &base]);
    }
    handed(&w.hand_in());
    let first = Cell::new(true);
    w.promote_saying(&|tree: &Path, target: &str| {
        if target.contains("AGAIN=t::x") {
            let said = json!({"crate": DIR, "passed": ["t::x"], "failed": [], "lacking": []});
            return (0, format!("rust-checks: BY NAME {said}\n"));
        }
        if !first.replace(false) {
            return (0, String::new());
        }
        let at = karo_event_log::guards::event_log_hooks::now_stamp(std::time::SystemTime::now());
        let row = json!({"ev": "Phase", "step": "test", "code": 1, "t0": at, "t1": at, "clone": tree, "crates": [DIR]});
        let events = w.common.join("karo-events");
        std::fs::create_dir_all(&events).unwrap();
        std::fs::write(events.join("_unassigned.jsonl"), format!("{row}\n")).unwrap();
        let again = json!({"crate": DIR, "passed": [], "failed": ["t::x"]});
        let red = "---- t::x stdout ----\nwrong\n\nfailures:\n    t::x\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n";
        (2, format!("rust-checks: AGAIN {again}\nrust-checks: test FAILED on {DIR}\n{red}\nrust-checks: 1 crate(s) failed test - fix it\n"))
    });
    git(&w.root, &["cat-file", "-e", &format!("{DEVELOP}:{WORK}")]);
    assert!(karo_queue::builder_queue::repairs::open(&w.common).is_empty());
}
