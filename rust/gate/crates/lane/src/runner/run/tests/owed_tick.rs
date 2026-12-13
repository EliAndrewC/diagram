//! EVERY TASK OWED ITS TICK, TICKED BY THE LANE'S STEP (feature 477 T24): work on `origin/main` whose box stays open, which
//! `make builder-next` lists "owed its tick, passed over" (`l7r_shared::builder_queue::policy::on_main`, 464 T37), ticked at the step
//! with no session's hand. The 476 shakedown's three (2026-12-06), each ticked by hand: 476 T99, built inside T12's repair hand-in
//! 8188bea022 (`Built here: T99`); 476 T56, its repair r295 answered moot, its change 2575b63175 kept and carried to main; and a hand-in
//! the direct route put on main while its box stood on `staging` alone (476 T92, owed line #178).

use super::*;

/// The `owed` lines of the lane's log the step's owed ticks wrote.
fn owed_ticks(w: &World) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == "owed" && x["why"] == super::super::owed_tick::OWED)
        .collect()
}

/// The commit of `origin/main`'s tip whose subject is the tick of `task`, its message.
fn tick_message(w: &World, task: &str) -> String {
    git(&w.clone, &["fetch", "-q", "origin"]);
    let log = git(&w.clone, &["log", "--format=%B%x1e", "origin/main"]);
    log.split('\x1e')
        .find(|m| m.trim_start().starts_with(&format!("461 {task} ticked")))
        .unwrap_or_default()
        .trim()
        .to_owned()
}

/// A hand-in of `task` pushed to `origin/main` by hand, its repair `repair` ejected by the lane and answered moot by the pool's log
/// (476 T56's shape: r295's revert could not be made, `make repair-moot` answered it, its change kept), its done ref gone.
fn mooted_on_main(w: &World, task: &str, repair: &str) -> String {
    let one = w.hand_in("461", task, &format!("{task}.txt"), "a\n");
    git(&w.clone, &["push", "-q", "origin", &format!("{one}:main")]);
    let eject = json!({"batch": "lane-1", "change": one, "repair": repair});
    log::append(&w.common, "t", "eject", &eject).unwrap();
    let moot = json!({"utc": "2026-11-28T00:00:02Z", "event": "moot", "repair_of": repair, "moot": "already built", "detail": format!("461 {task}")});
    let pool = w.common.join(l7r_shared::builder_queue::LOG);
    let mut text = std::fs::read_to_string(&pool).unwrap();
    let _ = writeln!(text, "{moot}");
    std::fs::write(&pool, text).unwrap();
    git(
        &w.clone,
        &["update-ref", "-d", &format!("refs/l7r/done/461-{task}")],
    );
    one
}

/// RED FIRST (476 T99's shape): a task BUILT INSIDE another's hand-in (`Built here: T02`) that main holds is ticked on main beside
/// the hand-in's own, its note the reason `make builder-next` gives; before, the own task alone was ticked (461 T235) and T02 stood
/// open, owed its tick, until the session ticked it.
#[test]
fn a_task_built_inside_a_hand_in_main_holds_is_ticked_with_its_reason() {
    let w = world("lane-owed-tick-inside");
    let message = "461 T01: work\n\nBuilt here: T02 - its test world rebuilt";
    let one = w.hand_in_saying("461", "T01", ("a.txt", "a\n"), message);
    git(&w.clone, &["push", "-q", "origin", &format!("{one}:main")]);
    assert_eq!(step(&lane_of(&w)), Ok(false));
    let boxes = super::landed::main_boxes(&w);
    assert!(boxes.contains("- [x] T01 one"), "{boxes}");
    assert!(boxes.contains("- [x] T02 two"), "{boxes}");
    let said = tick_message(&w, "T02");
    let short = &one[..10];
    assert!(
        said.contains(&format!(
            "built inside 461 T01's hand-in {short} (Built here: T02), on origin/main"
        )),
        "{said}"
    );
    assert!(owed_ticks(&w).is_empty(), "{:?}", owed_ticks(&w));
}

/// RED FIRST (476 T56's shape): a hand-in its lane repair ejected and `make repair-moot` answered, its change on main all the same,
/// is ticked on main; before, every lane reader read it ejected (`log::landed_on`) and it stood open for good.
#[test]
fn a_mooted_repair_s_hand_in_main_holds_is_ticked() {
    let w = world("lane-owed-tick-moot");
    let one = mooted_on_main(&w, "T03", "r1");
    assert_eq!(step(&lane_of(&w)), Ok(false));
    let boxes = super::landed::main_boxes(&w);
    assert!(boxes.contains("- [x] T03 three"), "{boxes}");
    let said = tick_message(&w, "T03");
    assert!(
        said.contains(&format!("its done line's {} is on origin/main", &one[..10])),
        "{said}"
    );
}

/// RED FIRST (476 T92's shape): a hand-in the direct route put on main while its box stood off main (a filing on `develop`) is not
/// ticked there yet - its box missing, the tick is refused and said (461 T235) - and once the box reaches main the next step ticks
/// it; before, the first step deleted its done ref and no later step read it again.
#[test]
fn a_direct_landing_whose_box_reaches_main_later_is_ticked_then() {
    let w = world("lane-owed-tick-direct");
    let one = w.hand_in("461", "T08", "a.txt", "a\n");
    git(&w.clone, &["push", "-q", "origin", &format!("{one}:main")]);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(false));
    assert!(!super::landed::main_boxes(&w).contains("T08"));
    assert_eq!(w.refs(), "");
    // the filing carrying its box reaches main
    git(&w.clone, &["fetch", "-q", "origin"]);
    git(&w.clone, &["reset", "-q", "--hard", "origin/main"]);
    let file = w.clone.join("specs/461-x/tasks.md");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, format!("{text}- [ ] T08 eight\n")).unwrap();
    git(&w.clone, &["commit", "-qam", "461 T08 filed"]);
    git(&w.clone, &["push", "-q", "origin", "HEAD:main"]);
    assert_eq!(step(&l), Ok(false));
    let boxes = super::landed::main_boxes(&w);
    assert!(boxes.contains("- [x] T08 eight"), "{boxes}");
    assert!(owed_ticks(&w).is_empty(), "{:?}", owed_ticks(&w));
}

/// A tick the step cannot make (its push refused by `origin`) is ONE `owed` line naming the task, why and the `make tick` with its
/// reason as NOTE - said once across polls, the tick asked again at each.
#[test]
fn an_owed_tick_that_cannot_be_made_is_one_owed_line_said_once() {
    let w = world("lane-owed-tick-refused");
    mooted_on_main(&w, "T04", "r2");
    let hook = w.dir.path().join("origin.git/hooks/pre-receive");
    std::fs::write(&hook, "#!/bin/sh\necho 'refused by origin' >&2\nexit 1\n").unwrap();
    std::process::Command::new("chmod")
        .args(["+x", &hook.to_string_lossy()])
        .status()
        .unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(false));
    let said = owed_ticks(&w);
    assert_eq!(said.len(), 1, "{said:?}");
    let line = said[0]["line"].as_str().unwrap();
    assert!(
        line.contains("461 T04")
            && line.contains("make tick F=461 T=T04 NOTE=")
            && line.contains("did not reach main"),
        "{line}"
    );
    assert_eq!(said[0]["task"], "461 T04");
    assert_eq!(step(&l), Ok(false));
    assert_eq!(owed_ticks(&w).len(), 1, "{:?}", owed_ticks(&w));
    assert!(!super::landed::main_boxes(&w).contains("- [x] T04"));
}

/// Under the staged setting a task `staging` already ticks is the snapshot's to carry to main (465 T18): not ticked on main, nothing
/// said, and no tree brought for it.
#[test]
fn an_owed_task_staging_already_ticks_is_left_to_the_snapshot() {
    let w = world("lane-owed-tick-staging");
    put(
        &w.clone,
        "docs/settings/switches.json",
        r#"{"hand-in-base": {"state": "staged"}, "review-tier": {"state": "builder"}}"#,
    );
    let base = git(&w.clone, &["rev-parse", "origin/main"]);
    git(&w.clone, &["update-ref", "refs/heads/develop", &base]);
    let tree = w.dir.path().join("staging-tree");
    git(
        &w.clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &tree.to_string_lossy(),
            &base,
        ],
    );
    let tasks = std::fs::read_to_string(tree.join("specs/461-x/tasks.md")).unwrap();
    put(
        &tree,
        "specs/461-x/tasks.md",
        &tasks.replace("- [ ] T05 ", "- [x] T05 "),
    );
    git(&tree, &["commit", "-qam", "461 T05 ticked on staging"]);
    let staging = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", "refs/heads/staging", &staging]);
    mooted_on_main(&w, "T05", "r3");
    let _ = step(&lane_of(&w));
    assert!(owed_ticks(&w).is_empty(), "{:?}", owed_ticks(&w));
    assert!(super::landed::main_boxes(&w).contains("- [ ] T05 five"));
}

/// 477 T27: a measurement's hand-in main holds that leaves its task open (`Leaves open:`) and names a task built inside it on no
/// `Completes:` line ticks neither, and says nothing owed: the step reads the one reading `make builder-next` reads
/// (`l7r_shared::builder_queue::policy::completes`), which lists neither owed its tick.
#[test]
fn a_measurement_s_left_open_task_main_holds_is_not_ticked() {
    let w = world("lane-owed-tick-left-open");
    let message =
        "461 T01: read\n\nLeaves open: T01 -> T03\nBuilt here: T02 - its trace\n\nDecisions: none";
    let one = w.hand_in_saying("461", "T01", ("a.txt", "a\n"), message);
    git(&w.clone, &["push", "-q", "origin", &format!("{one}:main")]);
    assert_eq!(step(&lane_of(&w)), Ok(false));
    let boxes = super::landed::main_boxes(&w);
    assert!(boxes.contains("- [ ] T01 one"), "{boxes}");
    assert!(boxes.contains("- [ ] T02 two"), "{boxes}");
    assert!(owed_ticks(&w).is_empty(), "{:?}", owed_ticks(&w));
}

/// 477 T298, the 2026-12-09 case: 477 T01's hand-in on main said `Leaves open: T01 -> T270`; T270 was withdrawn moot and T01 stood
/// open until the session ticked it by hand. While its rest is open the step ticks nothing; once main holds the rest's box ticked
/// (withdrawn, as `make task-withdraw` ticks it), the step ticks the left-open task, its note naming the closed rest.
#[test]
fn a_left_open_task_main_holds_is_ticked_once_its_rest_is_withdrawn() {
    let w = world("lane-owed-tick-rest-closed");
    let message = "461 T01: read\n\nLeaves open: T01 -> T03\n\nDecisions: none";
    let one = w.hand_in_saying("461", "T01", ("a.txt", "a\n"), message);
    git(&w.clone, &["push", "-q", "origin", &format!("{one}:main")]);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(false));
    assert!(super::landed::main_boxes(&w).contains("- [ ] T01 one"));
    // T03 withdrawn on main: its box ticked by hand
    let tree = w.dir.path().join("withdraw-T03");
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["fetch", "-q", "origin"]);
    git(
        &w.clone,
        &["worktree", "add", "-q", "--detach", &at, "origin/main"],
    );
    let rel = "specs/461-x/tasks.md";
    let text = std::fs::read_to_string(tree.join(rel)).unwrap();
    put(
        &tree,
        rel,
        &text.replace("- [ ] T03 three", "- [x] T03 three"),
    );
    git(&tree, &["commit", "-qam", "461 T03 withdrawn: moot"]);
    git(&tree, &["push", "-q", "origin", "HEAD:main"]);
    assert_eq!(step(&l), Ok(false));
    let boxes = super::landed::main_boxes(&w);
    assert!(boxes.contains("- [x] T01 one"), "{boxes}");
    let said = tick_message(&w, "T01");
    assert!(
        said.contains("its rest T03 is closed (Leaves open: T01 -> T03)"),
        "{said}"
    );
    assert!(owed_ticks(&w).is_empty(), "{:?}", owed_ticks(&w));
}

/// RED FIRST (477 T450): the open ids of a feature's text as `origin/main` holds it leave out an id its archive holds ticked -
/// 477 T402's box, put back open by a merge beside its tick, was owed a third tick the lane could not make on every step.
#[test]
fn an_open_box_beside_its_archived_tick_is_no_open_id() {
    let text =
        "- [ ] T401 open\n- [ ] T402 put back open\n- [x] T402 archived\n      verify: DONE. x\n";
    assert_eq!(super::super::owed_tick::open_ids(text), ["T401"]);
}
