// The join: each pool tree's one-crate `build` and `check` joined to the `slot-tell` line that told it - the last such telling among the
// six lines before it and the two after - by its telling and the crates it compiled; then the builds told wide that compiled one crate,
// by the reasons their `wide` field names and by its first entry, and the told-short builds that compiled more than one.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use super::{compiled, secs, stamp, tells, waited, Line, Tally, Trees};

// How many are listed of the builds told wide that compiled one crate and whose first reason is that a dependency's sources moved.
// PROCESS: NONE (a measurement's listing length)
const SOURCES_LISTED: usize = 12;

// One wide entry's reason, the text after its last `: ` (`2 more` has none).
#[must_use]
pub fn reason(w: &str) -> Option<&str> {
    w.rsplit_once(": ").map(|(_, r)| r)
}

// What moved, by one wide entry: a dependency line, a path crate, or the entry's own head (no dependency named).
#[must_use]
pub fn kind(w: &str) -> &str {
    let head = w.rsplit_once(": ").map_or(w, |(h, _)| h);
    if head.contains(" = ") {
        "a dependency line"
    } else if head.starts_with("rust/") {
        "a path crate"
    } else {
        head
    }
}

// The entries a wide field names, its last `<n> more` counted as n.
#[must_use]
pub fn named(w: &[String]) -> usize {
    match w.last().and_then(|l| l.strip_suffix(" more")) {
        Some(n) => w.len() - 1 + n.trim().parse::<usize>().unwrap_or(0),
        None => w.len(),
    }
}

#[derive(Default)]
struct Join {
    trees: BTreeSet<String>,
    told: Tally,
    why: Tally,
    first: Tally,
    widen: BTreeMap<usize, usize>,
    no_wide: Vec<String>,
    short_many: Vec<String>,
    sources: Vec<String>,
}

impl Join {
    fn one(&mut self, tree: &str, r: &Line, tell: &Line, wait: f64) {
        self.trees.insert(tree.to_owned());
        let (n, wide) = (r.compiled, tell.code == Some(1));
        let told = if wide { "told wide" } else { "told short" };
        self.told.add(&[&r.step, told, &compiled(n)], wait);
        let krate = r.crates.first().map_or("", String::as_str);
        if tell.code == Some(0) && n.unwrap_or(0) > 1 {
            let (at, own) = (stamp(&r.t0, 19), r.b - r.a - wait);
            let n = n.unwrap_or(0);
            self.short_many
                .push(format!("{at} {tree} {krate} {n} {}", secs(own)));
        }
        if wide && n == Some(1) {
            self.wide_one(tree, r, tell, wait);
        }
    }

    // A build told wide that compiled one crate, by the reasons its `wide` field gives.
    fn wide_one(&mut self, tree: &str, r: &Line, tell: &Line, wait: f64) {
        let w = &tell.wide;
        let Some(f0) = w.first() else {
            let (at, step) = (stamp(&r.t0, 16), &r.step);
            self.no_wide
                .push(format!("{at} {tree} {step} {}", tell.make));
            return;
        };
        if reason(f0) == Some("its sources moved") && self.sources.len() < SOURCES_LISTED {
            let (at, step, krate) = (stamp(&r.t0, 19), &r.step, &r.crates[0]);
            let three = w.iter().take(3).cloned().collect::<Vec<_>>().join("; ");
            self.sources.push(format!(
                "{at} {tree} {step} {krate} [{three}] {}",
                secs(wait)
            ));
        }
        let rs: BTreeSet<&str> = w.iter().filter_map(|x| reason(x)).collect();
        let rs = rs.into_iter().collect::<Vec<_>>().join(" + ");
        self.why.add(&[&r.step, &rs], wait);
        self.first
            .add(&[&r.step, reason(f0).unwrap_or("-"), kind(f0)], wait);
        *self.widen.entry(named(w)).or_default() += 1;
    }

    fn render(&self, (lo, hi): (f64, f64)) -> String {
        let hours = (hi - lo) / 3600.0;
        let mut out = format!(
            "window {hours:.2} h, pool trees {}\n--- one-crate builds and checks, by telling and crates compiled (count, minutes waited for a slot)\n{}",
            self.trees.len(),
            self.told.table(false)
        );
        let (n, w) = self
            .told
            .sum(|k| k[1] == "told wide" && k[2] == "compiled 1");
        let (per, min) = (
            f64::from(u32::try_from(n).unwrap_or(u32::MAX)) / hours,
            w / 60.0,
        );
        let _ = writeln!(
            out,
            "told wide, compiled one: {n}, {min:.0} min; per hour {per:.1}, {:.1} min\nof them with no wide field: {}",
            min / hours,
            self.no_wide.len()
        );
        list(&mut out, &self.no_wide);
        out += "--- why (told wide, compiled one): the set of reasons its wide field names\n";
        out += &self.why.table(true);
        out += "--- its first named entry: reason, what\n";
        out += &self.first.table(true);
        let widen: Vec<String> = self
            .widen
            .iter()
            .map(|(k, v)| format!("{k}: {v}"))
            .collect();
        let _ = writeln!(
            out,
            "--- entries named in the wide field (entries: builds): {}\n--- told short, compiled over one crate: {}",
            widen.join(", "),
            self.short_many.len()
        );
        list(&mut out, &self.short_many);
        let _ = writeln!(
            out,
            "--- told wide on its sources moved, compiled one (first {SOURCES_LISTED})"
        );
        list(&mut out, &self.sources);
        out
    }
}

fn list(out: &mut String, rows: &[String]) {
    for r in rows {
        let _ = writeln!(out, "   {r}");
    }
}

// The join's report over the window's lines by tree (the pre-warm's set aside).
#[must_use]
pub fn report(trees: &Trees, window: (f64, f64)) -> String {
    let mut j = Join::default();
    for (tree, ev) in trees {
        let ev: Vec<&Line> = ev.iter().filter(|r| r.step != "prewarm").collect();
        for (i, r) in ev.iter().enumerate() {
            if !matches!(r.step.as_str(), "build" | "check") || r.crates.len() != 1 {
                continue;
            }
            let near = &ev[i.saturating_sub(6)..(i + 3).min(ev.len())];
            if let Some(tell) = near.iter().rev().find(|x| tells(x, r)) {
                j.one(tree, r, tell, waited(ev.iter().copied(), r));
            }
        }
    }
    j.render(window)
}
