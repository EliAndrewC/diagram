// RED FIRST (494 T49): a task the session holds (`make pool-hold`) is never briefed again in its tree, and a resume and a release
// of one tree take the same lock. 496 T21 was held at 2026-12-19T01:43:01Z and its builder killed; the runner read it as ended with
// no report and briefed it again at 01:47:13Z, twelve seconds before the tree's hand release, so a builder worked in a tree the
// registry read as free.

use l7r_gate_task::builder_brief::run_held::briefing;
use l7r_lane::pool_hold;

use super::*;

const STATE: &str = "477 T16; NOT met: its context cap; nothing staged or committed";

fn hold(h: &Held, name: &str) {
    pool_hold::set(
        &h.common,
        &[name.to_owned()],
        "waits for the GM",
        "2026-12-14T08:30:00Z",
    )
    .unwrap();
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_held_task_is_not_briefed_again_its_tree_kept_and_its_end_says_so() {
    let repair = "477 T16 (repair r9)";
    for (tag, name, held) in [
        ("t49-held", "477 T16", "477 T16"),
        ("t49-held-repair", repair, "r9"),
    ] {
        let h = held_as(tag, STATE, name, "");
        hold(&h, held);
        let _ = swept(&h);
        assert_eq!(moves_named(&h.common, DISPATCHED).len(), 1, "{name}");
        let w = woke(&h.common);
        assert_eq!(w.len(), 1, "{w:?}");
        let said = format!("{held} is held (make pool-hold: waits for the GM)");
        assert!(
            w[0].contains(&said) && w[0].contains("its tree stays held"),
            "{}",
            w[0]
        );
        // its tree its task's still, its report where it was, and the hold standing
        assert!(!l7r_base::builder_pool::read(&h.common)[0].free());
        assert!(h.report.is_file());
        assert_eq!(pool_hold::read(&h.common).len(), 1);
    }
    // a repair is held by its id alone, never by its task's name
    let h = held_as("t49-held-other", STATE, repair, "");
    hold(&h, "477 T16");
    let _ = swept(&h);
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), 2);
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_tree_freed_or_a_task_held_under_the_briefing_lock_is_not_resumed() {
    // what the command holding the lock did meanwhile, and what the end then says
    type Did = fn(&Held);
    let cases: [(&str, Did, &str); 2] = [
        (
            "t49-freed",
            |h| pool(&h.common, &h.tree, &[]),
            "is no longer its task's",
        ),
        (
            "t49-late-hold",
            |h| hold(h, "477 T16"),
            "477 T16 is held (make pool-hold",
        ),
    ];
    for (tag, did, why) in cases {
        let h = held(tag, STATE);
        let lock = briefing(&h.common, "477 T16", 4343);
        std::thread::scope(|s| {
            let sweep = s.spawn(|| swept(&h));
            std::thread::sleep(std::time::Duration::from_millis(1500));
            did(&h);
            drop(lock);
            let _ = sweep.join().unwrap();
        });
        assert_eq!(moves_named(&h.common, DISPATCHED).len(), 1, "{tag}");
        let w = woke(&h.common);
        assert!(w.len() == 1 && w[0].contains(why), "{w:?}");
        assert!(h.report.is_file());
    }
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_resume_that_cannot_take_the_briefing_lock_starts_no_builder() {
    let h = held("t49-locked", STATE);
    let _lock = briefing(&h.common, "477 T16", 4343);
    let _ = swept(&h);
    assert_eq!(moves_named(&h.common, DISPATCHED).len(), 1);
    let w = woke(&h.common);
    assert!(
        w.len() == 1 && w[0].contains("another command holds its briefing lock"),
        "{w:?}"
    );
}
