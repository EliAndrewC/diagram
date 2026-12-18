// A fix-up nobody hands in (464 T158), its edges read on a hand-made batch (464 T166, lane-45's f81): a batch with no change left
// is no superseded one; a superseded batch's fix-up no pool tree was briefed for says so; and the unbuilt line's waits - no `fixup`
// line, a `fixup` line whose time does not read, and one with no `ref` and no earlier brief, said with the default ref and the
// default brief.

use std::cell::RefCell;

use l7r_shared::tempdir::TempDir;

use super::*;
use crate::log::BatchState;

fn no_env(_: &str) -> Option<String> {
    None
}

// Far past any ceiling of the lines below.
fn late() -> f64 {
    l7r_shared::iso::parse("2026-11-29T00:00:00Z").unwrap()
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

// Batch lane-9 awaiting fix-up r9 (asked 2026-11-28T00:00:00Z) whose builder the runner dispatched as pid 4242 at 00:01:00Z.
fn dispatched() -> Batch {
    let asked =
        json!({"event": KIND, "batch": "lane-9", "utc": "2026-11-28T00:00:00Z", "repair": "r9"});
    let mv = json!({"event": "move", "move": "dispatch", "batch": "lane-9", "repair": "r9", "pid": 4242, "utc": "2026-11-28T00:01:00Z", "builder": "/pool/b5"});
    batch(&["c1"], vec![asked, mv])
}

// 468 T261: at 05:00Z 2026-12-06 the ceiling line asked of lane-224's r273 "is its builder briefed and alive? ... brief a fresh
// one" while its runner-dispatched builder (pid 1092886) was alive at 45:21, just done with a 14-minute `make lint-fix`. Its
// dispatch line's pid read first: alive, the line says so with its time at work and the `make` it runs, owes nothing (no wake)
// and is said once a ceiling; red before: the line as for a builder gone.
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
    assert_eq!(said[0][l7r_shared::lane_wake::INFO], true);
    let line = said[0]["line"].as_str().unwrap();
    assert_eq!(line, "lane: batch lane-9's fix-up r9 is owed 1440 minutes with no commit on refs/l7r/batch/lane-9, but its builder is alive: pid 4242, dispatched by the runner at 2026-11-28T00:01:00Z, at work 1439:00, running make lint-fix CRATE=lane - nothing owed; its end with nothing handed in wakes the session, and this is said again each 45-minute ceiling while it works");
    // said once a ceiling, as the unbuilt line is
    let mut b = b;
    b.lines.extend(said);
    assert_eq!(reowe_in(&l, &b, &proc), Ok(()));
    assert_eq!(owed(t.path()).len(), 1);
}

// 468 T261: a live builder running no `make` says so.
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

// 468 T261: the dispatched pid gone, or another batch's process, with no commit: the ceiling line as before.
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
            l7r_shared::names::lane_dir(t.path()).join(l7r_shared::names::LANE_LOG),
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

// 477 T341: the runner-dispatched fix-up r434 (lane-371, pid 3419604) waited about 74 minutes on two forks, its only process its
// Stop hook's wait (`memwatch-hook.sh wait`: `sh -c`, `bash`, its `python3`), and the lane read it at work the whole time. A
// builder whose only processes are that wait is read idle, not working: the ceiling line owes (no `INFO`) and says so, with the
// fresh brief. Red before: `fixup-at-work`, `running no make`, owing nothing.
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
    assert!(said[0].get(l7r_shared::lane_wake::INFO).is_none());
    let line = said[0]["line"].as_str().unwrap();
    let idle = line.contains("its builder is alive but idle: pid 4242, dispatched by the runner at 2026-11-28T00:01:00Z, at work 1439:00, its only process its Stop hook's wait (memwatch-hook.sh wait) - its turn ended with nothing handed in;");
    assert!(idle, "{line}");
    assert!(line.contains("brief a fresh one: make builder-next (repair r9, kind fixup);"));
}

// 477 T341: the Stop's wait beside a builder's own work (a `make` under it) is no idle builder: at work as before.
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
