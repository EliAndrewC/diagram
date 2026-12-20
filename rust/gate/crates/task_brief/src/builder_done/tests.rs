// `make builder-done` on a real repository and its pool (feature 451 T394): a builder's tree committed, kept under its ref and
// released in one call, the commit outliving the tree's next handout; each refusal with nothing done; a guard file with and
// without `GUARD=`; a bundle; a done ref never written over while its commit waits on its carry, but by a hold whose handout built
// on it (461 T09), and its task's next handout building on it - or, with no apply program, handed no tree until then (451 T398).

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git, put};
use l7r_gate_core::write_executable;
use l7r_gate_core::Reply;

use serde_json::{json, Value};

use super::{guard_file, quoted, run, trailer};
use crate::builder_tree::{self, Env};
use crate::world::{common_of, env, layout_world, pool_of, words};

// The fixture's coordinator's tree in the new layout, `*.profraw` ignored as the project ignores it, its environment, and the tree
// `tasks` took (under `.worktrees/` beside it).
pub(super) fn held(tag: &str, tasks: &str) -> (l7r_base::tempdir::TempDir, PathBuf, Env, PathBuf) {
    let (dir, root) = layout_world(tag);
    commit(&root, ".gitignore", "*.profraw\n");
    let mut e = env(&dir);
    e.prewarm = false;
    let took = builder_tree::run(&words(&["take", tasks, "9001"]), &root, &e);
    let tree = PathBuf::from(took.stdout.trim());
    assert!(tree.is_dir());
    (dir, root, e, tree)
}

fn done(root: &Path, e: &Env, tasks: &str, msg: &str, guard: &str) -> Reply {
    run(&words(&[tasks, "9001"]), root, e, msg, guard)
}

fn refs(root: &Path) -> String {
    git(
        root,
        &["for-each-ref", "--format=%(refname)", "refs/l7r/done"],
    )
}

fn list(root: &Path, e: &Env) -> String {
    builder_tree::run(&words(&["list"]), root, e).stdout
}

#[test]
fn a_tree_is_committed_kept_and_released_in_one_call_and_its_commit_outlives_the_next_handout() {
    let (_dir, root, e, b1) = held("done-one", "T01");
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert!(list(&root, &e).ends_with("builder-trees: no done commit waits on its carry\n"));
    put(&b1, "scripts/a.py", "x = 2\n");
    put(&b1, "scripts/new.py", "y = 1\n");
    put(&b1, "default_1.profraw", "");
    put(&b1, "rust/x/default_2.profraw", "");
    put(&b1, "rust/x/kept.profraw", "");
    let said = done(&b1, &e, "T01", " 9001 T01: the reader reads\n", "");
    assert_eq!(said.code, 0);
    // the commit: the builder's work on the clone's HEAD, the subject and the trailer, under a ref of its own
    let sha = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    assert_eq!(
        git(&root, &["log", "-1", "--format=%P%n%B", &sha]),
        format!("{head}\n9001 T01: the reader reads\n\n{}", trailer())
    );
    assert_eq!(
        git(&root, &["show", "--name-only", "--format=", &sha]),
        "scripts/a.py\nscripts/new.py"
    );
    // the stray profile files went, another ignored file stayed
    assert!(
        !b1.join("default_1.profraw").exists() && !b1.join("rust/x/default_2.profraw").exists()
    );
    assert!(b1.join("rust/x/kept.profraw").exists());
    // the clone is untouched, the tree free and back at the clone's HEAD
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), head);
    assert!(pool_of(&root)[0].free());
    assert_eq!(git(&b1, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&b1, &["status", "--porcelain"]), "");
    assert!(!b1.join("scripts/new.py").exists());
    // the pool's log: the done line with its commit, then the release
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let lines: Vec<serde_json::Value> = log
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let at = lines.len() - 2;
    assert_eq!(
        (
            &lines[at]["event"],
            &lines[at]["commit"],
            &lines[at]["detail"]
        ),
        (
            &serde_json::json!("done"),
            &serde_json::json!(sha),
            &serde_json::json!("9001 T01")
        )
    );
    assert_eq!(lines[at]["tree"], serde_json::json!(b1));
    assert_eq!(lines[at + 1]["event"], "release");
    // what it prints: the commit, the release, then the next dispatch BEFORE the carry, the carry last
    let carry = format!("make carry FROM={} COMMIT={sha}", b1.display());
    assert!(
        said.stdout.contains("committed as") && said.stdout.contains("is free (9001 T01 released)")
    );
    // 470 T17: the feature has no queue.txt - step 1 is the policy's ranking, never a missing-file error
    assert!(!said.stdout.contains("No such file"), "{}", said.stdout);
    let brief = said.stdout.find("  1. ").unwrap();
    assert!(brief < said.stdout.find(&carry).unwrap());
    // 451 T450: the landing carries the commit; make carry is named for a carry by hand or a stopped one
    let land = format!("  2. make land F=9001 T=\"T01\" NOTE=\"<what was verified>\" - it carries this commit first (by hand, or where a carry stopped: {carry})\n");
    assert!(said.stdout.ends_with(&land), "{}", said.stdout);
    let order = "the next dispatch FIRST, the landing after it";
    assert!(said.stdout.contains(order));
    // the reader: the commit done and not yet carried, with its carry
    let listed = list(&root, &e);
    assert!(listed.contains("builder-trees: commits done and not yet carried into"));
    assert!(listed.contains(&format!(
        "  {}  9001-T01  9001 T01: the reader reads\n    {carry}\n",
        &sha[..10]
    )));
    // the tree's next handout: the done commit is still there to carry
    commit(&root, "scripts/later.py", "w = 1\n");
    let next = builder_tree::run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(PathBuf::from(next.stdout.trim()), b1);
    assert_eq!(git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]), sha);
    git(&root, &["cherry-pick", &sha]);
    assert_eq!(
        std::fs::read_to_string(root.join("scripts/new.py")).unwrap(),
        "y = 1\n"
    );
    // carried: the reader lets it go, and the next done drops its ref
    assert!(list(&root, &e).ends_with("builder-trees: no done commit waits on its carry\n"));
    put(&b1, "scripts/b.py", "z = 1\n");
    assert_eq!(done(&root, &e, "T02", "9001 T02: the second", "").code, 0);
    assert_eq!(refs(&root), "refs/l7r/done/9001-T02");
    // a done ref the log names no tree for is carried from the clone
    std::fs::remove_file(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(list(&root, &e).contains(&format!("make carry FROM={} COMMIT=", root.display())));
}

// A refusal with nothing done: its words, the tree still held with its work uncommitted, no ref.
fn refused(root: &Path, said: &Reply, why: &str) {
    assert_eq!(said.code, 2);
    assert!(said.stderr.contains(why));
    assert_eq!(said.stdout, "");
    assert!(!pool_of(root)[0].free());
    assert_eq!(refs(root), "");
}

#[test]
fn each_refusal_leaves_the_tree_held_and_nothing_committed() {
    let (dir, root, e, b1) = held("done-refused", "T01");
    let none: &[&str] = &[];
    let usage = run(&words(none), &root, &e, "m", "");
    refused(
        &root,
        &usage,
        "usage: make builder-done T=<task(s)> F=<n> MSG=",
    );
    let unnamed = run(&words(&["T01"]), &root, &e, "m", "");
    refused(&root, &unnamed, "F=<feature>");
    refused(
        &root,
        &done(&root, &e, "T01", " ", ""),
        "MSG is the commit's subject, one line",
    );
    refused(
        &root,
        &done(&root, &e, "T01", "a\nb", ""),
        "MSG is the commit's subject, one line",
    );
    refused(
        &root,
        &done(&root, &e, "T01", "m", "why"),
        "GUARD needs a reason of two words or more",
    );
    refused(
        &root,
        &done(&root, &e, "T07", "m", ""),
        "9001 T07 holds no pool tree",
    );
    let outside = run(&words(&["T01", "9001"]), &dir, &e, "m", "");
    assert_eq!(
        (outside.code, outside.stderr.as_str()),
        (2, "builder-done: not in a git repository\n")
    );
    // nothing to commit
    refused(&root, &done(&root, &e, "T01", "m", ""), "nothing to commit");
    // a conflict's markers in a changed file
    // Asserts CONFLICT_MARKERS_NEVER_STAGED.tool_commits.
    put(
        &b1,
        "scripts/a.py",
        "<<<<<<< ours\nx = 2\n=======\nx = 3\n>>>>>>> theirs\n",
    );
    let marked = done(&root, &e, "T01", "m", "");
    refused(&root, &marked, "a conflict's markers stand in scripts/a.py");
    put(&b1, "scripts/a.py", "x = 2\n");
    // a cherry-pick left unfinished
    let git_dir = PathBuf::from(git(&b1, &["rev-parse", "--absolute-git-dir"]));
    std::fs::write(git_dir.join("CHERRY_PICK_HEAD"), "x\n").unwrap();
    let picking = done(&root, &e, "T01", "m", "");
    refused(
        &root,
        &picking,
        "holds an unfinished cherry-pick (CHERRY_PICK_HEAD)",
    );
    std::fs::remove_file(git_dir.join("CHERRY_PICK_HEAD")).unwrap();
    assert_eq!(git(&b1, &["status", "--porcelain"]), "M scripts/a.py");
    // a bundle's tree is done by the whole bundle
    let b2 = builder_tree::run(&words(&["take", "T02,T03", "9001"]), &root, &e);
    put(Path::new(b2.stdout.trim()), "scripts/c.py", "c = 1\n");
    let part = done(&root, &e, "T02", "m", "");
    refused(
        &root,
        &part,
        "is held by 9001 T02,T03: make builder-done T=T02,T03 F=9001",
    );
    // a tree gone from disk
    std::fs::remove_dir_all(b2.stdout.trim()).unwrap();
    let gone = done(&root, &e, "T03,T02", "m", "");
    refused(&root, &gone, "is gone from disk");
}

#[test]
fn an_unmerged_path_is_refused() {
    let (_dir, root, e, b1) = held("done-unmerged", "T01");
    commit(&root, "scripts/a.py", "x = 5\n");
    let theirs = git(&root, &["rev-parse", "HEAD"]);
    commit(&b1, "scripts/a.py", "x = 7\n");
    let picked = l7r_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&b1)
            .args(["cherry-pick", &theirs]),
    )
    .unwrap();
    assert!(!picked.status.success());
    // the markers resolved by hand, the pick's own marker gone, the path never added
    put(&b1, "scripts/a.py", "x = 7\n");
    let git_dir = PathBuf::from(git(&b1, &["rev-parse", "--absolute-git-dir"]));
    std::fs::remove_file(git_dir.join("CHERRY_PICK_HEAD")).unwrap();
    let said = done(&root, &e, "T01", "m", "");
    refused(&root, &said, "an unmerged path stands: scripts/a.py");
}

#[test]
fn a_guard_file_is_committed_only_with_its_reason_and_the_refusal_prints_the_re_run() {
    let (_dir, root, e, b1) = held("done-guard", "T01");
    put(&b1, "Makefile", "all:\n");
    put(&b1, "scripts/hooks/x-hooks.sh", "#!/bin/sh\n");
    let bare = done(&root, &e, "T01", "9001 T01: it's built", "");
    refused(
        &root,
        &bare,
        "changes a guard file (Makefile, scripts/hooks/x-hooks.sh)",
    );
    assert!(
        bare.stderr.contains("  make builder-done T=T01 F=9001 MSG='9001 T01: it'\\''s built' GUARD=\"<what the guard-file edit does, and why it is legitimate>\"\n"));
    let said = done(
        &root,
        &e,
        "T01",
        "9001 T01: it's built",
        " adding an operation ",
    );
    assert_eq!(said.code, 0);
    assert_eq!(
        git(
            &root,
            &["log", "-1", "--format=%B", "refs/l7r/done/9001-T01"]
        ),
        format!(
            "9001 T01: it's built\nGUARD_EDIT_OK: adding an operation\n\n{}",
            trailer()
        )
    );
    assert_eq!(quoted("a b"), "'a b'");
    for held in [
        "Makefile",
        "rust/x/Makefile",
        "scripts/gates/a-hooks.sh",
        ".claude/settings.json",
        "tests/rolls.py",
        "docs/settings/switches.json",
        "docs/settings/work-budget.json",
        "rust/guard/src/guards/a.rs",
        "rust/guard/shared/src/lib.rs",
        "rust/guard/Cargo.toml",
        "rust/guard/shared/Cargo.toml",
        "rust/guard/shared/queue/src/handout.rs",
        "rust/guard/shared/queue/Cargo.toml",
        "scripts/hooks/l7r-guard.sh",
        "scripts/hooks/l7r-hook",
    ] {
        assert!(guard_file(held));
    }
    for free in [
        "tests/hooks/test-a-hooks.sh",
        "scripts/tests/hooks/test-a-hooks.sh",
        "rust/guard/src/guards/a/tests.rs",
        "rust/guard/src/tests/fixture.txt",
        "rust/gate/src/lib.rs",
        "docs/Makefile.md",
        "scripts/gates/review-gate.sh",
    ] {
        assert!(!guard_file(free));
    }
}

// 467 T23: `guard_file` is the guard's own list, read from `l7r_base`, not a copy of it. The copy's test-file rule (`/tests/`
// anywhere) freed a guard source the guard holds (its rule: `/tests/` then no space to the end), so make builder-done committed it
// with no `GUARD_EDIT_OK:` line while an Edit of it was refused.
#[test]
fn guard_file_is_the_guard_s_own_list() {
    for rel in [
        "rust/guard/src/tests/a b.rs",
        "rust/guard/src/guards/a.rs",
        "rust/guard/src/guards/a/tests.rs",
        "tests/hooks/test-a-hooks.sh",
        "Makefile",
        "docs/Makefile.md",
    ] {
        let (got, want) = (
            guard_file(rel),
            l7r_base::guard_files::named(&format!("/{rel}")),
        );
        assert_eq!(got, want, "{rel}");
    }
    assert!(guard_file("rust/guard/src/tests/a b.rs"));
}

#[test]
fn a_task_built_here_beside_the_held_one_gets_its_done_ref_and_the_done_line_s_also() {
    // 468 T161: a `Built here: T02` line (what `ALSO=T02` writes) keeps T02 under its own done ref, on the done line's `also`
    let (dir, root) = layout_world("done-also");
    let mut e = env(&dir);
    e.prewarm = false;
    let took = builder_tree::run(&words(&["take", "T01", "77"]), &root, &e);
    let b1 = PathBuf::from(took.stdout.trim());
    put(&b1, "scripts/n.py", "n = 1\n");
    let msg = "77 T01: the fix\n\nBuilt here: T02 - its flag";
    let said = run(&words(&["T01", "77"]), &root, &e, msg, "");
    assert_eq!(said.code, 0, "{}", said.stdout);
    let sha = git(&root, &["rev-parse", "refs/l7r/done/77-T01"]);
    assert_eq!(git(&root, &["rev-parse", "refs/l7r/done/77-T02"]), sha);
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let done: Value = log
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .rfind(|l| l["event"] == "done")
        .unwrap();
    assert_eq!(done["also"], json!(["T02"]));
}

#[test]
fn a_bundle_is_one_commit_under_a_ref_for_each_task() {
    let (dir, root) = layout_world("done-bundle");
    let mut e = env(&dir);
    e.prewarm = false;
    let took = builder_tree::run(&words(&["take", "T01,T02", "77"]), &root, &e);
    let b1 = PathBuf::from(took.stdout.trim());
    put(&b1, "scripts/n.py", "n = 1\n");
    let said = run(
        &words(&["T02 T01", "77"]),
        &root,
        &e,
        "77 T01 T02: both",
        "",
    );
    assert_eq!(said.code, 0);
    let sha = git(&root, &["rev-parse", "refs/l7r/done/77-T01"]);
    assert_eq!(git(&root, &["rev-parse", "refs/l7r/done/77-T02"]), sha);
    assert!(pool_of(&root)[0].free());
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(log.contains("\"detail\":\"77 T01,T02\"") && log.contains("\"event\":\"done\""));
    // no feature directory to name: no queue to read
    let unnamed = format!("  1. no next dispatch named: no feature 77 in this tree ({}) - make queue-add T=<task(s)> KIND=<kind> F=77 starts the queue\n", root.display());
    assert!(said.stdout.contains(&unnamed), "{}", said.stdout);
    let listed = list(&root, &e);
    assert!(listed.contains(&format!(
        "  {}  77-T01, 77-T02  77 T01 T02: both\n",
        &sha[..10]
    )));
}

#[test]
fn a_done_commit_not_yet_carried_is_never_written_over() {
    let (_dir, root, e, b1) = held("done-twice", "T01");
    // a done commit of T01 the clone's HEAD does not hold, while T01 holds the tree: a ref written by hand, as a tree held some
    // other way than a handout would leave it (a handout builds on the commit and logs it, 461 T09: this hold logged none)
    // (its subject its own: a commit is told carried by its author's second and its subject, and the fixture's commits share both)
    put(&b1, "scripts/n.py", "n = 1\n");
    git(&b1, &["add", "-A"]);
    git(&b1, &["commit", "-qm", "9001 T01: the build half"]);
    let first = git(&b1, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/l7r/done/9001-T01", &first]);
    put(&b1, "scripts/o.py", "o = 1\n");
    let said = done(&root, &e, "T01", "9001 T01: the closing half", "");
    assert_eq!(said.code, 2);
    assert!(said.stderr.contains(&format!(
        "builder-done: refused - nothing done: refs/l7r/done/9001-T01 ({}, \"9001 T01: the build half\") is done and not yet carried - carry it first: make carry FROM={} COMMIT={first}\n",
        &first[..10],
        root.display()
    )));
    assert_eq!(git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]), first);
    assert!(!pool_of(&root)[0].free() && b1.join("scripts/o.py").exists());
    // carried: the second commit takes the ref
    git(&root, &["cherry-pick", &first]);
    assert_eq!(
        done(&root, &e, "T01", "9001 T01: the closing half", "").code,
        0
    );
    let second = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    assert_ne!(second, first);
    assert_eq!(
        git(&root, &["log", "-1", "--format=%s", &second]),
        "9001 T01: the closing half"
    );
}

#[test]
fn another_tasks_done_keeps_the_ref_of_a_commit_that_waits_and_deletes_a_carried_ones() {
    let (_dir, root, e, b1) = held("done-waits", "T01");
    // (each commit's subject its own: a commit is told carried by its author's second and its subject)
    put(&b1, "scripts/n.py", "n = 1\n");
    assert_eq!(done(&root, &e, "T01", "9001 T01: waits", "").code, 0);
    let first = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    // T02's done while T01's commit waits on its carry: T01's ref is kept beside T02's
    let done_in_turn = |task: &str, file: &str, subject: &str| {
        let took = builder_tree::run(&words(&["take", task, "9001"]), &root, &e);
        assert_eq!(Path::new(took.stdout.trim()), b1);
        put(&b1, file, "o = 1\n");
        assert_eq!(done(&root, &e, task, subject, "").code, 0);
    };
    done_in_turn("T02", "scripts/o.py", "9001 T02: carried next");
    assert_eq!(
        refs(&root),
        "refs/l7r/done/9001-T01\nrefs/l7r/done/9001-T02"
    );
    // T02's commit carried, T01's still not: T03's done deletes T02's ref and keeps T01's, at the commit it named
    let second = git(&root, &["rev-parse", "refs/l7r/done/9001-T02"]);
    git(&root, &["cherry-pick", &second]);
    done_in_turn("T03", "scripts/p.py", "9001 T03: the last");
    assert_eq!(
        refs(&root),
        "refs/l7r/done/9001-T01\nrefs/l7r/done/9001-T03"
    );
    assert_eq!(git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]), first);
    assert!(list(&root, &e).contains(&format!("  {}  9001-T01  9001 T01: waits\n", &first[..10])));
}

// A stand-in for the no-commit carry's door (`l7r-gate land --carry --no-commit "" <sha>`, 461 T05), its words for the `Env`: it
// writes the tree it ran in and its arguments to `apply.sh.args` beside it, then runs `body`.
fn applier(dir: &Path, body: &str) -> Vec<String> {
    let at = dir.join("apply.sh");
    write_executable(
        &at,
        &format!("#!/bin/sh\nprintf '%s\\n' \"$(git rev-parse --show-toplevel)\" \"$@\" > \"$0.args\"\n{body}\n"),
    );
    [&*at.to_string_lossy(), "land", "--carry", "--no-commit"]
        .map(str::to_owned)
        .to_vec()
}

#[test]
fn a_commit_git_refuses_leaves_nothing_staged_and_the_tree_held() {
    let (_dir, root, e, b1) = held("done-hook", "T01");
    // the handout set core.hooksPath to the tree's own scripts/git-hooks (477 T665): the stand-in hook is named there
    git(
        &root,
        &[
            "config",
            "core.hooksPath",
            &common_of(&root).join("hooks").to_string_lossy(),
        ],
    );
    std::fs::create_dir_all(common_of(&root).join("hooks")).unwrap();
    write_executable(
        &common_of(&root).join("hooks/pre-commit"),
        "#!/bin/sh\necho the hook says no >&2\nexit 1\n",
    );
    put(&b1, "scripts/n.py", "n = 1\n");
    let said = done(&root, &e, "T01", "m", "");
    assert_eq!(said.code, 1);
    assert!(said.stderr.contains("git commit failed") && said.stderr.contains("the hook says no"));
    assert_eq!(git(&b1, &["status", "--porcelain"]), "?? scripts/n.py");
    assert!(!pool_of(&root)[0].free());
    assert_eq!(refs(&root), "");
}

// THE NEXT DISPATCH IS THE QUEUE'S (451 T313, T395): the first READY entry that overlaps no task in flight, with its command;
// the task just done reads as built and is never named again; no entry to hand out says why.
#[test]
fn the_next_dispatch_is_the_queue_s_next_entry() {
    let (_dir, root, e, b1) = held("done-queue", "T01");
    put(&root, "specs/9001-x/queue.txt", "T01 fix files=scripts/a.py\nT02 fix files=scripts/a.py\nT03 fix jobs=2 crates=rust/x files=-\n");
    builder_tree::run(&words(&["take", "T02", "9001"]), &root, &e);
    put(&b1, "scripts/a.py", "x = 2\n");
    let said = done(&b1, &e, "T01", "9001 T01: one", "");
    assert_eq!(said.code, 0);
    let sha = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    let want = format!("  1. make builder-brief T=T03 F=9001 KIND=fix JOBS=2 CRATE=\"rust/x\" ENTRY=1   (9001 T03, line 3 of specs/9001-x/queue.txt: the scheduling policy's pick - feature 9001 (share))\n  2. make land F=9001 T=\"T01\" NOTE=\"<what was verified>\" - it carries this commit first (by hand, or where a carry stopped: make carry FROM={} COMMIT={sha})\n", b1.display());
    assert!(said.stdout.ends_with(&want), "{}", said.stdout);
    // T03 handed out and T02 done: nothing is left to hand out, and T01, built, is not offered again
    builder_tree::run(&words(&["take", "T03", "9001"]), &root, &e);
    let b2 = pool_of(&root)[1].tree.clone();
    put(&b2, "scripts/b.py", "y = 2\n");
    let said = done(&b2, &e, "T02", "9001 T02: two", "");
    assert_eq!(said.code, 0);
    let none = "  1. no next dispatch: the queue is empty: each entry is landed, built or in flight (make queue F=9001)\n";
    assert!(said.stdout.contains(none), "{}", said.stdout);
}

// 451 T313's round-3 ruling, by the scheduling policy since 461 T82: step 1 names a READY performance entry of another active
// feature's queue before the done task's own feature's first pick, and an open performance task no queue line names first where no
// listed work of its class stands before it.
#[test]
fn the_next_dispatch_prefers_performance_work_of_any_queue() {
    let (_dir, root, e, b1) = held("done-any-queue", "T01");
    put(
        &root,
        "specs/9001-x/queue.txt",
        "T01 fix files=scripts/a.py\nT02 fix files=docs/a.md\n",
    );
    put(&root, "specs/9002-y/spec.md", "**Status**: In progress\n");
    put(
        &root,
        "specs/9002-y/tasks.md",
        "- [ ] T05 [perf] split the suite\n- [ ] T06 [perf] the faster gate\n",
    );
    put(&root, "specs/9002-y/queue.txt", "T05 fix files=docs/b.md\n");
    put(
        &common_of(&root),
        "task-starts.jsonl",
        "{\"feature\": \"9002-y\", \"task\": \"T05\", \"utc\": \"2026-11-27T01:00:00Z\"}\n",
    );
    put(&b1, "scripts/a.py", "x = 2\n");
    let said = done(&b1, &e, "T01", "9001 T01: one", "");
    assert_eq!(said.code, 0);
    // 461 T81 D9: a listed performance entry ranks before an unlisted performance task of its feature, so T06 is named after T05
    let want = "  1. make builder-brief T=T05 F=9002 KIND=fix ENTRY=1   (9002 T05, line 1 of specs/9002-y/queue.txt: the scheduling policy's pick - class perf first, then feature 9002 (share))\n  2. make land F=9001 T=\"T01\"";
    assert!(said.stdout.contains(want), "{}", said.stdout);
    // the other queue's performance entry lined and waiting, T06's too: the done task's own feature's pick
    put(
        &root,
        "specs/9002-y/queue.txt",
        "T05 fix files=docs/b.md waits=GM\nT06 fix files=- waits=GM\n",
    );
    // 468 T90: a waits=GM holds only while an open GM question names its task
    let asked = "{\"kind\": \"question\", \"status\": \"owed\", \"question\": \"T05 and T06?\"}\n";
    put(&root, "specs/9002-y/gm-review.jsonl", asked);
    let p = crate::builder_tree::pool(&root).unwrap();
    let next = crate::builder_queue::dispatch(&p, "9001");
    let own =
        next.starts_with("make builder-brief T=T02 F=9001 KIND=fix ENTRY=1   (9001 T02, line 2 of");
    assert!(own, "{next}");
    // the done task's feature holds no queue: said, and another queue's pick still named
    put(
        &root,
        "specs/9002-y/queue.txt",
        "T05 fix files=docs/b.md\nT06 fix files=- waits=GM\n",
    );
    let next = crate::builder_queue::dispatch(&p, "77");
    let named = next.starts_with("no next dispatch named: no feature 77 in this tree (")
        && next.contains("\n     make builder-brief T=T05 F=9002 KIND=fix ENTRY=1   (9002 T05");
    assert!(named, "{next}");
    // no queue anywhere, and the feature's queue missing: said, and the unlisted pick named by its brief after it (461 T178)
    std::fs::remove_file(root.join("specs/9002-y/queue.txt")).unwrap();
    // its open GM question gone too: a task a question names is never the unlisted pick
    std::fs::remove_file(root.join("specs/9002-y/gm-review.jsonl")).unwrap();
    std::fs::remove_file(root.join("specs/9001-x/queue.txt")).unwrap();
    let next = crate::builder_queue::dispatch(&p, "9001");
    // 470 T17: a feature with no queue.txt is no error - the policy's pick (here an unlisted task) is step 1 itself, and no
    // missing-file error is printed
    let pick = "make builder-brief T=T05 F=9002 KIND=fix   (9002 T05, open in specs/9002-y/tasks.md with no queue line: the scheduling policy's pick - ";
    assert!(next.starts_with(pick), "{next}");
    let clean = !next.contains("No such file") && !next.contains("no next dispatch named");
    assert!(clean, "{next}");
    // and nothing ranked to hand out either: said as no next dispatch, by make builder-next's ranking, still no missing-file error
    put(
        &root,
        "specs/9002-y/tasks.md",
        "- [x] T05 [perf] split the suite\n- [x] T06 [perf] the faster gate\n",
    );
    put(&root, "specs/9001-x/tasks.md", "- [x] T01 done\n");
    let next = crate::builder_queue::dispatch(&p, "9001");
    let none = "no next dispatch: the scheduling policy ranks no work free to hand out, and feature 9001 has no queue.txt (make builder-next F=9001 names what each feature waits on)\n";
    assert!(next.starts_with(none), "{next}");
    assert!(!next.contains("No such file"), "{next}");
}

// 461 T11: the carried rule asked of another rev - a commit cherry-picked onto `origin/main` is held by its author's time and
// subject, one only on a side branch is not, a missing object is in none, and no commits ask nothing.
#[test]
fn held_by_asks_the_carried_rule_of_any_rev() {
    let dir = l7r_gate_core::ci::fixtures::repo("done-held-by");
    let root = dir.path();
    git(root, &["checkout", "-qb", "side"]);
    commit(root, "a.txt", "a\n");
    let picked = git(root, &["rev-parse", "HEAD"]);
    put(root, "b.txt", "b\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "only on the side"]);
    let side = git(root, &["rev-parse", "HEAD"]);
    git(root, &["checkout", "-q", "main"]);
    git(root, &["cherry-pick", &picked]);
    git(root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let missing = "0123456789abcdef0123456789abcdef01234567".to_owned();
    let short = picked.get(..10).unwrap().to_owned();
    let held = super::held_by(
        root,
        "origin/main",
        &[short.clone(), side.clone(), missing.clone()],
    );
    assert_eq!(held.into_iter().collect::<Vec<_>>(), vec![short.clone()]);
    // 470 T97: the subjects come from the same reads, under each full sha; a commit asked by its sha and its prefix held under both
    let (held, subjects) = super::held_and_subjects(
        root,
        "origin/main",
        &[short.clone(), picked.clone(), side.clone()],
    );
    assert_eq!(held, [short, picked.clone()].into_iter().collect());
    assert_eq!(
        subjects.get(&side).map(String::as_str),
        Some("only on the side")
    );
    assert_eq!(subjects.len(), 2, "{subjects:?}");
    assert!(subjects.contains_key(&picked));
    assert!(super::held_by(root, "origin/main", &[missing]).is_empty());
    assert!(super::held_by(root, "origin/main", &[]).is_empty());
}

#[test]
fn from_phase_two_s_base_builder_trees_lists_what_waits_on_the_lane() {
    // 461 T22, plan D8: carried is asked of origin/main, where the lane lands, not of the clone's HEAD
    let (_dir, root, mut e, b1) = held("done-lane-listed", "T01");
    put(&b1, "scripts/a.py", "x = 2\n");
    assert_eq!(done(&b1, &e, "T01", "9001 T01: the lane's", "").code, 0);
    let sha = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    // in the clone's HEAD but not on origin/main: carried at phase 1's base, waiting on the lane at phase 2's
    git(&root, &["cherry-pick", &sha]);
    assert!(list(&root, &e).ends_with("builder-trees: no done commit waits on its carry\n"));
    e.origin = true;
    let listed = list(&root, &e);
    assert!(listed.contains("builder-trees: commits done and not yet on origin/main, waiting on the lane (make builder-done kept each under refs/l7r/done/ or refs/heads/task/; make lane for where each stands): 1\n"));
    assert!(listed.ends_with(&format!(
        "  {}  9001-T01  9001 T01: the lane's\n",
        &sha[..10]
    )));
    // landed on origin/main: nothing waits
    git(&root, &["push", "-q", "origin", "main"]);
    assert!(list(&root, &e).ends_with(
        "builder-trees: no done commit waits on the lane (origin/main holds every one)\n"
    ));
}

mod agents;
mod at_base;
mod branch;
mod build_on;
mod delta;
mod ejected;
mod found;
mod gone;
mod layout;
mod lost;
mod marks;
mod repair_held;
mod repairs;
mod subset;
mod unread;
mod whole;

// 461 T136, plan D21's table: a done commit HEAD holds by its history but the lane's log reads EJECTED (reverted on a shared
// branch, its commit kept in the ancestry) is still uncarried - `lane_log::held_and_not_ejected`, asked before "carried".
#[test]
fn an_ejected_done_commit_held_by_head_is_still_uncarried() {
    let (_dir, root) = layout_world("done-ejected");
    let head = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/l7r/done/9001-T04", &head]);
    let tasks = vec!["T04".to_owned()];
    assert!(super::to_carry(&root, "specs/9001-x", &tasks)
        .unwrap()
        .is_empty());
    let common = PathBuf::from(git(
        &root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    ));
    let eject = json!({"batch": "check-1", "change": head, "repair": "r1", "why": "red"});
    l7r_lane::lane_log::write::append(&common, "2026-11-28T00:00:00Z", "eject", &eject).unwrap();
    assert_eq!(
        super::to_carry(&root, "specs/9001-x", &tasks).unwrap(),
        vec![(head, vec!["refs/l7r/done/9001-T04".to_owned()])]
    );
}

// lane-72's fix-up r112: a tree whose git directory git cannot name refuses the commit, nothing done, and says to run it again.
#[test]
fn a_tree_git_cannot_name_refuses_its_commit_with_nothing_done() {
    let d = l7r_base::tempdir::TempDir::new("builder-done-unfit-lone");
    let lone = d.path().join("lone");
    std::fs::create_dir_all(&lone).unwrap();
    let tasks = vec!["T1".to_owned()];
    let ask = super::Ask {
        tasks: &tasks,
        feature: "463",
        subject: "s",
        body: "",
        guard: "",
    };
    let said = super::unfit(&lone, &ask).unwrap_or_default();
    assert!(said.contains("refused - nothing done"), "{said}");
}

// RED FIRST (468 T104): a task its builder found already built ends with a `withdrawn` line on the pool's log, no done ref, the
// tree released and one line for the session (`Found::withdrawn`, which the land crate's `hand_in/already_built.rs` calls).
#[test]
fn a_withdrawn_task_s_tree_is_logged_released_and_said_in_one_line() {
    let (_dir, root, e, tree) = held("builder-done-withdrawn", "T01");
    let f = super::found(&words(&["T01", "9001"]), &tree, "withdrawn", "").unwrap();
    let said = f.withdrawn(
        "0123456789abcdef",
        "commit 0123abcd holds it",
        ", staging moved to it",
    );
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let want = format!("builder-done: 9001 T01 withdrawn as already built, committed as 0123456789, staging moved to it; {} freed - nothing owed\n", tree.display());
    assert_eq!(said.stdout, want);
    assert!(refs(&root).is_empty());
    assert!(!list(&root, &e).contains("9001 T01"), "{}", list(&root, &e));
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let line = log
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .rfind(|l| l["event"] == "withdrawn")
        .unwrap();
    assert_eq!(
        (&line["commit"], &line["evidence"]),
        (
            &json!("0123456789abcdef"),
            &json!("commit 0123abcd holds it")
        )
    );
}

// RED FIRST (468 T143): a lane repair its builder found already built, answered moot, ends with a `withdrawn` line naming the
// repair (no commit, no done ref), the tree released and one line for the session (`Found::mooted`).
#[test]
fn a_mooted_repair_s_tree_is_logged_released_and_said_in_one_line() {
    let (_dir, root, e, tree) = held("builder-done-mooted", "T01");
    let f = super::found(&words(&["T01", "9001"]), &tree, "mooted", "").unwrap();
    let said = f.mooted(
        "r9",
        "fixed by 9b15",
        "repair-moot: r9 answered moot (on staging)\n",
        "nothing owed",
    );
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    let want = format!("builder-done: repair r9 answered moot as already built (repair-moot: r9 answered moot (on staging)); {} freed - nothing owed\n", tree.display());
    assert_eq!(said.stdout, want);
    assert!(refs(&root).is_empty());
    assert!(!list(&root, &e).contains("9001 T01"), "{}", list(&root, &e));
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let line = log
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .rfind(|l| l["event"] == "withdrawn")
        .unwrap();
    assert_eq!(
        (&line["moot"], &line["evidence"], &line["commit"]),
        (&json!("r9"), &json!("fixed by 9b15"), &Value::Null)
    );
}

// The two command lines this crate owns, reached from their own crate (the `task` crate's dispatch test reaches them only through
// its `cli`): `builder-done` with no tasks says its usage, `queue-add` with no entry is refused.
#[test]
fn the_hand_in_s_and_the_queue_s_command_lines_answer_bare() {
    let dir = l7r_gate_task_base::testkit::repo("brief-clis");
    let root = crate::world::into_layout(&l7r_gate_task_base::testkit::root_of(&dir));
    let done = super::cli(&[], &root);
    assert!(
        done.stderr.starts_with("usage: make builder-done"),
        "{}",
        done.stderr
    );
    let queue = crate::builder_queue::cli("queue-add", &[], &root);
    assert!(
        queue.stderr.starts_with("queue-add: refused - "),
        "{}",
        queue.stderr
    );
}
