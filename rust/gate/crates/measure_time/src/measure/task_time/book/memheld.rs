// A handout held past the memory line, booked. A `memory-refused` line of the pool's log is `make builder-tree` refusing to
// hand out a tree, because the containers' memory was past a set limit or because a lane repair was to go first. Nothing writes
// these lines any more, so only a window over older days has any.
//
// Each one holds its task from the refusal to that task's next handout - a `take`, `make`, `adopt` or `rehold` row naming one
// of its tasks, whichever feature's bundle names it ([`named`]) - or to its `done`, since work handed in waits on no handout.
//
// The span is blocking of the refused task, under a category of its own ([`MEM_HELD`]), so that what a held handout cost can be
// seen. It has no minutes: no machine works while a handout is held. A bundle's span goes to its first task. A task refused
// again before its handout is held once, its spans united.
//
// A refusal with no such ending holds its task to its last refusal: a retry shows that it still waited then, and nothing shows
// that it waited longer. This is a GUESS that errs low. To hold it to the window's end instead would book a task that was
// withdrawn, or built by hand, as blocked in every later window.

use std::collections::HashMap;

use serde_json::Value;

use super::super::super::events::ts;
use super::super::held::{holder, plain};
use super::{Cell, Key, Ledger};

pub const MEM_HELD: &str = "builder pool: a handout held past the memory line";

// One refusal's hold.
#[derive(Debug, Clone, PartialEq)]
pub struct Held {
    // The holder's feature number (`472`).
    pub feature: String,
    // The holder's tasks, as the refusal named them.
    pub tasks: Vec<String>,
    // The refusal.
    pub from: f64,
    // The next handout or hand-in of one of its tasks, else the last refusal of one.
    pub until: f64,
}

// The events that show a task waits for no tree: a handout of one, or its hand-in.
const ENDS: [&str; 5] = ["take", "make", "adopt", "rehold", "done"];

// Whether a row of `b`'s feature and tasks names one of `a`'s: `486 T17` is the second task of `477 477:T546,486:T17`.
fn named(a: (&str, &[String]), b: (&str, &[String])) -> bool {
    let whole = |feature: &str, task: &str| {
        if task.contains(':') {
            task.to_owned()
        } else {
            format!("{feature}:{task}")
        }
    };
    b.1.iter()
        .any(|x| a.1.iter().any(|y| whole(a.0, y) == whole(b.0, x)))
}

// Every refusal's hold in the pool logs `texts` (`held::logs`), each log read on its own.
#[must_use]
pub fn holds_in(texts: &[String]) -> Vec<Held> {
    let mut out = Vec::new();
    for text in texts {
        let rows: Vec<(String, String, Vec<String>, f64)> = text
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .filter_map(|v| {
                let field = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
                let at = ts(&field("utc")).ok()?;
                let (feature, tasks) = holder(&field("detail"));
                Some((field("event"), feature, tasks, at))
            })
            .collect();
        for (i, (event, feature, tasks, at)) in rows.iter().enumerate() {
            if event != "memory-refused" || tasks.is_empty() {
                continue;
            }
            let mut later = rows[i + 1..]
                .iter()
                .filter(|(_, f, ts, t)| t >= at && named((feature, tasks), (f, ts)));
            let end = later.clone().find(|r| ENDS.contains(&r.0.as_str()));
            let last = later.rfind(|r| r.0 == "memory-refused");
            let until = end.or(last).map_or(*at, |r| r.3);
            out.push(Held {
                feature: feature.clone(),
                tasks: tasks.clone(),
                from: *at,
                until,
            });
        }
    }
    out
}

// `holds` booked into `l` over `(lo, hi)`: each holder's first task's spans, united and cut to the window, as blocking of
// [`MEM_HELD`]. The key's feature is the one of `features` that opens with the holder's number, else the number itself.
pub fn book(l: &mut Ledger, holds: &[Held], features: &[String], (lo, hi): (f64, f64)) {
    let mut by_key: HashMap<Key, Vec<(f64, f64)>> = HashMap::new();
    for h in holds {
        let open = format!("{}-", h.feature);
        let feature = features
            .iter()
            .find(|f| **f == h.feature || f.starts_with(&open))
            .map_or_else(|| h.feature.clone(), Clone::clone);
        let task = plain(&h.tasks[0], &h.feature).to_owned();
        by_key
            .entry((feature, task))
            .or_default()
            .push((h.from.max(lo), h.until.min(hi)));
    }
    for (key, spans) in by_key {
        let secs = super::lane::union(spans);
        if secs > 0.0 {
            let c = Cell {
                block: secs,
                ..Cell::default()
            };
            l.add(&key, MEM_HELD, "", c);
        }
    }
}
