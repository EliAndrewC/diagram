// CASE: A LANDING RED FROM A FILING'S LINE BLAMES NO CHANGE (494 T74; lane-606, 2026-12-19): T01 handed in and promoted, a filing on
// `develop` after it holds a line the push's table refuses, and the refusal cites the document T01 wrote. The landing says the line,
// no change of the batch is named for it, main stands; the filing mended and promoted, the same landing moves main to `develop`.
// The landing prints its refusal to the process's own output, which a test in it cannot read back, so the text attributed is that
// refusal as the landing prints it, over the one row the stand-in says.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_lane_base::attribute::{reds, refusal, Change, Refusal};
use l7r_gate_lane_base::place::Place;

use super::{handed, World, DEVELOP, STAGING, WORK};

const FILED: &str = "notes/filed.md";

// [`FILED`] committed on `staging`'s tip with `text`, and promoted.
fn filed(w: &World, text: &str) {
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    put(&lane, FILED, text);
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", "900: a note filed"]);
    let tip = git(&lane, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &tip]);
    assert!(w.promote());
}

#[test]
fn a_landing_red_from_a_filed_line_names_it_blames_no_change_and_lands_once_it_is_mended() {
    let w = World::new("flow-filed-red");
    w.review_t01();
    handed(&w.hand_in());
    let change = Change {
        files: w.changed(&w.tip(STAGING)),
        tasks: vec!["900:T01".to_owned()],
    };
    assert!(change.files.contains(&WORK.to_owned()));
    filed(&w, "BAD\n");
    let row = format!("sync-with-main: a line names no rule, {WORK} - it said: {FILED}:1: BAD");
    w.push_checks(&format!(
        "#!/bin/sh\n[ \"$1\" = push-checks ] || exit 0\ngrep -q BAD \"$2/{FILED}\" || exit 0\necho '{row}'\nexit 1\n"
    ));
    let main = w.tip("origin/main");
    assert_ne!(w.land().code, 0);
    let text = format!("land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  push-checks: {row}\n");
    let read = reds(&[], ("", ""), &Place::read(&w.lane(), &[]), &text);
    let named = refusal(&read, &[change]);
    assert!(
        matches!(&named, Refusal::Unnamed(rows) if rows.len() == 1),
        "{named:?}"
    );
    assert_eq!(w.tip("origin/main"), main);
    filed(&w, "good\n");
    handed(&w.land());
    assert_eq!(w.tip("origin/main"), w.tip(DEVELOP));
}
