// A fix-up nobody hands in, its edges read on a hand-made batch: a batch with no change left is no superseded one; a superseded
// batch's fix-up that no pool tree was briefed for says so; and the unbuilt line's waits - no `fixup` line, a `fixup` line whose
// time does not read, and one with no `ref` and no earlier brief, said with the default ref and the default brief.

use std::cell::RefCell;

use l7r_os::tempdir::TempDir;

use super::*;
use crate::log::BatchState;

fn no_env(_: &str) -> Option<String> {
    None
}

// Far past any ceiling of the lines below.
fn late() -> f64 {
    l7r_os::iso::parse("2026-11-29T00:00:00Z").unwrap()
}

fn lane_at(common: &Path) -> Lane<'_> {
    Lane {
        common,
        now: &late,
        env: &no_env,
        moved: Box::leak(Box::new(RefCell::new(None))),
    }
}

fn batch(changes: &[&str], lines: Vec<Value>) -> Batch {
    Batch {
        id: "lane-9".to_owned(),
        changes: changes.iter().map(|c| (*c).to_owned()).collect(),
        lines,
        state: BatchState::Fixing,
    }
}

fn owed(common: &Path) -> Vec<Value> {
    crate::log::read(common)
        .to_vec()
        .into_iter()
        .filter(|l| l["event"] == "owed")
        .collect()
}

#[test]
fn a_batch_with_no_change_left_is_not_superseded_and_a_fix_up_no_tree_was_briefed_for_says_so() {
    let t = TempDir::new("lane-stuck-none-left");
    let l = lane_at(t.path());
    assert_eq!(superseded(&l, &batch(&[], Vec::new())), Ok(false));
    assert!(owed(t.path()).is_empty());
    assert_eq!(kept(&l, None), "no pool tree was briefed for it");
    let bare = json!({"event": "brief", "detail": "461"});
    assert_eq!(kept(&l, Some(&bare)), "no pool tree was briefed for it");
}

// Asserts COORDINATOR_KEPT_AWAKE.unbuilt_fixup_said.
#[test]
fn the_unbuilt_line_waits_on_a_fixup_line_that_reads_and_names_the_default_ref_and_brief() {
    let t = TempDir::new("lane-stuck-unbuilt-edges");
    let l = lane_at(t.path());
    // no `fixup` line of the batch: nothing to count from
    assert_eq!(reowe(&l, &batch(&["c1"], Vec::new())), Ok(()));
    // a `fixup` line whose time does not read: nothing either
    let torn = json!({"event": KIND, "batch": "lane-9", "utc": "not a time", "repair": "r9"});
    assert_eq!(reowe(&l, &batch(&["c1"], vec![torn])), Ok(()));
    assert!(owed(t.path()).is_empty());
    // no `ref` and no earlier `brief it:` line: the batch's own ref and the queue's next brief
    let asked =
        json!({"event": KIND, "batch": "lane-9", "utc": "2026-11-28T00:00:00Z", "repair": "r9"});
    assert_eq!(reowe(&l, &batch(&["c1"], vec![asked])), Ok(()));
    let said = owed(t.path());
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(said[0]["why"], UNBUILT);
    let line = said[0]["line"].as_str().unwrap();
    assert!(line.contains("with no commit on refs/l7r/batch/lane-9, never briefed"));
    assert!(line.contains("brief a fresh one: make builder-next (repair r9, kind fixup);"));
}

// A process `pid` of a scratch `/proc` under `proc`: its parent `parent`, its environment `env` and its command line `cmd`.
fn fake(proc: &Path, pid: u32, parent: u32, env: &str, cmd: &str) {
    let at = proc.join(pid.to_string());
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("stat"), format!("{pid} (x y) S {parent} {pid} 0")).unwrap();
    std::fs::write(at.join("environ"), env.replace(' ', "\0")).unwrap();
    std::fs::write(at.join("cmdline"), cmd.replace(' ', "\0")).unwrap();
}

// Batch lane-9 awaiting fix-up r9, whose builder the runner dispatched as pid 4242 a minute after it was asked.
fn dispatched() -> Batch {
    let asked =
        json!({"event": KIND, "batch": "lane-9", "utc": "2026-11-28T00:00:00Z", "repair": "r9"});
    let mv = json!({"event": "move", "move": "dispatch", "batch": "lane-9", "repair": "r9", "pid": 4242, "utc": "2026-11-28T00:01:00Z", "builder": "/pool/b5"});
    batch(&["c1"], vec![asked, mv])
}

// A builder the runner dispatched that still lives past the ceiling is at work: the line says so, with its time at work and the
// `make` it runs, owes nothing (no wake) and is said once a ceiling. Said as for a builder gone, it would have a second builder
// briefed over live work.
// Asserts COORDINATOR_KEPT_AWAKE.unbuilt_fixup_said.
#[test]
fn a_dispatched_builder_alive_past_the_ceiling_is_said_at_work_with_its_make_and_wakes_no_one() {
    let t = TempDir::new("lane-stuck-alive");
    let proc = t.path().join("proc");
    fake(&proc, 4242, 1, "L7R_LANE_AGENT=lane-9", "claude -p x");
    fake(&proc, 4250, 4242, "", "/bin/bash -c y");
    fake(&proc, 4251, 4250, "", "make lint-fix CRATE=lane");
    fake(&proc, 4252, 4251, "", "/usr/bin/make -C rust lint");
    let l = lane_at(t.path());
    let b = dispatched();
    assert_eq!(reowe_in(&l, &b, &proc), Ok(()));
    let said = owed(t.path());
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(said[0]["why"], AT_WORK);
    assert_eq!(said[0][l7r_lane::lane_wake::INFO], true);
    let line = said[0]["line"].as_str().unwrap();
    assert_eq!(line, "lane: batch lane-9's fix-up r9 is owed 1440 minutes with no commit on refs/l7r/batch/lane-9, but its builder is alive: pid 4242, dispatched by the runner at 2026-11-28T00:01:00Z, at work 1439:00, running make lint-fix CRATE=lane - nothing owed; its end with nothing handed in wakes the session, and this is said again each 45-minute ceiling while it works");
    // said once a ceiling, as the unbuilt line is
    let mut b = b;
    b.lines.extend(said);
    assert_eq!(reowe_in(&l, &b, &proc), Ok(()));
    assert_eq!(owed(t.path()).len(), 1);
}

// A live builder running no `make` says so.
// Asserts COORDINATOR_KEPT_AWAKE.unbuilt_fixup_said.
#[test]
fn a_dispatched_builder_alive_with_no_make_under_it_says_none() {
    let t = TempDir::new("lane-stuck-alive-idle");
    let proc = t.path().join("proc");
    fake(&proc, 4242, 1, "L7R_LANE_AGENT=lane-9", "claude -p x");
    fake(&proc, 4250, 4242, "", "git status");
    let l = lane_at(t.path());
    assert_eq!(reowe_in(&l, &dispatched(), &proc), Ok(()));
    let said = owed(t.path());
    let line = said[0]["line"].as_str().unwrap();
    let idle = line.contains("at work 1439:00, running no make - nothing owed");
    assert!(idle, "{line}");
}

// The dispatched pid gone, or another batch's process, with no commit: the unbuilt line.
// Asserts COORDINATOR_KEPT_AWAKE.unbuilt_fixup_said.
#[test]
fn a_dispatched_builder_gone_past_the_ceiling_is_the_unbuilt_line_as_before() {
    let t = TempDir::new("lane-stuck-gone");
    let proc = t.path().join("proc");
    let l = lane_at(t.path());
    for env in [None, Some("L7R_LANE_AGENT=lane-8")] {
        if let Some(e) = env {
            fake(&proc, 4242, 1, e, "claude -p x");
        }
        let _ = std::fs::remove_file(
            l7r_text::names::lane_dir(t.path()).join(l7r_text::names::LANE_LOG),
        );
        assert_eq!(reowe_in(&l, &dispatched(), &proc), Ok(()));
        let said = owed(t.path());
        assert_eq!(said.len(), 1, "{said:?}");
        assert_eq!(said[0]["why"], UNBUILT);
        let line = said[0]["line"].as_str().unwrap();
        let asked =
            line.contains("none on refs/l7r/batch/lane-9 yet - is its builder briefed and alive?");
        assert!(asked, "{line}");
        assert!(line.contains("brief a fresh one: make builder-next (repair r9, kind fixup);"));
    }
}

// A builder whose only processes are its Stop hook's wait (`memwatch-hook.sh wait`: `sh -c`, `bash`, its `python3`) has ended its
// turn and is read idle, not working: the ceiling line owes (no `INFO`) and says so, with the fresh brief.
// Asserts COORDINATOR_KEPT_AWAKE.unbuilt_fixup_said.
#[test]
fn a_dispatched_builder_whose_only_process_is_its_stop_wait_is_idle_and_owes() {
    let t = TempDir::new("lane-stuck-stop-wait");
    let proc = t.path().join("proc");
    fake(&proc, 4242, 1, "L7R_LANE_AGENT=lane-9", "claude -p x");
    fake(
        &proc,
        4250,
        4242,
        "",
        "/bin/sh -c bash \"$HOME/.claude/hooks/memwatch-hook.sh\" wait",
    );
    fake(
        &proc,
        4251,
        4250,
        "",
        "bash /home/agent/.claude/hooks/memwatch-hook.sh wait",
    );
    fake(&proc, 4252, 4251, "", "python3 -c x wait /mw");
    let l = lane_at(t.path());
    assert_eq!(reowe_in(&l, &dispatched(), &proc), Ok(()));
    let said = owed(t.path());
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(said[0]["why"], UNBUILT);
    assert!(said[0].get(l7r_lane::lane_wake::INFO).is_none());
    let line = said[0]["line"].as_str().unwrap();
    let idle = line.contains("its builder is alive but idle: pid 4242, dispatched by the runner at 2026-11-28T00:01:00Z, at work 1439:00, its only process its Stop hook's wait (memwatch-hook.sh wait) - its turn ended with nothing handed in;");
    assert!(idle, "{line}");
    assert!(line.contains("brief a fresh one: make builder-next (repair r9, kind fixup);"));
}

// The Stop's wait beside a builder's own work (a `make` under it) is no idle builder: it is at work.
// Asserts COORDINATOR_KEPT_AWAKE.unbuilt_fixup_said.
#[test]
fn a_stop_wait_beside_a_make_is_still_at_work() {
    let t = TempDir::new("lane-stuck-stop-wait-make");
    let proc = t.path().join("proc");
    fake(&proc, 4242, 1, "L7R_LANE_AGENT=lane-9", "claude -p x");
    fake(&proc, 4250, 4242, "", "bash /h/memwatch-hook.sh wait");
    fake(&proc, 4260, 4242, "", "make builder-checks CRATE=lane");
    let l = lane_at(t.path());
    assert_eq!(reowe_in(&l, &dispatched(), &proc), Ok(()));
    let said = owed(t.path());
    assert_eq!(said[0]["why"], AT_WORK);
}

// A pool `brief` line of repair r9 at `utc`, its tree `tree`, written to the pool's log under `common`.
fn briefed(common: &Path, tree: &Path, utc: &str) -> Value {
    let line = json!({"utc": utc, "event": "brief", "tree": tree.to_string_lossy(), "detail": "461 T01,T02", "repair": "r9"});
    let pool = common.join(l7r_text::names::POOL_LOG);
    std::fs::write(pool, format!("{line}\n")).unwrap();
    line
}

// The fix-up's tree is kept held while its builder may be at work, and said so; one the pool no longer holds for it has nothing to
// free.
#[test]
fn the_fix_up_s_tree_is_said_held_with_how_to_free_it_or_no_longer_held() {
    let t = TempDir::new("lane-stuck-kept");
    let l = lane_at(t.path());
    let tree = t.path().join("fixup-tree");
    let brief = briefed(t.path(), &tree, "2026-11-28T00:00:02Z");
    let at = tree.display();
    assert_eq!(kept(&l, Some(&brief)), format!("{at} is no longer held for 461 T01,T02 (its builder handed in or released it) - nothing to free"));
    let held = l7r_text::builder_pool::Tree {
        tree: tree.clone(),
        feature: "461".to_owned(),
        tasks: vec!["T01".to_owned(), "T02".to_owned()],
        since: "2026-11-28T00:00:02Z".to_owned(),
    };
    l7r_text::builder_pool::write(t.path(), &[held]).unwrap();
    assert_eq!(kept(&l, Some(&brief)), format!("{at} stays held for 461 T01,T02 - its builder may still be at work there: tell it to hand in what it has now (make builder-done), since the next fix-up the lane asks takes its reds and that commit as a head start, never a carry (468 T58); free it by name once that builder has stopped: make builder-tree-release T=T01,T02 F=461"));
}

#[test]
fn a_batch_holding_a_change_main_lacks_is_not_superseded() {
    let t = TempDir::new("lane-stuck-lacks");
    let l = lane_at(t.path());
    assert_eq!(superseded(&l, &batch(&["c1"], Vec::new())), Ok(false));
    assert!(crate::log::read(t.path()).is_empty());
}

// Main is read where the session keeps it, in the coordinator's tree: a batch of a commit `origin/main` holds there is ended, and one
// of a commit still ahead of it there is not.
#[test]
fn a_batch_whose_every_change_main_holds_in_the_coordinator_s_tree_is_superseded() {
    let (_told, clone) = l7r_gate_task_tree::told::layout_world("lane-stuck-held");
    let common = l7r_text::layout::common_dir(&clone).unwrap();
    let l = lane_at(&common);
    let at = |rev: &str| {
        let sha = crate::run::git(&clone, &["rev-parse", rev]).1;
        sha.trim().to_owned()
    };
    let (held, ahead) = (at("origin/main"), at("HEAD"));
    let of = |changes: &[&str]| superseded_after(&l, &batch(changes, Vec::new()), Some(1.5));
    assert_eq!(of(&[&held, &ahead]), Ok(false));
    assert!(crate::log::read(&common).is_empty());
    assert_eq!(of(&[&held]), Ok(true));
    let landed = &crate::log::read(&common)[0];
    assert_eq!(landed["ended"]["on_main"], json!([held]));
    assert!(owed(&common)[0]["line"]
        .to_string()
        .contains("stopped at 1.5 minutes"));
}

// The end's one `landed` line, nothing landed by the lane, and its one `owed` line: the fix-up and its tree, the ejection that
// stands, the gate main overtook. A batch with no fix-up asked is owed its review no more.
#[test]
fn a_superseded_batch_s_end_names_its_fix_up_its_ejections_and_the_gate_main_overtook() {
    let t = TempDir::new("lane-stuck-end");
    let l = lane_at(t.path());
    let lines = vec![
        json!({"event": "run", "batch": "lane-9", "n": 1, "minutes": 2.0}),
        json!({"event": "eject", "batch": "lane-9", "change": "c2"}),
        json!({"event": KIND, "batch": "lane-9", "repair": "r9"}),
    ];
    let on = ["c1".to_owned()];
    assert_eq!(end(&l, &batch(&["c1", "c2"], lines), &on, None), Ok(()));
    let landed = crate::log::read(t.path())[0].clone();
    assert_eq!(
        (&landed["event"], &landed["landed"], &landed["ended"]),
        (
            &json!("landed"),
            &json!([]),
            &json!({"by": "the lane's runner", "why": SUPERSEDED, "on_main": ["c1"]})
        )
    );
    let said = owed(t.path()).pop().unwrap();
    assert_eq!(said["why"], SUPERSEDED);
    let line = said["line"].as_str().unwrap();
    assert!(line.starts_with("lane: batch lane-9 ended by the lane's runner as superseded - its 1 change(s) are all on origin/main (landed by another route), so its fix-up r9 is owed no more: nothing landed by the lane, its 1 earlier ejection(s) standing (1 run(s), 2 minutes beside the builders); its fix-up's tree: no pool tree was briefed for it;"), "{line}");
    assert_eq!(end(&l, &batch(&["c1"], Vec::new()), &on, Some(3.5)), Ok(()));
    let line = owed(t.path()).pop().unwrap()["line"].to_string();
    assert!(line.contains("so its tier review is owed no more: nothing landed by the lane (0 run(s), 0 minutes beside the builders), its gate beside the review stopped at 3.5 minutes; the next step"), "{line}");
}

// Said once a ceiling for as long as it lasts, and a brief naming the repair restarts the clock.
// Asserts COORDINATOR_KEPT_AWAKE.unbuilt_fixup_said.
#[test]
fn a_fix_up_owed_past_the_ceiling_is_said_again_each_ceiling_and_a_new_brief_restarts_its_clock() {
    let t = TempDir::new("lane-stuck-ceiling");
    let asked = "2026-11-28T00:00:00Z";
    let t0 = l7r_os::iso::parse(asked).unwrap();
    let mut b = batch(
        &["c1"],
        vec![
            json!({"event": KIND, "batch": "lane-9", "utc": asked, "repair": "r9", "ref": "refs/l7r/batch/lane-9"}),
            json!({"event": "owed", "batch": "lane-9", "line": "x - brief it: make builder-brief T=T01 F=461 KIND=fixup"}),
        ],
    );
    // how many lines a poll says at `minutes` past the asking, the batch read with those said before it
    let poll = |b: &mut Batch, minutes: f64| -> usize {
        let now = move || t0 + minutes * 60.0;
        let l = Lane {
            now: &now,
            ..lane_at(t.path())
        };
        let was = owed(t.path()).len();
        assert_eq!(reowe(&l, b), Ok(()));
        let said = owed(t.path()).split_off(was);
        b.lines.extend(said.iter().cloned());
        said.len()
    };
    assert_eq!(
        [44.0, 46.0, 80.0, 92.0].map(|m| poll(&mut b, m)),
        [0, 1, 0, 1]
    );
    let first = owed(t.path())[0]["line"].as_str().unwrap().to_owned();
    assert!(first.starts_with("lane: batch lane-9's fix-up r9 is owed 46 minutes with no commit on refs/l7r/batch/lane-9, never briefed - past the 45-minute ceiling no fix-up builder is read as alive:"), "{first}");
    let want = "brief a fresh one: make builder-brief T=T01 F=461 KIND=fixup";
    assert!(first.contains(want), "{first}");
    // briefed two hours in: read as alive for the ceiling, then said again
    briefed(t.path(), &t.path().join("tree"), "2026-11-28T02:00:00Z");
    assert_eq!([160.0, 170.0].map(|m| poll(&mut b, m)), [0, 1]);
    let last = owed(t.path()).pop().unwrap()["line"].to_string();
    let want = ", briefed 50 minutes ago (2026-11-28T02:00:00Z) - past";
    assert!(last.contains(want), "{last}");
}

// Asserts COORDINATOR_KEPT_AWAKE.unbuilt_fixup_said.
#[test]
fn a_repair_s_brief_is_its_own_newest_and_a_tree_held_for_another_is_not_its_own() {
    let t = TempDir::new("lane-stuck-brief-of");
    let tree = t.path().join("fixup-tree");
    let own = briefed(t.path(), &tree, "2026-11-28T00:00:02Z");
    let others = [
        json!({"event": "brief", "repair": "r8", "detail": "461 T03"}),
        json!({"event": "done", "repair": "r9", "detail": "461 T01,T02"}),
    ];
    let lines: Vec<String> = [&own, &others[0], &others[1]]
        .iter()
        .map(|x| format!("{x}\n"))
        .collect();
    std::fs::write(t.path().join(l7r_text::names::POOL_LOG), lines.concat()).unwrap();
    assert_eq!(brief_of(t.path(), "r9"), Some(own.clone()));
    assert_eq!(brief_of(t.path(), "r7"), None);
    // the same tree held for another feature, and another tree held for the same tasks
    let held = |tree: &Path, feature: &str| l7r_text::builder_pool::Tree {
        tree: tree.to_path_buf(),
        feature: feature.to_owned(),
        tasks: vec!["T01".to_owned(), "T02".to_owned()],
        since: "2026-11-28T00:00:02Z".to_owned(),
    };
    let trees = [held(&tree, "462"), held(&t.path().join("b9"), "461")];
    l7r_text::builder_pool::write(t.path(), &trees).unwrap();
    let said = kept(&lane_at(t.path()), Some(&own));
    let gone = " is no longer held for 461 T01,T02 ";
    assert!(said.contains(gone), "{said}");
}

// A later move that is no dispatch, or another repair's, does not hide the builder dispatched.
// Asserts COORDINATOR_KEPT_AWAKE.unbuilt_fixup_said.
#[test]
fn a_move_that_dispatches_nothing_does_not_hide_the_builder_at_work() {
    let t = TempDir::new("lane-stuck-moves");
    let proc = t.path().join("proc");
    fake(&proc, 4242, 1, "L7R_LANE_AGENT=lane-9", "claude -p x");
    let mut b = dispatched();
    b.lines.extend([
        json!({"event": "move", "move": "release", "repair": "r9", "pid": 1}),
        json!({"event": "move", "move": "dispatch", "repair": "r8", "pid": 2}),
    ]);
    let (line, idle) = at_work(&proc, &b, "r9", late()).unwrap();
    assert!(line.starts_with("pid 4242, ") && !idle, "{line}");
}
