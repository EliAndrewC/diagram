// The window's figures taken beside the walk: how many actors worked at once, the minutes of the review agents, page sessions
// and pre-warm builds, each task's builder minutes, and each builder's own path.

use std::collections::{HashMap, HashSet};

use super::super::super::where_time::columns::SLOT_WAIT;
use super::{review_cat, Cell, Ix, Key, Ledger, What, World, PAGES, PREWARM};

// The window's seconds by how many actors worked at once: a main session in its own turn or run (never a wait, the GM's or idle),
// an agent inside one of its spans, a page session in one of its phases.
pub(super) fn at_once(w: &World, ix: &Ix, order: &[String], paged: &HashSet<String>) -> [f64; 4] {
    let (lo, hi) = w.window;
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

// The minutes of every review agent's span, every page-session phase and every pool tree's pre-warm build, clipped to the
// window.
//
// A pre-warm's seconds are a category of their own: its `Phase` lines (step `prewarm`) are no call's compile
// (`columns::category`), so no run books them. They go under their line's task, which `held::retask` set to the tree's holder,
// and never block: nobody waits on a pre-warm.
pub(super) fn span_minutes(w: &World, ix: &Ix, l: &mut Ledger) {
    let (lo, hi) = w.window;
    for (i, a) in w.agents.iter().enumerate() {
        if let Some(cat) = review_cat(&a.kind) {
            let secs: f64 = a
                .spans
                .iter()
                .map(|s| (s.1.min(hi) - s.0.max(lo)).max(0.0))
                .sum();
            l.add(
                &ix.agent_key[i],
                cat,
                "",
                Cell {
                    min: secs,
                    ..Cell::default()
                },
            );
        }
    }
    for p in w.pages {
        l.add(
            &p.key,
            PAGES,
            "",
            Cell {
                min: (p.t1.min(hi) - p.t0.max(lo)).max(0.0),
                ..Cell::default()
            },
        );
    }
    // the seconds of slot waits that no run held, under the task that held the tree then: minutes, never blocking, since no
    // call waited
    let mut placed: HashMap<&Key, Vec<(f64, f64)>> = HashMap::new();
    for (key, (a, b)) in &w.runs.placed {
        placed.entry(key).or_default().push((a.max(lo), b.min(hi)));
    }
    for (key, spans) in placed {
        let secs = super::lane::union(spans);
        if secs > 0.0 {
            let c = Cell {
                min: secs,
                ..Cell::default()
            };
            l.add(key, SLOT_WAIT, "", c);
        }
    }
    for p in w.runs.prewarm.iter().filter(|p| p.t1 > lo && p.t0 < hi) {
        l.add(
            &p.key,
            PREWARM,
            "",
            Cell {
                min: p.t1.min(hi) - p.t0.max(lo),
                ..Cell::default()
            },
        );
    }
}

// Each task's builders' seconds in the window and their count: every agent that is no review agent, under the task its lines
// name (its own, before any batch takes its later time).
pub(super) fn builder_minutes(w: &World, ix: &Ix, l: &mut Ledger) {
    let (lo, hi) = w.window;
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
    // a headless run-list builder is a session, not an agent: its minutes are its own segments', without its waits on the GM
    // and idle hours
    for (who, key) in &ix.headless {
        let secs: f64 = ix.segs[who]
            .iter()
            .filter(|s| !matches!(&s.what, What::Own(c) if c.starts_with("the GM") || c.starts_with("idle")))
            .map(|s| (s.t1.min(hi) - s.t0.max(lo)).max(0.0))
            .sum();
        if secs > 0.0 {
            let e = l.builders.entry(key.clone()).or_default();
            e.0 += secs;
            e.1 += 1;
        }
    }
}

// (key, category, target) -> seconds.
type Own = HashMap<(Key, String, String), f64>;

// The own path: the own clock of each builder that is a subagent, descended as a main session's is (`Ix::book_seg`) into a
// ledger of its own, and its blocking seconds read back. A review agent's span is no builder's, and a headless builder has no
// own path.
//
// Each segment is clipped to its builder's spans and booked to the builder's own task, as [`builder_minutes`] counts them, so
// that the path sums to those builders' minutes. For the same reason a line on which a bundle's builder names another task of
// the bundle is still on the path of the builder's own.
//
// The pieces outside its spans, when the builder was stopped - on its own work in flight or waiting to be resumed - are booked
// by the same descent into the second map, shown beside the path: a builder stopped on its own review is waiting on it.
pub(super) fn own_path(w: &World, ix: &Ix, order: &[String]) -> (Own, Own) {
    let (lo, hi) = w.window;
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
    let read = |l: Ledger| l.cells.into_iter().map(|(k, c)| (k, c.block)).collect();
    (read(own), read(stopped))
}
