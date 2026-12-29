// A RANKING'S WORK GROWS WITH ITS TASKS, NOT WITH THEIR SQUARE. The standalone tasks are one feature of over 700 open boxes, and what one
// task asks of the feature, asked again for each, took a builder's start minutes on 2026-12-25.

use super::*;
use crate::builder_queue::readings::BOX_LINES_READ;

// Would catch: a feature's lines, its plan or the GM's questions read again for each of its tasks.
// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
// Asserts TASK_TICK_BRANCH.waits_read_develop.
#[test]
fn a_ranking_reads_each_open_line_a_few_times_however_many_tasks_stand() {
    let (_dir, clone) = world("reads-once", &format!("462 all{WORDS}\n"));
    answered(&clone);
    let many = 300;
    let boxes = (0..many).fold(String::new(), |out, i| {
        out + &format!("- [ ] T{} plain work\n", i + 1000)
    });
    let tasks = format!("{boxes}- [ ] T9 held\n- [ ] T8 lands before T9\n");
    karo_os::testkit::tasks::put(
        &clone.join("specs/open/features/462-efficiency-backlog"),
        &tasks,
    );
    BOX_LINES_READ.set(0);
    let r = ranked(&clone, "");
    let offered = names(&r.work);
    assert!(offered.contains(&"462 T8".to_owned()), "{offered:?}");
    assert!(offered.len() >= many, "{}", offered.len());
    let held = r.passed.iter().find(|p| p.name == "462 T9").unwrap();
    assert_eq!(held.why, "it waits on T8");
    let read = BOX_LINES_READ.get();
    assert!((many..=3 * many).contains(&read), "{read}");
}
