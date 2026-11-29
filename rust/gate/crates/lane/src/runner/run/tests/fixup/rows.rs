//! A FIRST-PASS ROW OVER THE FIX-UP'S OWN DELTA IS THE FIX-UP'S (feature 461 T168, with T156 item 1): a fix-up that edits engine code
//! can leave the batch's landing a first-pass row - an owed claim `path::qualname#label`, a review-gate declaration - naming a file
//! its commit holds. Such a row drops the fix-up (a `fixed` line, `code` 1, the row among its `own` units) and the set runs again by
//! the rules before it: no change is ejected for the fix-up's fault, whether a change of the batch holds the file too (before T168,
//! routed to that change as its refusal) or none does (before T168, the runner stopped, the batch open). A row naming only a
//! change's own files is that change's refusal, as before.

use super::*;

/// The landing red in a gap of `a.txt` while the tree holds it and no `fixed.txt`; once the tree holds `fixed.txt`, refused by the
/// first pass with the common directory's `row` file's text as its one row, where the common directory holds one.
const ROWED: &str = "land:\n\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f a.txt ] && [ ! -f fixed.txt ]; then echo 'a.txt - lines no test reaches: 3'; exit 1; fi; if [ -f fixed.txt ] && [ -f \"$$c/row\" ]; then echo 'land: refused before anything ran - nothing landed, nothing ticked. Every refusal:'; printf '  '; cat \"$$c/row\"; exit 1; fi\n";

fn rowed(tag: &str, row: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    put(&w.clone, "Makefile", &makefile.replace("land:\n", ROWED));
    git(&w.clone, &["commit", "-qam", "the row's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    std::fs::write(w.common.join("row"), format!("{row}\n")).unwrap();
    w
}

/// A fix-up builder's one commit on top of batch `id` as carried, writing each of `files`, kept at the batch's ref.
fn fix_files(w: &World, id: &str, files: &[&str]) -> String {
    let name = format!("{}{id}", fixup::REF);
    let tree = w.dir.path().join(format!("fix-{id}-rows"));
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, &name]);
    for file in files {
        put(&tree, file, "fixed\n");
    }
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "the fix-up"]);
    let sha = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", &name, &sha]);
    sha
}

/// T01 (`a.txt`, the gap) and T02 (`b.txt`) handed in, the batch red in the gap, its fix-up asked; then the fix-up's commit writing
/// `files` taken as the next attempt. The world, the lane, and the two changes.
fn fixed_with(tag: &str, row: &str, files: &[&str]) -> (World, String, String, String) {
    let w = rowed(tag, row);
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("461", "T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "fixup").len(), 1);
    let fixed = fix_files(&w, "lane-1", files);
    let _ = step(&l);
    (w, one, two, fixed)
}

fn ejected(w: &World) -> Vec<(Value, Value)> {
    let each = |x: &Value| (x["change"].clone(), x["why"].clone());
    of(w, "eject").iter().map(each).collect()
}

/// The claims row names `b.txt`, which T02 holds and the fix-up edited: the fix-up's, so it is dropped and the set runs again by
/// the rules before it - the gap's change ejected `red`, T02 landed. Before T168 the row was routed to T02, ejected `refusal` for
/// the fix-up's fault.
#[test]
fn a_row_naming_a_file_the_fix_up_and_a_change_both_hold_drops_the_fix_up_and_ejects_no_change_for_it(
) {
    let row = "claims-gate.sh: a claim owed (b.txt::reach#the-reach): make claims-owed";
    let (w, one, two, fixed) = fixed_with("lane-fixup-row-both", row, &["fixed.txt", "b.txt"]);
    let lines = of(&w, "fixed");
    let own = format!("first-pass {row}");
    assert_eq!(
        (&lines[1]["commit"], &lines[1]["code"], &lines[1]["own"]),
        (&json!(fixed), &json!(1), &json!([own]))
    );
    assert_eq!(ejected(&w), [(json!(one), json!("red"))]);
    assert_eq!(of(&w, "landed")[0]["landed"], json!([two]));
    assert_eq!(w.origin_holds("b.txt"), "b");
}

/// The row names `fixed.txt` alone, a file only the fix-up holds: dropped the same way, where before T168 the row named no change
/// and the runner stopped with the batch open.
#[test]
fn a_row_naming_only_the_fix_up_s_files_drops_it_and_the_runner_goes_on() {
    let row = "review-gate.sh: drawing or placement code moved (fixed.txt) and no declaration answers this delta";
    let (w, one, two, fixed) = fixed_with("lane-fixup-row-own", row, &["fixed.txt"]);
    let lines = of(&w, "fixed");
    assert_eq!(
        (&lines[1]["commit"], &lines[1]["code"]),
        (&json!(fixed), &json!(1))
    );
    assert_eq!(ejected(&w), [(json!(one), json!("red"))]);
    assert_eq!(of(&w, "landed")[0]["landed"], json!([two]));
}

/// A row naming only a change's own file, none the fix-up holds, is that change's refusal as before: the fix-up kept.
#[test]
fn a_row_naming_only_a_change_s_file_is_its_refusal_and_keeps_the_fix_up() {
    let row = "claims-gate.sh: a claim owed (b.txt::reach#the-reach): make claims-owed";
    let (w, _one, two, fixed) = fixed_with("lane-fixup-row-change", row, &["fixed.txt"]);
    assert_eq!(ejected(&w)[0], (json!(two), json!("refusal")));
    assert!(of(&w, "fixed").iter().all(|x| x["code"] == 0));
    assert_eq!(of(&w, "fixed")[0]["commit"], json!(fixed));
}
