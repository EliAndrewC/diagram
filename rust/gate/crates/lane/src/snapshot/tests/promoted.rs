//! A TASK'S BOX TICKS WHEN IT REACHES `develop` (477 T198, the GM 2026-12-08, `promoted.rs`): a green move of `develop` ticks each
//! promoted hand-in's tasks on `develop`'s new tip, carried there under `staging`, main untouched and the done refs kept for the
//! batch; a task built inside a hand-in ticks with it, a refused tick is owed once, and a hand-in main already holds, a repair's and
//! a bisection's red change tick nothing here.

use super::direct::{bare_main, handed_in, stepped, world, BLOCKING};
use super::*;
use crate::snapshot::{direct, promoted};

/// A hand-in of feature 77's `task` with `message`: a commit on `staging` adding `box_lines` to its tasks.md, its `done` line
/// (`detail` `77 <task>`) on the pool's log.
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

/// A `done` line of the pool's log handing in `sha` as `detail`.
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

/// Feature 77's tasks as `rev` holds them, tasks-done.md with them.
fn boxes_at(w: &World, rev: &str) -> String {
    l7r_shared::speckit::tasks::all_text_at(&w.root, rev, "77")
}

/// Whether `rev` holds task `id` ticked.
fn ticked_at(w: &World, rev: &str, id: &str) -> bool {
    l7r_shared::speckit::tasks::archived(&boxes_at(w, rev), id)
}

/// Whether `staging` holds `rev` (the fixture's git fails the test where it does not).
fn staging_holds(w: &World, rev: &str) -> bool {
    git(
        &w.root,
        &["merge-base", "--is-ancestor", rev, &w.tip(STAGING)],
    )
    .is_empty()
}

fn owed(w: &World) -> Vec<Value> {
    of(w, "owed")
        .into_iter()
        .filter(|l| l["why"] == promoted::TICK_OWED)
        .collect()
}

/// 477 T198, RED FIRST: before it a hand-in's box stayed open on `develop` until the develop-to-main batch's landing ticked it on main
/// (468 T198's lane note: ticked "the direct route, check-1199" or by the batch), so a task built on `develop` read as unlanded work.
/// A green move now ticks it on `develop`'s tip, one tick commit carried there and under `staging`; main takes nothing.
#[test]
fn a_green_move_ticks_each_promoted_hand_in_s_box_on_develop() {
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
    assert_eq!(git(&w.root, &["rev-parse", &format!("{d}^")]), s);
    assert!(ticked_at(&w, &d, "T02"), "{}", boxes_at(&w, &d));
    assert!(!ticked_at(&w, &d, "T08"));
    assert!(staging_holds(&w, &d));
    // main untouched: the develop-to-main batch takes the work and its tick together
    assert_eq!(bare_main(&origin), before);
    // the done ref stays: the batch still carries the hand-in
    assert_eq!(git(&w.root, &["rev-parse", &name]), s);
    let l = &of(&w, promoted::EVENT)[0];
    assert_eq!(l["tier"], TIER);
    assert_eq!(l["id"], "check-1");
    assert_eq!(l["ticked"], serde_json::json!(["77 T02"]));
    assert!(l["tick_why"].is_null(), "{l}");
    assert_eq!(owed(&w), Vec::<Value>::new());
    let subject = git(&w.root, &["log", "-1", "--format=%s", &d]);
    assert_eq!(subject, "77 T02 ticked (promoted onto develop, check-1)");
}

/// A task its hand-in's message builds inside it (`Built here: T03`, `make builder-done ALSO=`, 468 T161) ticks with it, though the
/// message's `Completes:` line names only the hand-in's own.
#[test]
fn a_task_built_inside_a_promoted_hand_in_ticks_with_it() {
    let (w, _origin) = world("promoted-inside");
    handed_in_saying(
        &w,
        "T02",
        "- [ ] T02 the fix\n- [ ] T03 its twin\n- [ ] T04 left alone",
        "77 T02: the fix\n\nCompletes: T02\nBuilt here: T03",
    );
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let d = w.tip(DEVELOP);
    assert!(
        ticked_at(&w, &d, "T02") && ticked_at(&w, &d, "T03"),
        "{}",
        boxes_at(&w, &d)
    );
    assert!(!ticked_at(&w, &d, "T04"));
    let l = &of(&w, promoted::EVENT)[0];
    assert_eq!(l["ticked"], serde_json::json!(["77 T02", "77 T03"]));
}

/// A task of ANOTHER feature built inside a promoted hand-in (`Built here: 78:T05`) is asked under its own feature, its token
/// `78:T05`: here 78 has no spec directory, so its tick is said as not made, naming 78, while the hand-in's own ticks.
#[test]
fn a_task_of_another_feature_built_inside_a_promoted_hand_in_is_asked_under_its_feature() {
    let (w, _origin) = world("promoted-inside-other");
    handed_in_saying(
        &w,
        "T02",
        "- [ ] T02 the fix\n- [ ] T04 left alone",
        "77 T02: the fix\n\nCompletes: T02\nBuilt here: 78:T05",
    );
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    assert!(ticked_at(&w, &w.tip(DEVELOP), "T02"));
    let line = &of(&w, promoted::EVENT)[0];
    assert_eq!(line["ticked"], serde_json::json!(["77 T02"]));
    let why = line["tick_why"].to_string();
    assert!(why.contains("no single specs/78"), "{line}");
}

/// A tick the promotion cannot make (here, no box for the task) is said on the line and owed ONCE to the session, naming `make
/// tick`; `develop` stays at the move, the other hand-in's tick made.
#[test]
fn a_refused_tick_is_owed_to_the_session_and_the_rest_still_tick() {
    let (w, _origin) = world("promoted-refused");
    let a = handed_in(
        &w,
        "T02",
        "- [ ] T02 the fix\n- [ ] T08 nobody's yet",
        "a.txt",
    );
    let b = handed_in_saying(&w, "T09", "", "77 T09: no box filed");
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let tip = w.tip(DEVELOP);
    assert_eq!(git(&w.root, &["rev-parse", &format!("{tip}^")]), b);
    assert!(ticked_at(&w, &tip, "T02"));
    let line = &of(&w, promoted::EVENT)[0];
    assert_eq!(line["ticked"], serde_json::json!(["77 T02"]));
    let why = line["tick_why"].to_string();
    assert!(why.contains("77 T09"), "{line}");
    let owed = owed(&w);
    assert_eq!(owed.len(), 1, "{owed:?}");
    let said = owed[0]["line"].as_str().unwrap();
    assert!(said.contains("make tick"), "{said}");
    assert!(said.contains("77 T09"), "{said}");
    assert!(!said.contains(&a[..10]), "{said}");
}

/// 477 T208, RED FIRST (lane-331's tier review, f399): a refused tick's owed line carries the refusal's reason lines - the `tick:
/// refused` head, the open fix's trigger and cause, each fix's line - where before it kept the last line alone (check-1916 named 484
/// T34's refusal as just "overhaul: make arbiter-fix-declined ID=...", no trigger, no cause, read as advice to decline).
#[test]
fn a_refused_tick_s_owed_line_carries_the_refusal_s_reason_lines() {
    let (w, _origin) = world("promoted-refusal-lines");
    let side = w.root.with_file_name("hand");
    git(
        &w.root,
        &["worktree", "add", "-q", "--detach", &side.to_string_lossy()],
    );
    std::fs::create_dir_all(side.join("specs/77-x")).unwrap();
    let open = serde_json::json!({"trigger": "ask:lane-99-end", "fix": "open", "tooling_fix": "mend the counting"});
    std::fs::write(side.join("specs/77-x/arbiter.jsonl"), format!("{open}\n")).unwrap();
    handed_in(&w, "T02", "- [ ] T02 the fix\n- [ ] T08 nobody's yet", "");
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    let l = &of(&w, promoted::EVENT)[0];
    let why = l["tick_why"][0].as_str().unwrap();
    assert!(why.starts_with("77 T02: tick: refused - "), "{why}");
    assert!(
        why.contains("ask:lane-99-end") && why.contains("arbiter-fix-declined"),
        "{why}"
    );
    assert!(!why.contains('\n'), "{why}");
    let said = owed(&w)[0]["line"].as_str().unwrap().to_owned();
    assert!(
        said.contains("tick: refused - ") && said.contains("ask:lane-99-end"),
        "{said}"
    );
}

/// 477 T208: the refusal read from either output, stderr first; an output with no `tick: refused` head keeps its last line, and an
/// empty one says the tick failed.
#[test]
fn a_refusal_is_read_from_its_head_to_its_end() {
    let said = direct::refusal_of(
        "",
        "noise\ntick: refused - the fix is open:\n  ask:x: cause\n\n  overhaul: decline\n",
    );
    assert_eq!(
        said,
        "tick: refused - the fix is open: | ask:x: cause | overhaul: decline"
    );
    assert_eq!(
        direct::refusal_of("tick: refused - out\n", "warn\n"),
        "tick: refused - out"
    );
    assert_eq!(direct::refusal_of("first\nlast \n", "\n"), "last");
    assert_eq!(direct::refusal_of("", ""), "the tick failed");
}

/// A blocking hand-in the direct route put on main is ticked there by the route (461 T233), never again on `develop`: `develop` stays
/// at the move and no promotion line is written.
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
    let main = bare_main(&origin);
    assert_eq!(git(&origin, &["rev-parse", &format!("{main}^")]), s);
    assert!(of(&w, promoted::EVENT).is_empty());
    assert!(!ticked_at(&w, &s, "T01"));
}

/// A lane repair's hand-in (`main r12`) and a hand-in owning no task id tick nothing and write nothing.
#[test]
fn a_repair_s_hand_in_ticks_nothing() {
    let (w, _origin) = world("promoted-repair");
    let s = w.hand_in("repair.txt");
    done_line(&w, "main r12", &s);
    assert!(stepped(&w, &|_, _| 0, &direct::push, &|_| Ok(())));
    assert_eq!(w.tip(DEVELOP), s);
    assert!(of(&w, promoted::EVENT).is_empty());
}

/// A bisection's green prefix (`red.rs`) ticks its hand-ins as it moves `develop`; the red change, ejected, ticks nothing.
#[test]
fn a_bisections_green_prefix_ticks_its_hand_ins_and_the_red_change_none() {
    let (w, _origin) = world("promoted-prefix");
    let good = handed_in(&w, "T02", "- [ ] T02 the fix\n- [ ] T08 nobody's yet", "");
    handed_in(&w, "T07", "- [ ] T07 an ordinary task", "bad.txt");
    let make = |tree: &Path, _: &str| i32::from(tree.join("bad.txt").exists()) * 2;
    assert!(stepped(&w, &make, &direct::push, &|_| Ok(())));
    let lines = of(&w, promoted::EVENT);
    assert_eq!(
        lines[0]["ticked"],
        serde_json::json!(["77 T02"]),
        "{lines:?}"
    );
    let d = w.tip(DEVELOP);
    assert!(git(&w.root, &["merge-base", "--is-ancestor", &good, &d]).is_empty());
    assert!(ticked_at(&w, &d, "T02"), "{}", boxes_at(&w, &d));
    assert!(!ticked_at(&w, &d, "T07"));
}
