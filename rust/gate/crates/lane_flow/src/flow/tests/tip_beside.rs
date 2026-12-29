// A FAILURE MENDED ON `staging` PUTS NOTHING OUT, THROUGH THE FLOW: T01's hand-in fails a test in promotion, and its mend is handed in while
// the checks run. The tip is asked that test in the second tree before the hand-in is charged, and the next step takes both to `develop`.
// Catches a change put out before the tip has answered.

use std::path::Path;
use std::time::Duration;

use crate::snapshot::{second_tree, Second};
use karo_gate_core::ci::fixtures::{commit, git};
use serde_json::json;

use super::{handed, World, DEVELOP, STAGING, WORK};

const DIR: &str = "rust/c";
const MEND: &str = "rust/c/mend.rs";

// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_hand_in_mended_while_its_checks_ran_is_not_put_out() {
    let w = World::new("flow-tip-beside");
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    commit(&lane, "rust/c/Cargo.toml", "[package]\n");
    let base = git(&lane, &["rev-parse", "HEAD"]);
    for branch in [STAGING, DEVELOP] {
        git(&w.root, &["update-ref", branch, &base]);
    }
    handed(&w.hand_in());
    let ends = |tree: &Path, target: &str| {
        let red = tree.join(WORK).exists() && !tree.join(MEND).exists();
        let of = |is: bool| if is { vec!["t::x"] } else { Vec::new() };
        let mut said = String::new();
        if target.contains("AGAIN=t::x") {
            let row = json!({"crate": DIR, "passed": of(!red), "failed": of(red), "lacking": []});
            said = format!("rust-checks: BY NAME {row}\n");
        } else if red {
            let row = json!({"crate": DIR, "passed": [], "failed": ["t::x"]});
            said = format!("rust-checks: AGAIN {row}\n");
        }
        if red {
            said += "rust-checks: test FAILED on rust/c\n---- t::x stdout ----\nwrong\n\nfailures:\n    t::x\n\ntest result: FAILED. 0 passed; 1 failed; 0 ignored\n";
        }
        (i32::from(red) * 2, said)
    };
    let there = |c: &str| second_tree(&w.common, c);
    let ask = |tree: &Path, target: &str, attempt: &Path| {
        let (code, said) = ends(tree, target);
        let had = std::fs::read_to_string(attempt).unwrap_or_default();
        std::fs::write(attempt, had + &said).unwrap();
        code
    };
    let promote = || {
        let second = Second {
            tree: &there,
            make: &ask,
            look: Duration::from_millis(5),
        };
        w.promote_with(
            &["rust-test".to_owned()],
            &|tree, target| {
                let ended = ends(tree, target);
                if target == "rust-test" && ended.0 != 0 {
                    commit(&lane, MEND, "fn mend() {}\n");
                    let tip = git(&lane, &["rev-parse", "HEAD"]);
                    git(&w.root, &["update-ref", STAGING, &tip]);
                    let at = karo_event_log::guards::event_log_hooks::now_stamp(
                        std::time::SystemTime::now(),
                    );
                    let row = json!({"ev": "Phase", "step": "test", "code": 1, "t0": at, "t1": at, "clone": tree, "crates": [DIR]});
                    let events = w.common.join("karo-events");
                    std::fs::create_dir_all(&events).unwrap();
                    std::fs::write(events.join("_unassigned.jsonl"), format!("{row}\n")).unwrap();
                }
                ended
            },
            Some(second),
        );
    };
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    promote();
    let asked = crate::log::read(&w.common);
    let asked: Vec<_> = asked.iter().filter(|l| l["event"] == "recheck").collect();
    assert_eq!((asked.len(), &asked[0]["beside"]), (1, &json!(true)));
    assert!(karo_queue::builder_queue::repairs::open(&w.common).is_empty());
    promote();
    for f in [WORK, MEND] {
        git(&w.root, &["cat-file", "-e", &format!("{DEVELOP}:{f}")]);
    }
}
