// WHERE A HAND-IN GOES IS NO SETTING: the row of the setting that once named the base may stand in the record for a while, and it moves
// nothing (S1776).

use l7r_gate_core::ci::fixtures::{git, put};

use super::{handed, World, DEVELOP, STAGING};

// The old setting's row still names `origin` in the record: the hand-in goes onto `staging` all the same, its promotion moves `develop` to
// it, main stands where it was till then, and the landing takes it there.
// Asserts WORK_COMPARED_WITH_DEVELOP.starts_at_develop.
#[test]
fn a_hand_in_goes_onto_staging_whatever_the_old_setting_s_row_names() {
    let w = World::new("flow-old-base-row");
    let record = r#"{"hand-in-base": {"state": "origin", "why": "w", "who": "t", "utc": "2026-11-28T00:00:00Z"}}"#;
    put(&w.coordinator, l7r_lane_facts::switches::FILE, record);
    let before = (w.tip(STAGING), w.tip("refs/remotes/origin/main"));
    handed(&w.hand_in());
    let hand_in = w.tip(STAGING);
    assert_ne!(hand_in, before.0);
    assert_eq!(w.tip("refs/remotes/origin/main"), before.1);
    assert!(w.promote());
    let develop = w.tip(DEVELOP);
    let on = ["merge-base", "--is-ancestor", &hand_in, &develop];
    git(&w.root, &on);
    assert_eq!(w.tip("refs/remotes/origin/main"), before.1);
    let said = w.land();
    assert_eq!(said.code, 0, "{}\n{}", said.stdout, said.stderr);
    let main = w.tip("refs/remotes/origin/main");
    git(&w.root, &["merge-base", "--is-ancestor", &hand_in, &main]);
}
