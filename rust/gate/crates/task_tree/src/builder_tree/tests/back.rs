// A light task turned back, its work kept at a ref and its tree freed, goes to a Rust builder, whose tree starts with that work. A
// conflict is left for the builder, an apply that fails refuses the handout, and a task handed in since starts as usual.

use l7r_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git, put};
use serde_json::json;

use super::{common_of, layout_world, pool_of, words};
use crate::builder_tree::back::{given, kept as kept_work, stepped, turned_back, waiting};
use crate::builder_tree::{log_in, pool, release, run, Env};
use crate::told::{staged, Told};

const KEPT: &str = "refs/l7r/keep/9001-T01-light";

// A world whose light task T01 holds light1 with a document and code changed, one of its edits committed there, then turned back.
fn back(tag: &str) -> (Told, PathBuf, Env, l7r_gate_core::Reply) {
    back_with(tag, "")
}

// [`back`], the task map's text being `map`: written before the take, since a process reads the map once.
fn back_with(tag: &str, map: &str) -> (Told, PathBuf, Env, l7r_gate_core::Reply) {
    let (dir, root) = layout_world(tag);
    let p = pool(&root).unwrap();
    task_files(&p.clone.join("specs/open/features/9001-x"), "# Tasks\n\n- [ ] T01 [kind: docs/tooling] a guide\n- [ ] T02 [kind: docs/tooling] a guide\n");
    put(&p.clone, "specs/task-map.tsv", map);
    let mut e = Env {
        develop: false,
        staged: false,
        origin: false,
        ..staged(&dir)
    };
    e.lights = 2;
    let took = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(took.code, 0, "{}", took.stderr);
    let tree = PathBuf::from(took.stdout.trim());
    assert!(tree.ends_with("light1"), "{}", tree.display());
    let since = git(&tree, &["rev-parse", "HEAD"]);
    commit(&tree, "docs/guide.md", "a guide\n");
    put(&tree, "rust/new.rs", "fn new() {}\n");
    let held = pool_of(&root).into_iter().find(|t| t.tree == tree).unwrap();
    crate::dones::builds_on(&p, &tree, "9001 T01", "abc123", &e);
    // work that cannot be kept is not turned back: the tree stays as it stood, still held
    let code = ["rust/new.rs".to_owned()];
    assert!(turned_back(&p, &held, "no-such-commit", &code, &e).is_err());
    assert!(tree.join("rust/new.rs").is_file());
    assert!(pool_of(&root).iter().any(|t| t.tree == tree && !t.free()));
    let said = turned_back(&p, &held, &since, &code, &e).unwrap();
    assert_eq!(git(&root, &["rev-parse", &format!("{KEPT}^")]), since);
    (dir, root, e, said)
}

fn take(root: &Path, e: &Env) -> l7r_gate_core::Reply {
    run(&words(&["take", "T01", "9001"]), root, e)
}

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_task_turned_back_is_handed_a_rust_tree_that_starts_with_its_work() {
    let (_dir, root, e, said) = back("pool-back");
    assert_eq!(said.code, 2);
    assert!(
        said.stderr.contains("TURNED BACK") && said.stderr.contains("(rust/new.rs)"),
        "{}",
        said.stderr
    );
    assert!(
        said.stderr.contains("light1 is free (9001 T01 released)"),
        "{}",
        said.stderr
    );
    let light = pool_of(&root)
        .into_iter()
        .find(l7r_text::builder_pool::Tree::light)
        .unwrap();
    assert!(light.free());
    assert_eq!(git(&light.tree, &["status", "--porcelain"]), "");
    assert!(!light.tree.join("rust/new.rs").exists());
    // a new tree, then a warm one: each holds the work uncommitted, the done commit it was built on logged again
    for _ in 0..2 {
        let r = take(&root, &e);
        assert_eq!(r.code, 0, "{}", r.stderr);
        let tree = PathBuf::from(r.stdout.trim());
        assert!(tree.ends_with("b1"), "{}", tree.display());
        assert!(
            r.stderr.contains(&format!(
                "starts with the work of the light builder turned back ({KEPT}, "
            )),
            "{}",
            r.stderr
        );
        assert_eq!(
            std::fs::read_to_string(tree.join("rust/new.rs")).unwrap(),
            "fn new() {}\n"
        );
        assert!(tree.join("docs/guide.md").is_file());
        let p = pool(&root).unwrap();
        assert_eq!(crate::dones::built_on(&p, &tree, "9001 T01"), ["abc123"]);
        git(&tree, &["reset", "-q", "--hard"]);
        run(&words(&["release", "T01", "9001"]), &root, &e);
    }
    // handed in since: the next handout starts as usual
    log_in(
        &common_of(&root),
        &json!({"event": "done", "tree": "x", "detail": "9001 T01"}),
    );
    let r = take(&root, &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(!r.stderr.contains("turned back ("), "{}", r.stderr);
}

// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_turned_back_work_in_conflict_is_left_for_the_builder_and_one_that_cannot_be_applied_refuses() {
    let (dir, root, e, _) = back("pool-back-conflict");
    let kept = git(&root, &["rev-parse", KEPT]);
    // the apply's door fails outright: no tree handed out, the cold one freed again
    dir.refuse(&kept);
    let no = take(&root, &e);
    assert_eq!(no.code, 2, "{}", no.stderr);
    assert!(
        no.stderr.contains(&format!(
            "the work of the light builder turned back at {KEPT} could not be applied in "
        )),
        "{}",
        no.stderr
    );
    let warm = take(&root, &e);
    assert_eq!(warm.code, 2, "{}", warm.stderr);
    assert!(pool_of(&root)
        .iter()
        .all(l7r_text::builder_pool::Tree::free));
    dir.refuse("");
    // the same new file landed meanwhile: in conflict, left unmerged
    commit(&root, "rust/new.rs", "fn other() {}\n");
    let pick = git(&root, &["rev-parse", "HEAD"]);
    let r = take(&root, &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stderr
            .contains("IN CONFLICT - left unmerged for the builder: rust/new.rs"),
        "{}",
        r.stderr
    );
    // a repair's change the work does not hold is logged and named for after the conflict
    let tree = PathBuf::from(r.stdout.trim());
    git(&tree, &["reset", "-q", "--hard"]);
    let p = pool(&root).unwrap();
    let tasks = words(&["T01"]);
    let keep = format!("pick:{pick}");
    let more = crate::builder_tree::back::applied(
        &p,
        &tree,
        (&tasks, "9001"),
        "9001 T01",
        Some(&keep),
        &e,
    );
    assert!(more.unwrap().unwrap().contains("IN CONFLICT"));
    assert!(crate::dones::built_on(&p, &tree, "9001 T01").contains(&pick));
    // a `keep` of another form than `pick`: the turned-back work is not applied here
    assert!(crate::builder_tree::back::applied(
        &p,
        &tree,
        (&tasks, "9001"),
        "9001 T01",
        Some("merge:x"),
        &e
    )
    .is_none());
}

// A repair spanning features: each feature's tasks named on a line of their own, so the light reader finds each.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_spanning_repair_turned_back_names_each_feature_s_tasks() {
    let (_dir, root, e, _) = back("pool-back-spans");
    let r = take(&root, &e);
    let tree = PathBuf::from(r.stdout.trim());
    let held = l7r_text::builder_pool::Tree {
        tree: tree.clone(),
        feature: "9001".to_owned(),
        tasks: words(&["T01", "9002:T05", "9002:T06"]),
        since: String::new(),
    };
    let p = pool(&root).unwrap();
    turned_back(&p, &held, "HEAD", &["a".to_owned()], &e).unwrap();
    let lights = l7r_queue::builder_queue::light::BACK;
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let last: Vec<&str> = log
        .lines()
        .filter(|l| l.contains(&format!("\"{lights}\"")))
        .skip(1)
        .collect();
    assert_eq!(last.len(), 2);
    assert!(
        last[1].contains("\"9002\"") && last[1].contains("[\"T05\",\"T06\"]"),
        "{}",
        last[1]
    );
}

// A task that waits on another: its work kept for its next tree, which starts with it, no light task turned a Rust builder's; a tree with
// no change keeps nothing, and work that cannot be kept leaves the tree held.
#[test]
fn a_waiting_task_s_next_tree_starts_with_its_work() {
    let (dir, root) = layout_world("pool-waits");
    let p = pool(&root).unwrap();
    let e = Env {
        develop: false,
        staged: false,
        origin: false,
        ..staged(&dir)
    };
    let tree = PathBuf::from(take(&root, &e).stdout.trim());
    let since = git(&tree, &["rev-parse", "HEAD"]);
    let held = || pool_of(&root).into_iter().find(|t| t.tree == tree).unwrap();
    let (said, freed) = waiting(&p, &held(), &since, &e).unwrap();
    assert_eq!((said.as_str(), freed.code), ("", 0));
    assert!(held().free());
    take(&root, &e);
    commit(&tree, "docs/guide.md", "a guide\n");
    // a change its handout left to apply, not applied yet
    let _ = crate::dones::rest::write(&tree, &["abc123".to_owned()]);
    assert!(waiting(&p, &held(), "no-such-commit", &e).is_err());
    assert!(!held().free());
    let (said, freed) = waiting(&p, &held(), &since, &e).unwrap();
    assert!(
        said.contains("kept at refs/l7r/keep/9001-T01-waits ("),
        "{said}"
    );
    assert_eq!(freed.code, 0, "{}", freed.stderr);
    assert!(held().free() && !tree.join("docs/guide.md").exists());
    let r = take(&root, &e);
    let whose =
        "starts with the work of the builder whose task waited (refs/l7r/keep/9001-T01-waits, ";
    assert!(r.stderr.contains(whose), "{}", r.stderr);
    let next = PathBuf::from(r.stdout.trim());
    assert!(next.join("docs/guide.md").is_file());
    // that change is named for the next builder, not lost with the hold it was left in
    assert!(!r.stderr.contains("IN CONFLICT"), "{}", r.stderr);
    assert_eq!(crate::dones::rest::standing(&next), ["abc123"]);
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(
        !log.contains(l7r_queue::builder_queue::light::BACK),
        "{log}"
    );
}

// A world whose light task T01 holds light1, clean at its start: the tree, and the start's commit.
fn lit(tag: &str) -> (Told, PathBuf, Env, PathBuf, String) {
    let (dir, root) = layout_world(tag);
    task_files(
        &pool(&root)
            .unwrap()
            .clone
            .join("specs/open/features/9001-x"),
        "# Tasks\n\n- [ ] T01 [kind: docs/tooling] a guide\n",
    );
    let mut e = Env {
        develop: false,
        staged: false,
        origin: false,
        ..staged(&dir)
    };
    e.lights = 2;
    let took = take(&root, &e);
    let tree = PathBuf::from(took.stdout.trim());
    assert!(tree.ends_with("light1"), "{}", took.stderr);
    let start = git(&tree, &["rev-parse", "HEAD"]);
    git(
        &root,
        &["update-ref", l7r_text::names::STAGING, start.as_str()],
    );
    (dir, root, e, tree, start)
}

// The `light-back` lines of the pool's log.
fn backs(root: &Path) -> Vec<serde_json::Value> {
    l7r_lane::lane_log::lines_with(&common_of(root).join("builder-pool.log"), &["light-back"])
}

fn held_in(root: &Path, tree: &Path) -> l7r_text::builder_pool::Tree {
    pool_of(root).into_iter().find(|t| t.tree == tree).unwrap()
}

const NOW: &str = "2026-12-26T01:00:00Z";

// The runner's step for a light builder that changed nothing: the log line names no work, the tree is freed, and the next handout is a
// Rust tree. Taken again, or for a tree another task holds by then, it writes no second line and frees nothing.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_light_tree_s_step_with_no_work_frees_it_and_the_task_is_a_rust_builder_s() {
    let (_dir, root, e, tree, _) = lit("pool-given");
    let common = common_of(&root);
    let ours = ("9001", &words(&["T01"])[..]);
    given(&common, &tree, ours, NOW).unwrap();
    assert!(held_in(&root, &tree).free());
    let said = backs(&root);
    assert_eq!(said.len(), 1);
    assert_eq!(
        (&said[0]["utc"], &said[0]["feature"], &said[0]["tasks"]),
        (&json!(NOW), &json!("9001"), &json!(["T01"]))
    );
    assert!(said[0]["commit"].is_null());
    let mut trees = l7r_text::builder_pool::read_all(&common);
    let at = trees.iter_mut().find(|t| t.tree == tree).unwrap();
    at.feature = "9001".to_owned();
    at.tasks = words(&["T07"]);
    l7r_text::builder_pool::write(&common, &trees).unwrap();
    given(&common, &tree, ours, NOW).unwrap();
    assert_eq!(held_in(&root, &tree).tasks, ["T07"]);
    assert_eq!(backs(&root).len(), 1);
    let next = take(&root, &e);
    assert!(!next.stdout.contains("light"), "{}", next.stdout);
}

// Its work, each commit and what is uncommitted, is in the Rust tree; work that cannot be kept leaves the light tree held, saying why.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_light_tree_s_step_keeps_all_its_work_and_frees_it() {
    let (_dir, root, e, tree, _) = lit("pool-given-work");
    commit(&tree, "docs/a.md", "a\n");
    commit(&tree, "docs/b.md", "b\n");
    put(&tree, "docs/c.md", "c\n");
    let p = pool(&root).unwrap();
    given(&p.common, &tree, ("9001", &words(&["T01"])), NOW).unwrap();
    assert!(held_in(&root, &tree).free() && !tree.join("docs/c.md").exists());
    assert_eq!(backs(&root)[0]["ref"], KEPT);
    let next = PathBuf::from(take(&root, &e).stdout.trim());
    for f in ["docs/a.md", "docs/b.md", "docs/c.md"] {
        assert!(next.join(f).is_file(), "{f}");
    }
}

// The step cut after its log line with the work still in the tree, between the cleaning's two commands, after it, and after the release: the next pass
// frees what is held still, and the Rust tree starts with the work each time.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_step_cut_at_any_point_is_finished_by_the_next_pass() {
    for cut in 0..4 {
        let (_dir, root, e, tree, start) = lit(&format!("pool-given-cut-{cut}"));
        commit(&tree, "docs/a.md", "a\n");
        put(&tree, "docs/c.md", "c\n");
        let p = pool(&root).unwrap();
        let held = held_in(&root, &tree);
        let kept = kept_work(
            &p,
            &held,
            &start,
            (l7r_queue::builder_queue::light::BACK, "light", "m"),
            &e,
        );
        assert!(kept.is_ok());
        if cut > 0 {
            git(&tree, &["checkout", "-q", "-f", "--detach", &start]);
            assert!(tree.join("docs/c.md").is_file());
        }
        if cut > 1 {
            git(&tree, &["clean", "-fdq"]);
        }
        if cut > 2 {
            assert_eq!(release(&p, &held.tasks, &held.feature, &e).code, 0);
        }
        given(&p.common, &tree, ("9001", &words(&["T01"])), NOW).unwrap();
        assert!(held_in(&root, &tree).free(), "{cut}");
        let next = PathBuf::from(take(&root, &e).stdout.trim());
        let whole = next.join("docs/a.md").is_file() && next.join("docs/c.md").is_file();
        assert!(whole, "{cut}");
        assert_eq!(backs(&root).len(), 1, "{cut}");
    }
}

// A light tree gone from disk is freed all the same; one whose release is refused is said to be.
#[test]
fn a_light_tree_gone_from_disk_is_freed_and_a_refused_release_is_said() {
    let (_dir, root, e, tree, _) = lit("pool-given-gone");
    let p = pool(&root).unwrap();
    let mut other = held_in(&root, &tree);
    other.tasks = words(&["lane"]);
    assert!(!stepped(&p, &other, &e).unwrap_err().is_empty());
    std::fs::remove_dir_all(&tree).unwrap();
    given(&p.common, &tree, ("9001", &words(&["T01"])), NOW).unwrap();
    assert!(pool_of(&root).iter().all(|t| t.tree != tree || t.free()));
}

// A repair spanning features cut between its features' log lines: the next pass writes each its line.
#[test]
fn a_spanning_repair_cut_between_its_lines_has_each_written() {
    let (_dir, root, _, _, _) = lit("pool-given-spans");
    let common = common_of(&root);
    let light = PathBuf::from("/pool/light9");
    let one = json!({"utc": NOW, "event": "light-back", "tree": light, "detail": "9001 T01,9002:T05", "feature": "9001", "tasks": ["T01"]});
    log_in(&common, &one);
    let ours = words(&["T01", "9002:T05"]);
    for _ in 0..2 {
        given(&common, &light, ("9001", &ours), NOW).unwrap();
    }
    let said = backs(&root);
    assert_eq!(said.len(), 3);
    assert_eq!(
        (&said[2]["feature"], &said[2]["tasks"]),
        (&json!("9002"), &json!(["T05"]))
    );
}

// Catches a task moved since a light builder was turned back from it (495 T04, now S1012, on 2026-12-25) handed a light tree again, or a
// tree without its work.
// Asserts LIGHT_BUILDER_COMPILES_NOTHING.code_turned_back.
#[test]
fn a_task_moved_since_it_was_turned_back_is_handed_a_rust_tree_with_its_work() {
    let (_dir, root, e, _) = back_with("pool-back-moved", "9001 T01\t9001 T02\t2026-12-25\n");
    let r = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tree = PathBuf::from(r.stdout.trim());
    assert!(tree.ends_with("b1"), "{}", tree.display());
    assert!(tree.join("rust/new.rs").is_file(), "{}", r.stderr);
}
