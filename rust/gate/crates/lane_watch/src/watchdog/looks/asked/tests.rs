use std::cell::{Cell, RefCell};

use karo_os::tempdir::TempDir;

use super::*;
use karo_gate_process_checks::checks::process_idents::looks::kept::{DAY, HAND, IDLE};

// A pid past any the machine gives, so that no signal could reach a process.
const PID: u32 = 3_000_000_000;

// A `/proc` in which the agent is at work, or gone.
fn at_work(proc: &Path, works: bool) {
    let at = proc.join(PID.to_string());
    let _ = std::fs::remove_dir_all(&at);
    if works {
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join("stat"), format!("{PID} (claude) S 1")).unwrap();
        let env = format!("{}={AGENT}\0", karo_lane_facts::agent::ENV);
        std::fs::write(at.join("environ"), env).unwrap();
    }
}

// Would catch the figures left to a person given to an agent that judges, a landed change's process rule judged on the dearest model, or its end missed for the other's name.
// Asserts DECISION_REMEASURED_AT_TRIGGER.process_change_looked_at, PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_judged_at_first_look.
#[test]
fn the_figures_are_read_by_the_agent_that_measures() {
    let dir = TempDir::new("looks-reader");
    let (common, proc) = (dir.path(), dir.path().join("proc"));
    let started = RefCell::new(Vec::new());
    let start = |agent: &str, _: &str| {
        started.borrow_mut().push(agent.to_owned());
        Ok(Sent {
            pid: PID,
            log: "out".into(),
        })
    };
    let asked = json!({"state": ASKED, "t": 0.0, "prompt": "how many?"});
    for name in ALL {
        kept::write(common, name, &asked).unwrap();
    }
    step(common, &proc, 1.0, &start);
    assert_eq!(*started.borrow(), [RULE_CHECK, AGENT, AGENT, READER]);
    let at = proc.join(PID.to_string());
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("stat"), format!("{PID} (claude) S 1")).unwrap();
    let env = format!("{}={READER}\0", karo_lane_facts::agent::ENV);
    std::fs::write(at.join("environ"), env).unwrap();
    step(common, &proc, 2.0, &start);
    assert_eq!(kept::read(common, READ)["state"], RUNNING);
    assert_eq!(kept::read(common, DAY)["state"], ENDED);
}

// Would catch a second agent started on one asking, an end nobody notes, one left at work for ever, and one that never starts waited for
// without end.
// Asserts DECISION_REMEASURED_AT_TRIGGER.unmeasured_asked_daily, PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_judged_at_first_look.
#[test]
fn an_asking_is_started_once_and_its_end_is_noted() {
    let dir = TempDir::new("looks-asked");
    let (common, proc) = (dir.path(), dir.path().join("proc"));
    let (prompts, room) = (RefCell::new(Vec::new()), Cell::new(false));
    let start = |_: &str, prompt: &str| {
        if !room.get() {
            return Err("no room".to_owned());
        }
        prompts.borrow_mut().push(prompt.to_owned());
        at_work(&proc, true);
        Ok(Sent {
            pid: PID,
            log: "out".into(),
        })
    };
    let at = |now: f64| {
        step(common, &proc, now, &start);
        kept::read(common, DAY)
    };
    assert_eq!(at(0.0), Value::Null);
    let asked = json!({"state": ASKED, "t": 0.0, "prompt": "what?", "log": "old"});
    kept::write(common, DAY, &asked).unwrap();
    kept::write(common, HAND, &json!({"state": IDLE})).unwrap();
    // with no room it waits, and only so long
    assert_eq!(at(WAIT_S), asked);
    let never = at(WAIT_S + 1.0);
    assert_eq!(
        (&never["state"], &never["why"], &never["log"]),
        (&json!(ENDED), &json!("no room"), &json!(""))
    );
    kept::write(common, DAY, &asked).unwrap();
    room.set(true);
    let runs = at(10.0);
    assert_eq!(
        (&runs["state"], &runs["log"], &runs["began"]),
        (&json!(RUNNING), &json!("out"), &json!(10.0))
    );
    assert_eq!(at(10.0 + BOUND_S), runs);
    assert_eq!(*prompts.borrow(), ["what?"]);
    let over = at(11.0 + BOUND_S);
    assert_eq!(over["state"], ENDED);
    assert!(over["why"].as_str().unwrap().contains("past its bound"));
    // one that ends by itself is noted with nothing to say
    kept::write(common, DAY, &runs).unwrap();
    at_work(&proc, false);
    let ended = at(20.0);
    assert_eq!(
        (&ended["state"], &ended["why"], &ended["prompt"]),
        (&json!(ENDED), &json!(""), &json!("what?"))
    );
    assert_eq!(at(30.0), ended);
    assert_eq!(kept::read(common, HAND), json!({"state": IDLE}));
}
