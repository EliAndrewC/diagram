// A filing whose line names an ident has the `refs.json` its own door regenerated committed beside it. Would catch the fast track
// reading the whole as not spec-only: the line would stay on `staging`, and `make builder-brief` would refuse a task `develop` lacks.
// `develop` takes a list written from its own tree. Would catch one left stale there, or `staging`'s copy laid, by which
// `check process-idents` refuses a landing of `develop`.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_process_checks::checks::process_idents::{refs_stand, regenerate_refs};

use super::super::super::file_staged::file;
use super::super::refs::merged;
use super::{filed, line, on, promote, tiers, Track, DEVELOP, STAGING, TASKS_MD};

const REFS: &str = "docs/process/HELD_RULE/refs.json";
const WHY: &str = "docs/process/HELD_RULE/why.md";
const SAID: &str = "specs/451-x/said.md";
const CITER: &str = "rust/x.rs";

// `files` committed on `at` (none of `gone` left) with the ident's list written from that tree, as a door writes it.
fn listed(root: &Path, at: &str, files: &[(&str, &str)], gone: &[&str]) -> String {
    git(root, &["checkout", "-q", "--detach", at]);
    for (rel, text) in files {
        put(root, rel, text);
    }
    for rel in gone {
        std::fs::remove_file(root.join(rel)).unwrap();
    }
    git(root, &["add", "-A"]);
    regenerate_refs(root, &["HELD_RULE"]).unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "with its list"]);
    git(root, &["rev-parse", "HEAD"])
}

// The ident, its why.md naming a spec file that is not there yet, on both branches; the commit.
fn ident(root: &Path) -> String {
    let why = format!("His words: {SAID}.\n");
    let files = [
        ("docs/process/HELD_RULE/CLAUDE.md", "the summary\n"),
        (WHY, why.as_str()),
    ];
    let at = listed(root, "HEAD", &files, &[]);
    for r in [STAGING, DEVELOP] {
        git(root, &["update-ref", r, &at]);
    }
    at
}

// The list `at` holds, asserted to be what its own tree writes.
fn stands(root: &Path, at: &str) -> String {
    git(root, &["checkout", "-q", "--detach", at]);
    assert!(refs_stand(root, "HELD_RULE"), "stale at {at}");
    git(root, &["show", &format!("{at}:{REFS}")])
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.record_laid_at_once.
#[test]
fn develop_s_list_is_written_from_its_own_tree_for_a_file_added_and_one_removed() {
    let (_d, root) = tiers("fast-track-refs-own");
    let start = ident(&root);
    // a hand-in on staging cites the ident, which develop lacks: staging's copy would name a file that is not on develop
    let cites = [(CITER, "// HELD_RULE\n")];
    let tip = listed(&root, &start, &cites, &[]);
    let to = listed(&root, &tip, &[(SAID, "his words\n")], &[]);
    git(&root, &["update-ref", STAGING, &to]);
    let track = filed(&root, &tip, &to).unwrap();
    assert!(matches!(track, Track::Moved { .. }), "{track:?}");
    let held = stands(&root, DEVELOP);
    assert!(held.contains(SAID) && !held.contains(CITER), "{held}");
    let held = stands(&root, STAGING);
    assert!(held.contains(SAID) && held.contains(CITER), "{held}");
    // the file taken away again
    let tip = git(&root, &["rev-parse", STAGING]);
    let to = listed(&root, &tip, &[], &[SAID]);
    git(&root, &["update-ref", STAGING, &to]);
    let track = filed(&root, &tip, &to).unwrap();
    assert!(matches!(track, Track::Moved { .. }), "{track:?}");
    assert_eq!(stands(&root, DEVELOP), stands(&root, &start));
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn a_promotion_over_a_filing_that_moved_develop_s_list_writes_the_merged_tree_s() {
    let (_d, root) = tiers("fast-track-refs-promote");
    let start = ident(&root);
    // the snapshot's hand-in names another file in why.md, there with it; the filing adds the one named already
    let both = format!("His words: {SAID}.\n\nAnd {CITER}.\n");
    let green = listed(&root, &start, &[(CITER, "fn x() {}\n"), (WHY, &both)], &[]);
    let f = listed(&root, &start, &[(SAID, "his words\n")], &[]);
    git(&root, &["update-ref", STAGING, &green]);
    git(&root, &["update-ref", DEVELOP, &f]);
    let to = promote(&root, &green, &start, &f).unwrap().unwrap();
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), to);
    let held = stands(&root, &to);
    assert!(held.contains(SAID) && held.contains(CITER), "{held}");
    assert_eq!(stands(&root, STAGING), held);
}

#[test]
fn a_list_whose_ident_one_side_took_away_goes_with_it() {
    let (_d, root) = tiers("fast-track-refs-gone");
    let start = ident(&root);
    git(&root, &["rm", "-rq", "docs/process/HELD_RULE"]);
    git(&root, &["commit", "-qm", "the ident gone"]);
    let gone = git(&root, &["rev-parse", "HEAD"]);
    let f = listed(&root, &start, &[(SAID, "his words\n")], &[]);
    let of = merged(&root, &gone, &f).unwrap().unwrap();
    let left = ["ls-tree", "-r", "--name-only", &of, "--", "docs/process"];
    assert_eq!(git(&root, &left), "");
    assert_eq!(git(&root, &["show", &format!("{of}:{SAID}")]), "his words");
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.record_laid_at_once.
#[test]
fn a_filing_whose_door_regenerated_an_ident_s_refs_goes_onto_develop_at_once() {
    let (_d, root) = tiers("fast-track-refs-door");
    put(&root, "docs/process/HELD_RULE/CLAUDE.md", "the summary\n");
    // its why.md names the spec file the filing adds, so the filing moves its `names`; the line naming the ident moves nothing
    let said_in = "specs/451-x/said.md";
    let why = format!("His words: {said_in}.\n");
    put(&root, "docs/process/HELD_RULE/why.md", &why);
    // its feature's spec is reviewed, so the filing does not hold its directory back
    let spec = "# Feature 451\n\n**Status**: Draft\n**Affects**: tooling\n\n## Review history\n\n- Round 1: spec-fidelity FAITHFUL.\n";
    put(&root, "specs/451-x/spec.md", spec);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the ident"]);
    for r in [STAGING, DEVELOP] {
        git(&root, &["update-ref", r, "HEAD"]);
    }
    let text = line("T10").replace("T10 filed", "T10 HELD_RULE fix round 1 of T9");
    put(&root, TASKS_MD, &text);
    put(&root, said_in, "his words\n");
    let said = file(&root, "451: T10 filed", &[said_in.to_owned()], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let out = &said.stdout;
    assert!(
        out.contains(&format!("{REFS} regenerated by make file-staged")),
        "{out}"
    );
    assert!(out.contains("put onto develop at once"), "{out}");
    let tasks = git(&root, &["show", &format!("{DEVELOP}:{TASKS_MD}")]);
    assert!(tasks.contains("T10 HELD_RULE fix round"), "{tasks}");
    // staging holds the refs the filing wrote, and develop those written from its own tree
    let on_staging = git(&root, &["show", &format!("{STAGING}:{REFS}")]);
    assert!(on_staging.contains(said_in), "{on_staging}");
    assert!(stands(&root, DEVELOP).contains(said_in));
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.record_laid_at_once.
#[test]
fn the_refs_left_on_staging_never_stop_the_lay_and_code_beside_them_still_waits() {
    let (_d, root) = tiers("fast-track-refs-left");
    let start = git(&root, &["rev-parse", STAGING]);
    let d = on(&root, &start, &[(REFS, "{\"at\": \"develop\"}\n")]);
    git(&root, &["update-ref", DEVELOP, &d]);
    // a hand-in on staging regenerated the ident's refs, and the filing regenerates them again: a conflict, were they laid
    let hand_in = [
        ("rust/x.rs", "fn x() {}\n"),
        (REFS, "{\"at\": \"hand-in\"}\n"),
    ];
    let tip = on(&root, &d, &hand_in);
    let filing = [
        (TASKS_MD, line("T10")),
        (REFS, "{\"at\": \"filing\"}\n".to_owned()),
    ];
    let filing = filing.each_ref().map(|(p, t)| (*p, t.as_str()));
    let to = on(&root, &tip, &filing);
    git(&root, &["update-ref", STAGING, &to]);
    let track = filed(&root, &tip, &to).unwrap();
    assert!(matches!(track, Track::Moved { .. }), "{track:?}");
    let at = |r: &str, p: &str| git(&root, &["show", &format!("{r}:{p}")]);
    assert!(at(DEVELOP, TASKS_MD).contains("T10 filed"));
    assert_eq!(at(DEVELOP, REFS), "{\"at\": \"develop\"}");
    assert_eq!(at(STAGING, REFS), "{\"at\": \"filing\"}");
    // an ident's own text, and a file of another name or depth, is no regenerated refs: the filing waits, naming it
    for other in [
        "docs/process/HELD_RULE/why.md",
        "docs/process/HELD_RULE/more/refs.json",
        "docs/process/refs.json",
    ] {
        let tip = git(&root, &["rev-parse", STAGING]);
        let files = [(REFS, "{}\n"), (other, "x\n")];
        let to = on(&root, &tip, &files);
        let said = filed(&root, &tip, &to).unwrap().said();
        assert!(
            said.contains(&format!("it carries {other}, not spec-only")),
            "{said}"
        );
    }
    // the refs alone: nothing for develop to take
    let tip = git(&root, &["rev-parse", STAGING]);
    let to = on(&root, &tip, &[(REFS, "{\"at\": \"again\"}\n")]);
    assert_eq!(filed(&root, &tip, &to).unwrap(), Track::Silent);
}
