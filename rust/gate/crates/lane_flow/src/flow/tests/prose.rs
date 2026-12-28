// A passage of prose changed by a builder's work and on `staging` both.

use l7r_gate_core::ci::fixtures::{git, put};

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
