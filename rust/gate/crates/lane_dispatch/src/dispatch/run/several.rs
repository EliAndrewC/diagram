// SEVERAL STARTS OF ONE SWEEP UNDER WAY AT ONCE. A start is a pick, its brief, which takes a tree and makes the builder's block, and the
// builder's launch. Made one after another, each waited for all of the one before: 226 pairs of launches in one sweep stood a median 79 s
// apart, and one slow brief held every free tree for five minutes (measured 2026-12-25, `builder-pool.log` and `lane.jsonl`).
//
// The picks stay one at a time, on the sweep's own thread, and the next is made only once the last one's brief holds its tree or has
// ended. So each pick is walked over a registry that shows every tree taken before it: the builders' count is not passed, and no task
// starts beside one whose crates it overlaps, though the open tasks are ranked once for the sweep (`policy::sweep`). What a brief does past its take, and the launch, go on beside the next pick, each on a
// thread of its own. No number bounds how many are under way: room in memory is asked for all of them at each pick ([`room_for`]), and
// that stops a sweep first (S2222, `docs/process/POOL_TREES_KEPT_BUSY/measurements/2026-12-27/sweep-starts/results.md`).
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`

use std::path::Path;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

use serde_json::Value;

use super::{heads, held_back, next, room_for, Env, DISPATCHED};
use crate::log;

// How often the registry is read for the tree of the last start, as its brief runs.
// PROCESS: NONE
const LOOK: Duration = Duration::from_millis(100);

// A pick of the run list given the names held back: its name and its brief command ([`super::pick`]'s).
pub type Picker<'a> = &'a dyn Fn(&[String]) -> Option<(String, String)>;

// A start's end: its task's name, and the lines it wrote or the panic it ended in.
type End = (String, std::thread::Result<Vec<Value>>);

// What a sweep's starts came to: the lines written, and why it began no more ([`super::empty`] says it of the places left).
pub struct Filled {
    pub made: Vec<Value>,
    pub why: String,
}

// Why a sweep began no more where memory had no room for the next start, where nothing was picked, and where its starts were used up.
pub const NO_MEMORY: &str = "no room in memory for one more start";
pub const NO_PICK: &str = "no pick";
pub const USED_UP: &str = "the sweep made all its starts; the next goes on";

// The starts under way, the lines of those ended, and the refusal that ended the sweep's picks, if any.
struct Under {
    names: Vec<String>,
    made: Vec<Value>,
    refused: Option<String>,
}

impl Under {
    // One start's end taken in. A panic goes on in the sweep, which says it (`beside`).
    fn settle(&mut self, (name, got): End) {
        self.names.retain(|n| *n != name);
        let got = got.unwrap_or_else(|p| std::panic::resume_unwind(p));
        let said = |l: &Value| l["said"].as_str().unwrap_or_default().to_owned();
        let ends = got.last().is_none_or(|l| {
            l["move"] != DISPATCHED && !karo_lane_facts::builder_brief::of_its_task(&said(l))
        });
        if ends && self.refused.is_none() {
            let why = got.last().map(said).unwrap_or_default();
            self.refused = Some(format!("{name} started no builder: {why}"));
        }
        self.made.extend(got);
    }

    // Takes in the ends that have come, waiting for none: a start that has ended asks no more room beside the next one's.
    fn settle_ended(&mut self, ends: &Receiver<End>) {
        ends.try_iter().for_each(|end| self.settle(end));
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

// Whether a tree of the pool is held for the pick `name` ([`is_for`]).
fn holds(common: &Path, name: &str) -> bool {
    karo_text::builder_pool::read(common)
        .iter()
        .any(|t| is_for(t, name))
}

// Whether `t` is held for the pick `name`: `<feature> <tasks>`, a lane repair's with ` (repair r<n>)` after it.
pub(super) fn is_for(t: &karo_text::builder_pool::Tree, name: &str) -> bool {
    t.holder() == name.split(" (").next().unwrap_or(name)
}

// Briefs every free tree: [`next`] of `pick`'s pick (given the tasks [`held_back`] at `now` with `retry_s`, and those under way) while
// it dispatches and there is room in memory for it beside those under way, at most `most` times (the pool's trees). A refusal, or no
// pick, begins no more until the next sweep; those under way are waited for. A refusal of the task alone
// (`karo_lane_facts::builder_brief::of_its_task`) takes one of the `most` and ends nothing: the next pick may start.
#[must_use]
pub fn dispatch_all(
    common: &Path,
    env: Env<'_>,
    at: (&str, f64),
    pick: Picker<'_>,
    most: usize,
) -> Vec<Value> {
    fill(common, env, at, pick, most).made
}

// [`dispatch_all`] with why it began no more.
#[must_use]
pub fn fill(
    common: &Path,
    env: Env<'_>,
    (now, retry_s): (&str, f64),
    pick: Picker<'_>,
    most: usize,
) -> Filled {
    let mut why = USED_UP;
    let Some(run) = karo_lane::pool_hold::run::dispatching(common) else {
        let (made, why) = (Vec::new(), NO_PICK.to_owned());
        return Filled { made, why };
    };
    let at = karo_os::iso::parse(now).unwrap_or(0.0);
    let mut under = Under {
        names: Vec::new(),
        made: Vec::new(),
        refused: None,
    };
    // every place is filled from the one ranking the first pick makes, the pass's own where it stands ([`super::handouts_until`])
    let _one = karo_queue::builder_queue::policy::sweep::Sweep::begin();
    std::thread::scope(|s| {
        let (ended, ends) = channel::<End>();
        for _ in 0..most {
            under.settle_ended(&ends);
            if under.refused.is_some() {
                break;
            }
            if !room_for(common, env, under.names.len() + 1) {
                why = NO_MEMORY;
                break;
            }
            let mut back = held_back(&log::read(common), &run.utc, at, retry_s, &heads(common));
            back.extend(under.names.iter().cloned());
            let Some(picked) = pick(&back) else {
                why = NO_PICK;
                break;
            };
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
    let why = under.refused.unwrap_or_else(|| why.to_owned());
    Filled {
        made: under.made,
        why,
    }
}

#[cfg(test)]
mod tests;
