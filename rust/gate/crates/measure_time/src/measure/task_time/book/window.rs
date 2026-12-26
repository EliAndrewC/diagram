// The window's figures taken beside the walk: how many actors worked at once, the minutes of the review agents and page
// sessions, each task's builder minutes, and each builder's own path.

use std::collections::{HashMap, HashSet};

use super::super::super::where_time::columns::SLOT_WAIT;
use super::{review_cat, Cell, Ix, Key, Ledger, Rows, What, PAGES};

// The window's seconds by how many actors worked at once: a main session in its own turn or run (never a wait, the GM's or idle),
// an agent inside one of its spans, a page session in one of its phases.
pub(super) fn at_once(
    ix: &Ix,
    order: &[String],
    paged: &HashSet<String>,
    (lo, hi): (f64, f64),
) -> [f64; 4] {
    let w = ix.w;
    let mut edges: Vec<(f64, i32)> = Vec::new();
    let mut put = |a: f64, b: f64| {
        let (a, b) = (a.max(lo), b.min(hi));
        if b > a {
            edges.extend([(a, 1), (b, -1)]);
        }
    };
    for who in order
        .iter()
        .filter(|w| w.starts_with("s:") && !paged.contains(*w))
    {
        for s in &ix.segs[who] {
            let working = match &s.what {
                What::Own(c) => !c.starts_with("the GM") && !c.starts_with("idle"),
                What::Run(_) => true,
                What::Wait(..) => false,
            };
            if working {
                put(s.t0, s.t1);
            }
        }
    }
    for a in w.agents {
        for sp in &a.spans {
            put(sp.0, sp.1);
        }
    }
    for p in w.pages {
        put(p.t0, p.t1);
    }
    edges.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut out = [0.0; 4];
    let (mut n, mut at) = (0_i32, lo);
    for (t, d) in edges {
        out[usize::try_from(n).unwrap_or(0).min(3)] += t - at;
        at = t;
        n += d;
    }
    out[0] += hi - at;
    out
}

// Books `secs` as minutes of `key`, where there are any.
fn minutes(l: &mut Ledger, key: &Key, cat: &str, secs: f64) {
    if secs > 0.0 {
        let c = Cell {
            min: secs,
            ..Cell::default()
        };
        l.add(key, cat, "", c);
    }
}

// The minutes of every review agent's span and every page-session phase, clipped to the window.
pub(super) fn span_minutes(ix: &Ix, (lo, hi): (f64, f64), l: &mut Ledger) {
    let w = ix.w;
    for (i, a) in w.agents.iter().enumerate() {
        if let Some(cat) = review_cat(&a.kind) {
            let secs: f64 = a
                .spans
                .iter()
                .map(|s| (s.1.min(hi) - s.0.max(lo)).max(0.0))
                .sum();
            minutes(l, &ix.agent_key[i], cat, secs);
        }
    }
    for p in w.pages {
        minutes(l, &p.key, PAGES, (p.t1.min(hi) - p.t0.max(lo)).max(0.0));
    }
    // the seconds of slot waits that no run held, under the task that held the tree then: minutes, never blocking, since no
    // call waited
    let mut placed: HashMap<&Key, Vec<(f64, f64)>> = HashMap::new();
    for (key, (a, b)) in &w.runs.placed {
        placed.entry(key).or_default().push((a.max(lo), b.min(hi)));
    }
    for (key, spans) in placed {
        let secs = super::lane::union(spans);
        minutes(l, key, SLOT_WAIT, secs);
    }
}

// Each task's builders' seconds in the window and their count: every agent that is no review agent, under the task its lines
// name (its own, before any batch takes its later time).
// `headless` holds the seconds of those that run as sessions of their own ([`headless_seconds`]).
pub(super) fn builder_minutes(
    ix: &Ix,
    (lo, hi): (f64, f64),
    headless: &HashMap<String, f64>,
    l: &mut Ledger,
) {
    let w = ix.w;
    for (i, a) in w.agents.iter().enumerate() {
        let secs: f64 = a
            .spans
            .iter()
            .map(|s| (s.1.min(hi) - s.0.max(lo)).max(0.0))
            .sum();
        if review_cat(&a.kind).is_none() && secs > 0.0 {
            let e = l.builders.entry(ix.agent_own[i].clone()).or_default();
            e.0 += secs;
            e.1 += 1;
        }
    }
    for (who, key) in &ix.headless {
        let secs = headless.get(who).copied().unwrap_or_default();
        if secs > 0.0 {
            let e = l.builders.entry(key.clone()).or_default();
            e.0 += secs;
            e.1 += 1;
        }
    }
}

// Whether a headless builder's segment is its own time, and no wait on the GM or idle hour.
fn at_work(what: &What) -> bool {
    !matches!(what, What::Own(c) if c.starts_with("the GM") || c.starts_with("idle"))
}

// The seconds in `(lo, hi)` of each headless run-list builder. It is a session, not an agent: its minutes are its own segments',
// without its waits on the GM and idle hours.
pub(super) fn headless_seconds(ix: &Ix, (lo, hi): (f64, f64)) -> HashMap<String, f64> {
    let secs = |who: &String| {
        ix.segs[who]
            .iter()
            .filter(|s| at_work(&s.what))
            .map(|s| (s.t1.min(hi) - s.t0.max(lo)).max(0.0))
            .sum()
    };
    ix.headless
        .keys()
        .map(|who| (who.clone(), secs(who)))
        .collect()
}

// (key, category, target) -> seconds.
type Own = Rows<f64>;

// The own path: the own clock of each builder, a subagent or a headless session, descended as a main session's is
// (`Ix::book_seg`) into a ledger of its own, and its blocking seconds read back. A review agent's span is no builder's.
//
// Each segment is clipped to its builder's spans and booked to the builder's own task, as [`builder_minutes`] counts them, so
// that the path sums to those builders' minutes. For the same reason a line on which a bundle's builder names another task of
// the bundle is still on the path of the builder's own.
//
// The pieces outside its spans, when the builder was stopped - on its own work in flight or waiting to be resumed - are booked
// by the same descent into the second map, shown beside the path: a builder stopped on its own review is waiting on it.
//
// A headless builder has no spans: its path is the segments that [`headless_seconds`] counts, and it is never stopped.
pub(super) fn own_path(ix: &Ix, order: &[String], (lo, hi): (f64, f64)) -> (Own, Own) {
    let w = ix.w;
    let (mut own, mut stopped) = (Ledger::default(), Ledger::default());
    let builders = order
        .iter()
        .filter_map(|who| Some((who, *ix.agent_of.get(who.as_str())?)))
        .filter(|(_, i)| review_cat(&w.agents[*i].kind).is_none());
    for (who, i) in builders {
        let key = Some(&ix.agent_own[i]);
        for s in &ix.segs[who] {
            let (x0, y0) = (s.t0.max(lo), s.t1.min(hi));
            let mut at = x0;
            for sp in &w.agents[i].spans {
                let (x, y) = (x0.max(sp.0), y0.min(sp.1));
                if y > x {
                    if x > at {
                        ix.book_seg(&mut stopped, s, (at, x), key, 0);
                    }
                    ix.book_seg(&mut own, s, (x, y), key, 0);
                    at = y;
                }
            }
            if y0 > at {
                ix.book_seg(&mut stopped, s, (at, y0), key, 0);
            }
        }
    }
    for (who, key) in order.iter().filter_map(|w| ix.headless.get_key_value(w)) {
        for s in ix.segs[who].iter().filter(|s| at_work(&s.what)) {
            let (x, y) = (s.t0.max(lo), s.t1.min(hi));
            if y > x {
                ix.book_seg(&mut own, s, (x, y), Some(key), 0);
            }
        }
    }
    let read = |l: Ledger| l.cells.into_iter().map(|(k, c)| (k, c.block)).collect();
    (read(own), read(stopped))
}
