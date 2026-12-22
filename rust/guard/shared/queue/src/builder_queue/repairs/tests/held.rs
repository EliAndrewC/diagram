// RED FIRST (468 T163): a lane repair the session cannot work is passed over by `offer` - held by `make pool-hold` (`r<n>`) or
// waiting on a round-arbiter tooling fix open on `origin/main` in its feature - so the queue, the pool-idle Stop and the memory
// line's yield (470 T28) no longer read it as owed. WHY: from ~04:10Z on 2026-12-05 r224 (463 T151), whose hand-in would be refused
// at its tick until 468 T156's fix for `ask:tier-463-T149-T153-T155-stuck` landed, was the pool-idle Stop's pick at every turn, and
// the reserve held for it refused every other tree. A `SCHED_OK` sets none aside past its own Stop (470 T151).
// GUARD_EDIT_OK: feature 470 T151 - the repairs passed over as held or waiting on a tooling fix, a SCHED_OK remembering none

use super::{git, ids, put, world};
use crate::builder_queue::repairs::offer;

fn passed(common: &std::path::Path) -> Vec<(String, String)> {
    offer(common, &[])
        .passed
        .into_iter()
        .map(|(r, w)| (r.id, w))
        .collect()
}

#[test]
fn a_repair_held_by_its_id_is_passed_over_a_remembered_sched_ok_holds_none() {
    let (_dir, common) = world("held");
    assert_eq!(ids(&offer(&common, &[]).ready), ["r1", "r2", "r3"]);
    put(
        &common.join("pool-hold.json"),
        &serde_json::json!({"tasks": [
            {"name": "r1", "reason": "waits on the GM's go", "utc": "2026-12-05T05:00:00Z"},
            {"name": "r2", "reason": "SCHED_OK: 461 T14 waits on its review", "utc": "2026-12-05T05:00:00Z", "state": "cmd"},
        ]})
        .to_string(),
    );
    assert_eq!(ids(&offer(&common, &[]).ready), ["r2", "r3"]);
    let why = passed(&common);
    assert_eq!(why.len(), 1);
    assert_eq!(why[0].0, "r1");
    assert!(
        why[0]
            .1
            .contains("held, make pool-hold (waits on the GM's go"),
        "{}",
        why[0].1
    );
}

#[test]
fn a_repair_waits_while_its_feature_s_tooling_fix_is_open_on_origin_main() {
    let (_dir, common) = world("arbiter-fix");
    let checkout = common.parent().unwrap();
    git(checkout, &["init", "-q", "-b", "main"]);
    git(checkout, &["config", "user.email", "t@t"]);
    git(checkout, &["config", "user.name", "t"]);
    let rows = checkout.join("specs/461-landing-lane/arbiter.jsonl");
    put(
        &rows,
        "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"eject nothing behind a red probe\"}\n",
    );
    git(checkout, &["add", "-A"]);
    git(checkout, &["commit", "-qm", "ruled"]);
    git(
        checkout,
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    // the coordinator's tree, the registry's, a worktree of the checkout: where the rulings are read, through origin/main
    let coord = super::coordinator(&common).to_string_lossy().into_owned();
    git(checkout, &["worktree", "add", "-q", "--detach", &coord]);
    // 486 T22: made and pending on 461 T13 - `LANDING=`'s pending row filed onto staging (486 T11) - so r1, T13's own repair,
    // carries it; the retired git-directory entry, left over, reads as nothing
    put(
        &common.join("arbiter-fix-landing.json"),
        r#"[{"trigger": "ask:x-stuck", "feature": "461-landing-lane", "task": "T14", "home": "461-landing-lane"}]"#,
    );
    let open = std::fs::read_to_string(&rows).unwrap();
    put(
        &rows,
        &format!("{open}{{\"fix_of\": \"ask:x-stuck\", \"status\": \"pending\", \"note\": \"eject nothing\", \"task\": \"461 T13\"}}\n"),
    );
    git(checkout, &["commit", "-qam", "pending"]);
    git(checkout, &["update-ref", "refs/heads/staging", "HEAD"]);
    assert_eq!(ids(&offer(&common, &[]).ready), ["r1"]);
    let why = passed(&common);
    assert_eq!(why.len(), 2);
    assert_eq!(why[0].1, "waits on the round arbiter's tooling fix ask:x-stuck (made, pending on 461 T13: done where that task's hand-in lands): its hand-in's ticks would be refused the same way until that fix lands");
    // not made yet: open
    git(checkout, &["update-ref", "-d", "refs/heads/staging"]);
    assert_eq!(ids(&offer(&common, &[]).ready), Vec::<&str>::new());
    assert!(passed(&common)[0]
        .1
        .contains("ask:x-stuck (open, not yet made)"));
    // only in the checkout's own files: not yet on main, still waiting
    put(
        &rows,
        "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"eject nothing\"}\n{\"status\": \"done\", \"fix_of\": \"ask:x-stuck\"}\n",
    );
    git(checkout, &["commit", "-qam", "settled"]);
    assert_eq!(ids(&offer(&common, &[]).ready), Vec::<&str>::new());
    // a SCHED_OK's pass over r1 kept at a state it no longer reads (its state now names the open fix): the pass stands no more,
    // and the fix still holds it
    crate::sched_pass::record(
        &common,
        &[("r1".to_owned(), "stale".to_owned())],
        "r1 waits",
        "t",
    )
    .unwrap();
    assert!(passed(&common)[0]
        .1
        .contains("ask:x-stuck (open, not yet made)"));
    // settled on origin/main: offered again
    git(
        checkout,
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    assert_eq!(ids(&offer(&common, &[]).ready), ["r1", "r2", "r3"]);
}

// 470 T158: a `SCHED_OK` naming a repair passes it over, the next pick named, and writes no hold; since 490 T66 it is kept nowhere -
// no Stop records a pass now - so a walk with no line names the repair again.
#[test]
fn a_sched_ok_naming_a_repair_passes_it_over_and_keeps_no_pass() {
    let (_dir, clone, common) = super::coordinator_with_queue("sched-repair");
    let pick = |skip: &str| match crate::builder_queue::idle_past(&clone, 3, skip) {
        crate::builder_queue::Verdict::Idle(i) => i.tasks,
        other => format!("{other:?}"),
    };
    assert_eq!(
        pick("461 T13 waits on its tooling fix"),
        "461 T14 (repair r2), a FRESH builder"
    );
    assert!(!common.join("pool-hold.json").exists());
    assert!(!common.join(crate::sched_pass::FILE).exists());
    assert_eq!(pick(""), "461 T13 (repair r1), a FRESH builder");
}

// 477 T352: the repair of the task that carries a tooling fix still open on `origin/main` - its landing ticked it on `develop` and
// wrote the done row there (`(landed with <feature> <task>)`), its pending entry forgotten as it pushed, and the lane ejected it -
// is not passed over waiting on that fix: it IS the fix. WHY: on 2026-12-10 `make builder-next` passed over 477 T151's repair r443
// as "waits on the round arbiter's tooling fix ask:t151-hold-three-occurrences (open, not yet made)", and it was briefed by hand.
// GUARD_EDIT_OK: feature 477 T352 - the repair of the task a done row on develop or staging names is offered; no guard weakened
#[test]
fn the_repair_of_the_task_a_done_row_on_develop_names_carries_its_open_fix() {
    let (_dir, common) = world("arbiter-fix-carried");
    let checkout = common.parent().unwrap();
    git(checkout, &["init", "-q", "-b", "main"]);
    git(checkout, &["config", "user.email", "t@t"]);
    git(checkout, &["config", "user.name", "t"]);
    let rows = checkout.join("specs/461-landing-lane/arbiter.jsonl");
    let open =
        "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"eject nothing\"}\n";
    put(&rows, open);
    git(checkout, &["add", "-A"]);
    git(checkout, &["commit", "-qm", "ruled"]);
    git(
        checkout,
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    let coord = super::coordinator(&common).to_string_lossy().into_owned();
    git(checkout, &["worktree", "add", "-q", "--detach", &coord]);
    assert_eq!(ids(&offer(&common, &[]).ready), Vec::<&str>::new());
    // T13's landing ticked it on develop, settling the fix there: r1, T13's repair, carries it; r2 and r3 still wait
    put(
        &rows,
        &format!("{open}{{\"fix_of\": \"ask:x-stuck\", \"status\": \"done\", \"note\": \"eject nothing (landed with 461-landing-lane T13)\"}}\n"),
    );
    git(checkout, &["commit", "-qam", "ticked"]);
    git(checkout, &["update-ref", "refs/heads/develop", "HEAD"]);
    assert_eq!(ids(&offer(&common, &[]).ready), ["r1"]);
    let why = passed(&common);
    assert_eq!(
        why.iter().map(|(r, _)| r.as_str()).collect::<Vec<_>>(),
        ["r2", "r3"]
    );
    // on staging alone, the same; a row naming another feature's T13 carries nothing for 461
    git(checkout, &["update-ref", "-d", "refs/heads/develop"]);
    git(checkout, &["update-ref", "refs/heads/staging", "HEAD"]);
    assert_eq!(ids(&offer(&common, &[]).ready), ["r1"]);
    put(
        &rows,
        &format!("{open}{{\"fix_of\": \"ask:x-stuck\", \"status\": \"done\", \"note\": \"x (landed with 4610-other T13)\"}}\n{{\"fix_of\": \"ask:x-stuck\", \"status\": \"done\", \"note\": \"x (by hand)\"}}\n"),
    );
    git(checkout, &["commit", "-qam", "other"]);
    git(checkout, &["update-ref", "refs/heads/staging", "HEAD"]);
    assert_eq!(ids(&offer(&common, &[]).ready), Vec::<&str>::new());
    // 486 T22: a hand-in's done row (486 T11) names its task `<number> <task>`, its note no carrier: r1 carries it; another
    // feature's number carries nothing for 461
    put(
        &rows,
        &format!("{open}{{\"fix_of\": \"ask:x-stuck\", \"status\": \"done\", \"note\": \"eject nothing\", \"task\": \"4610 T13\"}}\n{{\"fix_of\": \"ask:x-stuck\", \"status\": \"done\", \"note\": \"eject nothing\", \"task\": \"461 T13\"}}\n"),
    );
    git(checkout, &["commit", "-qam", "handed in"]);
    git(checkout, &["update-ref", "refs/heads/staging", "HEAD"]);
    assert_eq!(ids(&offer(&common, &[]).ready), ["r1"]);
}

// GUARD_EDIT_OK: feature 477 T643 - an arbiter's repair of another ruling waits on the open fix; the fix's own work is offered
// 477 T643: an arbiter's repair answering ANOTHER ruling waits on its feature's open tooling fix as any repair does, while one
// answering the fix's own ruling, and the repair of a task whose line cites the fix's trigger, are offered - they build it. WHY:
// on 2026-12-16 r576 (a `continue` on 477 T620) was briefed 3 times while ask:lane-551-dead-attempt stood open, each hand-in
// refused at its tick for that fix.
#[test]
fn an_arbiter_s_repair_of_another_ruling_waits_on_the_open_fix_the_fix_s_own_work_is_offered() {
    let (_dir, common) = world("arbiter-fix-own");
    let checkout = common.parent().unwrap();
    git(checkout, &["init", "-q", "-b", "main"]);
    git(checkout, &["config", "user.email", "t@t"]);
    git(checkout, &["config", "user.name", "t"]);
    put(
        &checkout.join("specs/461-landing-lane/arbiter.jsonl"),
        "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"end the attempt\"}\n",
    );
    put(
        &checkout.join("specs/461-landing-lane/tasks.md"),
        "- [ ] T20 a\n- [ ] T21 b\n- [ ] T22 the round arbiter's fix for ask:x-stuck.\n",
    );
    git(checkout, &["add", "-A"]);
    git(checkout, &["commit", "-qm", "ruled"]);
    git(
        checkout,
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    let coord = super::coordinator(&common).to_string_lossy().into_owned();
    git(checkout, &["worktree", "add", "-q", "--detach", &coord]);
    let entry = |id: &str, task: &str, why: &str, attempt: &str| {
        format!("{{\"utc\": \"2026-11-28T04:00:00Z\", \"repair\": \"{id}\", \"feature\": \"461-landing-lane\", \"tasks\": [\"{task}\"], \"kind\": \"fix\", \"ejected\": [\"{id}x\"], \"batch\": \"lane-{id}\", \"why\": \"{why}\", \"units\": [\"continue: put it back\"], \"attempt\": \"{attempt}\"}}\n")
    };
    let eject = |id: &str, why: &str| {
        format!("{{\"utc\": \"2026-11-28T04:00:01Z\", \"event\": \"eject\", \"of_batch\": \"lane-{id}\", \"change\": \"{id}x\", \"repair\": \"{id}\", \"why\": \"{why}\"}}\n")
    };
    let entries = [
        entry("r5", "T20", "arbiter", "ask:lane-461-T20"),
        entry("r6", "T21", "arbiter", "ask:x-stuck"),
        entry("r7", "T22", "red", "/a7.log"),
    ]
    .concat();
    put(&common.join("l7r-lane/repairs.jsonl"), &entries);
    let lane = [
        eject("r5", "arbiter"),
        eject("r6", "arbiter"),
        eject("r7", "red"),
    ]
    .concat();
    put(&common.join("l7r-lane/lane.jsonl"), &lane);
    // r5 answers another ruling: it waits; r6 answers the fix's own ruling, r7's T22 cites it: both build it
    assert_eq!(ids(&offer(&common, &[]).ready), ["r6", "r7"]);
    let why = passed(&common);
    assert_eq!(
        why.iter().map(|(r, _)| r.as_str()).collect::<Vec<_>>(),
        ["r5"]
    );
    assert!(
        why[0].1.contains("ask:x-stuck (open, not yet made)"),
        "{}",
        why[0].1
    );
}

// 470 T158: a pass kept at the state the repair still reads sets it aside, said with the pass's own words.
#[test]
fn a_pass_kept_at_the_repair_s_state_sets_it_aside() {
    let (_dir, common) = world("pass-stands");
    let mut read = crate::builder_queue::repairs::set_aside::Reader::new(&common);
    let state = read.state(&offer(&common, &[]).ready[0]);
    let line = "461 T13 waits on its review";
    crate::sched_pass::record(&common, &[("r1".to_owned(), state)], line, "t").unwrap();
    assert_eq!(ids(&offer(&common, &[]).ready), ["r2", "r3"]);
    let why = passed(&common);
    assert_eq!(why[0].0, "r1");
    assert!(
        why[0].1.starts_with("set aside by a SCHED_OK at "),
        "{}",
        why[0].1
    );
}
