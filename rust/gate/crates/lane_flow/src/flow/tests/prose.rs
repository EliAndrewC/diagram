// A passage of prose changed by a builder's work and on `staging` both.

use karo_gate_core::ci::fixtures::{git, put};

use super::hand_in::filed;
use super::{handed, World, DEVELOP, STAGING};

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
// The three texts of 481 T13's hand-in, which went on with no stop and lost the task's edit. It now stops, `staging` where it stood, and what
// the builder makes of the two texts is what `develop` holds once promoted.
#[test]
fn a_hand_in_whose_prose_staging_changed_too_stops_until_its_builder_joins_the_two() {
    let w = World::new("flow-hand-in-prose");
    let page = "docs/notes.md";
    let tip = filed(&w, &[(page, "The guards, parts 06 to 08.\n")]);
    git(&w.tree, &["checkout", "-q", "--detach", &tip]);
    put(&w.tree, page, "The guards, parts 06 and 08.\n");
    let other = filed(&w, &[(page, "The guards, parts 07 and 08.\n")]);
    let said = w.hand_in();
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    let why = "docs/notes.md (both sides changed the passage at `The guards, parts 06 to 08.`)";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    assert_eq!(w.tip(STAGING).trim(), other);
    put(&w.tree, page, "The guards, part 08.\n");
    git(&w.tree, &["add", "--", page]);
    handed(&w.hand_in());
    assert!(w.promote());
    for tip in [w.tip(STAGING), w.tip(DEVELOP)] {
        let held = git(&w.root, &["show", &format!("{tip}:{page}")]);
        assert_eq!(held.trim_end(), "The guards, part 08.");
    }
}

// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
// `staging` rolled a decision's history over and took an entry in while a builder's work wrote its own at the end: one passage both changed,
// to git, which stopped 12 hand-ins in three days (S1280). It lands with no stop, each entry in one place.
#[test]
fn a_hand_in_whose_decision_s_history_rolled_over_meanwhile_lands_with_no_stop() {
    let w = World::new("flow-hand-in-rolled");
    let (history, part) = (
        "docs/process/HELD_RULE/history.md",
        "docs/process/HELD_RULE/history/01.md",
    );
    let file = |tasks: &[u32]| {
        let all = tasks
            .iter()
            .map(|t| format!("## Entry (S{t})\n\n- S{t}.\n"));
        all.collect::<Vec<_>>().join("\n")
    };
    let tip = filed(&w, &[(history, &file(&[1, 2]))]);
    git(&w.tree, &["checkout", "-q", "--detach", &tip]);
    put(&w.tree, history, &file(&[1, 2, 4]));
    filed(&w, &[(history, &file(&[2, 3])), (part, &file(&[1]))]);
    handed(&w.hand_in());
    assert!(w.promote());
    for tip in [w.tip(STAGING), w.tip(DEVELOP)] {
        for (path, tasks) in [(history, &[2, 3, 4][..]), (part, &[1])] {
            let held = git(&w.root, &["show", &format!("{tip}:{path}")]);
            assert_eq!(held.trim_end(), file(tasks).trim_end(), "{path}");
        }
    }
}
