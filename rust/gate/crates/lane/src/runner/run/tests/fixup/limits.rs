//! THE FIX-UP'S THREE LANE-SIDE LIMITS (feature 461 T156; T120's handoff items 5, 12, 13): a red only in the fix-up's own files drops
//! the fix-up and runs the set again by the rules before it, no change ejected for its fault; a carry of the fix-up refused on the
//! lane's own tree stops the runner with the batch open, the fix-up kept; and the long wait's line says what the batch's ref holds
//! where it is not the one commit the lane takes.

use super::*;

/// The landing red in `a.txt` while the tree holds it and no `fixed.txt`, and - where the common directory holds `own` - red in
/// `fixed.txt`, the file the fix-up adds, while the tree holds that.
const OWN: &str = "land:\n\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f a.txt ] && [ ! -f fixed.txt ]; then echo 'a.txt - lines no test reaches: 3'; exit 1; fi; if [ -f \"$$c/own\" ] && [ -f fixed.txt ]; then echo 'fixed.txt - lines no test reaches: 1'; exit 1; fi\n";

fn own_world(tag: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    put(&w.clone, "Makefile", &makefile.replace("land:\n", OWN));
    git(&w.clone, &["commit", "-qam", "the own red's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w
}

/// Item 1: the fix-up's gate red only in the file it added - no change holds it. The fix-up is dropped (`fixed`, `code` 1, its `own`
/// units), the set runs again without it, and the red that asked it is read by the rules before it: its change ejected, the other
/// landed. Before T156 the red was placed on no change and halved, the fix-up riding every half, so both changes were ejected.
#[test]
fn a_red_only_in_the_fix_up_s_own_files_drops_it_and_the_set_runs_again_by_the_rules_before_it() {
    let w = own_world("lane-fixup-own");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let two = w.hand_in("461", "T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "fixup").len(), 1);
    std::fs::write(w.common.join("own"), "").unwrap();
    let fixed = fix(&w, "lane-1", "fixed.txt");
    assert_eq!(step(&l), Ok(true));
    let lines = of(&w, "fixed");
    assert_eq!(lines[0]["code"], 0);
    assert_eq!(
        (&lines[1]["commit"], &lines[1]["code"], &lines[1]["own"]),
        (&json!(fixed), &json!(1), &json!(["fixed.txt cover-run"]))
    );
    let ejected: Vec<Value> = of(&w, "eject")
        .iter()
        .map(|x| x["change"].clone())
        .collect();
    assert_eq!(ejected, [json!(one)]);
    assert_eq!(of(&w, "landed")[0]["landed"], json!([two]));
    assert_eq!(w.origin_holds("b.txt"), "b");
    assert_eq!(Fix::read(&l, "lane-1").commit, None);
}

/// Item 2: a carry of the fix-up refused on the lane's own tree names no change and is no fault of the fix-up's: the runner stops
/// with the batch open and the fix-up kept, as a change's carry so refused stops it; the next start lands the batch whole on it.
/// Before T156 the fix-up was dropped and its one change ejected for the gap it closed.
#[test]
fn a_fix_up_carry_refused_on_the_lane_s_own_tree_stops_the_runner_and_keeps_the_fix_up() {
    let w = gapped("lane-fixup-refused", "a.txt - lines no test reaches: 3\n");
    let one = w.hand_in("461", "T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let fixed = fix(&w, "lane-1", "fixed.txt");
    let refused = w.common.join(format!("carry-refused-{fixed}"));
    std::fs::write(&refused, "").unwrap();
    let stopped = step(&l).unwrap_err();
    assert!(
        stopped.contains("the carry of its fix-up") && stopped.contains("on the lane's own tree"),
        "{stopped}"
    );
    let last = w.lane().pop().unwrap();
    assert_eq!(
        (&last["event"], &last["conflict"], &last["fixup"]),
        (&json!("carry"), &json!([]), &json!(fixed))
    );
    assert_ne!(last["code"], 0);
    assert!(of(&w, "fixed").is_empty());
    assert!(of(&w, "eject").is_empty());
    assert_eq!(Fix::read(&l, "lane-1").commit, Some(fixed));
    let b = open(&w);
    std::fs::remove_file(&refused).unwrap();
    resume(&l, &b, &b.changes).unwrap();
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
}

/// Item 3: the long wait's line reads the ref - nothing on it yet, two commits, a commit not on the base, or a merge whose first
/// parent is not the base - and says why what it holds is not taken.
#[test]
fn the_long_wait_s_line_says_what_the_ref_holds_and_why_it_is_not_taken() {
    let w = gapped("lane-fixup-ref", "a.txt - lines no test reaches: 3\n");
    w.hand_in("461", "T01", "a.txt", "a\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let name = "refs/l7r/batch/lane-1";
    let base = git(&w.clone, &["rev-parse", name]);
    let b = open(&w);
    let said = |b: &Batch| crate::wake::awaiting_line(&w.common, b, 12000.0, "r1");
    let head = "lane: batch lane-1 has awaited its fix-up builder's commit for 200 minutes (repair r1, kind fixup): ";
    let tail = " Nothing joins the batch, and no later hand-in lands, until that commit arrives";
    assert_eq!(
        said(&b),
        format!("{head}none on {name} yet - is its builder briefed and alive?{tail}")
    );
    // two commits on the base
    let first = fix(&w, "lane-1", "one.txt");
    let text = said(&b);
    assert!(
        text.contains(&format!(
            "{name} holds {}, ONE commit on the batch as carried: taken at the runner's next step",
            &first[..10]
        )),
        "{text}"
    );
    let second = fix(&w, "lane-1", "two.txt");
    let short = |s: &str| s[..10].to_owned();
    assert_eq!(
        said(&b),
        format!("{head}{name} holds {}, not taken: 2 commits on the batch as carried ({}), where the lane takes ONE whose parent is that commit - make it one commit on {} and move the ref there.{tail}", short(&second), short(&base), short(&base))
    );
    assert_eq!(step(&l), Ok(false));
    // a commit not on the base (a rebased one)
    let main = git(&w.clone, &["rev-parse", "origin/main"]);
    git(&w.clone, &["update-ref", name, &main]);
    let rebased = fix(&w, "lane-1", "rebased.txt");
    let text = said(&b);
    assert!(
        text.contains(&format!(
            "{name} holds {}, not taken: a commit not built on the batch as carried ({})",
            short(&rebased),
            short(&base)
        )),
        "{text}"
    );
    // a merge whose first parent is not the base
    let tree = w.dir.path().join("merge-lane-1");
    let at = tree.to_string_lossy().into_owned();
    git(
        &w.clone,
        &["worktree", "add", "-q", "--detach", &at, &first],
    );
    git(
        &tree,
        &["merge", "-q", "--no-ff", "-m", "a merge", &rebased],
    );
    let merge = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", name, &merge]);
    let text = said(&b);
    assert!(
        text.contains(&format!("{name} holds {}, not taken: a merge whose first parent is not the batch as carried ({})", short(&merge), short(&base))),
        "{text}"
    );
    // the ref gone
    git(&w.clone, &["update-ref", "-d", name]);
    assert!(said(&b).contains(&format!("no ref {name}")), "{}", said(&b));
}
