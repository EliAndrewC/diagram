// The done commits' smaller readers, asked directly: the kind a hand-in is read as, the lane's line, the pool log's readings of a
// hold, a build half's commit kept again, a handout's rest, and a done read that failed.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{commit, git, put};
use serde_json::json;

use crate::builder_tree::{self, Pool};
use crate::dones::{lost, pool_log, rest, whole};
use crate::told::{layout_world, Told};
use crate::world::{common_of, env, words};

fn pool(root: &Path) -> Pool {
    builder_tree::pool(root).ok().unwrap()
}

fn log(root: &Path, line: &serde_json::Value) {
    builder_tree::log_in(&common_of(root), line);
}

// Catches a build half claiming its whole task (rule 1) still read as a build half, or another kind changed.
#[test]
fn a_build_half_that_completes_its_task_is_read_as_a_fix() {
    let half = || Some("build-half".to_owned());
    assert_eq!(
        whole::kind(half(), "x\nCompletes: T01\n"),
        Some("fix".to_owned())
    );
    assert_eq!(
        whole::kind(half(), "No closing half: x"),
        Some("fix".to_owned())
    );
    assert_eq!(whole::kind(half(), "x"), half());
    assert_eq!(whole::kind(None, "Completes: T01"), None);
    let line = whole::lane_line(true, "9001", &["T01".to_owned()], &[]);
    assert!(line.starts_with("handed in to the lane "), "{line}");
    let next = "the task stays open for its closing half - make builder-brief T=T01 F=9001 KIND=closing-half";
    assert!(line.contains(next), "{line}");
    let failed = whole::off_staging_of(Path::new("/x"), Err("git did not start".to_owned()));
    assert_eq!(failed, "builder-done: git did not start\n");
}

// Catches a reading of the log's end alone that takes a hold for unbriefed where its brief stands farther back than the first read, or
// that reads a line cut at the read's start.
#[test]
fn a_hold_older_than_the_log_s_end_is_read_from_where_it_began() {
    let (_dir, root) = layout_world("pool-log-long");
    let p = pool(&root);
    let (a, holder) = (Path::new("/trees/b1"), "9001 T01");
    let line = |tree: &str, event: &str, more: &str| {
        format!("{{\"event\":\"{event}\",\"tree\":\"{tree}\",\"detail\":\"{holder}\"{more}}}\n")
    };
    let mut text = line("/trees/b1", "brief", ",\"kind\":\"measurement\"");
    text += &line("/trees/b1", "take", "");
    text += &line("/trees/b1", "brief", ",\"kind\":\"fix\"");
    let other = line(
        "/trees/b2",
        "take",
        &format!(",\"why\":\"{}\"", "x".repeat(4000)),
    );
    text += &other.repeat(1400);
    let at = p.common.join("builder-pool.log");
    std::fs::write(&at, &text).unwrap();
    assert_eq!(pool_log::kind_of(&p, a, holder).as_deref(), Some("fix"));
    assert_eq!(pool_log::briefs(&p, a, holder).len(), 1);
    // a tree the log never names is asked of the whole of it
    assert!(pool_log::briefs(&p, Path::new("/trees/b9"), holder).is_empty());
    std::fs::remove_file(&at).unwrap();
    assert!(pool_log::briefs(&p, a, holder).is_empty());
}

// Catches a hold's reading that loses a task handed in before a grow, counts one from an earlier hold, or names the wrong entry or
// kind; and a carry named from a tree other than the one its done line names.
#[test]
fn a_hold_s_hand_ins_entry_and_kind_are_read_from_the_pool_s_log() {
    let (_dir, root) = layout_world("pool-log-hold");
    let p = pool(&root);
    let (a, b) = (Path::new("/trees/b1"), Path::new("/trees/b2"));
    let holder = "9001 T01,T02,T03";
    let at = |tree: &Path, event: &str, extra: serde_json::Value| {
        let mut line = json!({"event": event, "tree": tree, "detail": holder});
        line.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        log(&root, &line);
    };
    // b1: a done of an earlier hold, then T01 handed in, the hold grown, T02 and T03 handed in
    at(a, "done", json!({"detail": "9001 T09", "commit": "c0"}));
    at(a, "take", json!({}));
    at(a, "done", json!({"detail": "9001 T01", "commit": "c1"}));
    at(a, "take", json!({"grown": true}));
    at(a, "done", json!({"detail": "9001 T02,T03", "commit": "c2"}));
    assert_eq!(pool_log::handed(&p, a), ["T01", "T02", "T03"]);
    at(a, "take", json!({}));
    assert!(pool_log::handed(&p, a).is_empty());
    // b2: briefed twice under its hold, the last entry and kind named
    at(b, "brief", json!({"entry": 2, "kind": "fix"}));
    at(b, "take", json!({}));
    assert_eq!(pool_log::entry_of(&p, b, holder), None);
    assert_eq!(pool_log::kind_of(&p, b, holder), None);
    at(b, "brief", json!({"entry": 3, "kind": "fix"}));
    at(b, "brief", json!({"kind": "build-half"}));
    assert_eq!(pool_log::entry_of(&p, b, holder), Some(3));
    assert_eq!(
        pool_log::kind_of(&p, b, holder),
        Some("build-half".to_owned())
    );
    assert_eq!(
        pool_log::carry_command(&p, "c1"),
        "make carry FROM=/trees/b1 COMMIT=c1"
    );
    assert_eq!(
        pool_log::carry_command(&p, "c9"),
        format!("make carry FROM={} COMMIT=c9", p.clone.display())
    );
}

// Catches a hold read as unbriefed where a builder was briefed in it (whatever its brief's detail, or past a grow), where the log
// shows no start, or where the start names another holder; and one taken and never briefed read as briefed.
#[test]
fn a_hold_taken_and_never_briefed_is_read_as_unbriefed() {
    let (_dir, root) = layout_world("pool-log-unbriefed");
    let p = pool(&root);
    let b = Path::new("/trees/light2");
    let holder = "500 T08";
    let at = |event: &str, extra: serde_json::Value| {
        let mut line = json!({"event": event, "tree": b, "detail": holder});
        line.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        log(&root, &line);
    };
    assert!(!pool_log::unbriefed(&p, b, holder), "no log, no start");
    // an earlier hold briefed, then the session's take with no brief
    at("take", json!({"detail": "500 T04"}));
    at("brief", json!({"detail": "500 T04", "kind": "fix"}));
    at("release", json!({"detail": "500 T04"}));
    at("take", json!({}));
    assert!(pool_log::unbriefed(&p, b, holder));
    assert!(!pool_log::unbriefed(&p, b, "500 T09"), "another holder");
    // a grow's take reads past to the start, still unbriefed; a brief of any detail ends it
    at("take", json!({"grown": true, "detail": "500 T08,T09"}));
    assert!(pool_log::unbriefed(&p, b, holder));
    at("brief", json!({"detail": "500 T08,T09", "kind": "fix"}));
    assert!(!pool_log::unbriefed(&p, b, holder));
}

// Catches a hand-in naming another commit than the one its tree started at, or one where no start is recorded.
#[test]
fn a_hand_in_s_base_is_the_commit_its_tree_started_at() {
    let (dir, root) = layout_world("pool-log-base");
    let e = env(&dir);
    let took = builder_tree::run(&words(&["take", "T01", "9001"]), &root, &e);
    let tree = std::path::PathBuf::from(took.stdout.trim());
    let p = pool(&root);
    let at = l7r_text::builder_pool::Started {
        start: "staging".to_owned(),
        base: git(&root, &["rev-parse", "HEAD"]),
    };
    l7r_text::builder_pool::set_started(&common_of(&root), &tree, &at).unwrap();
    assert_eq!(pool_log::base_at(&p, &tree), Some(at.base));
    assert_eq!(pool_log::base_at(&p, Path::new("/not/held")), None);
}

// A world whose 9001 T01 handed in as `kind` (its brief and done lines logged), its commit on no ref: the root and the commit.
fn lost_half(tag: &str, kind: &str) -> (Told, std::path::PathBuf, String) {
    let (dir, root) = layout_world(tag);
    commit(&root, "scripts/n.py", "n = 1\n");
    let sha = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["reset", "-q", "--hard", "HEAD~1"]);
    let tree = "/trees/b1";
    log(
        &root,
        &json!({"event": "brief", "tree": tree, "detail": "9001 T01", "kind": kind}),
    );
    log(
        &root,
        &json!({"utc": "2026-12-20T10:00:00Z", "event": "done", "tree": tree, "detail": "9001 T01", "commit": sha, "handed_in": true}),
    );
    (dir, root, sha)
}

const ONE: &str = "refs/heads/task/9001-T01";

// Catches a build half's commit left on no ref, a branch that stands moved, or a commit kept that HEAD, a done ref or a closing
// half already holds.
#[test]
fn a_build_half_s_commit_on_no_ref_is_kept_again_at_its_branch() {
    let t01 = ["T01".to_owned()];
    let (_dir, root, sha) = lost_half("lost-again", "build-half");
    let p = pool(&root);
    let said = lost::kept_again(&p, &t01, "9001");
    assert_eq!(
        said,
        format!(
            "builder-tree: the build half's {} was on no ref: kept again at {ONE} (494 T81)\n",
            &sha[..10]
        )
    );
    assert_eq!(git(&root, &["rev-parse", ONE]), sha);
    // standing: left as it is
    assert_eq!(lost::kept_again(&p, &t01, "9001"), "");
    // kept under its done ref instead: nothing lost
    git(&root, &["update-ref", "-d", ONE]);
    git(&root, &["update-ref", "refs/l7r/done/9001-T01", &sha]);
    assert_eq!(lost::kept_again(&p, &t01, "9001"), "");
    // another task: nothing of its own
    assert_eq!(lost::kept_again(&p, &["T02".to_owned()], "9001"), "");
    // on no ref again, asked by a handout: put back before the done commits are read, so the handout builds on it
    git(&root, &["update-ref", "-d", "refs/l7r/done/9001-T01"]);
    let mut e = env(&root);
    e.apply = vec!["/no/such/apply".to_owned()];
    let built = crate::dones::build_on(&p, &root, &t01, "9001", "9001 T01", false, &e);
    let on = format!("the handout could not build on {ONE} (");
    assert!(built.unwrap_err().contains(&on));
    // the clone's HEAD holding its pick: carried, not lost
    git(&root, &["update-ref", "-d", ONE]);
    git(&root, &["cherry-pick", &sha]);
    assert_eq!(lost::kept_again(&p, &t01, "9001"), "");
    // a closing half's: not lost
    let (_dir, root, _) = lost_half("lost-closed", "closing-half");
    assert_eq!(lost::kept_again(&pool(&root), &t01, "9001"), "");
    // a commit the store no longer holds: said, nothing to build on
    let (_dir, root, sha) = lost_half("lost-gone", "build-half");
    let path = common_of(&root).join("builder-pool.log");
    let was = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, was.replace(&sha, &"d".repeat(40))).unwrap();
    let said = lost::kept_again(&pool(&root), &t01, "9001");
    assert!(said.contains(&format!("is on no ref and could NOT be put back at {ONE}: this handout starts without its work (494 T81)")), "{said}");
}

// Catches a hand-in let through while its rest names a change the tree does not hold, one refused for a change it holds or for a
// `specs/` file alone, and a rest that cannot be written said as written.
#[test]
fn a_rest_whose_change_the_tree_lacks_refuses_the_hand_in() {
    let (_dir, root) = layout_world("rest-unapplied");
    assert_eq!(rest::unapplied(&root, &[]), None);
    put(&root, "specs/9001-x/plan.md", "a plan\n");
    commit(&root, "scripts/r.py", "r = 1\n");
    let sha = git(&root, &["rev-parse", "HEAD"]);
    let said = rest::write(&root, &[sha.clone()]);
    assert!(
        said.contains("not applied yet, to apply stacked once the conflict is resolved"),
        "{said}"
    );
    let refused = rest::unapplied(&root, &[]).unwrap();
    assert!(
        refused.contains(&format!(
            "its change {} is not in the tree (scripts/r.py unchanged)",
            &sha[..10]
        )),
        "{refused}"
    );
    let changed = [("M".to_owned(), "scripts/r.py".to_owned())];
    assert_eq!(rest::unapplied(&root, &changed), None);
    rest::clear(&root);
    assert_eq!(rest::unapplied(&root, &[]), None);
    let nowhere = rest::write(Path::new("/no/such/tree"), &[sha]);
    assert!(
        nowhere.contains("not applied yet, and not written ("),
        "{nowhere}"
    );
    assert!(nowhere.contains("make carry-stacked COMMIT="), "{nowhere}");
}

// Catches a done read that did not start listed as no done commit waiting.
#[test]
fn a_listing_whose_done_read_failed_says_why() {
    let (dir, root) = layout_world("listing-unread");
    let p = pool(&root);
    let e = env(&dir);
    let said = l7r_gate_task_base::with_git("/no/such/git", || crate::dones::listed(&p, &e));
    assert!(
        said.starts_with("builder-trees: the done commits ("),
        "{said}"
    );
    assert!(!said.contains("no done commit waits"), "{said}");
}

// Catches a done commit that HEAD holds by its history but that the lane's log says was ejected (reverted on a shared branch, its
// commit kept in the ancestry) read as carried: `lane_log::held_and_not_ejected`, asked before "carried".
#[test]
fn an_ejected_done_commit_held_by_head_is_still_uncarried() {
    let done = |name: &str, sha: &str, key: &str| crate::dones::Done {
        name: name.to_owned(),
        refname: format!("refs/l7r/done/{name}"),
        sha: sha.to_owned(),
        key: key.to_owned(),
    };
    let all = [
        done("9001-T01", &"a".repeat(40), "100\theld"),
        done("9001-T02", "bbb", "100\tnot held"),
        done("9001-T03", "ccc", "101\theld"),
    ];
    let held = std::iter::once("100\theld".to_owned()).collect();
    let names = |lane: &[serde_json::Value]| -> Vec<String> {
        let left = crate::dones::not_held(&all, &held, lane);
        left.iter().map(|d| d.name.clone()).collect()
    };
    assert_eq!(names(&[]), ["9001-T02", "9001-T03"]);
    let eject = json!({"utc": "2026-11-28T00:00:00Z", "event": "eject", "batch": "check-1", "change": "a".repeat(40), "repair": "r1", "why": "red"});
    assert_eq!(names(&[eject]), ["9001-T01", "9001-T02", "9001-T03"]);
}

// Catches the lane's log read by a token that a line naming the commit does not hold, so that an ejected commit reads as carried.
#[test]
fn a_commit_the_history_holds_waits_again_where_the_lane_s_log_names_it_ejected() {
    let (_dir, root) = layout_world("uncarried-named");
    commit(&root, "rust/a.rs", "fn a() {}\n");
    let sha = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/l7r/done/9001-T01", &sha]);
    let all = crate::dones::dones(&root).unwrap();
    let left = |rev: &str| crate::dones::uncarried_by(&root, rev, &all).len();
    assert_eq!((left("HEAD"), left("HEAD~1")), (0, 1));
    // the line naming it cuts it short
    let eject = json!({"batch": "check-1", "change": &sha[..10], "repair": "r1", "why": "red"});
    let now = "2026-12-25T00:00:00Z";
    l7r_lane::lane_log::write::append(&common_of(&root), now, "eject", &eject).unwrap();
    assert_eq!((left("HEAD"), left("HEAD~1")), (1, 1));
}

// Catches a build half handed in under its task's old name not kept again for the task it is now.
#[test]
fn a_moved_task_s_lost_build_half_is_kept_again() {
    let (_dir, root, sha) = lost_half("lost-moved", "build-half");
    let map = root.join("specs/task-map.tsv");
    std::fs::create_dir_all(root.join("specs")).unwrap();
    std::fs::write(map, "9001 T01\t9001 T02\t2026-12-25\n").unwrap();
    let said = lost::kept_again(&pool(&root), &["T02".to_owned()], "9001");
    assert!(said.contains(&format!("kept again at {ONE}")), "{said}");
    assert_eq!(git(&root, &["rev-parse", ONE]), sha);
}
