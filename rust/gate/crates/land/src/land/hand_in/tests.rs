// The hand-in's apply (461 T07, plan D3 steps 1-3, 5, 6), on scratch clones with a pool tree held as a handout leaves it: the work
// applied onto the clone's HEAD and landed there as one commit; a conflict with the base refused naming its files and resumed after
// the builder's resolution, the paths a rule resolves resolved at the resume; a first-pass refusal committing nothing, its rules'
// list read back at the resume; and each way it refuses with nothing done.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool;
use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_core::{write_executable, Reply};
use serde_json::Value;

use super::super::tests::{fx, has, key, push_call, tool, Fx};
use super::super::unfinished::tests::{repo, TASKS};
use super::{base_of, io, must, none as clear, pass, run, Asked, FirstPass};

mod already_built;
mod also;
mod branch;
mod copied;
mod direct;
mod fix;
mod fixup;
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
mod record;
mod regenerated;
mod relocated;
mod since_base;
mod spanning;
mod staged;
mod stray;
mod ticks;
mod tools;
mod waived;
mod wording;

const TASKS_MD: &str = "specs/451-x/tasks.md";
pub(super) const SCRATCH: &str = "refs/l7r/hand-in/9001-T01";
const DONE: &str = "refs/l7r/done/9001-T01";

fn with_line(line: &str) -> String {
    TASKS.replace(
        "tooling only\n",
        &format!("tooling only\n- none: {line} - tooling only\n"),
    )
}

// A checkout and a pool tree beside it, detached at the checkout's HEAD and held by 9001 T01, as a handout leaves it; the registry
// names the checkout the coordinator's tree ([`register`]).
pub(super) fn pool(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let (dir, root) = repo(tag);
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

// The registry of `root`'s repository holding `held` and naming `root` the coordinator's tree (476 T33): the develop branch layout,
// whose resolver never reads the old shape's fallback (the common directory's parent), deleted by step 11's R0.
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

// The tree brought to the clone's HEAD, as a handout brings it.
pub(super) fn handed_out(root: &Path, tree: &Path) {
    let head = git(root, &["rev-parse", "HEAD"]);
    git(tree, &["checkout", "-q", "--detach", &head]);
}

// Phase 1's base, the clone's HEAD: these worlds' landings stand in the clone.
const CLONE: Result<l7r_base::builder_pool::Base, String> = Ok(l7r_base::builder_pool::Base::Clone);

// `make builder-done T=T01 F=9001` as a hand-in, run in the tree, the base by `knob`.
fn handed(tree: &Path, knob: &str, first: FirstPass) -> Reply {
    let args = ["T01".to_owned(), "9001".to_owned()];
    let base = l7r_base::builder_pool::hand_in_base(Some(knob));
    run(&args, tree, ("9001 T01: the work", "", ""), &base, first)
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
fn landed(said: &Reply) {
    let got = (said.code, said.stderr.as_str());
    assert_eq!(got, (0, ""), "{}", said.stdout);
}

// Every refusal with nothing committed: no done ref, the tree still held.
pub(super) fn nothing_done(root: &Path, said: &Reply, code: i32, why: &str) {
    assert_eq!((said.code, said.stdout.as_str()), (code, ""));
    has(&said.stderr, why);
    assert!(!holds(root, DONE));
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
    has(&said.stderr, "rust/lib.rs (a line that is not prose");
    has(
        &said.stderr,
        "specs/451-x/tasks.md (its rule would resolve it; left with the rest)",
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
    nothing_done(&root, &again, 2, "rust/lib.rs (a line that is not prose");
    assert!(!again.stderr.contains("tasks.md ("));
    // resolved by hand: the resume resolves tasks.md by its rule and lands one commit on the base
    put(&tree, "rust/lib.rs", "fn both() {}\n");
    git(&tree, &["add", "--", "rust/lib.rs"]);
    // a file written while resolving and never added is committed too: everything is staged first (T05)
    put(&tree, "rust/extra.rs", "fn extra() {}\n");
    let resumed = handed(&tree, "clone", &clear);
    landed(&resumed);
    let (parent, names) = done(&root);
    assert_eq!(
        (parent, names.as_str()),
        (head, "rust/extra.rs\nrust/lib.rs\nspecs/451-x/tasks.md")
    );
    let tasks = git(&root, &["show", &format!("{DONE}:{TASKS_MD}")]);
    assert!(tasks.contains("T01 - tooling") && tasks.contains("T02 - tooling"));
    assert!(!holds(&root, SCRATCH));
    assert!(!files(&tree).join("9001-T01.resolved").exists());
}

#[test]
fn a_first_pass_refusal_commits_nothing_and_the_resume_reads_the_rules_resolved_list() {
    let (_dir, root, tree) = pool("hand-in-first-pass");
    commit(&root, "a page", &[("docs/a.md", "one two three\n")]);
    handed_out(&root, &tree);
    commit(
        &root,
        "the clone's word",
        &[("docs/a.md", "ONE two three\n")],
    );
    put(&tree, "docs/a.md", "one two THREE\n");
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
    assert!(resolved.starts_with("docs/a.md ("), "{resolved}");
    assert!(holds(&root, SCRATCH));
    let resumed = handed(&tree, "clone", &clear);
    landed(&resumed);
    assert_eq!(
        git(&root, &["show", &format!("{DONE}:docs/a.md")]),
        "ONE two THREE"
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
    // 461 T39 (built inside T07): docs/a.md's words rule merges it to the clone's own text, which the working tree then holds -
    // unchanged against HEAD and not at the scratch commit's blob - so only the `.resolved` list tells it from a file missing
    let (_dir, root, tree) = pool("hand-in-ruled-past-not-verified");
    commit(&root, "a page", &[("docs/a.md", "one two three\n")]);
    handed_out(&root, &tree);
    commit(
        &root,
        "the clone's",
        &[
            ("docs/a.md", "ONE TWO three\n"),
            ("rust/lib.rs", "fn clone() {}\n"),
        ],
    );
    put(&tree, "docs/a.md", "ONE two three\n");
    put(&tree, "rust/lib.rs", "fn builder() {}\n");
    nothing_done(&root, &handed(&tree, "clone", &clear), 2, "STOPPED");
    // resolved by taking the base's side: the resume resolves docs/a.md by its rule, then its end fails on lib.rs
    put(&tree, "rust/lib.rs", "fn clone() {}\n");
    git(&tree, &["add", "--", "rust/lib.rs"]);
    let dropped = handed(&tree, "clone", &clear);
    nothing_done(&root, &dropped, 1, "NOT VERIFIED");
    let resolved =
        std::fs::read_to_string(files(&tree).join("9001-T01.resolved")).unwrap_or_default();
    assert!(resolved.starts_with("docs/a.md ("), "{resolved}");
    // mended: the third run lands, docs/a.md held by its rule though the base's text
    put(&tree, "rust/lib.rs", "fn both() {}\n");
    git(&tree, &["add", "--", "rust/lib.rs"]);
    let mended = handed(&tree, "clone", &clear);
    landed(&mended);
    assert_eq!(done(&root).1, "rust/lib.rs");
}

// A hook of the clone's that acts once, while `flag` stands in the common git directory, then removes it.
pub(in crate::land) fn hook(root: &Path, name: &str, flag: &str, act: &str) {
    let body = format!("#!/bin/sh\nf=\"$(git rev-parse --git-common-dir)/{flag}\"\n[ -f \"$f\" ] || exit 0\nrm -f \"$f\"\n{act}\n");
    std::fs::create_dir_all(root.join(".git/hooks")).unwrap();
    write_executable(&root.join(".git/hooks").join(name), &body);
}

#[test]
fn a_scratch_commit_git_refuses_leaves_the_work_uncommitted() {
    let (_dir, root, tree) = pool("hand-in-scratch-refused");
    hook(
        &root,
        "pre-commit",
        "no-commit",
        "echo refused by the hook >&2; exit 1",
    );
    std::fs::write(root.join(".git/no-commit"), "").unwrap();
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let said = handed(&tree, "clone", &clear);
    nothing_done(&root, &said, 1, "hand-in: git commit failed in ");
    has(&said.stderr, "refused by the hook");
    assert!(!holds(&root, SCRATCH));
    assert_eq!(git(&tree, &["status", "--porcelain"]), "?? rust/held.rs");
}

#[test]
fn a_hand_in_commit_git_refuses_is_said_and_the_next_run_resumes() {
    let (_dir, root, tree) = pool("hand-in-commit-refused");
    hook(
        &root,
        "pre-commit",
        "no-commit",
        "echo refused by the hook >&2; exit 1",
    );
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let flag = root.join(".git/no-commit");
    // the first pass is the last step before the commit: it arms the hook
    let arm = |_: &Asked| {
        std::fs::write(&flag, "").unwrap();
        Vec::new()
    };
    let said = handed(&tree, "clone", &arm);
    nothing_done(&root, &said, 1, "hand-in: git commit failed in ");
    has(
        &said.stderr,
        "the work stands applied, uncommitted; run it again",
    );
    assert!(holds(&root, SCRATCH));
    let resumed = handed(&tree, "clone", &clear);
    landed(&resumed);
    assert_eq!(done(&root).1, "rust/held.rs");
}

#[test]
fn an_apply_refused_puts_the_work_back_uncommitted() {
    let (_dir, root, tree) = pool("hand-in-apply-refused");
    // a checkout hook that stages a file once: the apply then finds staged work and refuses before applying anything
    hook(
        &root,
        "post-checkout",
        "stage",
        "echo x > stray.txt && git add stray.txt",
    );
    std::fs::write(root.join(".git/stage"), "").unwrap();
    put(&tree, "rust/held.rs", "fn held() {}\n");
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
    // 461 T22: the default flipped, so a hand-in with HAND_IN_BASE unset builds on origin/main, not on the clone's staged commit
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
    git(&origin, &["branch", "-m", "main", "trunk"]);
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
    // a reference-transaction hook vetoes the scratch ref: without the undo the scratch commit stood on the tree's HEAD with no
    // ref, and the next run found nothing to commit
    let (_dir, root, tree) = pool("hand-in-ref-vetoed");
    let veto = "#!/bin/sh\n[ \"$1\" = prepared ] || exit 0\ngrep -q refs/l7r/hand-in/ || exit 0\necho vetoed >&2\nexit 1\n";
    let at = root.join(".git/hooks/reference-transaction");
    std::fs::create_dir_all(root.join(".git/hooks")).unwrap();
    write_executable(&at, veto);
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
    std::fs::remove_file(&at).unwrap();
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
    // 461 T133, plan D17 step 2: staged with no staging branch - refused where the base is found, naming the command that makes it
    let staged = handed(&tree, "staged", &clear);
    nothing_done(
        &root,
        &staged,
        2,
        "hand-in: refused - nothing done: hand-in-base is staged and refs/heads/staging does not exist - make tiers-init in the clone makes it",
    );
    // the arm in land.rs: the arguments checked as make builder-done checks them
    let usage = super::super::cli(&["--hand-in".to_owned()], &tree);
    nothing_done(
        &root,
        &usage,
        2,
        "usage: make builder-done T=<task(s)> F=<n> MSG=",
    );
    // today's refusals (builder_done::unready): a guard file with no GUARD=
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

#[test]
fn the_records_a_clear_first_pass_writes_are_committed_with_the_work() {
    // D4: the first pass writes its records into the tree uncommitted, so the hand-in's commit carries them with the work
    let (_dir, root, tree) = pool("hand-in-records");
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let records = |at: &Asked| {
        put(at.tree, "docs/records/review-ledger/2026-11.md", "a row\n");
        Vec::new()
    };
    landed(&handed(&tree, "clone", &records));
    assert_eq!(
        done(&root).1,
        "docs/records/review-ledger/2026-11.md\nrust/held.rs"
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

// A landing's fixture (`fx`: its tools stubbed, its in-process asks faked) with a pool tree off its clone held by 449 T1, the landing
// re-rooted at that tree, as [`super::first_pass`] roots it: T06's hand-in mode asked by the hand-in itself, end to end (461 T08).
fn at_hand_in(tag: &str) -> (Fx, PathBuf) {
    let mut fx = fx(tag);
    let tree = fx.dir.join("t1");
    git(
        &fx.root,
        &["worktree", "add", "-q", "--detach", &tree.to_string_lossy()],
    );
    let held = builder_pool::Tree {
        tree: tree.clone(),
        feature: "449".to_owned(),
        tasks: vec!["T1".to_owned()],
        since: String::new(),
    };
    register(&fx.root, held);
    fx.land.root = fx.land.root.at(tree.clone());
    put(&tree, "rust/held.rs", "fn held() {}\n");
    (fx, tree)
}

// `make builder-done T=T1 F=449` with the real first pass over the fixture's landing.
fn handed_in(fx: &Fx, tree: &Path) -> Reply {
    let args = ["T1".to_owned(), "449".to_owned()];
    run(&args, tree, ("449 T1: the work", "", ""), &CLONE, &|a| {
        pass(&fx.land, a)
    })
}

// The hand-in refused by its first pass, nothing committed, the tree still held, the reason said with its command.
fn refused_by_the_first_pass(fx: &Fx, said: &Reply, reason: &str) {
    nothing_done(
        &fx.root,
        said,
        2,
        "hand-in: refused by the first pass - nothing committed",
    );
    has(&said.stderr, reason);
    assert!(!holds(&fx.root, &format!("{REFS_DONE}449-T1")));
}

const REFS_DONE: &str = "refs/l7r/done/";

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_hand_in_whose_plan_review_is_owed_is_refused_with_its_command() {
    let (fx, tree) = at_hand_in("hand-in-plan-owed");
    let base = git(&fx.root, &["rev-parse", "HEAD"]);
    // plan-gate.sh asked over the hand-in's delta: the working tree against the base it stands on (D4)
    let line = format!("{} {base}", tool("gates/plan-gate.sh"));
    fx.answer(&line, "rc", "1");
    fx.answer(
        &line,
        "out",
        "T1's plan review is owed - make plan-delta F=449\n",
    );
    let said = handed_in(&fx, &tree);
    refused_by_the_first_pass(
        &fx,
        &said,
        "plan-gate.sh: T1's plan review is owed - make plan-delta F=449",
    );
    // answered, the next run commits on the base with the work
    std::fs::remove_file(fx.stub.join(format!("{}.rc", key(&line)))).unwrap();
    let resumed = handed_in(&fx, &tree);
    landed(&resumed);
    let names = git(
        &fx.root,
        &[
            "show",
            "--name-only",
            "--format=",
            &format!("{REFS_DONE}449-T1"),
        ],
    );
    has(&names, "rust/held.rs");
    let parent = git(&fx.root, &["rev-parse", &format!("{REFS_DONE}449-T1^")]);
    assert_eq!(parent, base);
}

#[test]
fn a_hand_in_whose_ledger_row_is_owed_is_refused_with_its_command_and_runs_no_coverage() {
    let (fx, tree) = at_hand_in("hand-in-ledger-owed");
    *fx.answers.ledger.borrow_mut() = "| ? | a pass |\n".to_owned();
    let said = handed_in(&fx, &tree);
    refused_by_the_first_pass(
        &fx,
        &said,
        "review passes with no ledger row - make ledger-owed WRITE=",
    );
    // FR-002: the first pass at hand-in asks no coverage run, nor the gate
    // ...and the push's table over the builder's tree, never the clone's
    let log = fx.log();
    let clone = fx.root.display().to_string();
    has(
        &log,
        &push_call(&fx).replace(&clone, &tree.display().to_string()),
    );
    let runs = |w: &str| ["cover", "crate-checks", "done", "rust"].contains(&w);
    assert!(!log.split_whitespace().any(runs), "{log}");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_first_pass_that_cannot_be_asked_refuses_never_clears() {
    // no spec directory for the feature in the tree: the real pass, rooted at the tree as the process roots it
    let (_dir, root, tree) = pool("hand-in-no-spec");
    let tasks = ["T01".to_owned()];
    let asked = Asked {
        tree: &tree,
        base: "HEAD",
        feature: "9001",
        tasks: &tasks,
        note: "9001 T01: the work",
        message: "9001 T01: the work",
        kind: "",
        staged: false,
    };
    let why = super::first_pass(None, "", &asked).join("\n");
    has(&why, "no single specs/9001* directory with a tasks.md in ");
    has(&why, "make builder-done T=T01 F=<feature>");
    // through the hand-in, nothing committed
    put(&tree, "rust/held.rs", "fn held() {}\n");
    let args = ["T01".to_owned(), "9001".to_owned()];
    let asking = super::asking(None, String::new());
    let said = run(
        &args,
        &tree,
        ("9001 T01: the work", "", ""),
        &CLONE,
        &asking,
    );
    nothing_done(&root, &said, 2, "no single specs/9001* directory");
    // a pass that raises: its tasks.md unreadable as text
    let (fx, tree) = at_hand_in("hand-in-raise");
    std::fs::write(tree.join("specs/449-x/tasks.md"), b"\xff\xfe\n").unwrap();
    let asked = Asked {
        tree: &tree,
        base: "HEAD",
        feature: "449",
        tasks: &["T1".to_owned()],
        note: "449 T1: the work",
        message: "449 T1: the work",
        kind: "",
        staged: false,
    };
    has(
        &pass(&fx.land, &asked).join("\n"),
        "the first pass could not be asked: ",
    );
}

// 461 T44: the fixture's hand-in with T1's plan section the unfilled stub (`make task-add`'s), the approach checklist beside it and
// the tree's builder briefed as `kind` on the pool's log (none where empty), as `make builder-brief` logs it.
fn briefed_as(tag: &str, kind: &str) -> (Fx, PathBuf) {
    let (fx, tree) = at_hand_in(tag);
    let stub = l7r_gate_plan::plan::template::stubs("T1")[1].clone();
    put(&tree, "specs/449-x/plan.md", &format!("# Plan\n\n{stub}"));
    put(
        &tree,
        "docs/process/approach-checklist.md",
        "## A. the approach\n\n1. one\n13. one the stub leaves unanswered\n",
    );
    if !kind.is_empty() {
        brief(&fx, &tree, kind);
    }
    (fx, tree)
}

// The pool log's one line: the tree briefed as `kind` at the review tier in force, its `tier` (477 T309) and `utc` as `make
// builder-brief` writes them, which the hand-in's tier reads (477 T313).
fn brief(fx: &Fx, tree: &Path, kind: &str) {
    let tier = l7r_lane::tiers::review_tier_at(&fx.root).word();
    let line = serde_json::json!({"utc": "2026-12-09T15:00:00Z", "event": "brief", "tree": tree, "detail": "449 T1", "kind": kind, "tier": tier});
    put(&fx.root, ".git/builder-pool.log", &format!("{line}\n"));
}

// The two asks of a stub section (observed 2026-11-27 on 461 T44's own: `l7r-gate tick --land-check 461 <note> T44`, which left
// item 12 of the real checklist unanswered; the fixture's checklist asks an item 13 no stub answers).
const UNREVIEWED: &str = "449-x's plan decisions have no current CLEAR review (feature 243)";
const NO_APPROACH: &str = "T1's Approach block leaves part A item(s) 13 unanswered";

// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_build_half_hands_in_with_its_section_still_to_come() {
    let (fx, tree) = briefed_as("hand-in-build-half", "build-half");
    landed(&handed_in(&fx, &tree));
    has(
        &git(
            &fx.root,
            &["show", "--name-only", "--format=", "refs/l7r/done/449-T1"],
        ),
        "rust/held.rs",
    );
}

// 461 T60: a build half's hand-in of the feature's last open box is not asked the feature-close check (`report.md` owed), which its
// closing half answers (451 T537's build half refused so at 22:06:03Z on 2026-11-27); a fix's and a measurement's hand-in (no closing
// half follows a measurement) and the landing still ask it.
// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_build_half_of_the_feature_s_last_task_hands_in_with_its_close_still_to_come() {
    let last = |tag: &str, kind: &str| {
        let (fx, tree) = briefed_as(tag, kind);
        put(
            &tree,
            "specs/449-x/tasks.md",
            "# Tasks\n\n- [ ] T1 one\n      verify: \n- [x] T2 two\n",
        );
        (fx, tree)
    };
    let (fx, tree) = last("hand-in-build-half-last", "build-half");
    let stops = fx
        .land
        .cheap_refusals(
            &tree.join("specs/449-x"),
            &["T1".to_owned()],
            "449 T1: the work",
            &super::super::Pass::Landing,
            None,
        )
        .unwrap()
        .join("\n");
    has(&stops, CLOSE);
    landed(&handed_in(&fx, &tree));
    for kind in ["fix", "measurement"] {
        let (fx, tree) = last(&format!("hand-in-{kind}-last"), kind);
        has(&handed_in(&fx, &tree).stderr, CLOSE);
    }
}

// The feature-close ask's refusal.
const CLOSE: &str = "this tick would close the feature, and:\n  449-x has no report.md";

// 461 T75: a measurement owes its section at hand-in as a fix does - its tick at the landing asks it (462 T278's batch stopped
// there on 2026-11-28, its section a stub), so the hand-in asks it where the builder that holds the context answers it.
// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_fix_a_closing_half_a_measurement_and_an_unbriefed_tree_still_owe_the_section_at_hand_in() {
    for kind in ["fix", "closing-half", "measurement", ""] {
        let (fx, tree) = briefed_as(&format!("hand-in-owed-{}", kind.len()), kind);
        let said = handed_in(&fx, &tree);
        refused_by_the_first_pass(&fx, &said, UNREVIEWED);
        has(&said.stderr, NO_APPROACH);
    }
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.build_half_later.
#[test]
fn a_build_half_s_tree_still_owes_its_section_at_the_landing() {
    let (fx, tree) = briefed_as("hand-in-landing-owed", "build-half");
    let d = tree.join("specs/449-x");
    let stops = fx
        .land
        .cheap_refusals(
            &d,
            &["T1".to_owned()],
            "449 T1: the work",
            &super::super::Pass::Landing,
            None,
        )
        .unwrap()
        .join("\n");
    has(&stops, UNREVIEWED);
    has(&stops, NO_APPROACH);
}

#[test]
fn a_measurement_hands_in_its_record_beside_its_section() {
    let (fx, tree) = briefed_as("hand-in-measurement", "measurement");
    let said = handed_in(&fx, &tree);
    let none = "a measurement hands in its record beside its plan section, and the work holds nothing under docs/records/measurements/";
    refused_by_the_first_pass(&fx, &said, none);
    put(
        &tree,
        "docs/records/measurements/2026-11-27/x/results.md",
        "| a | 1 s |\n",
    );
    // the record written, the stub section is still refused
    let said = handed_in(&fx, &tree);
    refused_by_the_first_pass(&fx, &said, UNREVIEWED);
    assert!(!said.stderr.contains(none), "{}", said.stderr);
}

#[test]
fn a_measurement_s_record_that_cannot_be_looked_for_is_a_reason() {
    let (fx, tree) = briefed_as("hand-in-measurement-raise", "measurement");
    let asked = Asked {
        tree: &tree,
        base: "no-such-base",
        feature: "449",
        tasks: &["T1".to_owned()],
        note: "449 T1: the work",
        message: "449 T1: the work",
        kind: "measurement",
        staged: false,
    };
    has(
        &pass(&fx.land, &asked).join("\n"),
        "a measurement's record could not be looked for: git diff --cached --name-only no-such-base -- failed",
    );
}

// 461 T130, plan D19: the base is the CLONE'S switch record's - not the tree's own checkout's copy, and not the environment's,
// where a `HAND_IN_BASE=` is refused naming `make tiers`.
#[test]
fn the_base_is_read_from_the_clone_s_record_by_every_tree_and_never_from_the_environment() {
    use l7r_base::builder_pool::Base;
    let (dir, root, tree) = pool("hand-in-knob");
    let record = |at: &Path, base: &str| {
        let entry = format!("{{\"hand-in-base\": {{\"state\": \"{base}\"}}}}");
        put(at, "docs/settings/switches.json", &entry);
    };
    // no record: today's base, from the clone and from its tree
    assert_eq!(base_of(&root, None), Ok(Base::Origin));
    assert_eq!(base_of(&tree, None), Ok(Base::Origin));
    // the tree's own copy says nothing
    record(&tree, "clone");
    assert_eq!(base_of(&tree, None), Ok(Base::Origin));
    for (word, base) in [
        ("clone", Base::Clone),
        ("origin", Base::Origin),
        ("staged", Base::Staged),
    ] {
        record(&root, word);
        assert_eq!(base_of(&tree, None), Ok(base));
        assert_eq!(base_of(&root, Some("")), Ok(base));
    }
    record(&root, "soon");
    let err = base_of(&tree, None).unwrap_err();
    assert!(err.starts_with("hand-in-base takes clone, origin, staged, not \"soon\""));
    // the variable, on any record: refused, and the hand-in with it
    record(&root, "origin");
    let err = base_of(&tree, Some("clone")).unwrap_err();
    assert!(err.starts_with("HAND_IN_BASE=clone is no longer read from the environment (461 T130)"));
    assert!(err.contains("make tiers SET=hand-in-base=clone REASON="));
    // outside a repository there is no clone to read
    let err = base_of(&dir.join("nowhere"), None).unwrap_err();
    assert!(err.contains("is in no git repository: the hand-in's base cannot be read"));
    // the process's own reading: no variable in a test's environment, the record's value
    assert_eq!(super::base(&tree), Ok(Base::Origin));
}

// THE REVIEW TIER AT HAND-IN (461 T171, T173): a fix's hand-in with no plan section reviewed and a Decisions list in its message is
// refused at `builder` for the section, and accepted past it; past it a message with no list is refused for the list.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn a_decisions_only_hand_in_is_refused_at_builder_and_accepted_at_develop_to_main() {
    let listed = "449 T1: the work\n\nDecisions:\n- the knob's default: the GM's words\n";
    let hand = |fx: &Fx, tree: &Path, msg: &str| {
        let args = ["T1".to_owned(), "449".to_owned()];
        run(&args, tree, (msg, "", ""), &CLONE, &|a| pass(&fx.land, a))
    };
    let (fx, tree) = briefed_as("hand-in-tier-builder", "fix");
    let said = hand(&fx, &tree, listed);
    refused_by_the_first_pass(&fx, &said, UNREVIEWED);
    let (fx, tree) = briefed_as("hand-in-tier-main", "fix");
    put(
        &fx.root,
        "docs/settings/switches.json",
        "{\"review-tier\": {\"state\": \"develop-to-main\"}}\n",
    );
    // briefed at develop-to-main: the tier its hand-in is judged by (477 T313)
    brief(&fx, &tree, "fix");
    let said = hand(&fx, &tree, "449 T1: the work");
    refused_by_the_first_pass(&fx, &said, "review-tier is develop-to-main (the task's brief line): the commit's message carries no Decisions: list");
    assert!(
        !said.stderr.contains(UNREVIEWED) && !said.stderr.contains(NO_APPROACH),
        "{}",
        said.stderr
    );
    landed(&hand(&fx, &tree, listed));
    let body = git(
        &fx.root,
        &["log", "-1", "--format=%B", &format!("{REFS_DONE}449-T1")],
    );
    has(&body, "Decisions:\n- the knob's default: the GM's words");
}
