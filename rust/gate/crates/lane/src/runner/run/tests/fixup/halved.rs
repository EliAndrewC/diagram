//! THE FIX-UP BESIDE A RED OF ANOTHER KIND (feature 461 T165, cases (b) to (e); (a) is `fixup.rs`'s mixed red): a change red only in
//! one-pass reds the record places on it is never ejected by a halving or for another change's red, and its reds reach the batch's
//! ONE fix-up once the other kind's red is ejected or bisected. Before T165 each of these batches was halved over every change and
//! the change red only in its gap ejected. Each Phase file ends its line, so a later run's line is read as its own.

use super::*;

/// The landing red, while the tree holds no `fixed.txt`, in each line of the common directory's `gap` file whose file the tree
/// holds: printed first, so a task's Phase line is written beside it, and the landing ended before its own `red` check.
const EACH: &str = "land:\n\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ ! -f fixed.txt ]; then while IFS= read -r x; do if [ -f \"$${x%% - *}\" ]; then echo \"$$x\"; fi; done < \"$$c/gap\"; fi\n";
const EACH_ENDS: &str = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/gap\" ] && [ ! -f fixed.txt ]; then while IFS= read -r x; do if [ -f \"$${x%% - *}\" ]; then exit 1; fi; done < \"$$c/gap\"; fi\n";

/// A world whose landing is red in each line of `gap` whose file the set carries.
fn each(tag: &str, gap: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let makefile = makefile.replace("land:\n", EACH);
    let ended = format!("{EACH_ENDS}{RED_CHECK}");
    put(&w.clone, "Makefile", &makefile.replace(RED_CHECK, &ended));
    git(&w.clone, &["commit", "-qam", "the per-file gap's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    std::fs::write(w.common.join("gap"), gap).unwrap();
    w
}

fn ejected(w: &World) -> Vec<(Value, Value)> {
    let each = |x: &Value| (x["change"].clone(), x["why"].clone());
    of(w, "eject").iter().map(each).collect()
}

/// The one fix-up asked, and the changes it was asked over.
fn asked_over(w: &World) -> Value {
    let asked = of(w, "fixup");
    assert_eq!(asked.len(), 1, "{:?}", w.events());
    asked[0]["carried"].clone()
}

const A_GAP: &str = "a.txt - lines no test reaches: 3\n";

/// (b) A failing test in a crate no change holds (placed on no change) beside T01's gap: the bisection finds T02 and ejects it, and
/// T01, whose own run is red only in its gap, is held for the fix-up asked once the halving ends.
#[test]
fn a_red_on_no_change_beside_a_one_pass_red_ejects_the_change_found_and_holds_the_other_for_the_fix_up(
) {
    let w = each("lane-t165-b", A_GAP);
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("461", "T02", "b.txt", "b\n");
    std::fs::write(
        w.common.join("phase-T02"),
        format!("{}\n", PHASE.replace("lib/two", "lib/zzz")),
    )
    .unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "attribute")[0]["how"], "none");
    assert_eq!(ejected(&w), [(json!(two), json!("inferred"))]);
    assert_eq!(asked_over(&w), json!([one]));
    assert!(open(&w).open());
}

/// (c) A lint over `lib/two` names T02 and T03, a failing test over `lib/one` T01 alone: T01 is ejected at once, no halving, and the
/// rest's own run, red in the lint alone, asks the fix-up.
#[test]
fn a_one_pass_red_on_several_changes_beside_another_kind_s_red_on_one_ejects_that_one_directly() {
    let w = world("lane-t165-c");
    let one = w.hand_in("461", "T01", "lib/one/x.rs", "x\n");
    let two = w.hand_in("461", "T02", "lib/two/x.rs", "x\n");
    let three = w.hand_in("461", "T03", "lib/two/y.rs", "y\n");
    std::fs::write(
        w.common.join("phase-T01"),
        format!("{}\n", PHASE.replace("lib/two", "lib/one")),
    )
    .unwrap();
    let lint = PHASE.replace("\"test\"", "\"lint\"") + "\n";
    std::fs::write(w.common.join("phase-T02"), lint).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert!(of(&w, "attribute")
        .iter()
        .all(|x| x["how"] != "candidates" && x["how"] != "none"));
    assert_eq!(ejected(&w), [(json!(one), json!("red"))]);
    assert_eq!(asked_over(&w), json!([two, three]));
}

/// (d) Inside a halving, before the batch has used its fix-up: T02 is a candidate of the failing test over `lib/two` and red in its
/// own gap besides; its own run, red only in that gap, ejects nothing, and the gap reaches the fix-up once the halving ends.
#[test]
fn a_halving_ejects_no_change_red_only_in_its_own_one_pass_reds_and_hands_them_to_the_fix_up() {
    let w = each("lane-t165-d", "lib/two/y.rs - lines no test reaches: 1\n");
    let one = w.hand_in("461", "T01", "lib/two/x.rs", "x\n");
    let two = w.hand_in("461", "T02", "lib/two/y.rs", "y\n");
    std::fs::write(w.common.join("phase-T01"), format!("{PHASE}\n")).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "attribute")[0]["how"], "candidates");
    assert_eq!(ejected(&w), [(json!(one), json!("red"))]);
    assert_eq!(asked_over(&w), json!([two]));
}

/// (e) A batch red only in one-pass reds, one of them (a lint over a crate no change holds) placed on no change: only that red is
/// bisected - T02 ejected - and T01's placed gap reaches the fix-up.
#[test]
fn a_one_pass_red_on_no_change_is_bisected_alone_and_the_placed_ones_reach_the_fix_up() {
    let w = each("lane-t165-e", A_GAP);
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("461", "T02", "b.txt", "b\n");
    let lint = PHASE
        .replace("\"test\"", "\"lint\"")
        .replace("lib/two", "lib/zzz")
        + "\n";
    std::fs::write(w.common.join("phase-T02"), lint).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        w.lane()[2]["red"],
        json!(["lib/zzz lint", "a.txt cover-run"])
    );
    assert_eq!(ejected(&w), [(json!(two), json!("inferred"))]);
    assert_eq!(asked_over(&w), json!([one]));
}
