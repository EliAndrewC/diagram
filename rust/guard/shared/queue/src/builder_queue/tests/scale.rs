// 470 T135: the pool-idle Stop's ranking reads the lane's log through its index, not once a hand-in.

use std::fmt::Write as _;

use super::*;
use l7r_base::names::POOL_LOG;

// 470 T135: a board's ejection reading asks the lane's log of each hand-in through one index by commit
// ([`l7r_lane::lane_log::Mentions`]), so the lines read grow with the lines that name a hand-in, not with hand-ins times the log. Found
// 2026-12-05 ~20:40Z: the pool-idle Stop's pick took 3.8-14.5 s on the coordinator's tree, two thirds of it here - every hand-in
// of a feature asked `ejected` and `ejected_task` over the whole lane log, some 1,000 hand-ins by 7,000 lines a board.
#[test]
fn a_board_reads_the_lane_log_once_through_its_index_not_once_a_hand_in() {
    let (_dir, clone) = world("scale", "T3 fix files=a\n", POOL);
    let common = clone.join(".git");
    let (hand_ins, filler) = (200_usize, 2_000_usize);
    let commit = |i: usize| format!("{i:07x}{}", "a".repeat(33));
    let pool = (0..hand_ins).fold(String::new(), |mut out, i| {
        let _ = writeln!(
            out,
            "{{\"event\":\"done\",\"detail\":\"451 T{}\",\"commit\":\"{}\",\"handed_in\":true}}",
            i + 10,
            commit(i)
        );
        out
    });
    put(&common.join(POOL_LOG), &pool);
    // one ejection, of the first hand-in, among batches naming other commits
    let mut lane = (0..filler).fold(String::new(), |mut out, i| {
        let _ = writeln!(
            out,
            "{{\"event\":\"batch\",\"batch\":\"b{i}\",\"changes\":[\"{}\"]}}",
            commit(hand_ins + i)
        );
        out
    });
    let _ = writeln!(
        lane,
        "{{\"event\":\"eject\",\"batch\":\"b0\",\"change\":\"{}\",\"repair\":\"r1\"}}",
        commit(0)
    );
    put(&common.join("l7r-lane/lane.jsonl"), &lane);
    let trees = l7r_base::builder_pool::read(&common);
    l7r_lane::lane_log::READ.set(0);
    let b = board(&clone, &common, &clone.join("specs/451-x"), &trees).unwrap();
    let read = l7r_lane::lane_log::READ.get();
    let want: std::collections::BTreeMap<String, String> =
        [("T10".to_owned(), "r1".to_owned())].into();
    assert_eq!(b.facts.ejected, want);
    // the old reading: 200 hand-ins, each over 2,001 lines twice - some 800,000; through the index, a few a hand-in
    assert!(
        read <= 4 * hand_ins,
        "{read} lane lines read, {hand_ins} hand-ins"
    );
}
