// The research places under `make designate`.

use super::{commit, Site, DUES};
use crate::research::Work;

// Would catch: a research place filled, or the session woken over it, with work outside the designated set.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
#[test]
fn under_designated_work_only_its_tasks_and_their_trees_are_offered() {
    use l7r_lane::pool_hold::designated::{change, Designated};
    let s = Site::new("research-designated", &[("507-dues", DUES)]);
    assert!(s.tasks().len() > 1, "{:?}", s.tasks());
    let designate = |name: &str| {
        let d = Designated {
            names: vec![name.to_owned()],
            ..Designated::default()
        };
        change(&s.common(), |was| *was = Some(d)).unwrap();
    };
    designate("507 T05");
    assert_eq!(s.tasks(), ["507 T05"]);
    // a tree with unfiled work whose task cannot be told is left; one whose task is in is taken up
    let tree = s.made("pages");
    commit(&tree);
    let unfiled = |s: &Site| {
        let work = s.look().map(|l| l.work).unwrap_or_default();
        work.iter().any(|w| matches!(w, Work::Unfiled(_)))
    };
    assert!(!unfiled(&s));
    s.takes("507 T05 pages 2026-12-27T15:00:00Z\n");
    assert!(unfiled(&s));
    s.takes("507 T02 pages 2026-12-27T15:00:00Z\n");
    assert!(!unfiled(&s));
}
