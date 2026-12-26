// A handout held past the memory line, booked. A `memory-refused` line of the pool's log is `make builder-tree` refusing to
// hand out a tree, because the containers' memory was past a set limit or because a lane repair was to go first. Nothing writes
// these lines any more, so only a window over older days has any.
//
// Each one holds its task from the refusal to that task's next handout - a `take`, `make`, `adopt` or `rehold` row naming one
// of its tasks, whichever feature's bundle names it ([`whole`]) - or to its `done`, since work handed in waits on no handout.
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

// The event of a refusal.
const REFUSED: &str = "memory-refused";

// The events that show a task waits for no tree: a handout of one, or its hand-in.
const ENDS: [&str; 5] = ["take", "make", "adopt", "rehold", "done"];

// A task's name with its feature's number: `T17` of `486`, and `486:T17` in another feature's bundle, are both `486:T17`.
fn whole(feature: &str, task: &str) -> String {
    if task.contains(':') {
        task.to_owned()
    } else {
        format!("{feature}:{task}")
    }
}

// A row that refuses a tree or ends a hold.
struct Row {
    refused: bool,
    feature: String,
    tasks: Vec<String>,
    at: f64,
}

// The rows of one pool log that a hold is read from, in its order.
fn rows_of(text: &str) -> Vec<Row> {
    let rows = text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok());
    rows.filter_map(|v| {
        let field = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("");
        let refused = field("event") == REFUSED;
        if !refused && !ENDS.contains(&field("event")) {
            return None;
        }
        let at = ts(field("utc")).ok()?;
        let (feature, tasks) = holder(field("detail"));
        Some(Row {
            refused,
            feature,
            tasks,
            at,
        })
    })
    .collect()
}

// Every refusal's hold in the pool logs `texts` (`held::logs`), each log read on its own. Each looks through its own tasks' rows alone: a
// week's report spent 6 s on looking through the whole log for each (S1806).
#[must_use]
pub fn holds_in(texts: &[String]) -> Vec<Held> {
    let mut out = Vec::new();
    for text in texts.iter().filter(|t| t.contains(REFUSED)) {
        let rows = rows_of(text);
        let mut naming: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, r) in rows.iter().enumerate() {
            for task in &r.tasks {
                naming.entry(whole(&r.feature, task)).or_default().push(i);
            }
        }
        for (i, r) in rows.iter().enumerate() {
            if !r.refused || r.tasks.is_empty() {
                continue;
            }
            let (mut end, mut last) = (None, None);
            for task in &r.tasks {
                for &n in &naming[&whole(&r.feature, task)] {
                    if n <= i || rows[n].at < r.at {
                        continue;
                    }
                    if rows[n].refused {
                        last = last.max(Some(n));
                    } else {
                        end = Some(end.map_or(n, |e: usize| e.min(n)));
                    }
                }
            }
            out.push(Held {
                feature: r.feature.clone(),
                tasks: r.tasks.clone(),
                from: r.at,
                until: end.or(last).map_or(r.at, |n| rows[n].at),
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
