// A TASK PUT FIRST AS IT IS FILED WAITS FOR NO PROMOTION: filed onto `staging` alone, it starts at `staging`'s tip, where one off the
// list waits for `develop` to take its line. One whose line `develop` holds starts there, first or not. A hand-in that ticks a task gives
// its place on the list to the next.

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_task_brief::pool_hold::run::prioritize;
use karo_lane::pool_hold::first;
use karo_queue::builder_queue::staging_start::staging_start;

use super::{handed, World, DEVELOP, FEATURE, SPEC, STAGING};

#[test]
fn a_task_put_first_as_it_is_filed_starts_at_staging_and_a_hand_in_takes_its_own_off() {
    let w = World::new("flow-priority");
    let c = &w.coordinator;
    // two tasks on `staging` alone, as a filing leaves them where a feature's other files keep it off `develop`
    git(c, &["checkout", "-q", "--detach", STAGING]);
    karo_gate_core::ci::fixtures::tasks(c, SPEC, &["T08 off the list", "T09 a finding"]);
    git(c, &["add", "-A"]);
    git(c, &["commit", "-qm", "900: two filings"]);
    let filed = git(c, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &filed]);
    assert_ne!(w.tip(DEVELOP), filed);
    let start = |id: &str| staging_start(&w.root, FEATURE, &[id.to_owned()]);
    assert_eq!(start("T09"), None);
    for (id, line) in [("T01", "the flow's first"), ("T09", "a finding")] {
        let said = prioritize::filed(c, (FEATURE, id, line), false, "2026-12-23T19:19:00Z");
        handed(&said);
    }
    assert!(start("T09").is_some() && start("T08").is_none());
    // first too, its line on `develop`
    assert_eq!(start("T01"), None);
    assert_eq!(first::names(&w.common), ["900 T09", "900 T01"]);
    handed(&w.hand_in());
    assert_eq!(first::names(&w.common), ["900 T09"]);
}
