// SEVERAL STARTS OF ONE SWEEP UNDER WAY AT ONCE. A start is a pick, its brief, which takes a tree and makes the builder's block, and the
// builder's launch. Made one after another, each waited for all of the one before: 226 pairs of launches in one sweep stood a median 79 s
// apart, and one slow brief held every free tree for five minutes (measured 2026-12-25, `builder-pool.log` and `lane.jsonl`).
//
// The picks stay one at a time, on the sweep's own thread, and the next is made only once the last one's brief holds its tree or has
// ended. So each pick is walked over a registry that shows every tree taken before it: the builders' count is not passed, and no task
// starts beside one whose crates it overlaps, though the open tasks are ranked once for the sweep (`policy::sweep`). What a brief does past its take, and the launch, go on beside the next pick, each on a
// thread of its own, at most [`STARTS`] at once.
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`

use std::path::Path;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

use serde_json::Value;

use super::{heads, held_back, next, room_for, Env, DISPATCHED};
use crate::log;

// GUESS knob (`LANE_RUN_STARTS`): how many starts of a sweep may be under way at once; at 1 they go one after another, each
// on the sweep's own thread.
// PROCESS: GUESS
pub const STARTS: f64 = 4.0;

// How often the registry is read for the tree of the last start, as its brief runs.
// PROCESS: NONE
const LOOK: Duration = Duration::from_millis(100);

// A pick of the run list given the names held back: its name and its brief command ([`super::pick`]'s).
pub type Picker<'a> = &'a dyn Fn(&[String]) -> Option<(String, String)>;

// A start's end: its task's name, and the lines it wrote or the panic it ended in.
type End = (String, std::thread::Result<Vec<Value>>);

// The starts under way, the lines of those ended, and whether a refusal ended the sweep's picks.
struct Under {
    names: Vec<String>,
    made: Vec<Value>,
    refused: bool,
}

impl Under {
    // How many are under way, as the knob counts them.
    fn count(&self) -> f64 {
        u32::try_from(self.names.len()).map_or(f64::MAX, f64::from)
    }

    // One start's end taken in. A panic goes on in the sweep, which says it (`beside`).
    fn settle(&mut self, (name, got): End) {
        self.names.retain(|n| *n != name);
        let got = got.unwrap_or_else(|p| std::panic::resume_unwind(p));
        self.refused |= got.last().is_none_or(|l| {
            let own = l["said"]
                .as_str()
                .is_some_and(l7r_lane_facts::builder_brief::of_its_task);
            l["move"] != DISPATCHED && !own
        });
        self.made.extend(got);
    }

    // Waits until the start of `name` holds its tree or has ended, taking in each end that comes meanwhile.
    fn until_held(&mut self, common: &Path, ends: &Receiver<End>, name: &str) {
        while self.names.iter().any(|n| n == name) && !holds(common, name) {
            if let Ok(end) = ends.recv_timeout(LOOK) {
                self.settle(end);
            }
        }
    }
}

// Whether a tree of the pool is held for the pick `name`: `<feature> <tasks>`, a lane repair's with ` (repair r<n>)` after it.
fn holds(common: &Path, name: &str) -> bool {
    let task = name.split(" (").next().unwrap_or(name);
    l7r_text::builder_pool::read(common)
        .iter()
        .any(|t| t.holder() == task)
}

// Briefs every free tree: [`next`] of `pick`'s pick (given the tasks [`held_back`] at `now` with `retry_s`, and those under way) while
// it dispatches and there is room in memory for it beside those under way, at most `most` times (the pool's trees). A refusal, or no
// pick, begins no more until the next sweep; those under way are waited for. A refusal of the task alone
// (`l7r_lane_facts::builder_brief::of_its_task`) takes one of the `most` and ends nothing: the next pick may start.
#[must_use]
pub fn dispatch_all(
    common: &Path,
    env: Env<'_>,
    (now, retry_s): (&str, f64),
    pick: Picker<'_>,
    most: usize,
) -> Vec<Value> {
    let Some(run) = l7r_lane::pool_hold::run::dispatching(common) else {
        return Vec::new();
    };
    let at = l7r_os::iso::parse(now).unwrap_or(0.0);
    let starts = crate::locks::knob(env, "LANE_RUN_STARTS", STARTS).unwrap_or(STARTS);
    let mut under = Under {
        names: Vec::new(),
        made: Vec::new(),
        refused: false,
    };
    // every place is filled from the one ranking the first pick makes
    let _one = l7r_queue::builder_queue::policy::sweep::Sweep::begin();
    std::thread::scope(|s| {
        let (ended, ends) = channel::<End>();
        for _ in 0..most {
            // a place among the starts under way
            while !under.names.is_empty() && under.count() >= starts {
                ends.iter().take(1).for_each(|end| under.settle(end));
            }
            if under.refused || !room_for(common, env, under.names.len() + 1) {
                break;
            }
            let mut back = held_back(&log::read(common), &run.utc, at, retry_s, &heads(common));
            back.extend(under.names.iter().cloned());
            let Some(picked) = pick(&back) else {
                break;
            };
            if starts <= 1.0 {
                under.settle((String::new(), Ok(next(common, env, now, Some(picked)))));
                continue;
            }
            let name = picked.0.clone();
            under.names.push(name.clone());
            let ended = ended.clone();
            s.spawn(move || {
                let name = picked.0.clone();
                let start = std::panic::AssertUnwindSafe(|| next(common, env, now, Some(picked)));
                let _ = ended.send((name, std::panic::catch_unwind(start)));
            });
            under.until_held(common, &ends, &name);
        }
        while !under.names.is_empty() {
            ends.iter().take(1).for_each(|end| under.settle(end));
        }
    });
    under.made
}

#[cfg(test)]
mod tests;
