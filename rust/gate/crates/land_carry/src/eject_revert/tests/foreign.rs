// A revert that would touch a file its change never changed (`foreign`). Each such file is named against the stacked revert that brings
// it, a renamed file by both its paths.

use karo_gate_core::ci::fixtures::git;
use karo_lane::repair_type::WHY_ON_TOP as ON_TOP;

use super::super::{eject, Ejected};
use super::{events, units, World, NOW};

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.fixed_on_top_instead.
#[test]
fn a_revert_that_would_touch_a_file_its_change_never_changed_is_refused() {
    // A later hand-in that touches the change's file and also one of its own is never reverted with it, since that would take its own
    // work out too. The revert cannot be made.
    let w = World::new("eject-own-files", &[("rust/c.rs", "fn c() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() { 1 }\n")]);
    let l = w.on_staging(
        "451 T3: l",
        &[
            ("rust/c.rs", "fn c() { 2 }\n"),
            ("rust/tool-source.sh", "echo tools\n"),
        ],
    );
    let tip = w.staging();
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let stops = vec![format!("rust/tool-source.sh (the revert of {} - stacked where a revert stopped on rust/c.rs - would touch it, a file {} never changed - an eject reverts only its change's own files)", &l[..10], &c[..10])];
    let repair = "r1".to_owned();
    assert_eq!(got, Ok(Ejected::Cannot { repair, stops }));
    // nothing is reverted: an integrate repair fixes the red on top of staging, with the red's units
    assert_eq!(w.repairs()[0]["why"], ON_TOP);
    assert_eq!(units(&w, 0), ["rust/c.rs test"]);
    let attempt = w.repairs()[0]["attempt"].as_str().unwrap().to_owned();
    assert!(
        attempt.contains("nothing reverted: fix the red on top of"),
        "{attempt}"
    );
    // staging is unmoved, and the later hand-in's file stands
    assert_eq!(w.staging(), tip);
    assert!(w.at(&w.staging(), "rust/tool-source.sh").is_some());
    assert_eq!(events(&w), ["eject"]);
    // the eject line ejected nothing, as that of a revert that cannot be made
    assert_eq!(w.log()[0]["why"], "revert");
    assert_eq!(w.log()[0]["on_top"], true);
    assert!(git(&w.tree, &["status", "--porcelain"]).is_empty());
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), tip);
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.fixed_on_top_instead.
#[test]
fn a_stacked_revert_s_files_are_named_against_it_and_the_entry_holds_only_what_the_repair_tree_leaves_unmerged(
) {
    // The revert of the change stops on its two files, and a later hand-in's revert is stacked for one of them. This test catches a
    // message that blames the change's own revert for the later hand-in's files, which the repair's brief would then list as in
    // conflict.
    let w = World::new(
        "eject-stacked-names",
        &[("scripts/s.sh", "s\n"), ("tests/t.sh", "t\n")],
    );
    let c = w.on_staging(
        "451 T2: c",
        &[("scripts/s.sh", "s 1\n"), ("tests/t.sh", "t 1\n")],
    );
    let l = w.on_staging(
        "451 T3: l",
        &[("tests/t.sh", "t 2\n"), ("docs/guards.md", "g\n")],
    );
    let tip = w.staging();
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    // the foreign file is named against the stacked revert that brings it, with the stop that one was stacked for
    let s = format!("docs/guards.md (the revert of {} - stacked where a revert stopped on tests/t.sh - would touch it, a file {} never changed - an eject reverts only its change's own files)", &l[..10], &c[..10]);
    let stops = vec![s.clone()];
    let repair = "r1".to_owned();
    assert_eq!(got, Ok(Ejected::Cannot { repair, stops }));
    // the repair fixes the red on top with nothing reverted, so its units are the red's and never the paths the revert left unmerged
    assert_eq!(w.repairs()[0]["why"], ON_TOP);
    assert_eq!(units(&w, 0), ["rust/c.rs test"]);
    assert_eq!(w.staging(), tip);
    // the attempt gives the same words
    let attempt = w.repairs()[0]["attempt"].as_str().unwrap().to_owned();
    assert!(attempt.contains(&s), "{attempt}");
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.fixed_on_top_instead.
#[test]
fn a_file_a_stacked_hand_in_renamed_is_named_against_that_hand_in_by_both_its_paths() {
    // Read with rename detection, a file that a later hand-in renamed would be listed by its new path alone, and the old path, which
    // its stacked revert brings back, would be laid to the failing change
    let doc = "a page long enough that git reads its move as a rename\n".repeat(8);
    let w = World::new(
        "eject-renamed",
        &[("tests/t.sh", "t\n"), ("docs/a.md", doc.as_str())],
    );
    let c = w.on_staging("451 T2: c", &[("tests/t.sh", "t 1\n")]);
    let l = w.on_staging(
        "451 T3: l",
        &[
            ("tests/t.sh", "t 2\n"),
            ("docs/a.md", ""),
            ("docs/b.md", doc.as_str()),
        ],
    );
    // git's own diff reads the move as a rename and leaves the old path out
    let moved = git(&w.tree, &["diff", "--name-only", &format!("{l}^1"), &l]);
    assert!(!moved.contains("docs/a.md"), "{moved}");
    let got = eject(&w.tree, NOW, &w.ejection(&c));
    let named = |p: &str| {
        format!("{p} (the revert of {} - stacked where a revert stopped on tests/t.sh - would touch it, a file {} never changed - an eject reverts only its change's own files)", &l[..10], &c[..10])
    };
    let stops = vec![named("docs/a.md"), named("docs/b.md")];
    let repair = "r1".to_owned();
    assert_eq!(got, Ok(Ejected::Cannot { repair, stops }));
}

// Asserts RED_CHANGE_TAKEN_OFF_STAGING.fixed_on_top_instead.
#[test]
fn a_held_change_whose_revert_reaches_too_far_is_a_pin_still_and_its_line_says_nothing_was_reverted(
) {
    // This test catches a held change's `eject` line that reads as an ejection made, and one whose `why` the tripwire no longer counts.
    let w = World::new("eject-own-files-held", &[("rust/c.rs", "fn c() {}\n")]);
    let c = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() { 1 }\n")]);
    w.on_staging(
        "451 T3: l",
        &[("rust/c.rs", "fn c() { 2 }\n"), ("rust/tool.sh", "echo\n")],
    );
    let tip = w.staging();
    let mut e = w.ejection(&c);
    e.hold = Some("ask:lane-451-T2".to_owned());
    let got = eject(&w.tree, NOW, &e).unwrap();
    assert!(
        matches!(&got, Ejected::Held { revert, .. } if revert.is_empty()),
        "{got:?}"
    );
    assert_eq!(w.staging(), tip);
    let line = &w.log()[0];
    assert_eq!(line["on_top"], true);
    assert_eq!(line["why"], "red");
}
