// Which of the run list's tasks the status line counts as queued: those that will get a builder when one comes free. A task held is
// not one, nor is a task waiting on a held one, which is effectively held itself.

use super::left_rest::handed_in;
use super::on_main::{commit, done, git};
use super::*;
use crate::builder_queue::policy::queued::queued;
use l7r_lane::lane_wake::Reading;

const RULINGS: &str = "specs/open/features/462-efficiency-backlog/arbiter.jsonl";

// The run list `tasks` standing in `clone`, each of `held` held by `make pool-hold`: a third word is what ends its hold.
fn list(clone: &Path, tasks: &[&str], held: &[&str]) {
    let holds: Vec<serde_json::Value> = held
        .iter()
        .map(|t| {
            let words: Vec<&str> = t.split(' ').collect();
            serde_json::json!({"name": words[..2].join(" "), "reason": "the GM's go", "utc": "x", "on": words[2..]})
        })
        .collect();
    put(
        &clone.join(".git/pool-hold.json"),
        &serde_json::json!({"tasks": holds, "run": {"tasks": tasks, "reason": "r", "utc": "u"}})
            .to_string(),
    );
}

// The tasks queued in `clone`.
fn now(clone: &Path) -> Vec<String> {
    queued(clone, &Reading::new(clone.join(".git")))
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.queued_leaves_out_held.
#[test]
fn a_chain_behind_queued_work_is_queued_whole_and_one_behind_a_held_task_is_not() {
    let (_dir, clone) = handed_in(
        "queued-chain",
        "- [ ] T01 first\n- [ ] T02 after T01\n- [ ] T03 (waits: T02 lands) third\n- [ ] T04 after T03\n- [ ] T05 after T04\n- [ ] T10 held\n- [ ] T11 after T10\n- [ ] T12 after T11\n- [ ] T20 off the list\n- [ ] T21 after T20\n- [ ] T30 after T31\n- [ ] T31 after T30\n- [ ] T40 [waits-on: F461.T76, F461.T09] on 461's\n- [ ] T41 [waits-on: F461.T99] on no box\n- [ ] T43 [waits-on: F461] on a feature\n- [x] T42 landed\n",
        &[],
    );
    let all = [
        "462 T05", "462 T04", "462 T03", "462 T02", "462 T01", "462 T10", "462 T11", "462 T12",
        "462 T21", "462 T30", "462 T31", "462 T40", "462 T41", "462 T42", "462 T43", "461 T76",
        "499 T1", "r224",
    ];
    list(&clone, &all, &["462 T10"]);
    // 461 T76 is in flight, itself no more queued; 499 is no feature and r224 no task
    assert_eq!(
        now(&clone),
        ["462 T05", "462 T04", "462 T03", "462 T02", "462 T01", "462 T40"]
    );
    // the chain's first task held: every one behind it is effectively held
    list(&clone, &all, &["462 T10", "462 T01"]);
    assert_eq!(now(&clone), ["462 T40"]);
    // So is every one behind a task whose own line waits until a time still ahead, and none once it has come
    let tasks = clone.join("specs/open/features/462-efficiency-backlog");
    list(&clone, &["462 T01", "462 T02"], &[]);
    for (time, queued) in [("2999-01-01T00:00Z", 0), ("2026-01-01T00:00Z", 2)] {
        l7r_os::testkit::tasks::add(&tasks, format!("- [ ] T01 (waits: {time}) first\n"));
        assert_eq!(now(&clone).len(), queued, "{time}");
    }
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.queued_leaves_out_held.
#[test]
fn a_task_something_holds_or_no_builder_takes_is_not_queued() {
    let (_dir, clone) = handed_in(
        "queued-holds",
        "- [ ] T01 ruled\n- [ ] T02 phase: homesteads\n- [ ] T03 a question\n- [ ] T04 another question\n- [ ] T05 tick 461 T09\n- [ ] T06 the session's\n- [ ] T07 [measure] which, which, which, which, which, which, which and which\n- [ ] T09 held\n- [ ] T10 a batch's wait\n- [ ] T11 plain\n",
        &[],
    );
    let ruling = |what: &str| {
        put(
            &clone.join(RULINGS),
            &format!("{{\"trigger\": \"ask:set-down-462-x\", \"ruling\": \"continue\", \"utc\": \"2026-11-29T00:00:00Z\", \"what\": \"{what}\"}}\n"),
        );
    };
    ruling("Do not start T01");
    put(&clone.join("rust/parked/src/homesteads.rs"), "");
    put(
        &clone.join("specs/open/features/462-efficiency-backlog/gm-review.jsonl"),
        "{\"kind\": \"question\", \"status\": \"owed\", \"question\": \"may they go? (T03, T04)\"}\n",
    );
    let all: Vec<String> = (1..=11).map(|n| format!("462 T{n:02}")).collect();
    let all: Vec<&str> = all.iter().map(String::as_str).collect();
    let lane = clone.join(".git/l7r-lane/lane.jsonl");
    let open = "{\"event\": \"batch\", \"batch\": \"lane-5\", \"changes\": []}\n";
    put(&lane, open);
    list(
        &clone,
        &all,
        &["462 T06 session", "462 T09", "462 T10 lane:lane-5"],
    );
    assert_eq!(now(&clone), ["462 T11"]);
    // a ruling on the whole feature holds its tasks, as the ranking reads it
    ruling("Set 462 down now");
    assert!(now(&clone).is_empty());
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn work_handed_in_is_queued_no_more_and_clears_a_wait_with_its_rests() {
    let (_dir, clone) = handed_in(
        "queued-handed-in",
        "- [ ] T06 the readers\n- [ ] T27 step 2d's rest after T06\n- [ ] T28 (waits: T06 lands) not its rest\n- [ ] T60 kept\n- [ ] T61 after T60\n- [ ] T70 two halves\n- [ ] T80 on no branch\n",
        &[
            ("T06", "462 T06: part\n\nLeaves open: T06 -> T27, 461:T82\n"),
            ("T80", "462 T80: lost\n"),
        ],
    );
    git(&clone, &["update-ref", "refs/l7r/done/462-T60", "HEAD"]);
    let all = [
        "462 T06", "462 T27", "462 T28", "462 T60", "462 T61", "462 T70", "461 T82",
    ];
    list(&clone, &all, &[]);
    assert_eq!(
        now(&clone),
        ["462 T27", "462 T28", "462 T61", "462 T70", "461 T82"]
    );
    // a rest held holds what waits on the task left open to it
    list(&clone, &all, &["461 T82"]);
    assert_eq!(now(&clone), ["462 T27", "462 T61", "462 T70"]);
    // the build half handed in: its closing half is queued still; both in: none
    let half = |kind: &str, sha: &str| {
        format!("{{\"utc\": \"2026-11-29T03:40:00Z\", \"event\": \"brief\", \"tree\": \"/t\", \"detail\": \"462 T70\", \"kind\": \"{kind}\"}}\n{}", done("462 T70", sha))
    };
    let log = clone.join(".git/builder-pool.log");
    let had = std::fs::read_to_string(&log).unwrap();
    let first = format!(
        "{had}{}",
        half(
            "build-half",
            &commit(
                &clone,
                "462 T70: built\n\nLeaves open: T70 - its closing half\n"
            )
        )
    );
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&log, &first);
    assert!(now(&clone).contains(&"462 T70".to_owned()));
    let second = half("closing-half", &commit(&clone, "462 T70: closed"));
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&log, &format!("{first}{second}"));
    assert!(!now(&clone).contains(&"462 T70".to_owned()));
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_feature_staging_alone_holds_is_read_there() {
    let (_dir, clone) = handed_in("queued-staged", "- [ ] T01 one\n", &[]);
    l7r_os::testkit::tasks::put(
        &clone.join("specs/open/features/9002-new"),
        "- [ ] T01 new\n- [ ] T02 after T01\n",
    );
    git(&clone, &["add", "specs/open/features/9002-new"]);
    commit(&clone, "9002 filed onto staging");
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    std::fs::remove_dir_all(clone.join("specs/open/features/9002-new")).unwrap();
    put(
        &clone.join("docs/settings/switches.json"),
        "{\"hand-in-base\": {\"state\": \"staged\"}}",
    );
    list(&clone, &["9002 T02", "9002 T01"], &[]);
    assert_eq!(now(&clone), ["9002 T02", "9002 T01"]);
}

// The hand-ins of a feature with no listed task are read too: a rest off the list holds what waits on the task left open to it, and
// work handed in there clears a wait on it.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_wait_reads_the_hand_ins_of_a_feature_with_no_listed_task() {
    let (_dir, clone) = handed_in(
        "queued-unlisted",
        "- [ ] T06 the readers\n- [ ] T28 (waits: T06 lands) not its rest\n- [ ] T62 [waits-on: F461.T81] on 461's\n",
        &[
            ("T06", "462 T06: part\n\nLeaves open: T06 -> 461:T82\n"),
            ("T80", "462 T80: lost\n"),
        ],
    );
    let all = ["462 T28", "462 T62"];
    list(&clone, &all, &[]);
    // 461's T82 and T81 are open, off the list and no builder's
    assert!(now(&clone).is_empty());
    let log = clone.join(".git/builder-pool.log");
    let had = std::fs::read_to_string(&log).unwrap();
    let built = commit(&clone, "461 T81: its policy\n");
    git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    put(&log, &format!("{had}{}", done("461 T81", &built)));
    assert_eq!(now(&clone), ["462 T62"]);
}

// A feature's open tooling fix gates its other hand-ins, so each of its tasks waits on the task that builds the fix: held, it holds
// them all.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.queued_leaves_out_held.
#[test]
fn a_feature_s_tooling_fix_holds_its_tasks_where_the_task_building_it_is_held() {
    let rows =
        "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"end the attempt\"}\n";
    let (_dir, clone) = handed_in(
        "queued-fix",
        "- [ ] T01 plain\n- [ ] T02 the arbiter's fix for ask:x-stuck.\n- [ ] T03 plain\n",
        &[],
    );
    let lands = |rows: &str| {
        put(&clone.join(RULINGS), rows);
        git(&clone, &["add", "-A", "specs"]);
        commit(&clone, "its rulings");
        git(&clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    };
    lands(rows);
    git(&clone, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let all = ["462 T01", "462 T02", "462 T03"];
    list(&clone, &all, &[]);
    assert_eq!(now(&clone), all);
    list(&clone, &all, &["462 T02"]);
    assert!(now(&clone).is_empty());
    // made, and pending on another task: that task's hold
    lands(&format!(
        "{rows}{{\"fix_of\": \"ask:x-stuck\", \"status\": \"pending\", \"task\": \"462 T03\"}}\n"
    ));
    list(&clone, &all, &["462 T03"]);
    assert_eq!(now(&clone), ["462 T02"]);
}

// The session's own step needs no builder, so it is not counted, and it holds nothing behind it - a task behind it counts where its
// other waits clear. The step off the list, held or waiting on a held task holds them still, as any task waited on does.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.queued_leaves_out_held.
#[test]
fn the_session_s_own_step_is_not_counted_and_holds_nothing_behind_it() {
    let (_dir, clone) = handed_in(
        "queued-session",
        "- [ ] T01 the session's\n- [ ] T02 after T01\n- [ ] T03 after T02\n- [ ] T04 held\n- [ ] T05 after T01, after T04\n- [ ] T06 tick 461 T09\n- [ ] T07 after T06\n- [ ] T08 the session's, after T04\n- [ ] T09 after T08\n- [ ] T10 [measure] the session's: which, which, which, which, which, which, which and which\n- [ ] T11 after T10\n",
        &[],
    );
    let all: Vec<String> = (1..=11).map(|n| format!("462 T{n:02}")).collect();
    let all: Vec<&str> = all.iter().map(String::as_str).collect();
    let steps = ["462 T01 session", "462 T08 session", "462 T10 session"];
    list(&clone, &all, &[&steps[..], &["462 T04"]].concat());
    assert_eq!(now(&clone), ["462 T02", "462 T03", "462 T07", "462 T11"]);
    // the step off the list: what waits on it is not counted, as behind any task off it
    list(
        &clone,
        &["462 T02", "462 T03", "462 T06", "462 T07"],
        &steps,
    );
    assert_eq!(now(&clone), ["462 T07"]);
    // the step held: what waits on it is effectively held
    list(
        &clone,
        &all,
        &[&steps[1..], &["462 T04", "462 T01"]].concat(),
    );
    assert_eq!(now(&clone), ["462 T07", "462 T11"]);
}

// With no run list standing, the tasks the ranking offers a free builder are queued, each task of an entry - a task waiting on an
// open one, one held off as too early and a lane repair left out, as `make builder-next` hands none of them to a task's builder.
// Asserts POOL_TREES_KEPT_BUSY.run_list.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.queued_leaves_out_held.
#[test]
fn with_no_run_list_the_ranking_s_ready_tasks_are_queued() {
    let (_dir, clone) = handed_in(
        "queued-ready",
        "- [ ] T01 first\n- [ ] T02 (waits: T01 lands) second\n- [ ] T03 third\n- [ ] T04 fourth\n- [ ] T05 fifth\n",
        &[],
    );
    put(
        &clone.join(".git/l7r-lane/repairs.jsonl"),
        "{\"repair\": \"r1\", \"feature\": \"462-efficiency-backlog\", \"tasks\": [\"T05\"], \"kind\": \"fix\", \"batch\": \"462-1\", \"why\": \"unplaced\", \"units\": [], \"attempt\": \"a.log\"}\n",
    );
    let r = ranked(&clone, "");
    assert!(r
        .work
        .iter()
        .any(|w| matches!(w.work.source, Source::Repair(_))));
    assert_eq!(
        now(&clone),
        ["461 T82", "462 T01", "462 T03", "462 T04", "462 T05"]
    );
    // 461 T82 the world's [bugfix] task, ranked first. T01 held off as too early: passed over, and T02 still waits on it
    let log = clone.join(".git/l7r-lane/lane.jsonl");
    let had = std::fs::read_to_string(&log).unwrap();
    put(
        &log,
        &format!("{had}{{\"utc\": \"2026-12-21T00:00:00Z\", \"event\": \"move\", \"move\": \"{}\", \"task\": \"462 T01\", \"why\": \"too early\", \"until\": \"2999-01-01T00:00:00Z\"}}\n", crate::builder_queue::policy::early::EARLY),
    );
    assert_eq!(now(&clone), ["461 T82", "462 T03", "462 T04", "462 T05"]);
}

// Would catch: the status line counting work outside the set, a held member or one behind it, only what a builder could take this
// minute, or a count kept from before the designated work changed.
// Asserts POOL_TREES_KEPT_BUSY.designated_only.
// Asserts STATUS_LINE_SAYS_EACH_ONCE.queued_leaves_out_held.
#[test]
fn the_queued_count_under_designated_work_is_its_members_that_wait_for_a_builder() {
    use super::designated::{designate, tasks, UTC};
    use crate::builder_queue::policy::{count, kept};
    use l7r_lane::pool_hold::{self, designated::change};
    let (_dir, clone) = world("designated-queued", "");
    let git = clone.join(".git");
    tasks(&clone, "470-dep", "- [ ] T1 first\n- [ ] T2 after T1\n- [ ] T3 held\n- [ ] T4 after T3\n- [ ] T5 [perf] unrelated\n- [x] T6 done\n");
    tasks(
        &clone,
        "480-other",
        "- [ ] T1 a last one\n- [ ] T2 unrelated\n",
    );
    let read = || l7r_lane::lane_wake::Reading::new(git.clone());
    let all = count::queued(&clone, &read());
    let why = ("the GM's go", UTC);
    pool_hold::set_until(&git, &["470 T3".to_owned()], why, None).unwrap();
    designate(&clone, &["470 T2", "470 T4", "470 T6"], &["480 T1"]);
    assert_eq!(queued(&clone, &read()), ["470 T1", "470 T2", "480 T1"]);
    assert!(all > 3, "{all}");
    assert_eq!(count::queued(&clone, &read()), 3);
    // a ranking offers two of them now and writes no count of its own
    let file = git.join(count::FILE);
    std::fs::remove_file(&file).unwrap();
    let _ = kept::ranked(&clone, &read());
    assert!(!file.exists());
    assert_eq!(count::queued(&clone, &read()), 3);
    // changed: counted again at once
    change(&git, |d| {
        let d = d.as_mut().unwrap();
        d.last.clear();
        d.changed = "2026-12-27T16:00:00Z".to_owned();
    })
    .unwrap();
    assert_eq!(count::queued(&clone, &read()), 2);
}
