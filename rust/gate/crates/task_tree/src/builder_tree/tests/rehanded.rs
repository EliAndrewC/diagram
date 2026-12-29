// A repair's brief on a tree that a plain brief took. The tree its task already holds stands at `develop`'s tip with no ejected
// change applied, so handed back as it stands it would leave the builder to move it onto `staging` by hand. A repair's take
// (`at=staging keep=...`) of a tree held from a take with no `at` therefore hands it out again where it carries no work - released,
// and taken as the repair's handout, at `staging`'s tip with the ejected change applied - and refuses where it does carry work.
// Asked of the take itself here; `task_brief`'s `tree_tests/rehand.rs` asks the same through the brief and the hand-in.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{commit, git, put};

use crate::builder_tree::{grow::cut, Env};
use crate::told::{self, staged};
use crate::world::{common_of, pool_of, words};

const MAIN: &str = "refs/remotes/origin/main";
const DEVELOP: &str = "refs/heads/develop";
const STAGING: &str = "refs/heads/staging";

// The take `make builder-brief T=T01 F=9001 KIND=fix [REPAIR=r1]` asks in `root` under `e` (`task_brief`'s `builder_brief.rs`'s
// `take`): a plain brief's keeping its conflict, r1's at `staging`'s tip with the change the lane's log ejected picked.
fn brief(root: &Path, repair: &str, e: &Env) -> karo_gate_core::Reply {
    if repair.is_empty() {
        return super::run(&words(&["take", "T01", "9001", "conflict-kept"]), root, e);
    }
    let log =
        std::fs::read_to_string(common_of(root).join("karo-lane").join("lane.jsonl")).unwrap();
    let change = serde_json::from_str::<serde_json::Value>(log.lines().next().unwrap()).unwrap();
    let keep = format!("keep=pick:{}", change["change"].as_str().unwrap());
    super::run(
        &words(&["take", "T01", "9001", "at=refs/heads/staging", &keep]),
        root,
        e,
    )
}

// C1 (T01) committed on `develop`, ejected on `staging` (reverted there) with repair r1 open for it, and T01 briefed PLAIN first:
// its tree taken under `e` at `develop`'s tip, C1 committed under it. The tree, C1 and `staging`'s tip.
fn plain_first(root: &Path, e: &Env) -> (PathBuf, [String; 2]) {
    let back = git(root, &["rev-parse", "--abbrev-ref", "HEAD"]);
    git(root, &["update-ref", MAIN, "HEAD"]);
    commit(root, "scripts/n.py", "n = 1\n");
    let c1 = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", DEVELOP, "HEAD"]);
    git(root, &["revert", "--no-edit", &c1]);
    let s1 = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", STAGING, &s1]);
    git(root, &["reset", "-q", "--hard", &c1]);
    git(root, &["checkout", "-q", &back]);
    let lane = common_of(root).join("karo-lane");
    put(&lane, "repairs.jsonl", &format!("{{\"utc\": \"2026-12-13T14:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"fix\", \"ejected\": [\"{c1}\"], \"batch\": \"check-1\", \"why\": \"red\", \"units\": [\"a red\"], \"attempt\": \"a.log\"}}\n"));
    put(&lane, "lane.jsonl", &format!("{{\"utc\": \"2026-12-13T14:00:01Z\", \"event\": \"eject\", \"batch\": \"check-1\", \"change\": \"{c1}\", \"repair\": \"r1\", \"why\": \"red\"}}\n"));
    let r = brief(root, "", e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tree = pool_of(root)
        .into_iter()
        .find(|t| t.tasks == ["T01"])
        .unwrap()
        .tree;
    assert_ne!(git(&tree, &["rev-parse", "HEAD"]), s1);
    (tree, [c1, s1])
}

// Asserts REPAIR_TREE_AT_ITS_REF.plain_hold_handed_out_again.
#[test]
fn a_repair_s_brief_hands_a_clean_tree_a_plain_brief_took_out_again_at_staging_with_its_change_applied(
) {
    let (dir, root) = told::layout_world("pool-rehand");
    let (_tree, [c1, s1]) = plain_first(&root, &staged(&dir));
    let r = brief(&root, "r1", &staged(&dir));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(!r.stderr.contains("already holds it"), "{}", r.stderr);
    assert!(r.stderr.contains("handed out again"), "{}", r.stderr);
    let held = pool_of(&root)
        .into_iter()
        .find(|t| t.tasks == ["T01"])
        .unwrap()
        .tree;
    assert_eq!(git(&held, &["rev-parse", "HEAD"]), s1, "{}", r.stderr);
    assert_eq!(
        std::fs::read_to_string(held.join("scripts/n.py")).unwrap(),
        "n = 1\n"
    );
    assert!(
        git(&held, &["status", "--porcelain"]).contains("A  scripts/n.py"),
        "{}",
        r.stderr
    );
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let holds = log
        .lines()
        .any(|l| l.contains("\"event\":\"builds-on\"") && l.contains(c1.as_str()));
    assert!(holds, "{log}");
    // its start recorded as the repair's (no develop start), so its hand-in reads the knob, not develop's rule
    let started = karo_text::builder_pool::started(&common_of(&root), &held).unwrap();
    assert_eq!(started.start, "origin");
    // asked again, the repair's own hold: handed back as it stands
    let again = brief(&root, "r1", &staged(&dir));
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(
        again.stderr.contains("already holds it"),
        "{}",
        again.stderr
    );
}

// Asserts REPAIR_TREE_AT_ITS_REF.plain_hold_handed_out_again.
#[test]
fn a_repair_s_brief_on_a_plain_brief_s_tree_holding_work_is_refused_its_work_untouched() {
    let (dir, root) = told::layout_world("pool-rehand-work");
    let (tree, [_, s1]) = plain_first(&root, &staged(&dir));
    std::fs::write(tree.join("scripts/n.py"), "n = 1\nfixed\n").unwrap();
    let was = git(&tree, &["rev-parse", "HEAD"]);
    let r = brief(&root, "r1", &staged(&dir));
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stderr.contains("carries work"), "{}", r.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), was);
    assert_ne!(was, s1);
    assert_eq!(
        std::fs::read_to_string(tree.join("scripts/n.py")).unwrap(),
        "n = 1\nfixed\n"
    );
    let held = || {
        pool_of(&root)
            .into_iter()
            .find(|t| t.tree == tree)
            .unwrap()
            .tasks
    };
    assert_eq!(held(), ["T01"]);
    // clean, but moved off its base by hand: refused too, where it stands
    git(&tree, &["checkout", "-q", "--", "scripts/n.py"]);
    git(&tree, &["checkout", "-q", "--detach", &s1]);
    let r = brief(&root, "r1", &staged(&dir));
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stderr.contains("moved off its base"), "{}", r.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), s1);
    assert_eq!(held(), ["T01"]);
}

// This process put under the builder the runner launched into `tree`, pid 4242, alive on the test's `/proc`.
fn launched_here(root: &Path, e: &Env, tree: &Path) {
    let me = std::process::id();
    put(&common_of(root), "karo-lane/agents/launched.jsonl", &format!("{{\"utc\": \"2026-12-26T07:07:35Z\", \"tree\": \"{}\", \"pid\": 4242, \"marker\": \"run-9001-T01\", \"agent_log\": \"/l/a.log\"}}\n", tree.display()));
    put(&e.proc, "4242/stat", "4242 (claude) S 1 1\n");
    put(&e.proc, "4242/environ", "KARO_LANE_AGENT=run-9001-T01\0");
    let stat = format!("{me} (karo-gate) S 4242 1\n");
    put(&e.proc, &format!("{me}/stat"), &stat);
}

// Would catch: the builder whose task was ejected refused its own tree or handed another, its work lost, the ejected change missing, or
// the tree still read as a plain handout's, whose next brief would be refused.
// Asserts REPAIR_TREE_AT_ITS_REF.taken_up_in_place.
#[test]
fn a_repair_taken_up_by_the_builder_at_work_there_keeps_its_tree_and_its_work_on_staging_with_the_change(
) {
    for work in [true, false] {
        let (dir, root) = told::layout_world("pool-taken-up");
        let e = staged(&dir);
        let (tree, [_, s1]) = plain_first(&root, &e);
        launched_here(&root, &e, &tree);
        if work {
            std::fs::write(tree.join("scripts/new.py"), "new\n").unwrap();
        }
        let r = brief(&root, "r1", &e);
        assert_eq!(r.code, 0, "{}", r.stderr);
        assert_eq!(r.stdout.trim(), tree.display().to_string());
        let said = r
            .stderr
            .contains("its repair taken up by the builder at work there");
        assert!(said, "{}", r.stderr);
        assert_eq!(git(&tree, &["rev-parse", "HEAD"]), s1);
        let n = std::fs::read_to_string(tree.join("scripts/n.py")).unwrap();
        assert_eq!(n, "n = 1\n");
        assert_eq!(tree.join("scripts/new.py").exists(), work);
        let started = karo_text::builder_pool::started(&common_of(&root), &tree).unwrap();
        assert_eq!((started.start.as_str(), started.base), ("origin", s1));
        // asked again, the repair's own hold: handed back as it stands
        let again = brief(&root, "r1", &e);
        assert!(
            again.stderr.contains("already holds it"),
            "{}",
            again.stderr
        );
    }
}

// The logs of a run-list builder briefed on T01 into `tree` and ended there: its brief, its dispatch and the end the runner logged.
fn left_here(root: &Path, tree: &Path) {
    let common = common_of(root);
    let at = tree.display();
    let more = |rel: &str, line: &str| {
        let was = std::fs::read_to_string(common.join(rel)).unwrap();
        put(&common, rel, &format!("{was}{line}\n"));
    };
    more("builder-pool.log", &format!("{{\"utc\": \"2026-11-26T12:00:01Z\", \"event\": \"brief\", \"tree\": \"{at}\", \"detail\": \"9001 T01\"}}"));
    more("karo-lane/lane.jsonl", &format!("{{\"utc\": \"2026-11-26T12:00:02Z\", \"event\": \"move\", \"move\": \"run-dispatch\", \"task\": \"9001 T01\", \"agent_log\": \"/l/a.log\", \"builder\": \"{at}\"}}"));
    more("karo-lane/lane.jsonl", "{\"utc\": \"2026-11-26T13:00:00Z\", \"event\": \"move\", \"move\": \"run-ended\", \"task\": \"9001 T01\", \"agent_log\": \"/l/a.log\"}");
}

// Would catch: the repair refused, its task's finished work waiting in the tree of an ended builder until someone frees it by hand (r729,
// 2026-12-26), that work or the ejected change missing from the tree, and a commit of that builder's own left behind.
// Asserts REPAIR_TREE_AT_ITS_REF.taken_up_in_place.
#[test]
fn a_repair_takes_up_the_tree_its_task_s_ended_run_list_builder_left_with_the_work_in_it() {
    let (dir, root) = told::layout_world("pool-left");
    let e = staged(&dir);
    let (tree, [_, s1]) = plain_first(&root, &e);
    std::fs::write(tree.join("scripts/new.py"), "new\n").unwrap();
    let r = brief(&root, "r1", &e);
    assert!(r.stderr.contains("carries work"), "{}", r.stderr);
    left_here(&root, &tree);
    let r = brief(&root, "r1", &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(r.stdout.trim(), tree.display().to_string());
    let said = r
        .stderr
        .contains("taken up where its ended builder left it");
    assert!(said, "{}", r.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), s1);
    let read = |f: &str| std::fs::read_to_string(tree.join(f)).unwrap();
    assert_eq!(
        (read("scripts/n.py"), read("scripts/new.py")),
        ("n = 1\n".to_owned(), "new\n".to_owned())
    );
}

// Asserts REPAIR_TREE_AT_ITS_REF.taken_up_in_place.
#[test]
fn a_commit_an_ended_builder_made_keeps_its_tree_from_the_repair() {
    let (dir, root) = told::layout_world("pool-left-commit");
    let e = staged(&dir);
    let (tree, _) = plain_first(&root, &e);
    left_here(&root, &tree);
    commit(&tree, "scripts/own.py", "own\n");
    let own = git(&tree, &["rev-parse", "HEAD"]);
    let r = brief(&root, "r1", &e);
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stderr.contains("carries work"), "{}", r.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), own);
}

// Would catch: a builder's own commit left behind by the move to the start, and a revert or a merge made over its work.
// Asserts REPAIR_TREE_AT_ITS_REF.taken_up_in_place.
#[test]
fn a_repair_is_not_taken_up_over_a_commit_of_the_builder_s_own_nor_where_the_handout_reverts() {
    let (dir, root) = told::layout_world("pool-taken-up-not");
    let e = staged(&dir);
    let (tree, [c1, _]) = plain_first(&root, &e);
    launched_here(&root, &e, &tree);
    std::fs::write(tree.join("scripts/new.py"), "new\n").unwrap();
    let revert = format!("keep=revert:{c1}");
    let ask = words(&["take", "T01", "9001", "at=refs/heads/staging", &revert]);
    let r = super::run(&ask, &root, &e);
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stderr.contains("carries work"), "{}", r.stderr);
    commit(&tree, "scripts/own.py", "own\n");
    let own = git(&tree, &["rev-parse", "HEAD"]);
    let r = brief(&root, "r1", &e);
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stderr.contains("carries work"), "{}", r.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), own);
}

// Would catch: the ejected change dropped where the tree's HEAD has come to hold it (a stopped hand-in moved it) since its handout
// logged that it builds on it.
// Asserts REPAIR_TREE_AT_ITS_REF.taken_up_in_place.
#[test]
fn a_change_the_tree_builds_on_and_now_holds_committed_is_applied_again() {
    let (dir, root) = told::layout_world("pool-taken-up-committed");
    let e = staged(&dir);
    let (tree, [c1, s1]) = plain_first(&root, &e);
    launched_here(&root, &e, &tree);
    let log = common_of(&root).join("builder-pool.log");
    let on = format!("{{\"utc\":\"2026-12-26T07:07:23Z\",\"event\":\"builds-on\",\"tree\":\"{}\",\"detail\":\"9001 T01\",\"commit\":\"{c1}\"}}\n", tree.display());
    std::fs::write(&log, std::fs::read_to_string(&log).unwrap() + &on).unwrap();
    let r = brief(&root, "r1", &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), s1);
    let n = std::fs::read_to_string(tree.join("scripts/n.py")).unwrap();
    assert_eq!(n, "n = 1\n");
}

mod e2e;

// How a take-up looks at each point a kill can leave it, once the work is kept: `begun` alone; the tree moved to the start; the work's
// apply stopped halfway; the work and the ejected change applied and logged, the ref not yet gone; and a
// tree being put back, its HEAD on the kept work.
const CUTS: [&str; 5] = ["kept", "moved", "halfway", "applied", "put back"];

// The take-up of `held`'s tree, its work kept, left as a kill at `at` of [`CUTS`] leaves it, `c1` the ejected change and `s1` the start.
fn cut_at(root: &Path, held: &karo_text::builder_pool::Tree, at: &str, (c1, s1): (&str, &str)) {
    let before = cut::Before::default();
    let kept = cut::begun(held, &before, "the work").unwrap();
    assert!(kept.edited);
    if at == "kept" {
        return;
    }
    git(&held.tree, &["reset", "-q", "--hard", s1]);
    if at == "moved" {
        return;
    }
    if at == "put back" {
        git(&held.tree, &["reset", "-q", "--hard", &kept.work]);
        return;
    }
    std::fs::write(held.tree.join("scripts/new.py"), "ne").unwrap();
    if at == "halfway" {
        return;
    }
    std::fs::write(held.tree.join("scripts/new.py"), "new\n").unwrap();
    std::fs::write(held.tree.join("scripts/n.py"), "n = 1\n").unwrap();
    let log = common_of(root).join("builder-pool.log");
    let on = format!("{{\"utc\":\"2026-12-26T07:07:23Z\",\"event\":\"builds-on\",\"tree\":\"{}\",\"detail\":\"9001 T01\",\"commit\":\"{c1}\"}}\n", held.tree.display());
    std::fs::write(&log, std::fs::read_to_string(&log).unwrap() + &on).unwrap();
}

// Would catch: a builder's finished work gone from its tree, or the ejected change missing, where the run that carried them was killed
// partway and the brief is asked again.
// Asserts REPAIR_TREE_AT_ITS_REF.taken_up_in_place.
#[test]
fn a_take_up_cut_short_at_any_point_starts_over_with_the_work_and_the_change_whole() {
    for at in CUTS {
        let (dir, root) =
            told::layout_world(&format!("pool-taken-up-cut-{}", at.replace(' ', "-")));
        let e = staged(&dir);
        let (tree, [c1, s1]) = plain_first(&root, &e);
        launched_here(&root, &e, &tree);
        std::fs::write(tree.join("scripts/new.py"), "new\n").unwrap();
        let held = pool_of(&root).into_iter().find(|t| t.tree == tree).unwrap();
        cut_at(&root, &held, at, (&c1, &s1));
        let r = brief(&root, "r1", &e);
        assert_eq!(r.code, 0, "{at}: {}", r.stderr);
        assert!(r.stderr.contains("was cut short"), "{at}: {}", r.stderr);
        assert_eq!(git(&tree, &["rev-parse", "HEAD"]), s1, "{at}");
        let read = |f: &str| std::fs::read_to_string(tree.join(f)).unwrap();
        assert_eq!(read("scripts/new.py"), "new\n", "{at}");
        assert_eq!(read("scripts/n.py"), "n = 1\n", "{at}");
        assert_eq!(git(&tree, &["for-each-ref", cut::REF]), "", "{at}");
    }
}

// Would catch: the take going on over a tree whose work git would not put back, or an earlier hold's work laid over a later one's.
// Asserts REPAIR_TREE_AT_ITS_REF.taken_up_in_place.
#[test]
fn a_cut_take_up_that_cannot_be_put_back_is_refused_and_an_earlier_hold_s_is_passed_over() {
    let (dir, root) = told::layout_world("pool-taken-up-cut-not");
    let e = staged(&dir);
    let (tree, [c1, s1]) = plain_first(&root, &e);
    launched_here(&root, &e, &tree);
    std::fs::write(tree.join("scripts/new.py"), "new\n").unwrap();
    let mut held = pool_of(&root).into_iter().find(|t| t.tree == tree).unwrap();
    cut_at(&root, &held, "moved", (&c1, &s1));
    let work = git(&tree, &["rev-parse", cut::REF]);
    let lock = PathBuf::from(git(&tree, &["rev-parse", "--absolute-git-dir"])).join("index.lock");
    std::fs::write(&lock, "").unwrap();
    let r = brief(&root, "r1", &e);
    let put = cut::put_back(&tree, &work, &s1).unwrap_err();
    std::fs::remove_file(&lock).unwrap();
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stderr.contains("could not be put back"), "{}", r.stderr);
    assert!(put.starts_with("git reset -q --hard "), "{put}");
    assert_eq!(git(&tree, &["rev-parse", cut::REF]), work);
    held.since = "2026-12-27T00:00:00Z".to_owned();
    assert!(cut::resumed(&held).unwrap().is_none());
    assert!(!tree.join("scripts/new.py").exists());
}

// Would catch: a later change of a repair of two dropped at a take-up, or the first applied twice where the run was cut between them.
// Asserts REPAIR_TREE_AT_ITS_REF.taken_up_in_place.
#[test]
fn a_take_up_of_two_changes_cut_after_the_first_ends_with_both_and_the_work() {
    let (dir, root) = told::layout_world("pool-taken-up-two");
    let e = staged(&dir);
    let (tree, [c1, s1]) = plain_first(&root, &e);
    launched_here(&root, &e, &tree);
    let back = git(&root, &["rev-parse", "--abbrev-ref", "HEAD"]);
    git(&root, &["checkout", "-q", "--detach", &c1]);
    commit(&root, "scripts/m.py", "m = 1\n");
    let c2 = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "-q", &back]);
    std::fs::write(tree.join("scripts/new.py"), "new\n").unwrap();
    let held = pool_of(&root).into_iter().find(|t| t.tree == tree).unwrap();
    cut_at(&root, &held, "applied", (&c1, &s1));
    let keep = format!("keep=pick:{c1},{c2}");
    let ask = words(&["take", "T01", "9001", "at=refs/heads/staging", &keep]);
    let r = super::run(&ask, &root, &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let changed = git(&tree, &["status", "--porcelain", "-uall"]);
    assert_eq!(changed.lines().count(), 3, "{changed}");
    let read = |f: &str| std::fs::read_to_string(tree.join(f)).unwrap();
    let all = ["scripts/n.py", "scripts/m.py", "scripts/new.py"].map(read);
    assert_eq!(all, ["n = 1\n", "m = 1\n", "new\n"]);
}
