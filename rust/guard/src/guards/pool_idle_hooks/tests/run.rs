// 477 T344, red first: under a run list (`make pool-run`) the Stop over a free tree offers only the list's work - a READY entry off
// the list is never named - and once every listed task is ticked or handed in the run's done line is named once, no Stop held.
// GUARD_EDIT_OK: feature 477 T344 - the run list's Stop cases

use serde_json::{json, Value};

use super::{judge, put, refusal, stop, world};
use crate::guards::pool_idle_hooks::GUARD;
use crate::protocol::{run, Event};
use crate::shared::pool_hold::run as pool_run;

fn listed(clone: &std::path::Path, tasks: &str) {
    let names = pool_run::parse(tasks).unwrap();
    pool_run::set(&clone.join(".git"), &names, ("a set", "t"), (false, 2, 10)).unwrap();
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_ready_entry_off_the_run_list_holds_no_stop_and_one_on_it_does() {
    let (_dir, clone) = world("run-off", "T3 fix crates=rust/guard files=-\n");
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [ ] T3 open\n- [ ] T4 open\n",
    );
    // T4 listed, no queue line: the block names it, never the READY entry T3 off the list
    listed(&clone, "451 T4");
    let block = refusal(&judge(&stop("done"), Some(&clone), 3)).unwrap();
    assert!(
        block.contains("451 T4 has no queue line") && !block.contains("T3"),
        "{block}"
    );
    listed(&clone, "451 T3");
    let said = judge(&stop("done"), Some(&clone), 3);
    assert!(
        refusal(&said).is_some_and(|b| b.contains("451 T3 is READY")),
        "{said:?}"
    );
}

// Asserts POOL_TREES_KEPT_BUSY.run_list.
#[test]
fn a_run_list_done_is_named_once_and_holds_nothing() {
    crate::shared::log::quiet();
    let (_dir, clone) = world("run-done", "T3 fix crates=rust/guard files=-\n");
    put(
        &clone.join("specs/451-x/tasks.md"),
        "- [x] T3 landed\n- [ ] T4 open\n",
    );
    listed(&clone, "451 T3");
    crate::shared::env::set("POOL_IDLE_ROOT", &clone);
    let ask = |input: Value| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input,
        };
        run(&mut event, &[GUARD]).stdout
    };
    let input =
        json!({"hook_event_name": "Stop", "session_id": "s-run", "last_assistant_message": "done"});
    let first = ask(input.clone());
    let second = ask(input);
    crate::shared::env::unset("POOL_IDLE_ROOT");
    assert!(!first.contains("\"decision\":\"block\""), "{first}");
    assert!(
        first.contains("pool-idle: the run list is done (451 T3): nothing else is handed out until make pool-run"),
        "{first}"
    );
    assert_eq!(second, "");
}
