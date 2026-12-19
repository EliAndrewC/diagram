// The handout's one decision (470 T157): the clone's own commits and the count, as `make builder-tree` and the pool-idle
// Stop read them - no memory line since 477 T631, no base since 494 T83.

use std::path::Path;

use super::*;
use l7r_base::tempdir::TempDir;

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn pick(tasks: &[&str], repair: bool) -> Pick {
    Pick {
        key: "451".to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        repair,
    }
}

// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn the_count_refuses_all_but_an_owed_repair_s_own() {
    assert!(!counted(1, 2, || unreachable!()));
    assert!(counted(2, 2, || false));
    assert!(!counted(3, 2, || true));
}

// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn each_refusal_is_said_in_the_handout_s_words() {
    let count = Refusal::Count {
        held: 2,
        builders: 2,
    };
    assert!(count.said().contains("2 builders' trees are held"));
}

// The lane's repair r9 of 451 T9 ejected and open under `common`, holding no tree: the session's to brief.
fn owe(common: &Path) {
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        "{\"utc\": \"2026-12-06T01:20:00Z\", \"repair\": \"r9\", \"feature\": \"451-x\", \"tasks\": [\"T9\"], \"kind\": \"fix\", \"ejected\": [\"0123456789abcdef0123456789abcdef01234569\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [\"rust/gate lint\"], \"attempt\": \"/c/.git/l7r-lane/attempts/lane-1-1.log\"}\n",
    );
    put(
        &common.join("l7r-lane/lane.jsonl"),
        "{\"utc\": \"2026-12-06T01:20:00Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"0123456789abcdef0123456789abcdef01234569\", \"repair\": \"r9\", \"why\": \"red\"}\n",
    );
}

// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn the_decision_asks_the_clone_then_the_count_and_never_the_memory_or_main() {
    let dir = TempDir::new("handout-refusal");
    let clone = dir.join("c");
    let common = clone.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let mut pool = Pool {
        common: &common,
        held: &[],
        counted: 0,
        builders: 2,
        read: None,
        lights: &Lights::new(&clone, &common),
    };
    let plain = pick(&["T3"], false);
    assert_eq!(refusal(&pool, &plain), None);
    // the count
    pool.counted = 2;
    assert_eq!(
        refusal(&pool, &plain),
        Some(Refusal::Count {
            held: 2,
            builders: 2
        })
    );
    // an owed repair waiting: the ordinary pick yields to it nowhere (477 T631: 470 T28's yield was the memory line's), and the
    // repair's own passes the count
    owe(&common);
    pool.counted = 0;
    assert_eq!(refusal(&pool, &plain), None);
    pool.counted = 2;
    assert_eq!(refusal(&pool, &pick(&["T9"], true)), None);
    // 494 T83: main's and develop's tips, whatever they are, refuse nothing - a record an older handout left is read by none
    pool.counted = 0;
    let (d, m) = ("1".repeat(40), "2".repeat(40));
    put(&common.join("refs/heads/develop"), &format!("{d}\n"));
    put(
        &common.join(l7r_lane::clone_refused::MAIN),
        &format!("{m}\n"),
    );
    put(
        &common.join("pool-base-refused.json"),
        &format!("{{\"develop\": \"{d}\", \"main\": \"{m}\", \"said\": \"stops\"}}"),
    );
    assert_eq!(refusal(&pool, &plain), None);
    // GUARD_EDIT_OK: feature 477 T134 - the take's standing refusal for the clone's own commits, asked first, a repair refused too
    l7r_lane::clone_refused::record(&common, "builder-tree: refused - file them\n").unwrap();
    let clone = refusal(&pool, &pick(&["T9"], true)).unwrap();
    assert!(matches!(clone, Refusal::Clone(_)));
    assert_eq!(clone.said(), "make builder-tree refuses every take until staging or origin/main moves: refused - file them (477 T133)");
    assert!(matches!(refusal(&pool, &plain), Some(Refusal::Clone(_))));
}

// GUARD_EDIT_OK: feature 470 T164 - the walk's shared wording and SCHED_OK form: their own tests
// 470 T164: a refusal said beside the lower pick named in its place, in the handout's words less their task reference, and the pick's brief carrying the `SCHED_OK` its departure test asks.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn a_passed_pick_s_refusal_and_the_lower_pick_s_brief_are_said_as_the_walk_says_them() {
    let count = Refusal::Count {
        held: 3,
        builders: 3,
    };
    assert_eq!(count.passed(), "builder-tree refuses every tree: 3 builders' trees are held, at or past the builder count of 3");
    assert_eq!(
        sched_ok(
            "make builder-brief T=T4 F=451 KIND=fix",
            &["451 T3", "451 T2"]
        ),
        "make builder-brief T=T4 F=451 KIND=fix SCHED_OK=\"451 T3, 451 T2 refused by the handout\""
    );
    assert_eq!(
        sched_ok("make builder-brief T=T4", &[]),
        "make builder-brief T=T4"
    );
    assert_eq!(
        sched_ok("make queue-add T=T4", &["451 T3"]),
        "make queue-add T=T4"
    );
}

// 477 T249: over the caller's reading of the lane, the owed repair's own pick passes the count as it does read afresh.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn the_owed_repairs_are_read_over_the_caller_s_reading_where_it_gave_one() {
    let dir = TempDir::new("handout-refusal-read");
    let clone = dir.join("c");
    let common = clone.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    owe(&common);
    let read = l7r_lane::lane_wake::Reading::new(common.clone());
    let pool = Pool {
        common: &common,
        held: &[],
        counted: 2,
        builders: 2,
        read: Some(&read),
        lights: &Lights::new(&clone, &common),
    };
    assert_eq!(refusal(&pool, &pick(&["T9"], true)), None);
    assert_eq!(
        refusal(&pool, &pick(&["T3"], false)),
        Some(Refusal::Count {
            held: 2,
            builders: 2
        })
    );
}

// GUARD_EDIT_OK: feature 477 T643 - the task building its feature's open tooling fix passes the count
// 477 T643: at the count, the task whose line cites its feature's open round-arbiter tooling fix builds it and passes, as an owed
// repair's own does; any other task of the feature is refused. WHY: on 2026-12-16 477 T625, the fix for
// ask:lane-551-dead-attempt, got no tree at the stepped count of 2, the trees held by 477 builders that fix refused.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn the_task_that_builds_its_feature_s_open_tooling_fix_passes_the_count() {
    let dir = TempDir::new("handout-fix-task");
    let clone = dir.join("c");
    let common = clone.join(".git");
    let git = |args: &[&str]| {
        let ran = l7r_base::spawn::output(
            std::process::Command::new("git")
                .arg("-C")
                .arg(&clone)
                .args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(args),
        )
        .unwrap();
        assert!(ran.status.success(), "{args:?}");
    };
    std::fs::create_dir_all(&clone).unwrap();
    git(&["init", "-q"]);
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 plain work\n- [ ] T5 the round arbiter's fix (ask:x-stuck).\n",
    );
    put(
        &clone.join("specs/451-x/arbiter.jsonl"),
        "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"end the attempt\"}\n",
    );
    git(&["add", "-A"]);
    git(&["commit", "-qm", "ruled"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let pool = Pool {
        common: &common,
        held: &[],
        counted: 2,
        builders: 2,
        read: None,
        lights: &Lights::new(&clone, &common),
    };
    assert_eq!(refusal(&pool, &pick(&["T5"], false)), None);
    assert!(matches!(
        refusal(&pool, &pick(&["T3"], false)),
        Some(Refusal::Count { .. })
    ));
    // settled on origin/main: the count holds T5 as any
    put(
        &clone.join("specs/451-x/arbiter.jsonl"),
        "{\"trigger\": \"ask:x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"end the attempt\"}\n{\"fix_of\": \"ask:x-stuck\", \"status\": \"done\"}\n",
    );
    git(&["commit", "-qam", "done"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    assert!(matches!(
        refusal(&pool, &pick(&["T5"], false)),
        Some(Refusal::Count { .. })
    ));
}

// GUARD_EDIT_OK: feature 497 T07 - adding an operation, the light pick's own count: its own test
// 497 T07: a light pick is asked against the light trees alone - served at a full Rust count, refused at the light one - and a
// repair of a light task is light as its task is, passing the light count where the lane owes it, as it passes the Rust one.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn a_light_pick_meets_the_light_count_alone() {
    l7r_base::env::set("L7R_BUILDERS_LIGHT", "1");
    let dir = TempDir::new("handout-light");
    let clone = dir.join("c");
    let common = clone.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 [kind: docs/tooling] a guide\n- [ ] T4 [kind: local/tooling] code\n- [ ] T9 [kind: docs/tooling] a guide sent back\n",
    );
    let held = [Tree {
        tree: clone.join(".worktrees/light1"),
        feature: "451".to_owned(),
        tasks: vec!["T8".to_owned()],
        since: String::new(),
    }];
    let lights = Lights::new(&clone, &common);
    let mut pool = Pool {
        common: &common,
        held: &[],
        counted: 2,
        builders: 2,
        read: None,
        lights: &lights,
    };
    let light = pick(&["T3"], false);
    assert_eq!(refusal(&pool, &light), None);
    assert!(matches!(
        refusal(&pool, &pick(&["T4"], false)),
        Some(Refusal::Count { .. })
    ));
    pool.held = &held;
    let full = refusal(&pool, &light).unwrap();
    assert_eq!(full, Refusal::Light { held: 1, lights: 1 });
    assert!(full.said().contains("at or past their count of 1"));
    pool.counted = 0;
    assert_eq!(refusal(&pool, &pick(&["T4"], false)), None);
    let repair = pick(&["T9"], true);
    assert_eq!(refusal(&pool, &repair), Some(full));
    owe(&common);
    assert_eq!(refusal(&pool, &repair), None);
}
