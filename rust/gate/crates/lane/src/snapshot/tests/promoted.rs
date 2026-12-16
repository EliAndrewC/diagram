// THE PROMOTION TICKS NOTHING (486 T06, plan D3; `promoted.rs`): a green move of `develop` writes one `promoted` line where it
// promoted a hand-in main does not hold, and no tick commit - a hand-in's commit holds its own tick (486 T05), so `develop` holds it
// with the work. A hand-in main already holds, a repair's and a bisection's red change write no line. Before 486 T06 the move
// ticked each promoted hand-in on `develop` in a commit of its own (477 T198).

use super::direct::{bare_main, handed_in, stepped, world, BLOCKING};
use super::*;
use crate::snapshot::{direct, promoted};

// A hand-in of feature 77's `task` with `message`: a commit on `staging` adding `box_lines` to its tasks.md, its `done` line
// (`detail` `77 <task>`) on the pool's log.
fn handed_in_saying(w: &World, task: &str, box_lines: &str, message: &str) -> String {
    let side = w.root.with_file_name("say");
    if !side.is_dir() {
        git(
            &w.root,
            &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
        );
    }
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    let path = side.join("specs/77-x/tasks.md");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    std::fs::write(&path, format!("{text}{box_lines}\n")).unwrap();
    git(&side, &["add", "-A"]);
    git(&side, &["commit", "-qm", message]);
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    done_line(w, &format!("77 {task}"), &sha);
    sha
}

// A `done` line of the pool's log handing in `sha` as `detail`.
fn done_line(w: &World, detail: &str, sha: &str) {
    let line = serde_json::json!({"utc": "2026-11-30T00:00:00Z", "event": "done", "tree": "t", "detail": detail,
        "commit": sha, "handed_in": true});
    let log = w.common.join(l7r_shared::builder_queue::LOG);
    let all = format!(
        "{}{line}\n",
        std::fs::read_to_string(&log).unwrap_or_default()
    );
    std::fs::write(&log, all).unwrap();
}

// Feature 77's tasks as `rev` holds them, tasks-done.md with them.
fn boxes_at(w: &World, rev: &str) -> String {
    l7r_shared::speckit::tasks::all_text_at(&w.root, rev, "77")
}

// Whether `rev` holds task `id` ticked.
fn ticked_at(w: &World, rev: &str, id: &str) -> bool {
    l7r_shared::speckit::tasks::archived(&boxes_at(w, rev), id)
}

// Whether `staging` holds `rev` (the fixture's git fails the test where it does not).
fn staging_holds(w: &World, rev: &str) -> bool {
    git(
        &w.root,
        &["merge-base", "--is-ancestor", rev, &w.tip(STAGING)],
    )
    .is_empty()
}

// 486 T06, the promotion ticks nothing (plan D3): a green move writes its `promoted` line - `id`, `develop` - with no `ticked`, no
// tick commit and no `owed` line; `develop` is the hand-in itself, main untouched and the done ref kept for the batch.
// Asserts TASK_TICK_BRANCH.promotion_ticks_nothing.
#[test]
fn a_green_move_writes_its_promoted_line_and_ticks_nothing() {
    let (w, origin) = world("promoted-ticks");
    let before = bare_main(&origin);
    let s = handed_in(
        &w,
        "T02",
        "- [ ] T02 [bugfix] an ordinary fix\n- [ ] T08 nobody's yet",
        "fix.txt",
    );
    let name = format!("{}77-T02", l7r_gate_task::builder_done::REFS);
    git(&w.root, &["update-ref", &name, &s]);
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let d = w.tip(DEVELOP);
    assert_eq!(d, s);
    assert!(!ticked_at(&w, &d, "T02"), "{}", boxes_at(&w, &d));
    assert!(staging_holds(&w, &d));
    assert_eq!(bare_main(&origin), before);
    assert_eq!(git(&w.root, &["rev-parse", &name]), s);
    let l = &of(&w, promoted::EVENT)[0];
    assert_eq!(l["tier"], TIER);
    assert_eq!(l["id"], "check-1");
    assert_eq!(l["develop"], s.as_str());
    assert!(l["ticked"].is_null() && l["tick_why"].is_null(), "{l}");
    assert_eq!(of(&w, "owed"), Vec::<Value>::new());
}

// 486 T05's hand-in ticks its own box, and the task it builds inside it (`Built here: T03`): the promotion moves `develop` to that
// commit, so `develop` holds both ticks by the hand-in's commit and the promotion adds none.
// Asserts TASK_TICK_BRANCH.promotion_ticks_nothing.
#[test]
fn a_hand_in_s_own_ticks_reach_develop_with_it() {
    let (w, _origin) = world("promoted-inside");
    let s = handed_in_saying(
        &w,
        "T02",
        "- [x] T02 the fix\n- [x] T03 its twin\n- [ ] T04 left alone",
        "77 T02: the fix\n\nCompletes: T02\nBuilt here: T03",
    );
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let d = w.tip(DEVELOP);
    assert_eq!(d, s);
    assert!(
        ticked_at(&w, &d, "T02") && ticked_at(&w, &d, "T03"),
        "{}",
        boxes_at(&w, &d)
    );
    assert!(!ticked_at(&w, &d, "T04"));
    assert_eq!(of(&w, promoted::EVENT).len(), 1);
}

// A blocking hand-in the direct route put on main is ticked by neither route nor promotion (486 T06): main is the hand-in itself,
// `develop` stays at the move and no promotion line is written.
// Asserts TASK_TICK_BRANCH.promotion_ticks_nothing.
#[test]
fn a_hand_in_main_already_holds_is_not_ticked_again_on_develop() {
    let (w, origin) = world("promoted-direct");
    let s = handed_in(
        &w,
        "T01",
        &format!("{BLOCKING}\n- [ ] T08 nobody's yet"),
        "",
    );
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    assert_eq!(w.tip(DEVELOP), s);
    assert_eq!(bare_main(&origin), s);
    assert!(of(&w, promoted::EVENT).is_empty());
    assert!(!ticked_at(&w, &s, "T01"));
}

// A lane repair's hand-in (`main r12`) and a hand-in owning no task id tick nothing and write nothing.
// Asserts TASK_TICK_BRANCH.promotion_ticks_nothing.
#[test]
fn a_repair_s_hand_in_ticks_nothing() {
    let (w, _origin) = world("promoted-repair");
    let s = w.hand_in("repair.txt");
    done_line(&w, "main r12", &s);
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    assert_eq!(w.tip(DEVELOP), s);
    assert!(of(&w, promoted::EVENT).is_empty());
}

// A bisection's green prefix (`red.rs`) writes its `promoted` line as it moves `develop`, ticking nothing (486 T06); the red
// change, ejected, ticks nothing either.
// Asserts TASK_TICK_BRANCH.promotion_ticks_nothing.
#[test]
fn a_bisections_green_prefix_writes_its_line_and_ticks_nothing() {
    let (w, _origin) = world("promoted-prefix");
    let good = handed_in(&w, "T02", "- [ ] T02 the fix\n- [ ] T08 nobody's yet", "");
    handed_in(&w, "T07", "- [ ] T07 an ordinary task", "bad.txt");
    let make = |tree: &Path, _: &str| i32::from(tree.join("bad.txt").exists()) * 2;
    assert!(stepped(&w, &make, &direct::push, &|_| Ok(())));
    let lines = of(&w, promoted::EVENT);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0]["ticked"].is_null(), "{lines:?}");
    let d = w.tip(DEVELOP);
    assert!(git(&w.root, &["merge-base", "--is-ancestor", &good, &d]).is_empty());
    assert!(!ticked_at(&w, &d, "T02"), "{}", boxes_at(&w, &d));
    assert!(!ticked_at(&w, &d, "T07"));
}
