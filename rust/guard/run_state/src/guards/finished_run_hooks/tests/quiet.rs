// A Stop is held only for a run that ends in a verdict the session must report. A routine job, a `make task-add` detached on purpose
// or a launcher's `make builder-brief`, is let through in silence, its pass logged.

use std::cell::RefCell;
use std::path::Path;

use super::super::hold;
use super::super::runs::VERDICT_RUNS;
use super::{refused, world, World};

impl World {
    // A make detached to init, its output a plain log.
    fn detached(&self, pid: u32, words: &[&str]) {
        let log = self.root.join(format!("{pid}.log"));
        std::fs::write(&log, "").unwrap();
        self.add(pid, "make", 1, &self.clone, words, Some(&log));
    }

    // What a Stop writes to the guard's log, `<kind> <rule> <detail>` a line.
    fn logged(&self) -> Vec<String> {
        let fired = RefCell::new(Vec::new());
        hold(
            &self.clone,
            &self.ctx(),
            (Path::new(""), "t"),
            (&mut Vec::new(), &mut Vec::new()),
            &|kind, detail, rule| fired.borrow_mut().push(format!("{kind} {rule} {detail}")),
        );
        fired.into_inner()
    }
}

// Asserts LIVE_RUN_NOT_ABANDONED.unwatched_refused.
// Asserts LIVE_RUN_NOT_ABANDONED.pass_silent.
#[test]
fn a_detached_routine_job_lets_the_turn_close_and_its_pass_is_logged() {
    let w = world("quiet-job");
    w.detached(100, &["make", "-s", "task-add", "F=526"]);
    w.detached(101, &["make", "builder-brief", "T=T1"]);
    w.detached(102, &["make"]); // no target named
    let said = w.quiet_stop(None);
    assert!(said.contains("`make task-add` (pid 100) is still going; it ends in no verdict"));
    let log = |pid: u32| w.root.join(format!("{pid}.log")).display().to_string();
    assert_eq!(
        w.logged(),
        [
            format!("permitted no-verdict 100 task-add {}", log(100)),
            format!("permitted no-verdict 101 builder-brief {}", log(101)),
            format!("permitted no-verdict 102 make {}", log(102)),
        ]
    );
}

// A gate beside a routine job is refused alone, and the log's refusal names it alone.
// Asserts LIVE_RUN_NOT_ABANDONED.unwatched_refused.
#[test]
fn a_gate_beside_a_routine_job_is_refused_alone() {
    let w = world("quiet-beside");
    w.detached(100, &["make", "task-add"]);
    w.detached(101, &["make", "done"]);
    assert_eq!(w.logged(), ["blocked run-still-going 101 done"]);
    std::fs::remove_file(w.clone.join(".git/live-run.told")).unwrap();
    let said = refused(&w.run("Stop"));
    assert!(said.contains("pid 101 `make done`") && !said.contains("task-add"));
}

// Each target of the list is refused, one named after another target too.
// Asserts LIVE_RUN_NOT_ABANDONED.unwatched_refused.
#[test]
fn every_listed_target_is_refused_wherever_it_stands_in_the_command() {
    let w = world("quiet-listed");
    for (pid, target) in (100..).zip(VERDICT_RUNS) {
        w.detached(pid, &["make", target]);
    }
    w.detached(900, &["make", "format", "static"]);
    let blocked = w.logged().join("\n");
    for target in VERDICT_RUNS {
        assert!(
            blocked.contains(&format!(" {target}")),
            "{target}: {blocked}"
        );
    }
    assert!(blocked.contains("900 format"), "{blocked}");
}
