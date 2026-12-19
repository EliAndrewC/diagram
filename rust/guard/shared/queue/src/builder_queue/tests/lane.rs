// 468 T94: a `waits=lane:<batch|repair>` holds its entry while the lane's log reads that batch (a repair's, its own) not landed, and
// ends on its own when it lands. Found 2026-12-03: 468 T87's real hold was "a clean lane batch after r164", which no word checked.

use super::*;

fn board_of(clone: &Path) -> Board {
    let trees = l7r_base::builder_pool::read(&clone.join(".git"));
    board(
        clone,
        &clone.join(".git"),
        &clone.join("specs/451-x"),
        &trees,
    )
    .unwrap()
}

fn lane(clone: &Path, text: &str) {
    put(
        &l7r_lane::lane_log::write::path(&clone.join(".git")),
        &text.replace('\'', "\""),
    );
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_lane_wait_names_a_batch_or_a_repair() {
    let q = parse("T3 fix files=a waits=lane:r164,T1\nT4 fix files=b waits=lane:lane-9,lane:r2\n")
        .unwrap();
    assert_eq!(q[0].text(), "T3 fix crates=- files=a waits=T1,lane:r164");
    assert_eq!(q[0].lane, ["r164"]);
    assert_eq!(
        q[1].text(),
        "T4 fix crates=- files=b waits=lane:lane-9,lane:r2"
    );
    for bad in ["lane:", "lane:a/b", "lane:a.b", "lane"] {
        let why = parse(&format!("T3 fix files=a waits={bad}\n")).unwrap_err();
        assert!(why.contains("is no field of an entry"), "{bad}: {why}");
    }
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_lane_wait_on_a_batch_holds_until_the_batch_lands() {
    let (_d, clone) = world("lane-batch", "T3 fix files=a waits=lane:lane-9\n", POOL);
    // no such batch: it holds nothing, flagged
    let b = board_of(&clone);
    assert_eq!(b.states[0], State::Ready);
    let flag = flagged(&b, 0, &BTreeSet::new(), "  ");
    let want = "  FLAG: T3 waits=lane:lane-9 but the lane's log names no such batch or repair, so it is READY.";
    assert!(flag.starts_with(want), "{flag}");
    let Verdict::Idle(i) = idle(&clone, 3) else {
        panic!("idle")
    };
    assert!(
        i.flag
            .starts_with("  make builder-brief T=T3 F=451 KIND=fix"),
        "{}",
        i.flag
    );
    // the batch open: held, named with its state
    let open = "{'event':'batch','batch':'lane-9','changes':['abc1234']}\n";
    lane(&clone, open);
    let b = board_of(&clone);
    assert_eq!(
        b.states[0],
        State::Waiting("the lane (batch lane-9 carrying)".to_owned())
    );
    assert_eq!(flagged(&b, 0, &BTreeSet::new(), "  "), "");
    assert_eq!(idle(&clone, 3), Verdict::Quiet);
    // stopped is not landed: still held
    lane(
        &clone,
        &format!("{open}{{'event':'stop','batch':'lane-9'}}\n"),
    );
    assert_eq!(
        board_of(&clone).states[0],
        State::Waiting("the lane (batch lane-9 stopped)".to_owned())
    );
    // landed: released, on its own
    lane(
        &clone,
        &format!("{open}{{'event':'landed','batch':'lane-9'}}\n"),
    );
    let b = board_of(&clone);
    assert_eq!(b.states[0], State::Ready);
    assert_eq!(flagged(&b, 0, &BTreeSet::new(), "  "), "");
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_lane_wait_on_a_repair_holds_until_its_batch_lands() {
    let (_d, clone) = world("lane-repair", "T3 fix files=a waits=lane:r4\n", POOL);
    put(
        &l7r_lane::lane_log::write::repairs_path(&clone.join(".git")),
        "{\"repair\":\"r3\",\"batch\":\"lane-8\"}\n{\"repair\":\"r4\",\"batch\":\"lane-9\"}\n",
    );
    // its batch not in the lane's log: flagged, not held
    assert_eq!(board_of(&clone).states[0], State::Ready);
    let open = "{'event':'batch','batch':'lane-9','changes':['abc1234']}\n{'event':'fixup','batch':'lane-9','repair':'r4'}\n";
    lane(&clone, open);
    assert_eq!(
        board_of(&clone).states[0],
        State::Waiting("the lane (repair r4's batch lane-9 awaiting its fix-up)".to_owned())
    );
    lane(
        &clone,
        &format!("{open}{{'event':'landed','batch':'lane-9'}}\n"),
    );
    assert_eq!(board_of(&clone).states[0], State::Ready);
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_ranking_s_lane_waits_take_the_stop_s_batches_formed_once() {
    // 477 T265: each lane wait formed the lane's batches again, beside the pool-idle Stop's reading that formed them already (37M a
    // time of a 1.76G-instruction Stop, callgrind 2026-12-09)
    let (_d, clone) = world(
        "lane-once",
        "T3 fix files=a waits=lane:lane-9\nT4 fix files=b waits=lane:r4\n",
        POOL,
    );
    put(
        &l7r_lane::lane_log::write::repairs_path(&clone.join(".git")),
        "{\"repair\":\"r4\",\"batch\":\"lane-9\"}\n",
    );
    lane(
        &clone,
        "{'event':'batch','batch':'lane-9','changes':['abc1234']}\n",
    );
    let r = l7r_lane::lane_wake::Reading::new(clone.join(".git"));
    l7r_lane::lane_log::FORMED.set(0);
    assert_eq!(r.batches().len(), 1);
    let trees = l7r_base::builder_pool::read(&clone.join(".git"));
    let reads = facts::Reads::over(&clone, &r);
    let b = board_in(&clone, &clone.join("specs/451-x"), &trees, &reads).unwrap();
    assert_eq!(l7r_lane::lane_log::FORMED.get(), 1);
    // the answers are the ones made before: both held on the batch, carrying
    assert_eq!(
        b.states[..2],
        [
            State::Waiting("the lane (batch lane-9 carrying)".to_owned()),
            State::Waiting("the lane (repair r4's batch lane-9 carrying)".to_owned()),
        ]
    );
}

// Asserts POOL_TREES_KEPT_BUSY.decision_clears.
#[test]
fn a_lane_wait_the_facts_never_read_is_named_by_its_id() {
    let q = parse("T3 fix files=a waits=lane:lane-9\n").unwrap();
    assert_eq!(
        crate::builder_queue::lane::waits(&q[0], &Facts::default()),
        ["the lane (lane-9)"]
    );
}
