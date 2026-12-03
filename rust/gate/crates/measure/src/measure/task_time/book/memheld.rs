//! A HANDOUT HELD PAST THE MEMORY LINE, BOOKED (472 T30): each `memory-refused` line of the pool's log (470 T32, `make builder-tree`'s
//! refusal past the containers' memory line, or an ordinary handout yielding to a lane repair) holds its task from the refusal to
//! that task's next handout - a `take`, `make` or `adopt` row ([`super::super::held::opens`]) of the same feature naming one of its
//! tasks. That span is BLOCKING of the refused task (its first task, a bundle's as a clue reads it, `<number>:T<n>` of its own
//! number read plain), a category of its own ([`MEM_HELD`]), no minutes: no machine works while a handout is held. A task refused
//! again before its handout (a retry) is held once - its spans are unioned - and one with no handout after the refusal is held to the
//! window's end (a GUESS: a task built by hand or withdrawn after a refusal writes no line that ends its hold).
//!
//! WHY: on 2026-12-02 the clone's pool log held 49 such lines over 30 holders (`grep -c memory-refused <git common dir>/builder-pool.log`)
//! and the breakdown booked none of their wait to the task held, so a held handout's cost showed nowhere.

use std::collections::HashMap;

use serde_json::Value;

use super::super::super::events::ts;
use super::super::held::{holder, opens, plain};
use super::{Cell, Key, Ledger};

/// The category a held handout's blocking books to.
pub const MEM_HELD: &str = "builder pool: a handout held past the memory line";

/// One refusal's hold: the holder's feature number and tasks, and its span (the end infinite where no handout followed).
#[derive(Debug, Clone, PartialEq)]
pub struct Held {
    /// The holder's feature number (`472`).
    pub feature: String,
    /// The holder's tasks, as the refusal named them.
    pub tasks: Vec<String>,
    /// The refusal.
    pub from: f64,
    /// The next handout of one of its tasks, infinite where none followed.
    pub until: f64,
}

/// Every refusal's hold in the pool logs `texts` (`held::logs`), each log read on its own.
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
            let until = rows[i + 1..]
                .iter()
                .find(|(e, f, ts, t)| {
                    opens(e, ts) && f == feature && t >= at && ts.iter().any(|x| tasks.contains(x))
                })
                .map_or(f64::INFINITY, |r| r.3);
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

/// `holds` booked into `l` over `(lo, hi)`: each holder's first task's spans, unioned and cut to the window, as blocking of
/// [`MEM_HELD`] under its key - the feature `features` names that opens with its number, else the number itself.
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
