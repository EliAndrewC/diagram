// A lane repair the session cannot work is passed over by `offer` - held by `make pool-hold` (`r<n>`) or waiting on a round-arbiter
// tooling fix open on `staging` (main, where there are no tiers) in its feature - so that nothing reads it as owed. Its hand-in would be refused until the fix
// lands, and offered all the same it would be the pick at every asking.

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

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.work_a_fix_refuses_waits.
#[test]
fn a_repair_waits_while_its_feature_s_tooling_fix_is_open_on_origin_main() {
    let (_dir, common) = world("arbiter-fix");
    let checkout = common.parent().unwrap();
    git(checkout, &["init", "-q", "-b", "main"]);
    git(checkout, &["config", "user.email", "t@t"]);
    git(checkout, &["config", "user.name", "t"]);
    let rows = checkout.join("specs/open/features/461-landing-lane/arbiter.jsonl");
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
    // made and pending on 461 T13, by the pending row `LANDING=` files onto staging, so r1, T13's own repair, carries it; an entry
    // left in the git directory reads as nothing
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

// A `SCHED_OK` naming a repair passes it over, the next pick named, and is kept nowhere, as a hold or as a pass, so a walk with no
// line names the repair again.
#[test]
fn a_sched_ok_naming_a_repair_passes_it_over_and_keeps_no_pass() {
    let (_dir, clone, common) = super::coordinator_with_task("sched-repair");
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

// The repair of the task that carries a tooling fix still open on `staging` is not passed over as waiting on that fix: it IS the
// fix. The lane ejected the task after its landing had ticked it on `develop` and written the fix's done row there (`(landed with
// <feature> <task>)`), and reopened it on `staging`. What main holds is asked by nobody: here it has the fix open throughout.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.work_a_fix_refuses_waits.
#[test]
fn the_repair_of_the_task_a_done_row_on_develop_names_carries_its_open_fix() {
    let (_dir, common) = world("arbiter-fix-carried");
    let checkout = common.parent().unwrap();
    git(checkout, &["init", "-q", "-b", "main"]);
    git(checkout, &["config", "user.email", "t@t"]);
    git(checkout, &["config", "user.name", "t"]);
    let rows = checkout.join("specs/open/features/461-landing-lane/arbiter.jsonl");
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
    git(checkout, &["update-ref", "refs/heads/staging", "HEAD~1"]);
    assert_eq!(ids(&offer(&common, &[]).ready), ["r1"]);
    let why = passed(&common);
    assert_eq!(
        why.iter().map(|(r, _)| r.as_str()).collect::<Vec<_>>(),
        ["r2", "r3"]
    );
    // settled on staging too, nothing waits, main holding it open still
    git(checkout, &["update-ref", "refs/heads/staging", "HEAD"]);
    assert_eq!(ids(&offer(&common, &[]).ready), ["r1", "r2", "r3"]);
    git(checkout, &["update-ref", "refs/heads/staging", "HEAD~1"]);
    // a row naming another feature's T13 carries nothing for 461
    put(
        &rows,
        &format!("{open}{{\"fix_of\": \"ask:x-stuck\", \"status\": \"done\", \"note\": \"x (landed with 4610-other T13)\"}}\n{{\"fix_of\": \"ask:x-stuck\", \"status\": \"done\", \"note\": \"x (by hand)\"}}\n"),
    );
    git(checkout, &["commit", "-qam", "other"]);
    git(checkout, &["update-ref", "refs/heads/develop", "HEAD"]);
    assert_eq!(ids(&offer(&common, &[]).ready), Vec::<&str>::new());
    // a hand-in's done row names its task `<number> <task>`, its note no carrier: r1 carries it; another feature's number carries
    // nothing for 461
    put(
        &rows,
        &format!("{open}{{\"fix_of\": \"ask:x-stuck\", \"status\": \"done\", \"note\": \"eject nothing\", \"task\": \"4610 T13\"}}\n{{\"fix_of\": \"ask:x-stuck\", \"status\": \"done\", \"note\": \"eject nothing\", \"task\": \"461 T13\"}}\n"),
    );
    git(checkout, &["commit", "-qam", "handed in"]);
    git(checkout, &["update-ref", "refs/heads/develop", "HEAD"]);
    assert_eq!(ids(&offer(&common, &[]).ready), ["r1"]);
}

// An arbiter's repair answering ANOTHER ruling waits on its feature's open tooling fix as any repair does, since its hand-in would be
// refused for that fix. One answering the fix's own ruling, and the repair of a task whose line cites the fix's trigger, are offered:
// they build it.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.work_a_fix_refuses_waits.
#[test]
fn an_arbiter_s_repair_of_another_ruling_waits_on_the_open_fix_the_fix_s_own_work_is_offered() {
    let (_dir, common) = world("arbiter-fix-own");
    let checkout = common.parent().unwrap();
    git(checkout, &["init", "-q", "-b", "main"]);
    git(checkout, &["config", "user.email", "t@t"]);
    git(checkout, &["config", "user.name", "t"]);
    put(
        &checkout.join("specs/open/features/461-landing-lane/arbiter.jsonl"),
        "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"end the attempt\"}\n",
    );
    karo_os::testkit::tasks::put(
        &checkout.join("specs/open/features/461-landing-lane"),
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
    put(&common.join("karo-lane/repairs.jsonl"), &entries);
    let lane = [
        eject("r5", "arbiter"),
        eject("r6", "arbiter"),
        eject("r7", "red"),
    ]
    .concat();
    put(&common.join("karo-lane/lane.jsonl"), &lane);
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

// A pass kept at the state the repair still reads sets it aside, said with the pass's own words.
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

// Would catch: a repair handed out while its feature's fix is open in its task's own file, where rulings are written now.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.work_a_fix_refuses_waits.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_beside_its_task.
#[test]
fn a_repair_waits_for_a_fix_ruled_in_a_task_s_own_file() {
    let (_dir, common) = world("arbiter-own-file");
    let checkout = common.parent().unwrap();
    git(checkout, &["init", "-q", "-b", "main"]);
    git(checkout, &["config", "user.email", "t@t"]);
    git(checkout, &["config", "user.name", "t"]);
    let own = checkout.join("specs/open/features/461-landing-lane/tasks/F461.T90.md");
    let ruled = "---\nid: F461.T90\ntitle: a\ntype: Lane\n---\n\nWhy.\n\n## Rulings\n\n```jsonl\n{\"trigger\": \"ask:461-T90-stuck\", \"fix\": \"open\", \"tooling_fix\": \"mend it\"}\n";
    put(&own, &format!("{ruled}```\n"));
    git(checkout, &["add", "-A"]);
    git(checkout, &["commit", "-qm", "ruled"]);
    git(checkout, &["update-ref", "refs/heads/staging", "HEAD"]);
    let coord = super::coordinator(&common).to_string_lossy().into_owned();
    git(checkout, &["worktree", "add", "-q", "--detach", &coord]);
    assert_eq!(ids(&offer(&common, &[]).ready), Vec::<&str>::new());
    assert!(passed(&common)[0].1.contains("ask:461-T90-stuck"));
    let done = "{\"fix_of\": \"ask:461-T90-stuck\", \"status\": \"done\"}\n";
    put(&own, &format!("{ruled}{done}```\n"));
    git(checkout, &["commit", "-qam", "settled"]);
    git(checkout, &["update-ref", "refs/heads/staging", "HEAD"]);
    assert_eq!(ids(&offer(&common, &[]).ready), ["r1", "r2", "r3"]);
}
