// The hand-in's apply, on scratch clones with a pool tree held as a handout leaves it: the work applied onto the clone's HEAD and
// landed there as one commit; a conflict with the base refused naming its files and resumed after the builder's resolution, the
// paths a rule resolves resolved at the resume; a first-pass refusal committing nothing, its rules' list read back at the resume;
// and each way it refuses with nothing done.

use std::cell::Cell;
use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::Reply;
use l7r_os::tempdir::TempDir;
use l7r_text::builder_pool;
use serde_json::Value;

use super::super::tests::{fx, has, key, push_call, tool, Fx};
use super::{base_of, io, must, none as clear, pass, run, Asked, FirstPass};
use l7r_gate_land_base::testkit::TASKS;

use gated::{at_hand_in, handed_in, refused_by_the_first_pass, REFS_DONE};

mod already_built;
mod also;
mod branch;
mod built_times;
mod closing;
mod copied;
mod direct;
mod fix;
mod fixup;
mod fixup_merge;
mod gated;
mod integrate;
mod late;
mod layout;
mod light;
mod makefile;
mod moved;
mod page;
mod phases;
mod plan;
mod procedure;
mod regenerated;
mod relocated;
mod scratch;
mod since_base;
mod spanning;
pub(super) mod staged;
mod stray;
mod ticks;
mod tools;
mod waiting;
mod waived;
mod wording;
mod world;

pub(super) use world::{begun, landing, on_git, real_locks, refusing, stepping};

const TASKS_MD: &str = "specs/open/features/451-x/tasks.md";
pub(super) const SCRATCH: &str = "refs/l7r/hand-in/9001-T01";
const DONE: &str = "refs/heads/task/9001-T01";
// Where a superseded fix-up's work is kept for a carry, and an `ALSO=` task's commit.
const CARRIED: &str = "refs/l7r/done/9001-T01";

fn with_line(line: &str) -> String {
    TASKS.replace(
        "tooling only\n",
        &format!("tooling only\n- none: {line} - tooling only\n"),
    )
}

// A checkout and a pool tree beside it, detached at the checkout's HEAD and held by 9001 T01, as a handout leaves it; the registry
// names the checkout the coordinator's tree ([`register`]).
pub(super) fn pool(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root) = world::repo(tag);
    let tree = dir.join("t01");
    git(
        &root,
        &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
    );
    let held = builder_pool::Tree {
        tree: tree.clone(),
        feature: "9001".to_owned(),
        tasks: vec!["T01".to_owned()],
        since: String::new(),
    };
    register(&root, held);
    (dir, root, tree)
}

// The registry of `root`'s repository holding `held` and naming `root` the coordinator's tree, which the layout resolver reads
// there and never from the common directory's parent.
fn register(root: &Path, held: builder_pool::Tree) {
    builder_pool::write(&root.join(".git"), &[held]).unwrap();
    super::super::tests::layout::coordinator(root);
}

// A commit of `files` in `tree`.
pub(super) fn commit(tree: &Path, subject: &str, files: &[(&str, &str)]) {
    for (rel, text) in files {
        put(tree, rel, text);
    }
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-qm", subject]);
}

// The directory of the feature these worlds' tasks are of.
pub(super) const HOME: &str = "specs/open/features/9001-x";

// [`commit`] of the open tasks `open` of [`HOME`], each a file of its own, with `files` beside them.
pub(super) fn filed(tree: &Path, subject: &str, open: &[&str], files: &[(&str, &str)]) {
    l7r_gate_core::ci::fixtures::tasks(tree, HOME, open);
    commit(tree, subject, files);
}

// The tree brought to the clone's HEAD, as a handout brings it.
pub(super) fn handed_out(root: &Path, tree: &Path) {
    let head = git(root, &["rev-parse", "HEAD"]);
    git(tree, &["checkout", "-q", "--detach", &head]);
}

// The clone's HEAD as the base: these worlds' hand-ins stand on it.
const CLONE: Result<l7r_text::builder_pool::Base, String> = Ok(l7r_text::builder_pool::Base::Clone);

// `make builder-done T=T01 F=9001` as a hand-in, run in the tree, the base by `knob`.
pub(super) fn handed(tree: &Path, knob: &str, first: FirstPass) -> Reply {
    handed_saying(tree, knob, first, "9001 T01: the work")
}

// [`handed`] with `msg` as its MSG.
pub(super) fn handed_saying(tree: &Path, knob: &str, first: FirstPass, msg: &str) -> Reply {
    let args = ["T01".to_owned(), "9001".to_owned()];
    let base = l7r_text::builder_pool::hand_in_base(Some(knob));
    run(&args, tree, (msg, "", ""), &base, first)
}

// Whether the clone holds `name`.
pub(super) fn holds(root: &Path, name: &str) -> bool {
    !git(root, &["for-each-ref", "--format=%(refname)", name]).is_empty()
}

// The tree's own hand-in files.
pub(super) fn files(tree: &Path) -> PathBuf {
    PathBuf::from(git(tree, &["rev-parse", "--absolute-git-dir"])).join("l7r-hand-in")
}

fn held(root: &Path) -> bool {
    !builder_pool::read(&root.join(".git"))[0].free()
}

// The done commit: its parent and the files it changes.
fn done(root: &Path) -> (String, String) {
    let parent = git(root, &["rev-parse", &format!("{DONE}^")]);
    let names = git(root, &["show", "--name-only", "--format=", DONE]);
    (parent, names)
}

// A hand-in that ended with its commit: exit 0, nothing on stderr.
pub(super) fn landed(said: &Reply) {
    let got = (said.code, said.stderr.as_str());
    assert_eq!(got, (0, ""), "{}", said.stdout);
}

// Every refusal with nothing committed: no commit of T01's on its branch, which may stand
// at its base, the tree still held.
pub(super) fn nothing_done(root: &Path, said: &Reply, code: i32, why: &str) {
    assert_eq!((said.code, said.stdout.as_str()), (code, ""));
    has(&said.stderr, why);
    let subject = || git(root, &["log", "-1", "--format=%s", DONE]);
    assert!(!holds(root, DONE) || !subject().starts_with("9001 T01"));
    assert!(held(root));
}

#[test]
fn a_hand_in_applies_the_work_onto_the_clone_s_head_and_lands_one_commit_there() {
    let (_dir, root, tree) = pool("hand-in-clean");
    // the clone moves on after the handout: the hand-in lands on where work lands now, not on the tree's old base
    commit(&root, "later", &[("rust/later.rs", "fn later() {}\n")]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    landed(&said);
    has(&said.stdout, "hand-in: the work applied onto ");
    has(&said.stdout, " committed as ");
    assert_eq!(done(&root), (head.clone(), "rust/held.rs".to_owned()));
    let subject = git(&root, &["log", "-1", "--format=%s", DONE]);
    assert_eq!(subject, "9001 T01: the work");
    // the scratch ref and the tree's files gone, the clone untouched, the tree free at the clone's HEAD
    assert!(!holds(&root, SCRATCH));
    assert!(!files(&tree).join("9001-T01.base").exists());
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), head);
    assert!(!held(&root));
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    let line = log
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .rfind(|l| l["event"] == "done")
        .unwrap();
    assert_eq!(line["handed_in"], Value::Bool(true));
}

#[test]
fn a_hand_in_that_conflicts_with_its_base_is_refused_naming_the_files_and_resumes_after_resolution()
{
    let (_dir, root, tree) = pool("hand-in-conflict");
    commit(
        &root,
        "the clone's",
        &[
            ("rust/lib.rs", "fn clone() {}\n"),
            (TASKS_MD, &with_line("T02")),
        ],
    );
    let head = git(&root, &["rev-parse", "HEAD"]);
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    put(&tree, TASKS_MD, &with_line("T01"));
    let said = handed(&tree, "clone", &clear);
    nothing_done(&root, &said, 2, "hand-in: STOPPED - nothing committed: ");
    has(&said.stderr, "rust/lib.rs (both sides changed the passage");
    has(
        &said.stderr,
        "specs/open/features/451-x/tasks.md (its rule would resolve it; left with the rest)",
    );
    has(
        &said.stderr,
        "make builder-done T=T01 F=9001 MSG='9001 T01: the work'",
    );
    // the tree is left on the base with the conflict, the work kept at the scratch ref
    assert!(holds(&root, SCRATCH));
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    // run again unresolved: only the path no rule resolves is named
    let again = handed(&tree, "clone", &clear);
    nothing_done(
        &root,
        &again,
        2,
        "rust/lib.rs (both sides changed the passage",
    );
    assert!(!again.stderr.contains("tasks.md ("));
    // resolved by hand: the resume resolves tasks.md by its rule and lands one commit on the base
    put(&tree, "rust/lib.rs", "fn both() {}\n");
    git(&tree, &["add", "--", "rust/lib.rs"]);
    // a file written while resolving and never added is committed too: everything is staged first
    put(&tree, "rust/extra.rs", "fn extra() {}\n");
    let resumed = handed(&tree, "clone", &clear);
    landed(&resumed);
    let (parent, names) = done(&root);
    assert_eq!(
        (parent, names.as_str()),
        (
            head,
            "rust/extra.rs\nrust/lib.rs\nspecs/open/features/451-x/tasks.md"
        )
    );
    let tasks = git(&root, &["show", &format!("{DONE}:{TASKS_MD}")]);
    assert!(tasks.contains("T01 - tooling") && tasks.contains("T02 - tooling"));
    assert!(!holds(&root, SCRATCH));
    assert!(!files(&tree).join("9001-T01.resolved").exists());
}

#[test]
fn a_first_pass_refusal_commits_nothing_and_the_resume_reads_the_rules_resolved_list() {
    let (_dir, root, tree) = pool("hand-in-first-pass");
    commit(&root, "a log", &[("docs/a.jsonl", "1\n")]);
    handed_out(&root, &tree);
    commit(&root, "the clone's record", &[("docs/a.jsonl", "1\n2\n")]);
    put(&tree, "docs/a.jsonl", "1\n3\n");
    let owed =
        |_: &Asked| vec!["the plan review is owed: make plan-review T=T01 F=9001".to_owned()];
    let said = handed(&tree, "clone", &owed);
    nothing_done(
        &root,
        &said,
        2,
        "hand-in: refused by the first pass - nothing committed, the work applied onto ",
    );
    has(
        &said.stderr,
        "\n  the plan review is owed: make plan-review T=T01 F=9001\n",
    );
    let resolved = std::fs::read_to_string(files(&tree).join("9001-T01.resolved")).unwrap();
    assert!(resolved.starts_with("docs/a.jsonl ("), "{resolved}");
    assert!(holds(&root, SCRATCH));
    let resumed = handed(&tree, "clone", &clear);
    landed(&resumed);
    assert_eq!(
        git(&root, &["show", &format!("{DONE}:docs/a.jsonl")]),
        "1\n2\n3"
    );
    assert!(!files(&tree).join("9001-T01.resolved").exists());
}

#[test]
fn a_resolution_that_drops_the_work_is_not_verified() {
    let (_dir, root, tree) = pool("hand-in-dropped");
    commit(&root, "the clone's", &[("rust/lib.rs", "fn clone() {}\n")]);
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    nothing_done(&root, &handed(&tree, "clone", &clear), 2, "STOPPED");
    // "resolved" by taking the base's side: the work is gone from the tree
    put(&tree, "rust/lib.rs", "fn clone() {}\n");
    git(&tree, &["add", "--", "rust/lib.rs"]);
    let said = handed(&tree, "clone", &clear);
    nothing_done(
        &root,
        &said,
        1,
        "hand-in: NOT VERIFIED - nothing committed: ",
    );
    has(
        &said.stderr,
        "the working tree does not hold the applied commit's rust/lib.rs",
    );
}

#[test]
fn a_file_a_rule_resolved_back_to_the_base_s_text_stays_resolved_past_a_failed_end() {
    // docs/a.jsonl's rule merges it to the clone's own text, which the working tree then holds: unchanged against HEAD and not
    // at the scratch commit's blob, so only the `.resolved` list tells it from a file missing
    let (_dir, root, tree) = pool("hand-in-ruled-past-not-verified");
    commit(&root, "a log", &[("docs/a.jsonl", "1\n2\n3\n")]);
    handed_out(&root, &tree);
    commit(
        &root,
        "the clone's",
        &[("docs/a.jsonl", "3\n"), ("rust/lib.rs", "fn clone() {}\n")],
    );
    put(&tree, "docs/a.jsonl", "1\n3\n");
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    nothing_done(&root, &handed(&tree, "clone", &clear), 2, "STOPPED");
    // resolved by taking the base's side: the resume resolves docs/a.jsonl by its rule, then its end fails on lib.rs
    put(&tree, "rust/lib.rs", "fn clone() {}\n");
    git(&tree, &["add", "--", "rust/lib.rs"]);
    let dropped = handed(&tree, "clone", &clear);
    nothing_done(&root, &dropped, 1, "NOT VERIFIED");
    let resolved =
        std::fs::read_to_string(files(&tree).join("9001-T01.resolved")).unwrap_or_default();
    assert!(resolved.starts_with("docs/a.jsonl ("), "{resolved}");
    // mended: the third run lands, docs/a.jsonl held by its rule though the base's text
    put(&tree, "rust/lib.rs", "fn both() {}\n");
    git(&tree, &["add", "--", "rust/lib.rs"]);
    let mended = handed(&tree, "clone", &clear);
    landed(&mended);
    assert_eq!(done(&root).1, "rust/lib.rs");
}

#[test]
fn a_scratch_commit_git_refuses_leaves_the_work_uncommitted() {
    let (_dir, root, tree) = pool("hand-in-scratch-refused");
    stepping(refusing("--no-deref", "refused by git"));
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    nothing_done(&root, &said, 1, "hand-in: git commit failed in ");
    has(&said.stderr, "refused by git");
    assert!(!holds(&root, SCRATCH));
    assert_eq!(git(&tree, &["status", "--porcelain"]), "?? rust/held.rs");
}

// Catches a scratch commit that moves the task branch the tree stands on, or that leaves the work staged against the new HEAD, and one
// made of no change, which `git commit` refused.
#[test]
fn a_scratch_commit_moves_head_alone_and_none_is_made_of_no_change() {
    let (dir, _root, tree) = pool("hand-in-scratch-head");
    git(&tree, &["checkout", "-q", "-B", "task/9001-T01"]);
    let base = git(&tree, &["rev-parse", "HEAD"]);
    let message = dir.join("message");
    std::fs::write(&message, "9001 T01: the work\n").unwrap();
    let made = || super::scratch_commit(&tree, &message.to_string_lossy());
    let none = "nothing to commit, the tree holds no change";
    assert_eq!(made(), Err(none.to_owned()));
    put(&tree, "rust/held.rs", "fn held() {}\n");
    git(&tree, &["add", "-A"]);
    let sha = made().unwrap();
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), sha);
    assert_eq!(git(&tree, &["rev-parse", "HEAD^"]), base);
    assert_eq!(git(&tree, &["rev-parse", "refs/heads/task/9001-T01"]), base);
    assert_eq!(
        git(&tree, &["log", "-1", "--format=%s"]),
        "9001 T01: the work"
    );
    assert_eq!(git(&tree, &["status", "--porcelain"]), "");
}

#[test]
fn a_hand_in_commit_git_refuses_is_said_and_the_next_run_resumes() {
    let (_dir, root, tree) = pool("hand-in-commit-refused");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    // the first pass is the last step before the commit: git refuses each commit from there
    let arm = |_: &Asked| {
        stepping(refusing("commit", "refused by the hook"));
        Vec::new()
    };
    let said = handed(&tree, "clone", &arm);
    nothing_done(&root, &said, 1, "hand-in: git commit failed in ");
    has(
        &said.stderr,
        "the work stands applied, uncommitted; run it again",
    );
    assert!(holds(&root, SCRATCH));
    stepping(|_| None);
    let resumed = handed(&tree, "clone", &clear);
    landed(&resumed);
    assert_eq!(done(&root).1, "rust/held.rs");
}

#[test]
fn an_apply_refused_puts_the_work_back_uncommitted() {
    let (_dir, root, tree) = pool("hand-in-apply-refused");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    // a file staged once the scratch commit stands: the apply then finds staged work and refuses before applying anything
    let (at, once) = (tree.clone(), Cell::new(false));
    stepping(move |words| {
        let set = words.iter().any(|w| w == "update-ref") && words.iter().any(|w| w == SCRATCH);
        if !set || once.replace(true) {
            return None;
        }
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let said = l7r_held_git::run(&at.to_string_lossy(), &words);
        put(&at, "stray.txt", "x\n");
        l7r_held_git::run(&at.to_string_lossy(), &["add", "stray.txt"]);
        Some((said.code, said.err))
    });
    let said = handed(&tree, "clone", &clear);
    nothing_done(&root, &said, 2, "hand-in: refused - nothing applied: ");
    has(&said.stderr, "the work is back in the tree uncommitted");
    assert!(!holds(&root, SCRATCH));
    let status = git(&tree, &["status", "--porcelain"]);
    assert!(status.contains("?? rust/held.rs"), "{status}");
}

#[test]
fn a_base_already_holding_the_work_hands_nothing_in() {
    let (_dir, root, tree) = pool("hand-in-empty");
    commit(&root, "the same", &[("rust/held.rs", "fn held() {}\n")]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    nothing_done(&root, &said, 2, "hand-in: nothing to hand in - the base ");
    has(&said.stderr, "make builder-tree-release T=T01 F=9001");
    assert!(!holds(&root, SCRATCH));
}

#[test]
fn a_scratch_ref_this_tree_did_not_leave_is_refused() {
    let (_dir, root, tree) = pool("hand-in-stale");
    let head = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", SCRATCH, &head]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    nothing_done(
        &root,
        &said,
        2,
        "hand-in: refused - nothing done: refs/l7r/hand-in/9001-T01 stands",
    );
    has(&said.stderr, "git update-ref -d refs/l7r/hand-in/9001-T01");
}

#[test]
fn the_base_is_origin_main_after_a_fetch_where_the_knob_says_origin() {
    lands_on_origin_main("hand-in-origin", "origin");
}

#[test]
fn an_unset_knob_is_phase_two_s_base_origin_main() {
    // with the knob `hand-in-base` unset a hand-in builds on origin/main, not on the clone's staged commit
    lands_on_origin_main("hand-in-unset", "");
}

// A bare `origin` beside the clone, holding its HEAD as `main`.
fn with_origin(dir: &Path, root: &Path) {
    let origin = dir.join("origin.git");
    git(
        root,
        &["clone", "-q", "--bare", ".", &origin.to_string_lossy()],
    );
    git(
        root,
        &["remote", "add", "origin", &origin.to_string_lossy()],
    );
}

// A commit of `files` in the clone, landed on `origin/main`: its sha.
fn pushed(root: &Path, subject: &str, files: &[(&str, &str)]) -> String {
    commit(root, subject, files);
    git(root, &["push", "-q", "origin", "HEAD:main"]);
    git(root, &["rev-parse", "HEAD"])
}

// A hand-in with the base `knob` over a clone one commit ahead of its `origin/main`: it lands on `origin/main`.
fn lands_on_origin_main(tag: &str, knob: &str) {
    let (dir, root, tree) = pool(tag);
    with_origin(&dir, &root);
    let main = pushed(&root, "pushed", &[("rust/pushed.rs", "fn pushed() {}\n")]);
    commit(
        &root,
        "staged in the clone",
        &[("rust/staged.rs", "fn staged() {}\n")],
    );
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, knob, &clear);
    landed(&said);
    assert_eq!(done(&root), (main, "rust/held.rs".to_owned()));
}

#[test]
fn a_fetch_that_fails_refuses_with_nothing_done() {
    let (_dir, root, tree) = pool("hand-in-no-origin");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "origin", &clear);
    nothing_done(
        &root,
        &said,
        2,
        "hand-in: refused - nothing done: git fetch origin failed in ",
    );
    assert!(!holds(&root, SCRATCH));
    assert_eq!(git(&tree, &["status", "--porcelain"]), "?? rust/held.rs");
}

#[test]
fn a_git_step_that_fails_is_said_with_nothing_done() {
    // `handed()`'s Err path: an origin that fetches but holds no main, so `git rev-parse origin/main` fails before the scratch commit
    let (dir, root, tree) = pool("hand-in-no-main");
    let origin = dir.join("origin.git");
    git(
        &root,
        &["clone", "-q", "--bare", ".", &origin.to_string_lossy()],
    );
    git(&origin, &["update-ref", "refs/heads/trunk", "main"]);
    git(&origin, &["update-ref", "-d", "refs/heads/main"]);
    git(
        &root,
        &["remote", "add", "origin", &origin.to_string_lossy()],
    );
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "origin", &clear);
    nothing_done(
        &root,
        &said,
        2,
        "hand-in: git rev-parse origin/main failed in ",
    );
    assert!(!holds(&root, SCRATCH));
    assert_eq!(git(&tree, &["status", "--porcelain"]), "?? rust/held.rs");
}

#[test]
fn a_git_step_that_fails_after_the_scratch_commit_puts_the_work_back_uncommitted() {
    // git refuses the scratch ref's write: without the undo the scratch commit would stand on the tree's HEAD with
    // no ref, and the next run would find nothing to commit
    let (_dir, root, tree) = pool("hand-in-ref-vetoed");
    stepping(refusing(&format!("update-ref {SCRATCH}"), "vetoed"));
    let old = git(&tree, &["rev-parse", "HEAD"]);
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    nothing_done(
        &root,
        &said,
        2,
        "hand-in: git update-ref refs/l7r/hand-in/9001-T01 ",
    );
    has(&said.stderr, "the work is back in the tree uncommitted");
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), old);
    assert_eq!(git(&tree, &["status", "--porcelain"]), "?? rust/held.rs");
    assert!(!files(&tree).exists());
    stepping(|_| None);
    landed(&handed(&tree, "clone", &clear));
    assert_eq!(done(&root).1, "rust/held.rs");
}

#[test]
fn the_knob_the_arguments_and_today_s_refusals_are_asked_first() {
    let (_dir, root, tree) = pool("hand-in-asked");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let knob = handed(&tree, "elsewhere", &clear);
    nothing_done(
        &root,
        &knob,
        2,
        "the hand-in base (hand-in-base) is origin (origin/main after a fetch, phase 2, the default), clone",
    );
    // staged with no staging branch: refused where the base is found, naming the command that makes it
    let staged = handed(&tree, "staged", &clear);
    nothing_done(
        &root,
        &staged,
        2,
        "hand-in: refused - nothing done: hand-in-base is staged and refs/heads/staging does not exist - make tiers-init in the clone makes it",
    );
    // `cli`, which `land --hand-in` calls, checks its arguments as make builder-done checks them
    let usage = super::cli(&[], &tree, &crate::NoHold);
    nothing_done(
        &root,
        &usage,
        2,
        "usage: make builder-done T=<task(s)> F=<n> MSG=",
    );
    // the tree's own refusals (`Found::unready`): a guard file with no GUARD=
    put(&tree, "Makefile", "all:\n");
    let guard = handed(&tree, "clone", &clear);
    nothing_done(
        &root,
        &guard,
        2,
        "builder-done: refused - nothing done: the commit changes a guard file (Makefile)",
    );
    assert!(!holds(&root, SCRATCH));
}

#[test]
fn a_git_step_that_cannot_fail_says_so_where_it_does() {
    let (_dir, _root, tree) = pool("hand-in-must");
    assert_eq!(
        must(&tree, &["rev-parse", "--is-inside-work-tree"]),
        Ok("true".to_owned())
    );
    let why = must(&tree, &["rev-parse", "--verify", "-q", "no-such-ref"]).unwrap_err();
    has(&why, "git rev-parse --verify -q no-such-ref failed in ");
}

#[test]
fn a_resolution_added_with_its_markers_standing_is_refused() {
    let (_dir, root, tree) = pool("hand-in-markers");
    commit(&root, "the clone's", &[("rust/lib.rs", "fn clone() {}\n")]);
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    nothing_done(&root, &handed(&tree, "clone", &clear), 2, "STOPPED");
    // added as git left it, the markers in
    git(&tree, &["add", "--", "rust/lib.rs"]);
    let said = handed(&tree, "clone", &clear);
    let why = "hand-in: refused - nothing committed: a conflict's markers stand in rust/lib.rs of ";
    nothing_done(&root, &said, 2, why);
    assert!(holds(&root, SCRATCH));
}

// Would catch a row handed in at a log's old path, where no reader looks for it, or a file of `docs/records/` that is no log refused.
#[test]
fn a_log_written_at_its_old_path_is_refused_with_its_new_one() {
    let (_dir, root, tree) = pool("hand-in-old-log");
    put(&tree, "docs/records/other.md", "a record\n");
    put(&tree, "docs/records/review-ledger/2026-11.md", "a row\n");
    let said = handed(&tree, "clone", &clear);
    nothing_done(&root, &said, 2, "holds a log at its old path");
    let moved = "docs/records/review-ledger/2026-11.md=.tooling/logs/review-ledger/2026-11.md";
    has(
        &said.stderr,
        &format!("run it again with MOVED=\"{moved}\" added: make builder-done"),
    );
    // what the refusal asks, done as it says, hands the work in
    std::fs::remove_file(tree.join("docs/records/review-ledger/2026-11.md")).unwrap();
    put(&tree, ".tooling/logs/review-ledger/2026-11.md", "a row\n");
    let args = ["T01".to_owned(), "9001".to_owned()];
    landed(&run(
        &args,
        &tree,
        ("9001 T01: the work", "", moved),
        &CLONE,
        &clear,
    ));
    assert_eq!(
        done(&root).1,
        ".tooling/logs/review-ledger/2026-11.md\ndocs/records/other.md"
    );
}

#[test]
fn the_records_a_clear_first_pass_writes_are_committed_with_the_work() {
    // the first pass writes its records into the tree uncommitted, so the hand-in's commit carries them with the work
    let (_dir, root, tree) = pool("hand-in-records");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let records = |at: &Asked| {
        put(at.tree, ".tooling/logs/review-ledger/2026-11.md", "a row\n");
        Vec::new()
    };
    landed(&handed(&tree, "clone", &records));
    assert_eq!(
        done(&root).1,
        ".tooling/logs/review-ledger/2026-11.md\nrust/held.rs"
    );
    assert_eq!(git(&tree, &["status", "--porcelain"]), "");
}

#[test]
fn a_file_step_that_fails_is_said_as_its_error() {
    // the hand-in's own files are written under the tree's git directory; a write under a file, not a directory, fails
    let (_dir, _root, tree) = pool("hand-in-io");
    let under = tree.join("rust-file");
    std::fs::write(&under, "").unwrap();
    assert_eq!(io(std::fs::write(&under, "x")), Ok(()));
    let why = io(std::fs::write(under.join("base"), "x")).unwrap_err();
    has(&why, "Not a directory");
}
