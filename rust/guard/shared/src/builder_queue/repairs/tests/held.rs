//! RED FIRST (468 T163): a lane repair the session cannot work is passed over by `offer` - held by `make pool-hold` (`r<n>`), set
//! aside by a remembered `SCHED_OK` while its state is unchanged, or waiting on a round-arbiter tooling fix open on `origin/main` in
//! its feature - so the queue, the pool-idle Stop and the memory line's yield (470 T28) no longer read it as owed. WHY: from ~04:10Z
//! on 2026-12-05 r224 (463 T151), whose hand-in would be refused at its tick until 468 T156's fix for `ask:tier-463-T149-T153-T155-
//! stuck` landed, was the pool-idle Stop's pick at every turn, and the reserve held for it refused every other tree.
// GUARD_EDIT_OK: feature 468 T163 - the repairs passed over as held, set aside or waiting on a tooling fix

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
fn a_repair_held_by_its_id_or_set_aside_in_its_state_is_passed_over() {
    let (_dir, common) = world("held");
    assert_eq!(ids(&offer(&common, &[]).ready), ["r1", "r2", "r3"]);
    let r2 = offer(&common, &[]).ready[1].clone();
    let hold = |state: &str| {
        put(
            &common.join("pool-hold.json"),
            &serde_json::json!({"tasks": [
                {"name": "r1", "reason": "waits on the GM's go", "utc": "2026-12-05T05:00:00Z"},
                {"name": "r2", "reason": "SCHED_OK: 461 T14 waits on its review", "utc": "2026-12-05T05:00:00Z", "state": state},
            ]})
            .to_string(),
        );
    };
    hold(&format!("{} {}", r2.command(), r2.changes.join(" ")));
    assert_eq!(ids(&offer(&common, &[]).ready), ["r3"]);
    let why = passed(&common);
    assert_eq!(why[0].0, "r1");
    assert!(
        why[0]
            .1
            .contains("held, make pool-hold (waits on the GM's go"),
        "{}",
        why[0].1
    );
    assert!(
        why[1].1.contains("SCHED_OK: 461 T14 waits on its review"),
        "{}",
        why[1].1
    );
    // its state moved since the SCHED_OK: offered again
    hold("another state");
    assert_eq!(ids(&offer(&common, &[]).ready), ["r2", "r3"]);
}

#[test]
fn a_repair_waits_while_its_feature_s_tooling_fix_is_open_on_origin_main() {
    let (dir, common) = world("arbiter-fix");
    let clone = dir.join("c");
    git(&clone, &["init", "-q", "-b", "main"]);
    git(&clone, &["config", "user.email", "t@t"]);
    git(&clone, &["config", "user.name", "t"]);
    let rows = clone.join("specs/461-landing-lane/arbiter.jsonl");
    put(
        &rows,
        "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"eject nothing behind a red probe\"}\n",
    );
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-qm", "ruled"]);
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    // made under 461 T13 and settling on its landing: r1, T13's own repair, carries it
    put(
        &common.join("arbiter-fix-landing.json"),
        r#"[{"trigger": "ask:x-stuck", "feature": "461-landing-lane", "task": "T13", "home": "461-landing-lane"}]"#,
    );
    assert_eq!(ids(&offer(&common, &[]).ready), ["r1"]);
    let why = passed(&common);
    assert_eq!(why.len(), 2);
    assert_eq!(why[0].1, "waits on the round arbiter's tooling fix ask:x-stuck (made under 461 T13, settling on its landing): its hand-in's ticks would be refused the same way until that fix lands");
    // not made yet: open
    std::fs::remove_file(common.join("arbiter-fix-landing.json")).unwrap();
    assert_eq!(ids(&offer(&common, &[]).ready), Vec::<&str>::new());
    assert!(passed(&common)[0]
        .1
        .contains("ask:x-stuck (open, not yet made)"));
    // only in the clone's own files: not yet on main, still waiting
    put(
        &rows,
        "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"eject nothing\"}\n{\"status\": \"done\", \"fix_of\": \"ask:x-stuck\"}\n",
    );
    git(&clone, &["commit", "-qam", "settled"]);
    assert_eq!(ids(&offer(&common, &[]).ready), Vec::<&str>::new());
    // settled on origin/main: offered again
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    assert_eq!(ids(&offer(&common, &[]).ready), ["r1", "r2", "r3"]);
}

/// A `SCHED_OK` naming a repair is remembered by its id and state, the next pick named; one naming nothing ranked keeps nothing.
#[test]
fn a_sched_ok_naming_a_repair_sets_it_aside_by_its_id() {
    let (_dir, clone) = super::clone_with_queue("sched-repair");
    let common = clone.join(".git");
    let pick = |skip: &str| match crate::builder_queue::idle_past(&clone, 3, skip) {
        crate::builder_queue::Verdict::Idle(i) => i.tasks,
        other => format!("{other:?}"),
    };
    assert_eq!(
        pick("SCHED_OK: 999 T1 names no pick here"),
        "461 T13 (repair r1), a FRESH builder"
    );
    assert!(crate::pool_hold::read(&common).is_empty());
    assert_eq!(
        pick("461 T13 waits on its tooling fix"),
        "461 T14 (repair r2), a FRESH builder"
    );
    let held = crate::pool_hold::read(&common);
    assert_eq!(held[0].name, "r1");
    assert_eq!(held[0].reason, "SCHED_OK: 461 T13 waits on its tooling fix");
    // remembered: a later Stop with no line names the next
    assert_eq!(pick(""), "461 T14 (repair r2), a FRESH builder");
}

/// RED FIRST (468 T173, tier finding f238 on T163): a repair remembered by a `SCHED_OK` while its feature's tooling fix is open on
/// `origin/main` is named again once that fix lands - its state carries the fix's trigger - where the old state (its command and
/// changes) read the same before and after, so it stayed passed over until `make pool-hold CLEAR=1`.
#[test]
fn a_repair_set_aside_while_its_tooling_fix_is_open_is_named_again_once_the_fix_lands() {
    let (_dir, clone) = super::clone_with_queue("sched-fix-lands");
    let common = clone.join(".git");
    git(&clone, &["init", "-q", "-b", "main"]);
    git(&clone, &["config", "user.email", "t@t"]);
    git(&clone, &["config", "user.name", "t"]);
    let rows = clone.join("specs/461-landing-lane/arbiter.jsonl");
    put(
        &rows,
        "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"eject nothing\"}\n",
    );
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-qm", "ruled"]);
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    // made under 461 T13: r1, its own repair, carries it and is offered; r2 and r3 wait on it
    put(
        &common.join("arbiter-fix-landing.json"),
        r#"[{"trigger": "ask:x-stuck", "feature": "461-landing-lane", "task": "T13", "home": "461-landing-lane"}]"#,
    );
    let pick = |skip: &str| match crate::builder_queue::idle_past(&clone, 3, skip) {
        crate::builder_queue::Verdict::Idle(i) => i.tasks,
        other => format!("{other:?}"),
    };
    assert_eq!(pick(""), "461 T13 (repair r1), a FRESH builder");
    assert_ne!(
        pick("461 T13 waits on its tooling fix's landing"),
        "461 T13 (repair r1), a FRESH builder"
    );
    assert_eq!(crate::pool_hold::read(&common)[0].name, "r1");
    // the fix lands: its done row on origin/main, its pending entry settled
    put(
        &rows,
        "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"eject nothing\"}\n{\"status\": \"done\", \"fix_of\": \"ask:x-stuck\"}\n",
    );
    git(&clone, &["commit", "-qam", "settled"]);
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    std::fs::remove_file(common.join("arbiter-fix-landing.json")).unwrap();
    assert_eq!(pick(""), "461 T13 (repair r1), a FRESH builder");
}
