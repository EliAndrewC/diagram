// The lane's door: each verb asks the lane the steps it owes, in order.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use karo_gate_core::Reply;
use karo_lane::lane_wake::Reading;
use karo_queue::builder_queue::memo;

use karo_gate_task_base::testkit::{held_repo, root_of};

use super::{verb, LaneSteps};

// A lane that records what it was asked, its filing answering `filed` and its after-step adding ` after`.
#[derive(Default)]
struct Asked(RefCell<Vec<String>>);

// A lane whose close reads the logs under `common` as the ranking does, keeping that reading, and answers `closed`.
struct Reads {
    common: PathBuf,
    closed: bool,
    made: RefCell<Option<Rc<Reading>>>,
}

impl LaneSteps for Reads {
    fn before_next(&self, _: &Path) -> bool {
        *self.made.borrow_mut() = Some(memo::reading(&self.common));
        self.closed
    }
    fn task_add(&self, _: &[String], _: &Path) -> Reply {
        unreachable!("builder-next files nothing")
    }
    fn after_verb(&self, _: &str, done: Reply, _: &Path) -> Reply {
        done
    }
}

// Whether the ranking after a close that answered `closed` read the logs through the close's own reading of them. That reading takes a log
// at its first ask, so one the ranking asked does not hold a line written after it.
fn shared(closed: bool) -> bool {
    let dir = held_repo("lane-door-reading");
    let root = root_of(&dir);
    let common = root.join(".git");
    let log = common.join("karo-lane/lane.jsonl");
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    std::fs::write(&log, "{\"event\":\"batch\"}\n").unwrap();
    let lane = Reads {
        common,
        closed,
        made: RefCell::default(),
    };
    let _ = verb("builder-next", &[], &root, &lane);
    std::fs::write(&log, "{\"event\":\"batch\"}\n{\"event\":\"batch\"}\n").unwrap();
    let made = lane.made.take().unwrap();
    made.lane().len() == 1
}

// Would catch: the logs parsed once for the close and again for the ranking, or a close's own line hidden from the ranking after it.
// PROCESS: NONE (speed alone)
#[test]
fn the_close_and_the_ranking_share_a_reading_unless_the_close_wrote() {
    assert_eq!((shared(false), shared(true)), (true, false));
}

impl LaneSteps for Asked {
    fn before_next(&self, _: &Path) -> bool {
        self.0.borrow_mut().push("before-next".to_owned());
        false
    }
    fn task_add(&self, args: &[String], _: &Path) -> Reply {
        self.0
            .borrow_mut()
            .push(format!("task-add {}", args.join(" ")));
        Reply {
            stdout: "filed".to_owned(),
            stderr: String::new(),
            code: 0,
        }
    }
    fn after_verb(&self, verb: &str, mut done: Reply, _: &Path) -> Reply {
        self.0
            .borrow_mut()
            .push(format!("after {verb} {}", done.code));
        done.stdout += " after";
        done
    }
}

#[test]
fn builder_next_asks_the_close_first_and_every_verb_the_after_step() {
    let dir = held_repo("lane-door");
    let root = root_of(&dir);
    let lane = Asked::default();
    let next = verb("builder-next", &[], &root, &lane);
    let plain = crate::cli("builder-next", &[], &root);
    assert_eq!(next.code, plain.code);
    assert_eq!(next.stdout, format!("{} after", plain.stdout));
    assert_eq!(
        *lane.0.borrow(),
        [
            "before-next".to_owned(),
            format!("after builder-next {}", plain.code)
        ]
    );
}

#[test]
fn task_add_is_the_lane_s_filing_and_another_verb_the_task_crate_s() {
    let dir = held_repo("lane-door-add");
    let root = root_of(&dir);
    let lane = Asked::default();
    let added = verb("task-add", &["F=499".to_owned()], &root, &lane);
    assert_eq!((added.stdout.as_str(), added.code), ("filed after", 0));
    let queue = verb("queue", &[], &root, &lane);
    assert_eq!(queue.code, crate::cli("queue", &[], &root).code);
    assert_eq!(
        lane.0.borrow()[..2],
        ["task-add F=499".to_owned(), "after task-add 0".to_owned()]
    );
    assert_eq!(lane.0.borrow().len(), 3, "queue asks no close");
}
