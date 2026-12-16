// A revert that would touch a file its change never changed (464 T77, `foreign`): each such file named
// against the stacked revert that brings it (477 T20), a renamed file by both its paths (476 T14); split from `tests.rs` at the
// 1,000-line bar.

use l7r_gate_core::ci::fixtures::git;
use l7r_shared::builder_queue::repairs::staged::WHY_ON_TOP as ON_TOP;

use super::super::{eject, Ejected};
use super::{events, units, World, NOW};

#[test]
fn a_revert_that_would_touch_a_file_its_change_never_changed_is_refused() {
    // 464 T77, lane-25's b0bee691b2: the revert of T37 met later hand-ins, reverted them with it and reverted 90 files of their work;
    // a later hand-in touching the change's file AND one of its own is never reverted with it - the revert cannot be made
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
    // 477 T587: no revert at all - an integrate repair that fixes the red on top of staging, its units the red's
    assert_eq!(w.repairs()[0]["why"], ON_TOP);
    assert_eq!(units(&w, 0), ["rust/c.rs test"]);
    let attempt = w.repairs()[0]["attempt"].as_str().unwrap().to_owned();
    assert!(
        attempt.contains("nothing reverted: fix the red on top of"),
        "{attempt}"
    );
    // staging unmoved, the later hand-in's file standing
    assert_eq!(w.staging(), tip);
    assert!(w.at(&w.staging(), "rust/tool-source.sh").is_some());
    assert_eq!(events(&w), ["eject"]);
    // the eject line ejected nothing, as a revert that cannot be made's
    assert_eq!(w.log()[0]["why"], "revert");
    assert!(git(&w.tree, &["status", "--porcelain"]).is_empty());
    assert_eq!(git(&w.tree, &["rev-parse", "HEAD"]), tip);
}

#[test]
fn a_stacked_revert_s_files_are_named_against_it_and_the_entry_holds_only_what_the_repair_tree_leaves_unmerged(
) {
    // 477 T20, lane-251's r295: the revert of 476 T56 (2575b63175) stopped on its two files, T98's (11627cd556) revert was stacked
    // for one of them, and T98's five other files were worded as files "the revert of 2575b63175 would touch" and listed in the
    // repair's brief as in conflict, while its tree, holding T56's revert alone, had one path unmerged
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
    // the foreign file named against the stacked revert that brings it, and the stop it was stacked for
    let s = format!("docs/guards.md (the revert of {} - stacked where a revert stopped on tests/t.sh - would touch it, a file {} never changed - an eject reverts only its change's own files)", &l[..10], &c[..10]);
    let stops = vec![s.clone()];
    let repair = "r1".to_owned();
    assert_eq!(got, Ok(Ejected::Cannot { repair, stops }));
    // 477 T587: the repair fixes the red on top, nothing reverted - its units the red's, never the revert's unmerged paths
    assert_eq!(w.repairs()[0]["why"], ON_TOP);
    assert_eq!(units(&w, 0), ["rust/c.rs test"]);
    assert_eq!(w.staging(), tip);
    // the attempt keeps the words
    let attempt = w.repairs()[0]["attempt"].as_str().unwrap().to_owned();
    assert!(attempt.contains(&s), "{attempt}");
}

#[test]
fn a_file_a_stacked_hand_in_renamed_is_named_against_that_hand_in_by_both_its_paths() {
    // 476 T14, repair r298: `touched` read a later hand-in with rename detection, so a file it renamed was listed by its new path
    // alone and the old path, which its stacked revert brings back, was named against the failing change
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
    // git's own diff reads the move as a rename, its old path left out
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
