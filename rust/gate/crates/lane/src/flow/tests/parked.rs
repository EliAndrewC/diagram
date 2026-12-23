// A batch whose step fails stops the landings, never the dispatch: at `run-dispatch` `runner` the runner's loop parks the batch and lives
// on, so its run-list sweep beside it still briefs and starts the listed task on the free tree. Were the runner to end on the failure, its
// sweeps would end with it and no builder would start.

use std::cell::Cell;
use std::collections::BTreeSet;

use l7r_base::builder_pool;
use l7r_lane::tiers::{set, By, HAND_IN_BASE, RUN_DISPATCH};
use serde_json::{json, Value};

use super::World;
use crate::dispatch::builder::SHELL;
use crate::dispatch::run::{with_beside_as, DISPATCHED};
use crate::dispatch::PROGRAM;
use crate::log;
use crate::runner::parked::PARKED;
use crate::runner::{work, Run};

fn moved(w: &World, m: &str) -> Vec<Value> {
    log::read(&w.common)
        .iter()
        .filter(|l| l["move"] == m)
        .cloned()
        .collect()
}

#[test]
fn a_batch_whose_step_fails_is_parked_and_the_run_list_s_next_task_is_still_started() {
    let w = World::new("flow-parked");
    let by = By {
        why: "499 T39",
        who: "test",
        utc: "2026-12-21T00:00:00Z",
    };
    let clone = l7r_lane::tiers::clone_of(&w.common);
    set(&clone, RUN_DISPATCH, "runner", by).unwrap();
    // at `staged` promotion's runner starts the builders, and no batch of this one's holds it (`in_promotion.rs`)
    set(&clone, HAND_IN_BASE, "origin", by).unwrap();
    let names = [("900 T02".to_owned(), None)];
    l7r_lane::pool_hold::run::set(
        &w.common,
        &names,
        ("the run", "2026-12-21T00:00:00Z"),
        (false, 2, 10),
    )
    .unwrap();
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
        t.feature = String::new();
        t.tasks = Vec::new();
    }
    builder_pool::write(&w.common, &trees).unwrap();
    // the brief's stand-in prints the block for the free tree; the builder's sleeps
    let shell = w.root.join("shell");
    let block = format!(
        "BUILDER-BRIEF 900 T02 KIND=fix JOBS=1 TREE={}",
        w.tree.display()
    );
    l7r_gate_core::write_executable(&shell, &format!("#!/bin/sh\nprintf '{block}\\n'\n"));
    let claude = w.root.join("claude");
    l7r_gate_core::write_executable(&claude, "#!/bin/sh\nexec sleep 30\n");
    let env = |k: &str| match k {
        PROGRAM => Some(claude.to_string_lossy().into_owned()),
        SHELL => Some(shell.to_string_lossy().into_owned()),
        _ => None,
    };
    let clock = Cell::new(1000.0);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
    // each poll a real tenth of a second, the stop asked once the sweep has started the builder (or the bound passed)
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        std::thread::sleep(std::time::Duration::from_millis(100));
        if !moved(&w, DISPATCHED).is_empty() || std::time::Instant::now() > until {
            std::fs::write(crate::locks::stop_path(&w.common), "7").unwrap();
        }
    };
    let now = || clock.get();
    let hand_ins = BTreeSet::new;
    let mut resume = |_: &log::Batch, _: &[String]| Ok(());
    let steps = Cell::new(0);
    let mut step = || {
        steps.set(steps.get() + 1);
        log::append(
            &w.common,
            "t",
            "batch",
            &json!({"batch": "lane-628", "changes": ["aaaaaaa1"]}),
        )?;
        Err("lane: batch lane-628: make land's first pass refused at attempt 4".to_owned())
    };
    let unmoved = || None;
    let mut run = Run {
        common: &w.common,
        pid: 7,
        idle_s: 1.0,
        poll_s: 1.0,
        now: &now,
        sleep: &sleep,
        hand_ins: &hand_ins,
        resume: &mut resume,
        step: &mut step,
        built: "",
        moved: &unmoved,
    };
    let done = with_beside_as(&w.common, crate::supervised::Which::Lane, &env, 0.1, || {
        work(&mut run)
    });
    let started = moved(&w, DISPATCHED);
    for d in &started {
        if let Some(pid) = d["pid"].as_u64().and_then(|p| u32::try_from(p).ok()) {
            l7r_base::signal::send(
                l7r_base::signal::Target::Group(pid),
                l7r_base::signal::SIGKILL,
            );
        }
    }
    assert_eq!(done.unwrap(), "make lane-stop");
    assert_eq!(steps.get(), 1);
    assert_eq!(moved(&w, PARKED).len(), 1);
    assert_eq!(started.len(), 1, "{:?}", log::read(&w.common).to_vec());
    assert_eq!(started[0]["task"], "900 T02");
}
