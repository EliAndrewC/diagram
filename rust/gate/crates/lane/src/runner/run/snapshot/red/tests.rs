// The snapshot batch's red helpers on their own (feature 464 T42, the night's coverage debt): the candidate's revert when the
// ejection's commits do not pick (the change reverted alone, or neither, or its commit refused, or the ref moved), the candidate
// formed again where a pick stops (a fix-up's own red's, a cut's until 468 T176; a hold-out's, 468 T176), a span's revert at a prefix's gate, the pool's line that cannot be written, the trees
// no ejection touches, a merge that took main found red, and a checkout that fails.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git, put};
use l7r_shared::builder_pool::{self, Started, Tree};
use serde_json::json;

use super::super::super::{Lane, Redden};
use super::*;
use crate::attribute::Verdict;

// A clone whose base holds the feature's spec directory and a `make done` that passes; `f.txt` then written `x` by `e`, `y`, `z`,
// with `r1` (made at `y`) and `r2` (made at `z`) each its deletion, the stand-in of an ejection's revert.
struct World {
    _dir: l7r_shared::tempdir::TempDir,
    root: PathBuf,
    common: PathBuf,
    base: String,
    e: String,
    y: String,
    r1: String,
    r2: String,
}

fn at(root: &Path, rel: &str, text: &str) -> String {
    commit(root, rel, text);
    git(root, &["rev-parse", "HEAD"])
}

fn gone(root: &Path, from: &str) -> String {
    git(root, &["checkout", "-q", "--detach", from]);
    git(root, &["rm", "-q", "f.txt"]);
    git(root, &["commit", "-qm", "revert"]);
    git(root, &["rev-parse", "HEAD"])
}

fn world(tag: &str) -> World {
    let dir = l7r_shared::tempdir::TempDir::new(tag);
    let root = dir.join("clone");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    commit(&root, "specs/461-x/tasks.md", "- [ ] T01 one\n");
    let base = at(&root, "Makefile", "done:\n\t@true\n");
    // e's record file beside its code: a revert of e alone puts it back as the tree has it
    put(&root, "specs/461-x/notes.md", "n\n");
    let e = at(&root, "f.txt", "x\n");
    let y = at(&root, "f.txt", "y\n");
    let r1 = gone(&root, &y);
    git(&root, &["checkout", "-q", "--detach", &y]);
    let z = at(&root, "f.txt", "z\n");
    let r2 = gone(&root, &z);
    git(&root, &["checkout", "-q", "--detach", &base]);
    let common = root.join(".git");
    World {
        _dir: dir,
        root,
        common,
        base,
        e,
        y,
        r1,
        r2,
    }
}

fn lane(w: &World) -> Lane<'_> {
    Lane {
        common: &w.common,
        now: &|| 0.0,
        env: &|_| None,
        moved: Box::leak(Box::default()),
    }
}

fn hand_in(commit: &str) -> HandIn {
    HandIn {
        feature: "461".to_owned(),
        tasks: vec!["T01".to_owned()],
        commit: commit.to_owned(),
        at: String::new(),
        repair_of: None,
        build_half: false,
    }
}

fn reset(w: &World, to: &str) {
    clean(&w.root);
    git(&w.root, &["checkout", "-q", "--detach", to]);
}

#[test]
fn the_candidate_s_revert_falls_back_to_the_change_alone_and_each_way_it_cannot_be_made_is_said() {
    let w = world("lane-red-onto");
    let l = lane(&w);
    let h = hand_in(&w.e);
    let name = ref_of("lane-1");
    let s = Snap {
        id: "lane-1",
        d: &w.y,
        tree: &w.root,
    };
    // no candidate
    let err = onto_candidate(&l, &s, &h, &[], "r", false).unwrap_err();
    assert!(err.contains("names no commit"), "{err}");
    // a candidate that is no commit: it cannot be checked out
    let tree_obj = git(&w.root, &["rev-parse", &format!("{}^{{tree}}", w.base)]);
    git(&w.root, &["update-ref", &name, &tree_obj]);
    let err = onto_candidate(&l, &s, &h, &[], "r", false).unwrap_err();
    assert!(err.contains("could not be checked out"), "{err}");
    // at e: r1 (made at y) does not pick, so e is reverted alone and committed
    git(&w.root, &["update-ref", &name, &w.e]);
    let (first, gained, dropped) =
        onto_candidate(&l, &s, &h, &[w.r1.clone()], &w.r1, false).unwrap();
    assert_eq!(gained, [first.clone()]);
    assert!(!dropped);
    assert_eq!(git(&w.root, &["rev-parse", &name]), first);
    assert!(!w.root.join("f.txt").exists());
    // at y: neither r2 (made at z) nor a revert of e applies
    reset(&w, &w.base);
    git(&w.root, &["update-ref", &name, &w.y]);
    let err = onto_candidate(&l, &s, &h, &[w.r2.clone()], &w.r2, false).unwrap_err();
    assert!(err.starts_with("neither "), "{err}");
    // at e again, the commit refused by a hook
    reset(&w, &w.base);
    git(&w.root, &["update-ref", &name, &w.e]);
    let hook = w.common.join("hooks/pre-commit");
    l7r_gate_core::write_executable(&hook, "#!/bin/sh\nexit 1\n");
    let err = onto_candidate(&l, &s, &h, &[w.r1.clone()], &w.r1, false).unwrap_err();
    assert!(err.contains("could not be committed"), "{err}");
    std::fs::remove_file(&hook).unwrap();
    // the ref locked by another writer: it cannot be moved
    reset(&w, &w.base);
    let lock = w.common.join(format!("{name}.lock"));
    std::fs::write(&lock, "").unwrap();
    let err = onto_candidate(&l, &s, &h, &[w.r1.clone()], &w.r1, false).unwrap_err();
    assert!(err.contains("moved while it was reverted"), "{err}");
    std::fs::remove_file(&lock).unwrap();
}

#[test]
fn the_cut_s_candidate_takes_an_ejection_again_by_reverting_it_alone_and_says_what_it_cannot() {
    let w = world("lane-red-reform");
    let l = lane(&w);
    let line = |id: &str, fields: serde_json::Value| {
        let mut v = fields;
        v["batch"] = json!(id);
        crate::log::append(&w.common, "2026-11-29T00:00:00Z", "revert", &v).unwrap();
    };
    // a cut that cannot be checked out
    let e = reform(&l, "lane-1", &w.root, "nosuchcommit").unwrap_err();
    assert!(e.contains("could not be checked out"), "{e}");
    // at e: a revert line of a change the cut does not hold passed by; e's line, with no `commits`, its `to` r1 - which does not
    // pick at e, so e is reverted alone
    line(
        "lane-2",
        json!({"branch": ref_of("lane-2"), "reverted": w.r2, "to": w.r2}),
    );
    line(
        "lane-2",
        json!({"branch": ref_of("lane-2"), "reverted": w.e, "to": w.r1}),
    );
    assert_eq!(reform(&l, "lane-2", &w.root, &w.e), Ok(()));
    let formed = git(&w.root, &["rev-parse", &ref_of("lane-2")]);
    assert_eq!(git(&w.root, &["rev-parse", &format!("{formed}^")]), w.e);
    // at y: neither r2 nor e's revert applies - the ejected code would return
    line(
        "lane-3",
        json!({"branch": ref_of("lane-3"), "reverted": w.e, "commits": [w.r2]}),
    );
    let e = reform(&l, "lane-3", &w.root, &w.y).unwrap_err();
    assert!(e.contains("cannot be made again at its cut"), "{e}");
    // the ref locked: the cut's candidate cannot be moved
    line(
        "lane-4",
        json!({"branch": ref_of("lane-4"), "reverted": w.e, "commits": [w.r1]}),
    );
    let lock = w.common.join(format!("{}.lock", ref_of("lane-4")));
    std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
    std::fs::write(&lock, "").unwrap();
    let e = reform(&l, "lane-4", &w.root, &w.e).unwrap_err();
    assert!(e.contains("could not be moved"), "{e}");
}

// A HOLD-OUT TAKES THE BATCH'S OWN REVERT AGAIN (468 T176): a revert of an earlier ejection whose pick stops without the held change
// is never read as built on it - its change reverted alone, passed by where that change left with the held ones, and an error where
// it cannot be reverted (the ejected code would return).
#[test]
fn a_hold_out_takes_the_batch_s_own_revert_again_and_says_what_it_cannot() {
    let w = world("lane-red-hold-out");
    let l = lane(&w);
    git(
        &w.root,
        &["update-ref", "refs/remotes/origin/main", &w.base],
    );
    let line = |id: &str, fields: serde_json::Value| {
        let mut v = fields;
        v["batch"] = json!(id);
        v["branch"] = json!(ref_of(id));
        crate::log::append(&w.common, "2026-12-05T00:00:00Z", "revert", &v).unwrap();
        git(&w.common, &["update-ref", &ref_of(id), &w.r1]);
    };
    let held = [w.y.clone()];
    // r1 (its `to`) reverts e: y held, r1's pick stops at e, so e is reverted alone
    line("lane-1", json!({"reverted": w.e, "to": w.r1}));
    let made = super::super::out::hold_out(&l, "lane-1", &w.root, &held, None).unwrap();
    assert!(made.built_on.is_empty() && !made.dropped, "{made:?}");
    let tip = git(&w.root, &["rev-parse", &ref_of("lane-1")]);
    let said = git(&w.root, &["log", "-1", "--format=%s", &tip]);
    assert!(said.contains("taken again at a hold-out"), "{said}");
    // e picked again (its copy's tree e's), then reverted
    let tree = |at: &str| git(&w.root, &["rev-parse", &format!("{at}^{{tree}}")]);
    assert_eq!(tree(&format!("{tip}^")), tree(&w.e));
    // r1 (its `commits`) reverts y, which is held itself: passed by
    line("lane-2", json!({"reverted": w.y, "commits": [w.r1]}));
    let made = super::super::out::hold_out(&l, "lane-2", &w.root, &held, None).unwrap();
    assert!(made.built_on.is_empty(), "{made:?}");
    assert_eq!(tree(&ref_of("lane-2")), tree(&w.e));
    // r1 reverts r2, which cannot be reverted at e: an error, the tree clean
    line("lane-3", json!({"reverted": w.r2, "commits": [w.r1]}));
    let e = super::super::out::hold_out(&l, "lane-3", &w.root, &held, None).unwrap_err();
    let named = e.contains("cannot be made again past its held changes");
    assert!(named, "{e}");
    assert_eq!(git(&w.root, &["status", "--porcelain"]), "");
}

// A HOLD-OUT LAYS NO BOX MAIN HOLDS AGAIN (477 T183; lane-324, 2026-12-08): `origin/main` holds a change's box where its landing
// put it, and the chain's filing and that change re-picked onto it append the box at the file's end - git's clean text merge laid
// 484 T27 twice and spec-lint refused the batch. The change's copy is still made (its subject kept, read as its change), the box
// once.
#[test]
fn a_hold_out_lays_no_box_main_already_holds_again() {
    let w = world("lane-red-hold-out-box");
    let l = lane(&w);
    let rel = "specs/461-x/tasks.md";
    git(&w.root, &["checkout", "-q", "--detach", &w.base]);
    let b0 = at(&w.root, rel, "- [ ] T01 one\n- [ ] T02 two\n");
    let boxed = "- [ ] T27 three\n      research: rendering\n";
    let main = at(
        &w.root,
        rel,
        &format!("- [ ] T01 one\n{boxed}- [ ] T02 two\n"),
    );
    git(&w.root, &["checkout", "-q", "--detach", &b0]);
    let filed = "- [ ] T01 one\n- [ ] T02 two\n- [ ] T26 four\n";
    at(&w.root, rel, filed);
    let change = at(&w.root, rel, &format!("{filed}{boxed}"));
    git(&w.root, &["update-ref", "refs/remotes/origin/main", &main]);
    git(&w.common, &["update-ref", &ref_of("lane-5"), &change]);
    let made = super::super::out::hold_out(&l, "lane-5", &w.root, &[w.y.clone()], None).unwrap();
    assert!(made.built_on.is_empty(), "{made:?}");
    let tip = git(&w.root, &["rev-parse", &ref_of("lane-5")]);
    let text = git(&w.root, &["show", &format!("{tip}:{rel}")]);
    assert_eq!(text.matches("T27").count(), 1, "{text}");
    assert!(text.ends_with("- [ ] T26 four"), "{text}");
    let subject = |c: &str| git(&w.root, &["log", "-1", "--format=%s%x00%at", c]);
    assert_eq!(subject(&tip), subject(&change));
}

// The tasks.md of T183's hold-out case: `[b0, main, filing, change]` - `main` holds T27 mid-file, and `filing` (T26 appended at
// `b0`) then `change` (T27 appended after it), picked onto `main`, are git's clean merge laying T27 at the end again.
fn boxed_twice(w: &World) -> [String; 4] {
    let rel = "specs/461-x/tasks.md";
    git(&w.root, &["checkout", "-q", "--detach", &w.base]);
    let b0 = at(&w.root, rel, "- [ ] T01 one\n- [ ] T02 two\n");
    let boxed = "- [ ] T27 three\n      research: rendering\n";
    let main = at(
        &w.root,
        rel,
        &format!("- [ ] T01 one\n{boxed}- [ ] T02 two\n"),
    );
    git(&w.root, &["checkout", "-q", "--detach", &b0]);
    let filed = "- [ ] T01 one\n- [ ] T02 two\n- [ ] T26 four\n";
    let filing = at(&w.root, rel, filed);
    let change = at(&w.root, rel, &format!("{filed}{boxed}"));
    [b0, main, filing, change]
}

// T27's count in `rel` at batch `id`'s candidate ref.
fn t27_at(w: &World, id: &str) -> usize {
    let tip = git(&w.root, &["rev-parse", &ref_of(id)]);
    let text = git(&w.root, &["show", &format!("{tip}:specs/461-x/tasks.md")]);
    text.matches("T27").count()
}

// AN EJECTION TAKEN OUT OF THE CANDIDATE LAYS NO BOX THE CANDIDATE HOLDS AGAIN (477 T186): `take_out`'s pick of the commits the
// ejection made, onto a candidate holding T27 mid-file, goes through `land`'s `pick_copy` as the hold-out's does (477 T183).
#[test]
fn an_ejection_s_pick_onto_the_candidate_lays_no_box_it_holds_again() {
    let w = world("lane-red-onto-box");
    let l = lane(&w);
    let [_, main, filing, change] = boxed_twice(&w);
    git(&w.root, &["update-ref", &ref_of("lane-6"), &main]);
    let s = Snap {
        id: "lane-6",
        d: &main,
        tree: &w.root,
    };
    let made = [filing, change.clone()];
    let (_, gained, _) = onto_candidate(&l, &s, &hand_in(&change), &made, &change, false).unwrap();
    assert_eq!(gained.len(), 2, "{gained:?}");
    assert_eq!(t27_at(&w, "lane-6"), 1);
}

// A CUT'S CANDIDATE TAKES AN EJECTION AGAIN LAYING NO BOX THE CUT HOLDS (477 T186): `retake`'s pick of a revert line's `commits`
// at a cut holding T27 mid-file goes through `land`'s `pick_copy`.
#[test]
fn an_ejection_taken_again_at_the_cut_lays_no_box_it_holds_again() {
    let w = world("lane-red-reform-box");
    let l = lane(&w);
    let [b0, main, filing, change] = boxed_twice(&w);
    let v = json!({"batch": "lane-7", "branch": ref_of("lane-7"), "reverted": b0, "commits": [filing, change]});
    crate::log::append(&w.common, "2026-12-08T00:00:00Z", "revert", &v).unwrap();
    assert_eq!(reform(&l, "lane-7", &w.root, &main), Ok(()));
    assert_eq!(t27_at(&w, "lane-7"), 1);
}

#[test]
fn a_span_s_revert_at_a_prefix_s_gate_falls_back_to_the_change_s_and_else_reads_red() {
    let w = world("lane-red-gate");
    let l = lane(&w);
    let h = hand_in(&w.e);
    let todo = [&h];
    // no session's environment reaches the test (451 T38)
    assert_eq!((l.env)("L7R_EVENTS_DIR"), None);
    // at e: r1 does not pick, e's revert does; the gate runs, green
    reset(&w, &w.e);
    let span = (0, w.e.clone(), 1, w.r1.clone());
    assert_eq!(
        gate(&l, "lane-1", &w.root, &todo, &[&span], &w.e, (1, 1), &[]),
        Ok(true)
    );
    let run = crate::log::read(&w.common).pop().unwrap();
    assert_eq!(run["reverted"], json!([w.r1]));
    // at y: neither applies - read red, nothing run
    reset(&w, &w.y);
    let span = (0, w.e.clone(), 1, w.r2.clone());
    assert_eq!(
        gate(&l, "lane-1", &w.root, &todo, &[&span], &w.y, (1, 2), &[]),
        Ok(false)
    );
}

#[test]
fn a_prefix_red_only_in_what_the_fix_up_fixed_is_green_and_any_other_red_is_red() {
    let w = world("lane-red-gate-fixed");
    let l = lane(&w);
    let h = hand_in(&w.e);
    let todo = [&h];
    let red = "done:\n\t@echo 'f.txt - lines no test reaches: 1'; exit 1\n";
    // red in f.txt's coverage: its unit on the run line, and no fix-up's
    reset(&w, &w.e);
    put(&w.root, "Makefile", red);
    assert_eq!(
        gate(&l, "lane-1", &w.root, &todo, &[], &w.e, (1, 1), &[]),
        Ok(false)
    );
    let run = crate::log::read(&w.common).pop().unwrap();
    let units: Vec<String> = serde_json::from_value(run["red"].clone()).unwrap();
    assert_eq!(units.len(), 1, "{run}");
    assert!(units[0].ends_with("f.txt cover-run"), "{units:?}");
    // the same red where the fix-up fixed that unit: no red prefix
    reset(&w, &w.e);
    put(&w.root, "Makefile", red);
    assert_eq!(
        gate(&l, "lane-1", &w.root, &todo, &[], &w.e, (1, 2), &units),
        Ok(true)
    );
}

#[test]
fn a_merge_that_took_main_found_red_files_one_integrate_entry() {
    let w = world("lane-red-main");
    let l = lane(&w);
    let h = hand_in(&w.e);
    let snap = Snap {
        id: "lane-1",
        d: &w.y,
        tree: &w.root,
    };
    let red = Redden {
        n: 1,
        attempt: "/a/lane-1-1.log".to_owned(),
        units: vec!["lib/two test".to_owned()],
        one_pass: Vec::new(),
        verdict: Verdict::Unplaced,
        review: Vec::new(),
        own: Vec::new(),
        stray: Verdict::Unplaced,
        lint: crate::runner::run::fixup::head::Lint::default(),
    };
    let said = main_red(&l, &snap, &[&h], &w.y, &red).unwrap();
    assert!(said.contains("the merge that took main"), "{said}");
    let entry = &crate::repairs::read(&w.common)[0];
    assert_eq!(entry["why"], "main");
    assert_eq!(entry["batch"], format!("main-{}", w.y).as_str());
    // 468 T141: a second red merge while that repair is open is its duplicate - filed, mooted at once, said as owing nothing
    let again = main_red(&l, &snap, &[&h], &w.e, &red).unwrap();
    assert!(again.contains(crate::moot::duplicate::SAID), "{again}");
    let pool = l7r_shared::lane_log::lines_of(&w.common.join(l7r_shared::builder_queue::LOG));
    assert_eq!(pool.last().unwrap()["duplicate_of"], entry["repair"]);
}

// A red merge's [`Redden`] of `units`.
fn red_of(units: &[&str]) -> Redden {
    Redden {
        n: 1,
        attempt: "/a/lane-1-1.log".to_owned(),
        units: units.iter().map(|u| (*u).to_owned()).collect(),
        one_pass: Vec::new(),
        verdict: Verdict::Unplaced,
        review: Vec::new(),
        own: Vec::new(),
        stray: Verdict::Unplaced,
        lint: crate::runner::run::fixup::head::Lint::default(),
    }
}

#[test]
fn a_red_merge_s_repair_is_started_by_the_runner_and_its_batch_end_line_is_moved() {
    use crate::dispatch::builder::{tier::BRIEF, FIELD, SHELL};
    use l7r_shared::tiers::{set, By, LANE_DISPATCH};
    let w = world("lane-red-main-runner");
    let pool = w.root.with_file_name("pool-r1");
    std::fs::create_dir_all(&pool).unwrap();
    let asked = w.root.with_file_name("asked");
    // the stand-ins of `make builder-brief` (a block naming the pool tree) and `claude` (one that ends at once)
    let sh = w.root.with_file_name("shell");
    let body = format!("#!/bin/sh\nprintf '%s' \"$2\" > {}\nprintf 'BUILDER-BRIEF main r1 KIND=fix JOBS=1 TREE={}\\nSTOP POINT (fix): x\\n'\n", asked.display(), pool.display());
    l7r_gate_core::write_executable(&sh, &body);
    let claude = w.root.with_file_name("claude");
    l7r_gate_core::write_executable(&claude, "#!/bin/sh\nexit 0\n");
    let (sh, claude) = (
        sh.to_string_lossy().into_owned(),
        claude.to_string_lossy().into_owned(),
    );
    let env = move |k: &str| match k {
        crate::dispatch::PROGRAM => Some(claude.clone()),
        SHELL => Some(sh.clone()),
        _ => None,
    };
    assert_eq!(env("OTHER"), None);
    let l = Lane {
        env: &env,
        ..lane(&w)
    };
    let h = hand_in(&w.e);
    let snap = Snap {
        id: "lane-1",
        d: &w.y,
        tree: &w.root,
    };
    let by = By {
        why: "the trial of 468 T144",
        who: "test",
        utc: "2026-12-04T00:00:00Z",
    };
    set(&w.root, LANE_DISPATCH, "runner", by).unwrap();
    let said = main_red(&l, &snap, &[&h], &w.y, &red_of(&["lib/two test"])).unwrap();
    // the runner briefed the repair's builder through the tier's owe: its line moved, naming the tree and the brief
    let brief = std::fs::read_to_string(&asked).unwrap();
    assert!(brief.ends_with("REPAIR=r1"), "{brief}");
    let lines = crate::log::read(&w.common);
    let owed = lines.iter().rev().find(|x| x["event"] == "owed").unwrap();
    assert_eq!(
        (&owed["repair"], &owed["moved"]),
        (&json!("r1"), &json!(true))
    );
    assert_eq!(owed[FIELD], pool.to_string_lossy().as_ref());
    assert_eq!(owed[BRIEF], brief.as_str());
    assert!(said.contains(STARTED), "{said}");
    // the batch's end line moved: the session is woken by neither
    super::super::super::landed::ended_batch(&l, "lane-1", &[h.clone()], &[], Some(said), 1, None)
        .unwrap();
    let ended = crate::log::read(&w.common).pop().unwrap();
    assert_eq!(
        (&ended["batch"], &ended["moved"]),
        (&json!("lane-1"), &json!(true))
    );
    assert!(l7r_shared::lane_wake::take_unread(&w.common).is_empty());
    assert_eq!(
        l7r_shared::builder_queue::repairs::runner_owned(&w.common),
        ["r1"]
    );
    // its builder ended with nothing handed in: the lane's own sweep wakes the session for it, the tier's runner idle or not
    let stranded =
        || !crate::dispatch::builder::tier::stranded(&w.common, Path::new("/proc")).is_empty();
    assert!((0..250).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        stranded()
    }));
    let made = crate::moves::sweep(&w.common, "2026-12-04T00:01:00Z");
    let woke = made
        .iter()
        .any(|m| m["move"] == "woke" && m["repair"] == "r1");
    assert!(woke);
    assert!(l7r_shared::builder_queue::repairs::runner_owned(&w.common).is_empty());
}

#[test]
fn a_red_merge_s_builder_that_does_not_start_leaves_one_line_the_session_s() {
    use l7r_shared::tiers::{set, By, LANE_DISPATCH};
    let w = world("lane-red-main-nostart");
    let by = By {
        why: "the trial of 468 T144",
        who: "test",
        utc: "2026-12-04T00:00:00Z",
    };
    set(&w.root, LANE_DISPATCH, "runner", by).unwrap();
    let l = lane(&w);
    let h = hand_in(&w.e);
    let snap = Snap {
        id: "lane-1",
        d: &w.y,
        tree: &w.root,
    };
    // no shell to brief with: the tier's owed line written unmoved, the session's; the end line owes nothing beside it
    let said = main_red(&l, &snap, &[&h], &w.y, &red_of(&["lib/two test"])).unwrap();
    assert!(said.contains(APART), "{said}");
    super::super::super::landed::ended_batch(&l, "lane-1", &[h.clone()], &[], Some(said), 1, None)
        .unwrap();
    let taken = l7r_shared::lane_wake::take_unread_split(&w.common);
    let owing: Vec<&String> = taken
        .iter()
        .filter(|(_, info)| !info)
        .map(|(t, _)| t)
        .collect();
    assert_eq!(owing.len(), 1, "{taken:?}");
    assert!(owing[0].contains("filed as integrate repair r1"));
}

#[test]
fn the_pool_s_line_that_cannot_be_written_and_the_trees_no_ejection_touches() {
    let w = world("lane-red-pool");
    // trees not started, or started on a base without the change: no line
    let tree = |name: &str| Tree {
        tree: w.root.with_file_name(name),
        feature: "461".to_owned(),
        tasks: vec!["T09".to_owned()],
        since: "2026-11-29T00:00:00Z".to_owned(),
    };
    builder_pool::write(&w.common, &[tree("unstarted"), tree("before")]).unwrap();
    let start = Started {
        start: "develop".to_owned(),
        base: w.base.clone(),
    };
    builder_pool::set_started(&w.common, &w.root.with_file_name("before"), &start).unwrap();
    assert_eq!(built_on_refused(&w.common, &w.root, "lane-1", &w.e), Ok(()));
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    let refused = std::fs::read_to_string(&log).unwrap_or_default();
    assert!(!refused.contains(BUILT_ON_REFUSED), "{refused}");
    // the pool's log a directory: its line cannot be written
    let _ = std::fs::remove_file(&log);
    std::fs::create_dir_all(&log).unwrap();
    assert!(pool_line(&w.common, &json!({}))
        .unwrap_err()
        .starts_with("lane: "));
    // a tip that cannot be checked out is not brought onto main
    assert!(!onto_main(&w.root, "nosuchcommit"));
}

#[test]
fn the_batch_s_own_edges_no_develop_a_main_not_taken_and_a_hold_with_no_command() {
    let w = world("lane-red-batch-edges");
    let l = lane(&w);
    let h = hand_in(&w.e);
    // no develop: no batch
    let none = std::collections::BTreeSet::new();
    let mut asked = crate::runner::run::Asked {
        current: true,
        declined: None,
    };
    let ran = super::super::step(&l, (&[h.clone()], &[h.clone()], &none), &[], &mut asked);
    assert_eq!(ran, Ok(false));
    // ... and its decline said (477 T314)
    assert_eq!(
        asked.declined.as_deref(),
        Some("develop has no tip to snapshot (464 T01)")
    );
    // main that cannot be taken into staging after a push (no staging): its own owed line
    reset(&w, &w.base);
    assert_eq!(super::super::after_push(&l, "lane-1", &w.root), Ok(()));
    let owed = crate::log::read(&w.common).pop().unwrap();
    let said = owed["line"].as_str().unwrap();
    let untaken = said.contains("main could not be taken into staging");
    assert!(untaken, "{said}");
    // a hold whose rows name no command: its line names none
    let held = super::super::Held {
        rows: vec!["held by T09".to_owned()],
        commands: Vec::new(),
        changes: vec![h],
        attempt: "/a/lane-2-1.log".to_owned(),
    };
    assert_eq!(
        super::super::ended_by_hold(&l, "lane-2", &w.y, &w.root, &held, 1),
        Ok(())
    );
    let line = crate::log::read(&w.common).pop().unwrap();
    let said = line["line"].as_str().unwrap();
    let named = said.contains("is held (held by T09) - the next snapshot forms");
    assert!(named, "{said}");
}

// 464 T133: a prefix brought onto main where main's tick and the prefix's each numbered an archive part alike - the merge stopped on
// the archive's index and note alone - is finished by the archive's rule, the prefix's part renumbered after main's.
#[test]
fn a_merge_of_main_stopped_on_the_archive_alone_is_finished_by_its_rule() {
    let dir = l7r_shared::tempdir::TempDir::new("lane-red-archive");
    let root = dir.join("clone");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    let d = root.join("specs/461-x");
    let tick = |t: &str| {
        put(
            &d,
            "tasks-done.md",
            &format!("# 461-x - ticked\n\n- [x] {t} ticked\n"),
        );
        l7r_shared::speckit::archive::fold(&d, true).unwrap();
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "tick"]);
        git(&root, &["rev-parse", "HEAD"])
    };
    let base = tick("T1");
    tick("T240");
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&root, &["checkout", "-q", "--detach", &base]);
    let tip = tick("T92");
    // the lane's tree stands at origin/main when a prefix is brought onto it
    git(
        &root,
        &["checkout", "-q", "--detach", "refs/remotes/origin/main"],
    );
    assert!(onto_main(&root, &tip));
    assert!(d.join("archive/tasks-done/003-T92-T92.md").exists());
    assert_eq!(git(&root, &["rev-parse", "HEAD^1"]), tip);
}

// THE FIX-UP PICKED AGAIN (468 T110, T119, [`repick`]): clean where nothing below it moved; past a revert of `e`, or any change it
// edits that HEAD lacks, its stop on that file taken as HEAD has it; a commit refused leaves the tree where it was.
#[test]
fn the_fix_up_picked_again_takes_its_stops_as_head_has_them() {
    let w = world("lane-red-repick");
    // z: f.txt written `z` on y, the fix-up's stand-in
    let z = git(&w.root, &["rev-parse", &format!("{}^", w.r2)]);
    reset(&w, &w.y);
    assert!(repick(&w.root, &z));
    // at r1 (f.txt gone, e's revert's stand-in): its stop on f.txt taken as r1 has it
    reset(&w, &w.r1);
    assert!(repick(&w.root, &z));
    assert_eq!(git(&w.root, &["rev-parse", "HEAD^"]), w.r1);
    assert!(!w.root.join("f.txt").exists());
    // the commit refused by a hook
    reset(&w, &w.r1);
    let hook = w.common.join("hooks/pre-commit");
    l7r_gate_core::write_executable(&hook, "#!/bin/sh\nexit 1\n");
    assert!(!repick(&w.root, &z));
    assert_eq!(git(&w.root, &["rev-parse", "HEAD"]), w.r1);
    std::fs::remove_file(&hook).unwrap();
}

// Ten numbered lines, line 1 and line 9 as given.
fn ten(one: &str, nine: &str) -> String {
    (1..=10)
        .map(|i| match i {
            1 => format!("{one}\n"),
            9 => format!("{nine}\n"),
            _ => format!("{i}\n"),
        })
        .collect()
}

// THE FIX-UP TAKEN HUNK BY HUNK (468 T119, lane-125, `hunks`): of a file both changed, the fix-up's hunk HEAD's side does not
// touch rides and the conflicting one is HEAD's; a file both added, and one the fix-up deleted that HEAD changed, stay HEAD's.
#[test]
fn the_fix_up_rides_with_each_hunk_that_applies() {
    let w = world("lane-red-hunks");
    reset(&w, &w.y);
    put(&w.root, "m.txt", &ten("1", "9"));
    put(&w.root, "del.txt", "d\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the base"]);
    let b = git(&w.root, &["rev-parse", "HEAD"]);
    put(&w.root, "m.txt", &ten("1 mended", "9 mended"));
    put(&w.root, "both.txt", "fix\n");
    git(&w.root, &["rm", "-q", "del.txt"]);
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the fix-up"]);
    let fix = git(&w.root, &["rev-parse", "HEAD"]);
    reset(&w, &b);
    put(&w.root, "m.txt", &ten("1", "9 theirs"));
    put(&w.root, "both.txt", "head\n");
    put(&w.root, "del.txt", "d changed\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the set"]);
    let set = git(&w.root, &["rev-parse", "HEAD"]);
    assert!(repick(&w.root, &fix));
    assert_eq!(git(&w.root, &["rev-parse", "HEAD^"]), set);
    let read = |p: &str| std::fs::read_to_string(w.root.join(p)).unwrap();
    assert_eq!(read("m.txt"), ten("1 mended", "9 theirs"));
    assert_eq!(read("both.txt"), "head\n");
    assert_eq!(read("del.txt"), "d changed\n");
    assert_eq!(git(&w.root, &["status", "--porcelain"]), "");
}

// A crate's file, its fix-up mending lines 1 and 9 where the set rewrote line 9 (lane-127's r181 at red.rs: its signature's hunk
// rode, the `let` lines' did not), and the tree's `make rust-compiles` as `rule` gives it: the fix-up's sha, and the set's.
fn crate_carry(w: &World, rule: &str) -> (String, String) {
    reset(w, &w.y);
    put(&w.root, "rust/c/Cargo.toml", "[package]\nname = \"c\"\n");
    put(&w.root, "rust/c/src/lib.rs", &ten("1", "9"));
    put(&w.root, "notes.txt", "n\n");
    put(
        &w.root,
        "Makefile",
        &format!("done:\n\t@true\nrust-compiles:\n\t{rule}\n"),
    );
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the base"]);
    let b = git(&w.root, &["rev-parse", "HEAD"]);
    put(&w.root, "rust/c/src/lib.rs", &ten("1 mended", "9 mended"));
    put(&w.root, "notes.txt", "n mended\n");
    git(&w.root, &["commit", "-qam", "the fix-up"]);
    let fix = git(&w.root, &["rev-parse", "HEAD"]);
    reset(w, &b);
    put(&w.root, "rust/c/src/lib.rs", &ten("1", "9 theirs"));
    git(&w.root, &["commit", "-qam", "the set"]);
    (fix, git(&w.root, &["rev-parse", "HEAD"]))
}

// 468 T124 (lane-127, repair r182): a fix-up taken hunk by hunk that does not compile is not committed - the tree back at the set,
// clean, the carry false (the fix-up dropped, code 1, never a red blamed on a change or main); one that compiles rides, its crates
// checked once each.
#[test]
fn a_fix_up_taken_hunk_by_hunk_that_does_not_compile_is_not_carried() {
    let w = world("lane-red-hunks-build");
    let (fix, set) = crate_carry(&w, "@exit 1");
    assert!(!repick(&w.root, &fix));
    assert_eq!(git(&w.root, &["rev-parse", "HEAD"]), set);
    assert_eq!(git(&w.root, &["status", "--porcelain"]), "");
    let (fix, set) = crate_carry(&w, "@printf '%s\\n' '$(CRATE)' >> ../checked");
    assert!(repick(&w.root, &fix));
    assert_eq!(git(&w.root, &["rev-parse", "HEAD^"]), set);
    let checked = std::fs::read_to_string(w.root.join("../checked")).unwrap();
    assert_eq!(checked, "rust/c\n");
}

// lane-535 attempt 1's preflight red as `l7r-lane/attempts/lane-535-1.log` holds it (2026-12-16), its color kept: no unit read.
const LANE_535: &str = "land: the green-gate stamp does not cover this content - make done\ncheck-process-idents: owed: BUILDER_PRE_REVIEW: its date trigger fell due on 2026-12-16 - measure it again\ncheck-process-idents: 109 ident(s), 638 citation(s) in 298 file(s); 2 owed\ncheck-procedures: docs/process/procedures/verdict-apply.md: `replaces: plan review`, and its `## Close-out` names no `make procedure-close`, which records it as the plan review's verdict is: name it, or write `replaces: nothing`\ncheck-procedures: 1 file(s) refused - each line above says the fix (485 T02, plan D2)\nmake[3]: *** [Makefile:1599: _quick] Error 1\nmake[2]: *** [Makefile:1583: quick] Error 2\npreflight: `make quick` failed - the gate stops here (feature 375 FR-004)\n\n\u{1b}[1mGATE FAILED: preflight\u{1b}[0m (fix it and re-run; nothing expensive has run)\nmake[1]: *** [Makefile:83: done] Error 1\nland: make done is red - nothing landed; fix it and run make land again\n";

// 477 T606: an ejection's line over a red no unit names reads the preflight's failing check and its first refusal from the
// attempt's output - lane-535 said `red in  on 485-task-procedures-by-kind T132`.
#[test]
fn a_preflight_red_with_no_unit_names_its_check_and_first_refusal() {
    let dir = l7r_shared::tempdir::TempDir::new("t606-cause");
    let attempt = dir.join("lane-535-1.log");
    std::fs::write(&attempt, LANE_535).unwrap();
    let attempt = attempt.to_string_lossy().into_owned();
    assert_eq!(
        cause("red", &[], &attempt),
        "red in preflight check-procedures (docs/process/procedures/verdict-apply.md: `replaces: plan review`, and its `## Close-out` names no `make procedure-close`, which records it as the plan review's verdict is: name it, or write `replaces: nothing`)"
    );
    // units read are named as before, the attempt not read
    assert_eq!(
        cause("red", &["rust/a test".to_owned()], &attempt),
        "red in rust/a test"
    );
}
