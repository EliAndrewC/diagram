// THE HAND-IN ON REAL GIT, END TO END (491 T35; plan D4: at most five a module): a repository, its pool and its handouts, for what
// the module's tests on values (`bare.rs`) cannot see - that the git words the doors run do what the module reads them as. Each
// one's time and reason is a row of `specs/491-fast-tests/kept-slow/T35.tsv`.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git, put};
use l7r_gate_core::{write_executable, Reply};

use super::super::{run, trailer};
use crate::builder_tree::{self, Env};
use crate::world::{common_of, env, layout_world, pool_of, words};

// The fixture's coordinator's tree in the new layout, `*.profraw` ignored as the project ignores it, its environment, and the tree
// `tasks` took (under `.worktrees/` beside it).
fn held(tag: &str, tasks: &str) -> (l7r_base::tempdir::TempDir, PathBuf, Env, PathBuf) {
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

// The clone's knob `hand-in-ref` set to `value`, as `make tiers SET=` sets it.
fn hand_in_ref(root: &Path, value: &str) {
    let by = l7r_lane::tiers::By {
        why: "463 T158's test",
        who: "test",
        utc: "2026-12-05T04:00:00Z",
    };
    l7r_lane::tiers::set(root, l7r_lane::tiers::HAND_IN_REF, value, by).unwrap();
}

// The ref `tree`'s HEAD names, "" where it stands detached.
fn on(tree: &Path) -> String {
    let mut cmd = std::process::Command::new("git");
    cmd.arg("-C").arg(tree).args(["symbolic-ref", "-q", "HEAD"]);
    let out = l7r_gate_core::spawn::output(&mut cmd).unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

const TWO: &str = "refs/heads/task/9001-T01+T02";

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

// 463 T158 (step 9, unit B1): at `hand-in-ref` `branch` a handout stands on its task branch at its base, a hand-in keeps its
// commit there in place of the done refs, and its release leaves the tree detached.
#[test]
fn at_branch_a_handout_stands_on_its_branch_and_a_hand_in_keeps_its_commit_there() {
    let (dir, root) = layout_world("done-at-branch");
    hand_in_ref(&root, "branch");
    let mut e = env(&dir);
    e.prewarm = false;
    let took = builder_tree::run(&words(&["take", "T01,T02", "9001"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    let tree = PathBuf::from(took.stdout.trim());
    assert_eq!(on(&tree), TWO);
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(git(&root, &["rev-parse", TWO]), head);
    assert!(
        took.stderr.contains("on its task branch task/9001-T01+T02"),
        "{}",
        took.stderr
    );
    put(&tree, "scripts/n.py", "n = 1\n");
    let said = done(&root, &e, "T01,T02", "9001 T01: on its branch", "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    let sha = git(&root, &["rev-parse", TWO]);
    assert_ne!(sha, head);
    assert_eq!(
        git(&root, &["log", "-1", "--format=%s", &sha]),
        "9001 T01: on its branch"
    );
    assert!(
        said.stdout.contains(&format!("kept at {TWO}\n")),
        "{}",
        said.stdout
    );
    assert_eq!(refs(&root), "");
    assert_eq!(on(&tree), "");
}

// 463 T158: a release at `branch` detaches the tree even where it is left holding uncommitted work, so no free tree stands on a
// branch the carry deletes. 477 T13: it drops the task branch still at its hold's start - no hand-in on it - so the next handout of
// those tasks reads no done commit there (2026-12-06: `make builder-brief T=T11,T12 F=477` tried to carry the staging merge
// 74970b15a7 such a branch was left at). A branch holding a hand-in's commit outlives its release:
// `at_branch_a_handout_stands_on_its_branch_and_a_hand_in_keeps_its_commit_there`.
#[test]
fn a_release_detaches_its_tree_and_drops_a_task_branch_still_at_its_start() {
    let (dir, root) = layout_world("release-at-branch");
    hand_in_ref(&root, "branch");
    let mut e = env(&dir);
    e.prewarm = false;
    let took = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    let tree = PathBuf::from(took.stdout.trim());
    assert_eq!(on(&tree), "refs/heads/task/9001-T01");
    put(&tree, "scripts/a.py", "x = 9\n");
    let freed = builder_tree::run(&words(&["release", "T01", "9001"]), &root, &e);
    assert!(freed.stdout.contains("left as it is"), "{}", freed.stdout);
    assert_eq!(on(&tree), "");
    assert_eq!(git(&tree, &["status", "--porcelain"]), "M scripts/a.py");
    assert_eq!(git(&root, &["for-each-ref", "refs/heads/task/"]), "");
}

// The lane's files for one ejected change of T01: its repair entry and its `eject` line.
fn ejected(root: &Path, sha: &str) {
    let lane = common_of(root).join("l7r-lane");
    put(&lane, "repairs.jsonl", &format!("{{\"utc\": \"2026-11-26T12:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"fix\", \"ejected\": [\"{sha}\"], \"batch\": \"9001-1\", \"why\": \"red\", \"units\": [\"rust/x test\"], \"attempt\": \"/c/.git/l7r-lane/attempts/9001-1-1.log\"}}\n"));
    put(&lane, "lane.jsonl", &format!("{{\"utc\": \"2026-11-26T12:00:01Z\", \"event\": \"eject\", \"batch\": \"9001-1\", \"change\": \"{sha}\", \"repair\": \"r1\", \"why\": \"red\"}}\n"));
}

// 461 T16 (D7, US4): an ejected change's repair entry is the next dispatch, ahead of a READY queue entry; its brief names the
// gate's output and the change, its handout builds on the ejected commit, and its done answers the entry (`repair_of`) and
// supersedes the ejected ref - after which no command offers it again.
#[test]
fn a_repair_entry_is_dispatched_first_briefed_with_the_gate_s_output_and_answered_by_its_done() {
    let (dir, root, mut e, b1) = held("done-repair", "T01");
    e.apply = applier(&dir, "exec git cherry-pick -n \"$5\"");
    put(&b1, "scripts/n.py", "n = 1\n");
    assert_eq!(done(&root, &e, "T01", "9001 T01: the change", "").code, 0);
    let sha = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    ejected(&root, &sha);
    put(
        &root,
        "specs/9001-x/queue.txt",
        "T02 fix files=scripts/a.py\nT03 fix files=scripts/b.py\n",
    );
    // another builder's done: its step 1 names the repair before the queue's READY T03
    builder_tree::run(&words(&["take", "T02", "9001"]), &root, &e);
    put(&b1, "scripts/a.py", "a = 1\n");
    let said = done(&b1, &e, "T02", "9001 T02: two", "");
    assert_eq!(said.code, 0);
    let first = format!("  1. make builder-brief T=T01 F=9001 KIND=fix CRATE=\"rust/x\" REPAIR=r1   (9001 T01 (repair r1), the lane ejected {} from batch 9001-1 (red); the gate's output /c/.git/l7r-lane/attempts/9001-1-1.log - a FRESH builder, never one kept past its report: the scheduling policy's pick - an owed repair (r1) of the lane, its batch's critical path, first of all, then feature 9001 (share))\n", &sha[..10]);
    assert!(said.stdout.contains(&first), "{}", said.stdout);
    let brief = |a: &[&str]| crate::builder_brief::run(&words(a), &root, &e, "");
    // a repair no open entry has, or briefed as another task's, is refused before any tree is taken
    let none = brief(&["T01", "9001", "fix", "", "", "", "", "", "", "r9"]);
    assert!(
        none.stderr
            .starts_with("builder-brief: refused - REPAIR=r9 is no open repair entry of the lane"),
        "{}",
        none.stderr
    );
    let other = brief(&["T03", "9001", "fix", "", "", "", "", "", "", "r1"]);
    assert!(other.stderr.contains("REPAIR=r1 is 9001 T01 (repair r1) of kind fix, not this brief's: brief it as filed\n  make builder-brief T=T01 F=9001 KIND=fix CRATE=\"rust/x\" REPAIR=r1\n"), "{}", other.stderr);
    // 499 T77: the repair's task briefed with no REPAIR=, alone or in a bundle, is refused with the entry's command (r673's b1);
    // a task no open entry names is not held by it
    for t in ["T01", "T03,T01"] {
        let bare = brief(&[t, "9001", "fix"]);
        assert_eq!(bare.code, 2, "{}", bare.stderr);
        assert!(bare.stderr.starts_with("builder-brief: refused - 9001 T01 is a task of the lane's open repair 9001 T01 (repair r1): brief it with its REPAIR=, or its tick is refused for the ejection the repair answers (499 T77). Brief the entry as filed, a task beside it in a brief of its own:\n  make builder-brief T=T01 F=9001 KIND=fix CRATE=\"rust/x\" REPAIR=r1\n"), "{}", bare.stderr);
    }
    assert!(crate::builder_brief::repair_of::unbriefed(
        "9001",
        &["T03".to_owned(), "9002:T01".to_owned()],
        &common_of(&root)
    )
    .is_none());
    assert!(crate::builder_brief::repair_of::unbriefed(
        "9002",
        &["9001:T01".to_owned()],
        &common_of(&root)
    )
    .is_some());
    assert_eq!(pool_of(&root).iter().filter(|t| !t.free()).count(), 0);
    // the repair's brief: the gate's output and the change named, the ejected commit applied in the tree uncommitted
    let r = brief(&["T01", "9001", "fix", "", "", "rust/x", "", "", "", "r1"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let line = format!("REPAIR r1 (batch 9001-1, red): the lane ejected {}, applied in your tree uncommitted - fix it on top. Read first: the gate's output /c/.git/l7r-lane/attempts/9001-1-1.log\n", &sha[..10]);
    assert!(r.stdout.contains(&line), "{}", r.stdout);
    assert!(
        r.stderr
            .contains("builder-tree: it builds on refs/l7r/done/9001-T01"),
        "{}",
        r.stderr
    );
    // 462 T599: a repair's shape is its REPAIR line's, so no SHAPE line
    assert!(!r.stdout.contains("SHAPE:"), "{}", r.stdout);
    // still under the prefix guard's 2,000 characters with the repair's line (the fixture's checkout read as `/diagram`)
    let n = r
        .stdout
        .replace(
            &*common_of(&root).parent().unwrap().to_string_lossy(),
            "/diagram",
        )
        .chars()
        .count();
    assert!(n < 2000, "{n}\n{}", r.stdout);
    let tree = pool_of(&root)
        .into_iter()
        .find(|t| t.tasks == ["T01"])
        .unwrap()
        .tree;
    assert!(git(&tree, &["status", "--porcelain"]).contains("scripts/n.py"));
    // its done answers the entry and supersedes the ejected ref
    put(&tree, "scripts/n.py", "n = 2\n");
    let fixed = done(&root, &e, "T01", "9001 T01: the repair", "");
    assert_eq!(fixed.code, 0, "{}", fixed.stderr);
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let last = log
        .lines()
        .rfind(|l| l.contains("\"event\":\"done\""))
        .unwrap();
    assert!(last.contains("\"repair_of\":\"r1\""), "{last}");
    assert_ne!(git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]), sha);
    assert!(l7r_queue::builder_queue::repairs::open(&common_of(&root)).is_empty());
    assert!(!fixed.stdout.contains("REPAIR=r1"), "{}", fixed.stdout);
}

// 470 T85: a task's own done commit that no longer applies clean - its build half handed in a day before, the clone moved under it
// (470 T73 and T59, 2026-12-03 ~13:25Z and 13:44Z) - is handed out by its BRIEF with the conflict left in the tree for its builder,
// as an integrate repair's is (461 T95): before, the brief's handout put the tree back and refused, so no builder could be given the
// tree to resolve it. A measurement's words carry the keep beside its share; a bare `make builder-tree` is still refused, the carry
// named.
#[test]
fn a_brief_over_its_task_s_own_done_commit_in_conflict_hands_the_tree_out_with_the_conflict_in_it()
{
    let (dir, root, mut e, b1) = held("done-own-conflict", "T01");
    e.apply = applier(&dir, "exec git cherry-pick -n \"$5\"");
    put(&b1, "scripts/n.py", "n = 1\n");
    assert_eq!(
        done(&root, &e, "T01", "9001 T01: the build half", "").code,
        0
    );
    let first = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    // the clone moved under it: the build half no longer applies clean
    commit(&root, "scripts/n.py", "n = 3\n");
    let plain = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(plain.code, 2, "{}", plain.stderr);
    assert_eq!(git(&b1, &["status", "--porcelain"]), "");
    // RED FIRST: refused as the bare handout is, the tree put back free
    let r = crate::builder_brief::run(&words(&["T01", "9001", "closing-half"]), &root, &e, "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stderr.contains(&format!("builder-tree: it builds on refs/l7r/done/9001-T01 ({}, \"9001 T01: the build half\"), not yet carried: applied onto the clone's HEAD uncommitted, IN CONFLICT - left unmerged for the builder: scripts/n.py (resolve each, `git add` it; the builder's done supersedes it)\n", &first[..10])), "{}", r.stderr);
    assert_eq!(git(&b1, &["status", "--porcelain"]), "AA scripts/n.py");
    // resolved and added, the closing half's done supersedes the build half's ref: one ref, one commit of both
    put(&b1, "scripts/n.py", "n = 4\n");
    git(&b1, &["add", "--", "scripts/n.py"]);
    let closed = done(&root, &e, "T01", "9001 T01: the closing half", "");
    assert_eq!(closed.code, 0, "{}", closed.stderr);
    assert_eq!(refs(&root), "refs/l7r/done/9001-T01");
    let second = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    assert_ne!(second, first);
    // a measurement's handout: the keep read past its share's word
    commit(&root, "scripts/n.py", "n = 5\n");
    let kept = builder_tree::run(
        &words(&["take", "T01", "9001", "measurement", "conflict-kept"]),
        &root,
        &e,
    );
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    assert!(
        kept.stderr
            .contains("IN CONFLICT - left unmerged for the builder: scripts/n.py"),
        "{}",
        kept.stderr
    );
}
