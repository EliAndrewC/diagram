// A done commit not yet carried, asked of the take itself (`build_on.rs`): a handout waiting on its carry with no apply program,
// building on it with one, refused where that apply does not end verified, the conflict kept for a brief's builder; and what a
// landing carries. The done commit is made here as a hand-in leaves it: committed in the tree, kept under its done ref, the tree
// released. `task_brief`'s `builder_done/tests/e2e.rs` hands one in and out again.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{commit, git, put};

use super::whole::{held, held_with};
use crate::builder_tree::{self, Env};
use crate::told::{carrying, layout_world};
use crate::world::{common_of, pool_of, words};

// `task`'s done commit made from `tree`'s edits with subject `msg`, kept on its task branch, the tree stepped back and released, as
// `make builder-done` leaves it: the commit's sha.
pub(super) fn handed(root: &Path, e: &Env, tree: &Path, task: &str, msg: &str) -> String {
    git(tree, &["add", "-A"]);
    git(tree, &["commit", "-qm", msg]);
    let sha = git(tree, &["rev-parse", "HEAD"]);
    git(
        root,
        &["update-ref", &format!("refs/heads/task/9001-{task}"), &sha],
    );
    let line = serde_json::json!({"event": "done", "tree": tree, "detail": format!("9001 {task}"), "commit": sha});
    builder_tree::log_in(&common_of(root), &line);
    git(tree, &["checkout", "-q", "--detach", "HEAD~1"]);
    let freed = builder_tree::run(&words(&["release", task, "9001"]), root, e);
    assert_eq!(freed.code, 0, "{}", freed.stderr);
    sha
}

pub(super) fn take(root: &Path, e: &Env, w: &[&str]) -> l7r_gate_core::Reply {
    builder_tree::run(&words(w), root, e)
}

// Catches a handout with no apply program handed out while its task's own done commit waits on its carry, or one that waits on
// another task's or another feature's commit.
#[test]
fn with_no_apply_program_a_task_is_handed_no_tree_while_its_own_done_commit_waits_on_its_carry() {
    let (_dir, root, e, b1) = held("tree-done-handout", "T01");
    put(&b1, "scripts/n.py", "n = 1\n");
    let first = handed(&root, &e, &b1, "T01", "9001 T01: the build half");
    for tasks in ["T01", "T03,T01"] {
        let took = take(&root, &e, &["take", tasks, "9001"]);
        assert_eq!((took.code, took.stdout.as_str()), (2, ""));
        assert_eq!(
            took.stderr,
            format!(
                "builder-tree: refused - no tree handed out: refs/heads/task/9001-T01 ({}, \"9001 T01: the build half\") is done and not yet carried - carry it first: make carry FROM={} COMMIT={first}\n  a handout starts at the clone's HEAD, so this task's next builder would start without that commit's work\n",
                &first[..10],
                b1.display()
            )
        );
        assert!(pool_of(&root)[0].free());
    }
    let other = take(&root, &e, &["take", "T02", "9001"]);
    assert_eq!(other.code, 0, "{}", other.stderr);
    assert_eq!(take(&root, &e, &["release", "T02", "9001"]).code, 0);
    let alike = take(&root, &e, &["take", "T01", "77"]);
    assert_eq!(alike.code, 0, "{}", alike.stderr);
    assert_eq!(take(&root, &e, &["release", "T01", "77"]).code, 0);
    // carried: handed out at a HEAD that holds the build half's work
    git(&root, &["cherry-pick", &first]);
    let took = take(&root, &e, &["take", "T01", "9001"]);
    assert_eq!(took.code, 0, "{}", took.stderr);
    assert!(b1.join("scripts/n.py").exists());
}

// Catches a handout that skips its task's own done commit, commits it, or asks its door with words other than the sha alone.
#[test]
fn a_handout_builds_on_its_task_s_done_commit_uncommitted_at_the_clone_s_head() {
    let (dir, root, mut e, b1) = held("tree-done-builds-on", "T01");
    e.apply = carrying();
    put(&b1, "scripts/n.py", "n = 1\n");
    let first = handed(&root, &e, &b1, "T01", "9001 T01: the build half");
    commit(&root, "scripts/m.py", "m = 1\n");
    let head = git(&root, &["rev-parse", "HEAD"]);
    let took = take(&root, &e, &["take", "T01", "9001"]);
    assert_eq!(took.code, 0, "{}", took.stderr);
    assert!(took.stderr.contains(&format!(
        "builder-tree: it builds on refs/heads/task/9001-T01 ({}, \"9001 T01: the build half\"), not yet carried: applied onto the clone's HEAD uncommitted - the builder's done supersedes it\n",
        &first[..10]
    )), "{}", took.stderr);
    assert_eq!(git(&b1, &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&b1, &["status", "--porcelain"]), "A  scripts/n.py");
    // the empty word stands for no conflict option
    let at = b1.canonicalize().unwrap();
    let asked = format!("{}: land --carry --no-commit  {first}", at.display());
    assert_eq!(dir.doored(), [asked]);
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(log.contains("\"builds-on\""), "{log}");
}

// Catches an apply that did not end verified (its conflict, its failed end, a program that does not start) handing a tree out, or
// leaving the tree dirty or held.
#[test]
fn a_handout_whose_apply_does_not_end_verified_is_refused_with_the_tree_put_back_free() {
    let (dir, root, mut e, b1) = held("tree-done-apply-fails", "T01");
    put(&b1, "scripts/n.py", "n = 1\n");
    let first = handed(&root, &e, &b1, "T01", "9001 T01: the build half");
    let head = git(&root, &["rev-parse", "HEAD"]);
    let named = format!(
        "builder-tree: refused - no tree handed out: the handout could not build on refs/heads/task/9001-T01 ({}, \"9001 T01: the build half\"), not yet carried: its no-commit apply onto the clone's HEAD did not end verified - ",
        &first[..10]
    );
    let carry = format!(
        "\n  the tree is put back at the clone's HEAD and free; carry it first: make carry FROM={} COMMIT={first}\n",
        b1.display()
    );
    let stubs = [
        (
            (2, "", "carry: 1 path(s) unmerged"),
            "it exited 2:\ncarry: 1 path(s) unmerged",
        ),
        ((1, "NOT VERIFIED\n", ""), "it exited 1:\nNOT VERIFIED"),
    ];
    e.apply = carrying();
    for ((code, out, err), why) in stubs {
        dir.carried(code, out, err);
        let took = take(&root, &e, &["take", "T01", "9001"]);
        assert_eq!((took.code, took.stdout.as_str()), (2, ""));
        assert!(
            took.stderr.ends_with(&format!("{named}{why}{carry}")),
            "{}",
            took.stderr
        );
        assert!(pool_of(&root)[0].free());
        assert_eq!(git(&b1, &["rev-parse", "HEAD"]), head);
        assert_eq!(git(&b1, &["status", "--porcelain"]), "");
    }
    e.apply = vec!["/no/such/apply".to_owned()];
    let took = take(&root, &e, &["take", "T01", "9001"]);
    assert_eq!(took.code, 2);
    assert!(took
        .stderr
        .contains(&format!("{named}it did not start (/no/such/apply: ")));
    assert!(pool_of(&root)[0].free());
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(!log.contains("\"builds-on\""));
}

// Catches a landing that carries a commit HEAD holds, a task not landed, a shared commit twice, or newest first.
#[test]
fn the_commits_a_landing_carries_are_its_tasks_uncarried_ones_once_and_oldest_first() {
    let (_dir, root) = layout_world("tree-done-to-carry");
    git(&root, &["checkout", "-q", "-b", "side"]);
    let at = |rel: &str, when: u64| {
        put(&root, rel, "x\n");
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", rel, &format!("--date=@{when}")]);
        git(&root, &["rev-parse", "HEAD"])
    };
    let newer = at("n.txt", 1_700_000_000);
    let older = at("o.txt", 1_600_000_000);
    git(&root, &["checkout", "-q", "-"]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    for (task, sha) in [
        ("T01", &newer),
        ("T02", &older),
        ("T03", &older),
        ("T04", &head),
        ("T05", &newer),
    ] {
        git(
            &root,
            &["update-ref", &format!("refs/l7r/done/9001-{task}"), sha],
        );
    }
    let tasks: Vec<String> = ["T01", "T02", "T03", "T04"]
        .iter()
        .map(|t| (*t).to_owned())
        .collect();
    assert_eq!(
        crate::dones::to_carry(&root, "specs/open/features/9001-x", &tasks).unwrap(),
        vec![
            (
                older,
                vec![
                    "refs/l7r/done/9001-T02".to_owned(),
                    "refs/l7r/done/9001-T03".to_owned()
                ]
            ),
            (newer, vec!["refs/l7r/done/9001-T01".to_owned()]),
        ]
    );
}

// Catches a brief's handout over its task's own done commit in conflict refused (no builder could then be given the tree to resolve
// it), or a bare take handed it.
#[test]
fn a_brief_s_take_over_its_task_s_own_done_commit_in_conflict_keeps_the_conflict_in_the_tree() {
    let (_dir, root, mut e, b1) = held("tree-done-own-conflict", "T01");
    e.apply = carrying();
    put(&b1, "scripts/n.py", "n = 1\n");
    let first = handed(&root, &e, &b1, "T01", "9001 T01: the build half");
    commit(&root, "scripts/n.py", "n = 3\n");
    let plain = take(&root, &e, &["take", "T01", "9001"]);
    assert_eq!(plain.code, 2, "{}", plain.stderr);
    assert_eq!(git(&b1, &["status", "--porcelain"]), "");
    // a measurement's words carry the keep beside its share
    let kept = take(
        &root,
        &e,
        &["take", "T01", "9001", "measurement", "conflict-kept"],
    );
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    assert!(kept.stderr.contains(&format!("builder-tree: it builds on refs/heads/task/9001-T01 ({}, \"9001 T01: the build half\"), not yet carried: applied onto the clone's HEAD uncommitted, IN CONFLICT - left unmerged for the builder: scripts/n.py (resolve each, `git add` it; the builder's done supersedes it)\n", &first[..10])), "{}", kept.stderr);
    assert_eq!(git(&b1, &["status", "--porcelain"]), "AA scripts/n.py");
}

// Catches the open repair's ejected changes not read as its work, or an unnamed repair's read as some.
#[test]
fn a_repair_s_ejected_changes_are_its_work() {
    let (_dir, root) = layout_world("tree-done-ejected");
    let p = builder_tree::pool(&root).ok().unwrap();
    assert!(crate::dones::build_on::ejected_by(&p, None).is_empty());
    let change = git(&root, &["rev-parse", "HEAD"]);
    put(&common_of(&root).join("l7r-lane"), "repairs.jsonl", &format!("{{\"utc\": \"2026-12-20T10:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"fix\", \"ejected\": [\"{change}\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [\"a red\"], \"attempt\": \"a.log\"}}\n"));
    put(&common_of(&root).join("l7r-lane"), "lane.jsonl", &format!("{{\"utc\": \"2026-12-20T10:00:01Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"{change}\", \"repair\": \"r1\", \"why\": \"red\"}}\n"));
    assert_eq!(crate::dones::build_on::ejected_by(&p, Some("r1")), [change]);
    assert!(crate::dones::build_on::ejected_by(&p, Some("r2")).is_empty());
}

// Catches a cold tree handed out without its task's done commit, or one whose build on that commit failed kept held.
#[test]
fn a_cold_handout_whose_build_on_fails_is_refused_and_its_new_tree_freed() {
    let (dir, root) = layout_world("tree-done-cold-fails");
    commit(&root, "scripts/n.py", "n = 1\n");
    let sha = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["reset", "-q", "--hard", "HEAD~1"]);
    git(&root, &["update-ref", "refs/l7r/done/9001-T01", &sha]);
    git(&root, &["update-ref", "refs/l7r/done/9001-T02", &sha]);
    let e = Env {
        apply: carrying(),
        ..crate::world::env(&dir)
    };
    let cold = take(&root, &e, &["take", "T01", "9001"]);
    assert_eq!(cold.code, 0, "{}", cold.stderr);
    assert!(cold.stderr.contains("is NEW and held by 9001 T01: COLD"));
    let built = Path::new(cold.stdout.trim());
    assert_eq!(git(built, &["status", "--porcelain"]), "A  scripts/n.py");
    dir.carried(1, "", "");
    let took = take(&root, &e, &["take", "T02", "9001"]);
    assert_eq!(took.code, 2, "{}", took.stderr);
    assert!(
        took.stderr.contains("is NEW and held by 9001 T02: COLD"),
        "{}",
        took.stderr
    );
    assert!(
        took.stderr
            .contains("the handout could not build on refs/l7r/done/9001-T02"),
        "{}",
        took.stderr
    );
    assert!(!pool_of(&root).iter().any(|t| t.tasks == ["T02"]));
}

// Catches a waiting commit not named while its task holds a tree with a recorded start, or a done read that did not start read as
// nothing waiting, at a bare handout or a build.
#[test]
fn a_held_task_s_waiting_commit_is_named_and_an_unstarted_read_refuses() {
    let (dir, root, e, b1) = held("tree-done-waits", "T01");
    put(&root, "scripts/w.py", "w = 1\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9001 T01: the waiting one"]);
    let sha = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["reset", "-q", "--hard", "HEAD~1"]);
    git(&root, &["update-ref", "refs/l7r/done/9001-T01", &sha]);
    let p = builder_tree::pool(&root).ok().unwrap();
    let dones = crate::dones::dones(&root).unwrap();
    let t01 = ["T01".to_owned()];
    let w = crate::dones::waits(&p, &dones, &t01, "9001", &[]).unwrap();
    assert!(w.starts_with("refs/l7r/done/9001-T01 ("), "{w}");
    assert_eq!(crate::dones::waits(&p, &dones, &t01, "9001", &[sha]), None);
    let unread = l7r_gate_task_base::with_git("/no/such/git", || {
        crate::dones::handout_waits(&p, &t01, "9001", &crate::world::env(&dir))
    })
    .unwrap();
    assert!(
        unread.starts_with("builder-tree: refused - no tree handed out: the done commits ("),
        "{unread}"
    );
    let built = l7r_gate_task_base::with_git("/no/such/git", || {
        crate::dones::build_on(&p, &b1, &t01, "9001", "9001 T01", false, &e)
    })
    .unwrap_err();
    assert!(
        built.starts_with("builder-tree: refused - no tree handed out: the done commits ("),
        "{built}"
    );
}

// Catches a kept conflict at the first of two commits that applies the second over unmerged paths, or leaves it unnamed and
// unlogged.
#[test]
fn a_conflict_kept_at_the_first_commit_names_the_later_one_in_the_rest() {
    let (dir, root, mut e, b1) = held("tree-done-rest", "T01,T02");
    e.apply = carrying();
    assert_eq!(take(&root, &e, &["release", "T01,T02", "9001"]).code, 0);
    // two done commits, T01's the older, each on no branch of the clone
    let done = |task: &str, file: &str, when: &str| {
        put(&root, file, "1\n");
        git(&root, &["add", "-A"]);
        git(
            &root,
            &[
                "commit",
                "-qm",
                &format!("9001 {task}: its work"),
                &format!("--date=@{when}"),
            ],
        );
        let sha = git(&root, &["rev-parse", "HEAD"]);
        git(&root, &["reset", "-q", "--hard", "HEAD~1"]);
        git(
            &root,
            &["update-ref", &format!("refs/l7r/done/9001-{task}"), &sha],
        );
        sha
    };
    done("T01", "scripts/n.py", "1600000000");
    let second = done("T02", "scripts/m.py", "1700000000");
    commit(&root, "scripts/n.py", "n = 3\n");
    let kept = take(&root, &e, &["take", "T01,T02", "9001", "conflict-kept"]);
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    assert!(
        kept.stderr
            .contains("IN CONFLICT - left unmerged for the builder: scripts/n.py"),
        "{}",
        kept.stderr
    );
    let later = format!("builder-tree: it builds on refs/l7r/done/9001-T02 ({}), not yet carried: not applied yet\n", &second[..10]);
    assert!(kept.stderr.contains(&later), "{}", kept.stderr);
    let rest = std::fs::read_to_string(crate::dones::rest::path(&b1).unwrap()).unwrap();
    assert_eq!(rest, format!("make carry-stacked COMMIT={second}\n"));
    // the conflict's cause gone, both apply: the second asked of the door `--stacked`, over the first's staged paths
    git(&b1, &["reset", "-q", "--hard"]);
    assert_eq!(take(&root, &e, &["release", "T01,T02", "9001"]).code, 0);
    git(&root, &["reset", "-q", "--hard", "HEAD~1"]);
    let both = take(&root, &e, &["take", "T01,T02", "9001"]);
    assert_eq!(both.code, 0, "{}", both.stderr);
    let args = dir.doored().pop().unwrap();
    let stacked = format!("--no-commit --stacked  {second}");
    assert!(args.ends_with(&stacked), "{args}");
    let staged = "A  scripts/m.py\nA  scripts/n.py";
    assert_eq!(git(&b1, &["status", "--porcelain"]), staged);
}

// Catches a moved task's done commit missed by its present name, or by the old one still asked, a ref of each name not both carried,
// and a bundle's task of another feature missed.
#[test]
fn a_moved_task_s_done_commits_are_found_by_either_name() {
    let (_dir, root) = layout_world("tree-done-moved");
    put(
        &root,
        "specs/task-map.tsv",
        "9001 T01\t9001 T02\t2026-12-25\n9001 T07\tS12\t2026-12-25\n",
    );
    git(&root, &["checkout", "-q", "-b", "side"]);
    let at = |rel: &str, when: u64, refname: &str| {
        put(&root, rel, "x\n");
        git(&root, &["add", rel]);
        git(&root, &["commit", "-qm", rel, &format!("--date=@{when}")]);
        let sha = git(&root, &["rev-parse", "HEAD"]);
        git(&root, &["update-ref", refname, &sha]);
        (sha, vec![refname.to_owned()])
    };
    let old = at("o.txt", 1_600_000_000, "refs/heads/task/9001-T01");
    let new = at("n.txt", 1_700_000_000, "refs/l7r/done/9001-T02");
    let alone = at("a.txt", 1_700_000_001, "refs/l7r/done/9001-T07");
    let other = at("b.txt", 1_700_000_002, "refs/l7r/done/9002-T05");
    git(&root, &["checkout", "-q", "-"]);
    let carried = |feature: &str, task: &str| {
        crate::dones::to_carry(&root, feature, &[task.to_owned()]).unwrap()
    };
    let both = vec![old, new];
    assert_eq!(carried("specs/open/features/9001-x", "T02"), both);
    assert_eq!(carried("specs/open/features/9001-x", "T01"), both);
    assert_eq!(carried("standalone-tasks", "S12"), [alone]);
    assert_eq!(carried("specs/open/features/9001-x", "9002:T05"), [other]);
    let p = crate::builder_tree::pool(&root).unwrap();
    let dones = crate::dones::dones(&root).unwrap();
    for task in ["T01", "T02"] {
        let w = crate::dones::waits(&p, &dones, &[task.to_owned()], "9001", &[]).unwrap();
        assert!(w.contains("is done and not yet carried"), "{w}");
    }
}

// Catches a task branch at the start of a tree held under the task's old name read as a done commit that waits.
#[test]
fn the_start_of_a_tree_held_under_a_moved_task_s_old_name_is_no_done_commit() {
    let (_dir, root, _e, tree) = held_with(
        "tree-done-moved-base",
        "T01",
        "9001 T01\t9001 T02\t2026-12-25\n",
    );
    let p = crate::builder_tree::pool(&root).unwrap();
    git(&tree, &["checkout", "-q", "--detach"]);
    git(&tree, &["commit", "-q", "--allow-empty", "-m", "the start"]);
    let base = git(&tree, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/heads/task/9001-T01", &base]);
    let started = l7r_text::builder_pool::Started {
        start: "develop".to_owned(),
        base,
    };
    l7r_text::builder_pool::set_started(&common_of(&root), &tree, &started).unwrap();
    let dones = crate::dones::dones(&root).unwrap();
    let t02 = ["T02".to_owned()];
    assert_eq!(dones[0].name, "9001-T02");
    assert_eq!(crate::dones::waits(&p, &dones, &t02, "9001", &[]), None);
}
