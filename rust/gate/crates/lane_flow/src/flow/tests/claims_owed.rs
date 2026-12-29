// A HAND-IN OWING A CLAIMS CHECK: said only in the builder's report, the owed check would first be met at claims-gate.sh within the batch's
// attempt, and after its whole gate where another claims check is in flight, and would cost every change in the batch that attempt. So the
// hand-in writes the lane's owed line at once, its builder told; the snapshot's candidate holds the change out before its gate while the
// claim is owed, and lets it through once the claims round is recorded.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_lane_snapshot::run::claims_held;
use l7r_gate_lane_watch::wake::quiet::{self, Quiet};
use l7r_lane::lane_log::HandIn;

use super::{handed, World, FEATURE, STAGING};

const LIB: &str = "rust/phases/src/lib.rs";
const KEY: &str = "rust/phases/src/lib.rs::reach#reach";
const CODE: &str =
    "// Research: reach - GUESS: 12 ft, the flow's own\npub fn reach() -> f64 {\n    12.0\n}\n";

// `l7r-gate claims --root <root> args...`, its stdout; it must pass.
fn claims(root: &std::path::Path, args: &[&str]) -> String {
    let mut all = vec!["--root".to_owned(), root.to_string_lossy().into_owned()];
    all.extend(args.iter().map(|a| (*a).to_owned()));
    let got = l7r_gate_claims::claims::cli(&all);
    assert_eq!(got.code, 0, "{args:?}: {}{}", got.stdout, got.stderr);
    got.stdout
}

// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.staged_hand_in_told.
// Asserts CLAIMS_REFUSAL_ROUTED_EARLY.owing_change_held_out.
#[test]
fn a_hand_in_owing_a_claims_check_says_so_at_once_and_is_held_before_the_gate_until_the_round() {
    let w = World::new("flow-claims-owed");
    let row = format!("echo '[{{\"key\": \"{KEY}\", \"why\": \"new\"}}]'\n");
    super::listed(&w, ("landing", "claims-owed"), &row);
    put(&w.tree, LIB, CODE);
    let said = w.hand_in();
    handed(&said);
    let told = "hand-in: NOTICE (a flag, not a refusal - the work is handed in): 1 claim(s) it changed owe a check (owed (new): rust/phases/src/lib.rs::reach#reach); the lane's owed line tells the session now";
    assert!(said.stdout.contains(told), "{}", said.stdout);
    // the line as written is one the quiet wait holds while validation is stopped, and wakes for while it is on
    let lines = crate::log::read(&w.common);
    let l = lines.iter().rfind(|l| l["claims"].is_array()).unwrap();
    let wakes = |stopped: bool| {
        let q = Quiet {
            alive: &|| true,
            searches: &|| true,
            unvalidated: &|| stopped,
        };
        quiet::wakes(l, &q)
    };
    assert!(wakes(false) && !wakes(true));
    // it owes the session an action, so the prompt shows it at once
    let owed = l7r_lane::lane_wake::take_unread_split(&w.common);
    let line = owed
        .iter()
        .find(|(l, _)| l.contains("owing a claims check"));
    let (line, info) = line.expect("the hand-in's owed line");
    assert!(!info, "{line}");
    assert!(line.starts_with("lane: 900 T01 handed in ("), "{line}");
    assert!(
        line.contains(KEY) && line.contains("make claims-triage"),
        "{line}"
    );
    // the snapshot's candidate: the change held out before its gate while the claim is owed
    let change = HandIn {
        feature: FEATURE.to_owned(),
        tasks: vec!["T01".to_owned()],
        commit: w.tip(STAGING),
        at: String::new(),
        repair_of: None,
        build_half: false,
    };
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let held = claims_held(&lane, &[&change]);
    assert_eq!(held.len(), 1, "{held:?}");
    let row = &held[0].1;
    assert!(
        row.starts_with("900 T01: held before the gate - 1 claim(s)"),
        "{row}"
    );
    // the claims round recorded, nothing is held
    let out = lane.join("b-round");
    let bundle = out.to_string_lossy().into_owned();
    claims(&lane, &["bundle", "--owed", "--out", &bundle]);
    let reply = lane.join("reply.txt");
    std::fs::write(&reply, format!("VERDICT {KEY} IN-STEP - fine [§1]\n")).unwrap();
    claims(
        &lane,
        &[
            "record",
            "--bundle",
            &bundle,
            "--reply",
            &reply.to_string_lossy(),
        ],
    );
    let after = claims_held(&lane, &[&change]);
    assert!(after.is_empty(), "{after:?}");
}
