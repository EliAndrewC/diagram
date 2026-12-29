// Whole hold-outs over a chain on the git in memory (`run/described.rs`): what stays before the held change, and what leaves with it.

use karo_gate_core::ci::fixtures::git;

use super::super::{hold_out, ref_of, HELD_OUT};
use crate::run::bare::ID;
use crate::run::described::{world, World};

// The files of the batch's candidate in [`World`] `w`.
fn candidate_files(w: &World) -> Vec<String> {
    let listed = git(&w.tree, &["ls-tree", "-r", "--name-only", &ref_of(ID)]);
    listed.lines().map(str::to_owned).collect()
}

// The merge of `with` onto `at` in the lane's tree, its text `files` put over the first parent's own, where the chain then stands.
fn taken(w: &World, at: &str, with: &str, files: &[(&str, &str)]) -> String {
    git(&w.tree, &["checkout", "-q", "--detach", at]);
    let args = ["merge", "-q", "-s", "ours", "--no-ff", "--no-commit", with];
    git(&w.tree, &args);
    let sha = w.commit_here("taken", files);
    w.stands_at(&sha);
    sha
}

// A hold-out keeps the chain before the held change as it stands, its takings of main included. Here `origin/main` holds copies of
// its own of the filings laid before the held change, and a taking of it into `staging` settled the two. Picked one by one onto main
// without that taking, the filings would stop, the changes over them would be held out with a change they came before, and a filing
// the chain holds only in a merge would be left off the candidate.
#[test]
fn a_hold_out_keeps_the_chain_before_the_held_change_and_what_its_merges_bring() {
    const PLAN: &str = "f/plan.txt";
    let w = world("lane-out-filings", &[], |_, _| (0, String::new()));
    let main = git(&w.tree, &["rev-parse", "origin/main"]);
    w.filing(PLAN, "T44\n");
    let one = w.change("T01", &[("f/T01.txt", "1\n"), (PLAN, "T44\nT01\n")]);
    let copied = w.main_moves(&[(PLAN, "T44\nT45\n")]);
    taken(&w, &one.commit, &copied, &[(PLAN, "T44\nT45\nT01\n")]);
    let two = w.change("T02", &[("f/T02.txt", "2\n")]);
    let spec = [("f/clone.txt", "FR-014\n")];
    let clone = w.commit(&main, "a filing beside", &spec);
    taken(&w, &two.commit, &clone, &spec);
    w.change("T04", &[("f/clone.txt", "FR-014, T04\n")]);
    let made = hold_out(&w.lane(), ID, &w.tree, &[two.commit], None).unwrap();
    assert!(made.built_on.is_empty(), "{made:?}");
    // what stands before the held change is the chain's own, never a copy
    let picked = w.each(HELD_OUT, "picked");
    assert_eq!(picked[0].as_array().unwrap().len(), 2, "{picked:?}");
    let shown = |rel: &str| git(&w.tree, &["show", &format!("{}:{rel}", ref_of(ID))]);
    assert_eq!(shown(PLAN), "T44\nT45\nT01");
    assert_eq!(shown("f/clone.txt"), "FR-014, T04");
    let files = candidate_files(&w);
    assert!(files.contains(&"f/T01.txt".to_owned()), "{files:?}");
    assert!(!files.contains(&"f/T02.txt".to_owned()), "{files:?}");
}

// A change that adds a file into a directory a held change made picks without a stop, git making the directory, so the pick alone does
// not show that it is built on it. Left in, the candidate could hold a crate's directory with one test file and no `Cargo.toml`, and
// every cargo call would be refused. It is built on the held change by what that change made, and leaves with it.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.built_on_leaves_too.
#[test]
fn a_change_adding_into_a_directory_a_held_change_made_leaves_with_it() {
    let w = world("lane-out-made", &[], |_, _| (0, String::new()));
    let [_, two, three, _] = [
        ("T01", "f/T01.txt"),
        ("T02", "n/T02.txt"),
        ("T03", "n/T03.txt"),
        ("T04", "f/T04.txt"),
    ]
    .map(|(task, rel)| w.change(task, &[(rel, "x\n")]).commit);
    let made = hold_out(&w.lane(), ID, &w.tree, &[two], None).unwrap();
    assert_eq!(made.built_on, [three]);
    let files = candidate_files(&w);
    let own: Vec<&String> = files.iter().filter(|f| !f.starts_with("specs/")).collect();
    assert_eq!(own, ["f/T01.txt", "f/T04.txt"]);
}

// A lock left on the batch's ref. Gone on with, the ref would still name the candidate that holds the held change, and the log would
// say it was held out.
#[test]
fn a_candidate_its_ref_would_not_move_to_stops_the_run_with_no_line_written() {
    let w = world("lane-out-locked", &[], |_, _| (0, String::new()));
    let one = w.change("T01", &[("f/T01.txt", "1\n")]);
    let two = w.change("T02", &[("f/T02.txt", "2\n")]);
    let at = git(&w.tree, &["rev-parse", &ref_of(ID)]);
    let lock = w.common.join(format!("{}.lock", ref_of(ID)));
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::write(&lock, "").unwrap();
    let refused = |why: &str| {
        let first = format!(
            "lane: batch {ID}'s ref {} could not be moved to its candidate ",
            ref_of(ID)
        );
        assert!(why.starts_with(&first), "{why}");
        assert!(why.ends_with(" - the batch stays open"), "{why}");
        assert_eq!(git(&w.tree, &["rev-parse", &ref_of(ID)]), at);
    };
    refused(&hold_out(&w.lane(), ID, &w.tree, &[two.commit], None).unwrap_err());
    assert!(w.of(HELD_OUT).is_empty());
    // so it is where the candidate is first formed
    refused(&super::super::super::candidate(&w.lane(), ID, &w.tree, &at, &[one]).unwrap_err());
}
