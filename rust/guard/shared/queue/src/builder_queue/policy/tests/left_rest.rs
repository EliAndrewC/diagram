// A hand-in that says `Leaves open: T06 -> T27` makes T27 the rest of T06, whose box ticks only once T27 closes. Where T27's own
// line says `after T06`, that must not be read as a wait on T06's open box: each would wait on the other, and T27 would never be
// offered.

use super::on_main::{commit, done, git};
use super::*;

// The 462 of `world` with `tasks` as its boxes, its hand-ins' messages on `staging` but the last, which no branch holds.
pub(super) fn handed_in(tag: &str, tasks: &str, messages: &[(&str, &str)]) -> (TempDir, PathBuf) {
    let (dir, clone) = world(tag, &format!("462 all{WORDS}\n"));
    answered(&clone);
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/462-efficiency-backlog"),
        tasks,
    );
    commit(&clone, "the start");
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let mut log = String::new();
    for (i, (task, message)) in messages.iter().enumerate() {
        if i + 1 == messages.len() {
            git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
        }
        log += &done(&format!("462 {task}"), &commit(&clone, message));
    }
    put(&clone.join(".git/builder-pool.log"), &log);
    (dir, clone)
}

// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn the_2026_12_18_case_a_task_left_open_to_its_rest_holds_that_rest_by_no_wait() {
    let (_dir, clone) = handed_in(
        "left-rest",
        "- [ ] T06 the readers\n- [ ] T27 [kind: mechanism/tooling] step 2d's rest after T06\n- [ ] T28 (waits: T06 lands) not its rest\n- [ ] T40 a chain\n- [ ] T41 its rest after T40\n- [ ] T42 (waits: T40 lands) the rest of the rest\n- [ ] T50 on no branch\n- [ ] T51 its rest after T50\n",
        &[
            ("T06", "462 T06: part\n\nLeaves open: T06 -> T27\n"),
            ("T40", "462 T40: part\n\nLeaves open: T40 -> T41\n"),
            ("T41", "462 T41: part\n\nLeaves open: T41 -> T42\n"),
            ("T50", "462 T50: part\n\nLeaves open: T50 -> T51\n"),
        ],
    );
    let offered = names(&ranked(&clone, "").work);
    // T42 is T40's rest through T41
    for rest in ["462 T27", "462 T42"] {
        assert!(offered.contains(&rest.to_owned()), "{rest}: {offered:?}");
    }
    // T28 is no rest of T06's; T50's hand-in stands on no branch, so T50 is built again before its rest
    for held in ["462 T06", "462 T28", "462 T40", "462 T41", "462 T51"] {
        assert!(!offered.contains(&held.to_owned()), "{held}: {offered:?}");
    }
}

// A task held is said with the one hold that holds it - a ruling, a parked stage or a wait - so that they can be told apart.
// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_task_held_is_said_with_the_hold_that_holds_it() {
    let (_dir, clone) = handed_in(
        "hold-said",
        "- [ ] T01 ruled\n- [ ] T02 phase: homesteads\n- [ ] T03 after T01\n- [ ] T04 (waits: T01-T02 land) a range\n- [ ] T05 plain\n- [ ] T06 lands before T05\n",
        &[],
    );
    put(
        &clone.join("specs/open/features/462-efficiency-backlog/arbiter.jsonl"),
        "{\"trigger\": \"ask:set-down-462-x\", \"ruling\": \"continue\", \"utc\": \"2026-11-29T00:00:00Z\", \"what\": \"Do not start T01\"}\n",
    );
    let parks = "printf 'phase: homesteads\\tthe stage homesteads is parked\\n'";
    crate::testkit::parks(&clone, parks);
    let r = ranked(&clone, "");
    let why = |n: &str| {
        let p = r.passed.iter().find(|p| p.name == n);
        p.map(|p| p.why.clone()).unwrap_or_default()
    };
    assert_eq!(why("462 T01"), "a ruling holds it by name");
    assert_eq!(
        why("462 T02"),
        "the project holds it: the stage homesteads is parked"
    );
    assert_eq!(why("462 T03"), "it waits on T01");
    assert_eq!(why("462 T04"), "it waits on T01, T02");
    assert_eq!(why("462 T05"), "it waits on T06");
}
