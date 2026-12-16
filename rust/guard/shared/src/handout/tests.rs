// The handout's one decision (470 T157): the memory's line, share and yield, the count, the base, each as `make builder-tree` and
// the pool-idle Stop read it.

use std::path::Path;

use super::*;
use crate::base_refused::{record, DEVELOP, MAIN};
use crate::tempdir::TempDir;

const G: u64 = 1 << 30;

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn at(used: u64) -> Use {
    Use {
        used,
        max: 10 * G,
        from: "shared",
    }
}

fn pick(tasks: &[&str], repair: bool) -> Pick {
    Pick {
        key: "451".to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        measurement: false,
        repair,
    }
}

// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn the_memory_clears_yields_shares_and_refuses_as_the_handout_does() {
    let line = 7 * G;
    // more than a compile under the line: the owed list is never asked
    assert_eq!(memory(4 * G, line, false, || unreachable!()), Memory::Clear);
    assert_eq!(memory(5 * G, line, false, || false), Memory::Clear);
    assert_eq!(
        memory(5 * G, line, false, || true),
        Memory::Refused(Past::Yield)
    );
    assert_eq!(
        memory(8 * G, line, false, || false),
        Memory::Refused(Past::Line)
    );
    // a measurement on its share: warm handed out, cold refused past the line or yielding under it
    assert_eq!(memory(5 * G, line, true, || false), Memory::Share(None));
    assert_eq!(
        memory(5 * G, line, true, || true),
        Memory::Share(Some(Past::Yield))
    );
    assert_eq!(
        memory(line + G / 2, line, true, || false),
        Memory::Share(Some(Past::Line))
    );
    assert_eq!(
        memory(9 * G, line, true, || false),
        Memory::Refused(Past::Line)
    );
    assert_eq!(share_to(line), 8 * G);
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
    let line = Refusal::Line {
        at: at(8 * G),
        line: 7 * G,
        measurement: true,
    };
    assert!(line.said().contains(
        "8.00 of 10.00 GiB, past the line of 7.00 GiB and a measurement's share past it"
    ));
    let ordinary = Refusal::Line {
        at: at(8 * G),
        line: 7 * G,
        measurement: false,
    };
    assert!(ordinary.said().ends_with("7.00 GiB (470 T25, T38)"));
    let owed = Refusal::Yield {
        at: at(5 * G),
        line: 7 * G,
        owed: vec!["main r266 (repair r266)".to_owned()],
    };
    assert!(owed
        .said()
        .contains("the lane's owed repair main r266 (repair r266) holds no tree yet"));
    let base = Refused {
        develop: "1".repeat(40),
        main: "2".repeat(40),
        said: "stops in a.rs".to_owned(),
    };
    assert_eq!(Refusal::Base(base.clone()).said(), base.line());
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
fn the_decision_asks_the_memory_then_the_count_then_the_base() {
    let dir = TempDir::new("handout-refusal");
    let clone = dir.join("c");
    let common = clone.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let mut pool = Pool {
        common: &common,
        clone: &clone,
        held: &[],
        counted: 0,
        builders: 2,
        memory: Some((at(8 * G), 7 * G)),
        read: None,
    };
    let plain = pick(&["T3"], false);
    assert!(matches!(refusal(&pool, &plain), Some(Refusal::Line { .. })));
    pool.memory = None;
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
    // within a compile of the line, an owed repair waiting: the ordinary pick yields, the repair's own does not, and it passes the count
    owe(&common);
    pool.memory = Some((at(5 * G), 7 * G));
    pool.counted = 0;
    assert!(
        matches!(refusal(&pool, &plain), Some(Refusal::Yield { owed, .. }) if owed == ["451 T9 (repair r9)"])
    );
    pool.counted = 2;
    assert_eq!(refusal(&pool, &pick(&["T9"], true)), None);
    // the base: refused at develop's start, a repair starts at its own ref
    pool.counted = 0;
    pool.memory = None;
    put(&common.join(DEVELOP), &format!("{}\n", "1".repeat(40)));
    put(&common.join(MAIN), &format!("{}\n", "2".repeat(40)));
    record(&common, &"1".repeat(40), &"2".repeat(40), "stops in a.rs\n").unwrap();
    assert!(matches!(refusal(&pool, &plain), Some(Refusal::Base(_))));
    assert_eq!(refusal(&pool, &pick(&["T9"], true)), None);
    // GUARD_EDIT_OK: feature 477 T134 - the take's standing refusal for the clone's own commits, asked first, a repair refused too
    crate::clone_refused::record(&common, "builder-tree: refused - file them\n").unwrap();
    let clone = refusal(&pool, &pick(&["T9"], true)).unwrap();
    assert!(matches!(clone, Refusal::Clone(_)));
    assert_eq!(clone.said(), "make builder-tree refuses every take until staging or origin/main moves: refused - file them (477 T133)");
    assert!(matches!(refusal(&pool, &plain), Some(Refusal::Clone(_))));
}

// GUARD_EDIT_OK: feature 477 T230 - an arbiter tooling fix's handout yields to no owed repair, its own test
// RED FIRST (477 T230; 477 T229 on 2026-12-08): the brief of a task whose line names a round-arbiter trigger with its tooling fix
// open was refused "the lane's owed repair 484 T37 (r394); 477 T199 (r399); 477 T211 (r401) holds no tree yet", the very repairs
// that fix answers - the session mooted all twelve to break the deadlock. It yields to none; a line naming a trigger whose fix is
// settled, or none, still yields; the line itself still refuses it.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn an_arbiter_tooling_fix_s_handout_yields_to_no_owed_repair() {
    let dir = TempDir::new("handout-arbiter-fix");
    let clone = dir.join("c");
    let common = clone.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    owe(&common);
    put(
        &clone.join("specs/451-x/tasks.md"),
        "# Tasks\n\n- [ ] T5 [ask:lane-x-stuck] read the archive parts too\n- [ ] T6 the ruling on ask:lane-y-done, settled\n- [ ] T7 an ordinary task\n",
    );
    put(
        &clone.join("specs/477-lane/arbiter.jsonl"),
        "{\"trigger\": \"ask:lane-x-stuck\", \"fix\": \"open\", \"tooling_fix\": \"a.rs: read all\"}\n{\"trigger\": \"ask:lane-y-done\", \"fix\": \"open\", \"tooling_fix\": \"b.rs\"}\n{\"status\": \"done\", \"fix_of\": \"ask:lane-y-done\"}\n",
    );
    let reading = crate::lane_wake::Reading::new(common.clone());
    let mut pool = Pool {
        common: &common,
        clone: &clone,
        held: &[],
        counted: 0,
        builders: 2,
        memory: Some((at(5 * G), 7 * G)),
        // 477 T249: the owed repairs read over a caller's reading, as the pool-idle Stop gives its own
        read: Some(&reading),
    };
    assert_eq!(refusal(&pool, &pick(&["T5"], false)), None);
    assert_eq!(
        arbiter_fix(&clone, "451", &["T5".to_owned()]).as_deref(),
        Some("ask:lane-x-stuck")
    );
    for plain in ["T6", "T7", "T8"] {
        assert!(matches!(
            refusal(&pool, &pick(&[plain], false)),
            Some(Refusal::Yield { .. })
        ));
    }
    pool.memory = Some((at(8 * G), 7 * G));
    assert!(matches!(
        refusal(&pool, &pick(&["T5"], false)),
        Some(Refusal::Line { .. })
    ));
    assert_eq!(arbiter_fix(&clone, "999", &["T5".to_owned()]), None);
}

// GUARD_EDIT_OK: feature 477 T236 - an ask naming no feature is found in whichever feature's file filed it, its own test
// RED FIRST (477 T236, the tier review of lane-334's f407): an ask naming no feature number that is not `ask:lane-`
// (`ask:handouts-blocked-stray-test-commits`, filed in 484's `arbiter.jsonl`) was found by `arbiter::asked_feature` alone, which
// has no directory for it, so its fix's brief still yielded to the repairs it answers. It is read in every feature's file; one
// settled there, or filed nowhere, still passes nothing.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn an_arbiter_tooling_fix_naming_no_feature_is_found_in_the_file_that_filed_it() {
    let dir = TempDir::new("handout-arbiter-fix-unnumbered");
    let clone = dir.join("c");
    put(
        &clone.join("specs/451-x/tasks.md"),
        "# Tasks\n\n- [ ] T5 [ask:handouts-blocked-stray] drop the stray commits\n- [ ] T6 the ruling on ask:handouts-blocked-done\n- [ ] T7 the ruling on ask:handouts-filed-nowhere\n",
    );
    put(
        &clone.join("specs/484-docs/arbiter.jsonl"),
        "{\"trigger\": \"ask:handouts-blocked-stray\", \"fix\": \"open\", \"tooling_fix\": \"settled.rs\"}\n",
    );
    put(
        &clone.join("specs/482-cov/arbiter.jsonl"),
        "{\"trigger\": \"ask:handouts-blocked-done\", \"fix\": \"open\", \"tooling_fix\": \"b.rs\"}\n{\"status\": \"done\", \"fix_of\": \"ask:handouts-blocked-done\"}\n",
    );
    assert_eq!(
        arbiter_fix(&clone, "451", &["T5".to_owned()]).as_deref(),
        Some("ask:handouts-blocked-stray")
    );
    for plain in ["T6", "T7"] {
        assert_eq!(arbiter_fix(&clone, "451", &[plain.to_owned()]), None);
    }
}

// GUARD_EDIT_OK: feature 470 T164 - the walk's shared wording, SCHED_OK form, reading and cgroup: their own tests
// 470 T164: a refusal said beside the lower pick named in its place - the base as that pick's start at `develop`, the rest in the
// handout's words less their task reference - and the pick's brief carrying the `SCHED_OK` its departure test asks.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn a_passed_pick_s_refusal_and_the_lower_pick_s_brief_are_said_as_the_walk_says_them() {
    let base = Refusal::Base(Refused {
        develop: "1".repeat(40),
        main: "2".repeat(40),
        said: "stops\n".to_owned(),
    });
    assert_eq!(base.passed(), "its handout starts at develop, and origin/main 2222222222 does not merge onto develop's tip 1111111111");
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

// 470 T164: the handout's reading under the git common directory - none unread, the sampler's fresh row with its line, the
// runners' reserve walked only from a compile under the line - and the cgroup a test never reads live.
// Asserts POOL_TREES_KEPT_BUSY.no_handout_passes.
#[test]
fn the_reading_is_the_sampler_s_row_with_its_handout_line() {
    let t = TempDir::new("handout-reading");
    let common = t.path().join(".git");
    let proc = t.path().join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    let none = Path::new("");
    assert_eq!(reading(&common, none, &proc, 0), None);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let row = |used: u64| {
        put(
            &common.join(memuse::SAMPLES),
            &format!(
                "{{\"shared\": {{\"used\": {used}, \"max\": {}}}}}\n",
                10 * G
            ),
        );
    };
    row(G);
    assert_eq!(
        reading(&common, none, &proc, now),
        Some((at(G), at(G).handout_line(0)))
    );
    row(6 * G);
    let (u, line) = reading(&common, none, &proc, now).unwrap();
    assert_eq!(
        (u, line),
        (
            at(6 * G),
            at(6 * G).handout_line(memuse::reserve(&proc, &common))
        )
    );
    assert_eq!(cgroup(true), std::path::PathBuf::new());
    assert_eq!(cgroup(false), std::path::PathBuf::from("/sys/fs/cgroup"));
}
