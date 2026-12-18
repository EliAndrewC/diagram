// RED FIRST (490 T69): the hand-in of a repair spanning features - `T=T01,9002:T02 F=9001`, and the other feature's task alone,
// `T=9002:T02 F=9001` - keeps its scratch ref under each task's OWN feature, `refs/l7r/hand-in/9002-T02`, as 464 T129 named the done
// refs. WHY: repair r628 (2026-12-18) asked git for `refs/l7r/hand-in/490-489:T80`, no valid ref name, and stopped with the work put
// back. Each of the hand-in's scratch sites is driven: written, kept over a stop and read by the resume, deleted at the end, and
// written again where the swaps past the bound are lost.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use l7r_shared::builder_pool::{self, Base};
use l7r_shared::tempdir::TempDir;

use super::super::super::tests::has;
use super::super::{none as clear, run};
use super::staged::{second, two, Seam};
use super::{holds, landed};

const STAGING: &str = "refs/heads/staging";
const OTHER: &str = "refs/l7r/hand-in/9002-T02";

// [`two`]'s world, its first tree held by 9001's `tasks`.
fn world(tag: &str, tasks: &[&str]) -> (TempDir, PathBuf, PathBuf, PathBuf) {
    let (dir, root, t01, t02) = two(tag);
    let common = root.join(".git");
    let mut trees = builder_pool::read_all(&common);
    for t in trees.iter_mut().filter(|t| t.tree == t01) {
        t.tasks = tasks.iter().map(|t| (*t).to_owned()).collect();
    }
    builder_pool::write(&common, &trees).unwrap();
    (dir, root, t01, t02)
}

// `make builder-done T=<tasks> F=9001` at `staged`.
fn hand(tree: &Path, tasks: &str) -> Reply {
    let args = [tasks.to_owned(), "9001".to_owned()];
    let msg = ("9001 T01, 9002 T02: the repair", "", "");
    run(&args, tree, msg, &Ok(Base::Staged), &clear)
}

// The scratch refs that stand, by name.
fn scratches(root: &Path) -> String {
    let all = "refs/l7r/hand-in/";
    git(root, &["for-each-ref", "--format=%(refname)", all])
}

#[test]
fn a_repair_spanning_features_stops_and_resumes_on_each_task_s_own_scratch_ref() {
    let (_dir, root, t01, t02) = world("spanning-both", &["T01", "9002:T02"]);
    put(&t02, "rust/lib.rs", "fn theirs() {}\n");
    landed(&second(&t02));
    put(&t01, "rust/lib.rs", "fn ours() {}\n");
    let said = hand(&t01, "T01,9002:T02");
    assert_eq!(said.code, 2, "{}", said.stderr);
    has(&said.stderr, "hand-in: STOPPED - nothing committed: ");
    assert_eq!(scratches(&root), format!("{}\n{OTHER}", super::SCRATCH));
    put(&t01, "rust/lib.rs", "fn ours() {}\nfn theirs() {}\n");
    git(&t01, &["add", "--", "rust/lib.rs"]);
    landed(&hand(&t01, "T01,9002:T02"));
    assert_eq!(scratches(&root), "");
    let tip = git(&root, &["rev-parse", STAGING]);
    for done in ["refs/l7r/done/9001-T01", "refs/l7r/done/9002-T02"] {
        assert_eq!(git(&root, &["rev-parse", done]), tip);
    }
}

#[test]
fn the_other_feature_s_task_alone_is_kept_and_resumed_under_its_own_feature() {
    let (_dir, root, t01, t02) = world("spanning-alone", &["9002:T02"]);
    put(&t02, "rust/lib.rs", "fn theirs() {}\n");
    landed(&second(&t02));
    put(&t01, "rust/lib.rs", "fn ours() {}\n");
    let said = hand(&t01, "9002:T02");
    assert_eq!(said.code, 2, "{}", said.stderr);
    has(&said.stderr, &format!("the work is kept at {OTHER}; "));
    assert_eq!(scratches(&root), OTHER);
    put(&t01, "rust/lib.rs", "fn ours() {}\nfn theirs() {}\n");
    git(&t01, &["add", "--", "rust/lib.rs"]);
    landed(&hand(&t01, "9002:T02"));
    assert_eq!(scratches(&root), "");
    assert!(holds(&root, "refs/l7r/done/9002-T02"));
}

#[test]
fn past_the_bound_on_lost_swaps_the_work_is_kept_under_each_task_s_own_feature() {
    let (_dir, root, t01, _t02) = world("spanning-bound", &["9002:T02", "T01"]);
    put(&t01, "rust/a.rs", "fn a() {}\n");
    let root_ = root.clone();
    let seam = Seam::set(move || {
        let files = git(&root_, &["rev-parse", "HEAD^{tree}"]);
        let on = git(
            &root_,
            &["commit-tree", &files, "-p", STAGING, "-m", "moved"],
        );
        git(&root_, &["update-ref", STAGING, &on]);
    });
    let said = hand(&t01, "9002:T02,T01");
    drop(seam);
    assert_eq!(said.code, 1, "{}", said.stderr);
    has(&said.stderr, &format!(", kept at {OTHER}; run it again: "));
    assert_eq!(scratches(&root), format!("{}\n{OTHER}", super::SCRATCH));
    landed(&hand(&t01, "9002:T02,T01"));
    assert_eq!(scratches(&root), "");
}
