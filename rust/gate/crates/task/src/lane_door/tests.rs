// The lane's door: each lane step asked where the binary's `task_verb` asked it, in the same order.

use std::cell::RefCell;
use std::path::Path;

use l7r_gate_core::Reply;

use l7r_gate_task_base::testkit::{repo, root_of};

use super::{verb, LaneSteps};

// A lane that records what it was asked, its filing answering `filed` and its after-step adding ` after`.
#[derive(Default)]
struct Asked(RefCell<Vec<String>>);

impl LaneSteps for Asked {
    fn before_next(&self, _: &Path) {
        self.0.borrow_mut().push("before-next".to_owned());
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
    let dir = repo("lane-door");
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
    let dir = repo("lane-door-add");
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
