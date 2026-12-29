// A shelf tree that merged `staging` in itself, its conflict settled there, then filed after `staging` moved again: the replay stops on
// the commit that merge settled, and the tree's own merge is taken in its place (`file_staged/own_merge.rs`).

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::git;
use karo_queue::builder_queue::staging_start::DEVELOP;

use super::super::super::branches::STAGING;
use super::super::own_tree::file_own;
use super::own_tree::{commit_on, merged_on, shelf_tree};
use super::{World, UNSET};

const C: &str = "docs/c.md";
const SETTLED: &str = "the hand-in's line, and the session's\n";

// A shelf tree at its own merge of `staging`, which settled the two sides' `C` by hand to [`SETTLED`]: its place and that merge.
fn settled(w: &World) -> (PathBuf, String) {
    let shelf = shelf_tree(w);
    let own = commit_on(
        &shelf,
        "HEAD",
        &[(C, "the session's line\n")],
        "a session's commit",
    );
    let taken = w.hand_in(&[(C, "the hand-in's line\n")]);
    let merge = merged_on(&shelf, &own, &taken, &[(C, SETTLED)], "staging merged in");
    (shelf, merge)
}

// The filing of `pages` stopped on `C`, `staging` left at `tip` and the tree at `head`.
fn stops(w: &World, shelf: &Path, [tip, head]: [&str; 2]) {
    let said = file_own(shelf);
    assert_eq!(said.code, 1, "{}", said.stdout);
    let on = format!("the replay onto {STAGING} stops on {C}");
    assert!(said.stderr.contains(&on), "{}", said.stderr);
    assert_eq!(w.rev(STAGING), tip);
    assert_eq!(git(shelf, &["rev-parse", "HEAD"]), head);
}

// Catches the replay's stop on a commit the tree's own merge settled, which no merge made again gets past while `staging` moves.
// Asserts FILING_REPLAYED_NEVER_MERGED.own_merge_taken.
#[test]
fn a_conflict_the_tree_s_own_merge_settled_files_though_staging_moved_since() {
    let w = World::new("file-own-own-merge", UNSET);
    let (shelf, merge) = settled(&w);
    let tip = w.hand_in(&[("rust/later.rs", "fn l() {}\n")]);
    let said = file_own(&shelf);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let how = "the replay stops on what the shelf tree's own merge of staging settled";
    assert!(said.stdout.contains(how), "{}", said.stdout);
    // both sides' changes, `staging`'s own line kept first, and the tree on it
    let filed = w.rev(STAGING);
    assert_eq!(w.rev(&format!("{filed}^1")), tip);
    assert_eq!(w.rev(&format!("{filed}^2")), merge);
    let text = |p: &str| git(&w.root, &["show", &format!("{filed}:{p}")]) + "\n";
    assert_eq!(text(C), SETTLED);
    assert_eq!(text("rust/later.rs"), "fn l() {}\n");
    assert_eq!(git(&shelf, &["rev-parse", "HEAD"]), filed);
}

// Asserts FILING_REPLAYED_NEVER_MERGED.own_merge_taken.
#[test]
fn a_conflict_with_what_staging_took_after_the_merge_still_stops() {
    let w = World::new("file-own-own-merge-conflict", UNSET);
    let (shelf, merge) = settled(&w);
    let tip = w.hand_in(&[(C, "a later hand-in's line\n")]);
    stops(&w, &shelf, [&tip, &merge]);
}

// A tree that merged nothing of `staging`'s stops as before, though its end would merge clean: its second commit took the first back.
// Asserts FILING_REPLAYED_NEVER_MERGED.own_merge_taken.
#[test]
fn a_tree_that_never_merged_staging_stops_though_its_end_would_merge() {
    let w = World::new("file-own-no-merge", UNSET);
    let shelf = shelf_tree(&w);
    commit_on(
        &shelf,
        "HEAD",
        &[(C, "a session's line\n")],
        "a session's line",
    );
    git(&shelf, &["rm", "-q", C]);
    git(&shelf, &["commit", "-qm", "the line taken back"]);
    let head = git(&shelf, &["rev-parse", "HEAD"]);
    let tip = w.hand_in(&[(C, "the hand-in's line\n")]);
    stops(&w, &shelf, [&tip, &head]);
}

// A commit of `develop`'s that the tree holds and `staging` lacks is never brought by a shelf tree's filing.
// Asserts FILING_REPLAYED_NEVER_MERGED.own_merge_taken.
#[test]
fn a_tree_holding_a_commit_of_develop_s_that_staging_lacks_stops() {
    let w = World::new("file-own-own-merge-develop", UNSET);
    let (shelf, merge) = settled(&w);
    let theirs = commit_on(
        &w.tool,
        STAGING,
        &[("docs/develop.md", "develop's\n")],
        "develop's own",
    );
    git(&w.root, &["update-ref", DEVELOP, &theirs]);
    let head = merged_on(&shelf, &merge, &theirs, &[], "develop merged in");
    let tip = w.hand_in(&[("rust/later.rs", "fn l() {}\n")]);
    stops(&w, &shelf, [&tip, &head]);
}
