// An ident's generated `refs.json` at the verified end (497 T24): the list the pick merged with no conflict, or the one its
// generator writes, is held though its text is HEAD's own; a list the pick lost is refused, named.

use std::path::{Path, PathBuf};

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::put;
use l7r_gate_process_checks::checks::process_idents::regenerate_refs;

use super::super::apply::{apply, verified, Applied};
use super::super::{missing, Form};
use super::{commit, git, trees};

const REFS: &str = "docs/process/HELD_RULE/refs.json";

// A list of one rule a file, as `refs.json` lays its objects out.
fn list(files: &[&str]) -> String {
    let each: Vec<String> = files
        .iter()
        .map(|f| format!("    {{\n      \"file\": \"{f}\"\n    }}"))
        .collect();
    format!("{{\n  \"rules\": [\n{}\n  ]\n}}\n", each.join(",\n"))
}

// The base holding the list `was`, the builder's commit leaving it `theirs`, the base then `ours`: the tree and the commit.
fn sides(tag: &str, [was, theirs, ours]: [&str; 3]) -> (TempDir, PathBuf, String) {
    let (dir, root, builder) = trees(tag);
    commit(&root, "the list", &[(REFS, was)]);
    let tip = git(&root, &["rev-parse", "HEAD"]);
    git(&builder, &["merge", "-q", "--ff-only", &tip]);
    commit(&builder, "T24: code", &[(REFS, theirs)]);
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    if ours != was {
        commit(&root, "the base's own list", &[(REFS, ours)]);
    }
    (dir, root, sha)
}

fn text(root: &Path) -> String {
    std::fs::read_to_string(root.join(REFS)).unwrap()
}

fn lost() -> Result<usize, Vec<String>> {
    Err(vec![format!(
        "the working tree does not hold the applied commit's {REFS}"
    )])
}

// 494 T84's closing half (ffdaeede74, 2026-12-19): both sides took the `specs/` entries out of the list and the base's other lines
// had moved on, so the pick merged it to HEAD's own text, which is not the commit's.
#[test]
fn a_list_both_sides_took_the_same_entries_out_of_is_held_though_the_base_s_moved_on() {
    let was = list(&["a.rs", "b.rs", "c.rs", "d.rs", "specs/1.md", "specs/2.md"]);
    let theirs = list(&["a.rs", "b.rs", "c.rs", "d.rs"]);
    let ours = list(&["0.rs", "00.rs", "000.rs", "a.rs", "b.rs", "c.rs", "d.rs"]);
    let (_dir, root, sha) = sides("generated-same-removal", [&was, &theirs, &ours]);
    let applied = apply(&root, &sha, false);
    assert_eq!(
        applied,
        Ok(Applied::Verified {
            files: 1,
            resolved: Vec::new()
        })
    );
    assert_eq!(text(&root), ours);
    // the carry's own form, its pick committed empty or skipped, reads HEAD
    let head = git(&root, &["rev-parse", "HEAD"]);
    let held = missing(&root, &sha, &head, &[], Form::Commit);
    assert_eq!(held, Ok((1, Vec::new())));
}

// The commit's line dropped from the tree after the pick: the merge would hold it, and no generator writes the list without it.
#[test]
fn a_list_the_pick_lost_is_refused_and_named() {
    let (was, theirs) = (list(&["a.rs"]), list(&["a.rs", "b.rs"]));
    let (_dir, root, sha) = sides("generated-lost", [&was, &theirs, &was]);
    assert!(matches!(
        apply(&root, &sha, false),
        Ok(Applied::Verified { .. })
    ));
    git(&root, &["checkout", "-q", "HEAD", "--", REFS]);
    assert_eq!(verified(&root, &sha, &[]), Ok(lost()));
    // both sides changed the one line and the tree holds the base's: no clean merge, so refused too
    let ours = list(&["a.rs", "z.rs"]);
    let (_dir, root, sha) = sides("generated-lost-conflict", [&was, &theirs, &ours]);
    assert_eq!(verified(&root, &sha, &[]), Ok(lost()));
}

// `make process-refs` run over the applied work writes the list back to HEAD's own text, the commit's having been out of date: held
// as written again, and refused once it is no longer what the generator writes.
#[test]
fn a_list_written_again_by_its_generator_is_held_and_a_stale_one_is_not() {
    let (_dir, root, builder) = trees("generated-again");
    let own = [
        ("docs/process/HELD_RULE/CLAUDE.md", "the summary\n"),
        ("docs/process/HELD_RULE/why.md", "Why.\n"),
        ("docs/named.md", "under HELD_RULE\n"),
    ];
    commit(&root, "the ident", &own);
    regenerate_refs(&root, &["HELD_RULE"]).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "its refs"]);
    let tip = git(&root, &["rev-parse", "HEAD"]);
    git(&builder, &["merge", "-q", "--ff-only", &tip]);
    let stale = text(&root).replace("named.md", "stale.md");
    commit(&builder, "T24: code", &[(REFS, &stale)]);
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    assert!(matches!(
        apply(&root, &sha, false),
        Ok(Applied::Verified { .. })
    ));
    let written = regenerate_refs(&root, &["HELD_RULE"]).unwrap();
    assert_eq!(written, [REFS]);
    assert_eq!(verified(&root, &sha, &[]), Ok(Ok(1)));
    // another file names the ident now: HEAD's list is no longer the generator's, and the read wrote nothing
    put(&root, "docs/other.md", "and HELD_RULE\n");
    git(&root, &["add", "docs/other.md"]);
    let before = text(&root);
    assert_eq!(verified(&root, &sha, &[]), Ok(lost()));
    assert_eq!(text(&root), before);
}
