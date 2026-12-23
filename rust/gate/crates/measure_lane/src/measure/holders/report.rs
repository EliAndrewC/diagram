// What `measure holders` prints: the three readings of each kind's memory, the regression, the high samples, and a burst's samples with
// every span live at each (`--at`).

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::{Row, Span};

// A holder shorter than this is left out of the readings (two samples at the most).
const SHORTEST_S: f64 = 20.0;
// A holder's BASE is the lowest sample in this many seconds before it starts.
const BASE_S: f64 = 30.0;
// The `shared.used` lines the high samples are counted past, in GiB; the last is about memguard's kill point.
const EDGES: [f64; 4] = [8.0, 8.6, 9.0, 9.3];
// How many of the highest samples with no coverage build live are listed.
const HIGHEST: usize = 8;

// The spans sorted by start, searched by the longest one's length, so every span live at a time or overlapping another is found.
struct Index<'a> {
    spans: &'a [Span],
    longest: f64,
}

impl<'a> Index<'a> {
    fn new(spans: &'a [Span]) -> Self {
        let longest = spans.iter().map(|h| h.b - h.a).fold(0.0, f64::max);
        Self { spans, longest }
    }

    // The spans that start in `[from, to]`, by index.
    fn starting(&self, from: f64, to: f64) -> std::ops::Range<usize> {
        let lo = self.spans.partition_point(|h| h.a < from);
        lo..self.spans.partition_point(|h| h.a <= to).max(lo)
    }

    fn live(&self, t: f64) -> impl Iterator<Item = &'a Span> + '_ {
        let spans = self.spans;
        self.starting(t - self.longest, t)
            .map(move |j| &spans[j])
            .filter(move |h| h.a <= t && t <= h.b)
    }

    // The other spans overlapping the `i`th.
    fn beside(&self, i: usize) -> impl Iterator<Item = &'a Span> + '_ {
        let (spans, h) = (self.spans, &self.spans[i]);
        self.starting(h.a - self.longest, h.b)
            .filter(move |&j| j != i)
            .map(move |j| &spans[j])
            .filter(move |o| o.a < h.b && o.b > h.a)
    }
}

// A clone's name as the tables print it: what follows `diagram-backlog` in its path, or `clone` for the clone itself; a path without it
// whole, and `?` where the line names none.
fn tree(h: &Span) -> &str {
    let c = if h.clone.is_empty() { "?" } else { &h.clone };
    Some(c.rsplit("diagram-backlog").next().unwrap_or(c))
        .filter(|t| !t.is_empty())
        .unwrap_or("clone")
}

// A span's crates, each its last path part.
fn crates(h: &Span) -> String {
    h.crates
        .iter()
        .filter(|c| !c.is_empty())
        .map(|c| c.rsplit('/').next().unwrap_or(c))
        .collect::<Vec<_>>()
        .join(",")
}

// `--at`: each sample in the window with every span live at it, its kind, slot, tree, crates and seconds since it began.
pub(super) fn at(spans: &[Span], rows: &[Row], (from, to): (f64, f64)) -> String {
    let index = Index::new(spans);
    let mut out = String::new();
    for r in rows.iter().filter(|r| from <= r.t && r.t <= to) {
        let live: Vec<String> = index
            .live(r.t)
            .map(|h| {
                format!(
                    "{} {} {} [{}] {:+}s",
                    h.kind,
                    h.slot,
                    tree(h),
                    crates(h),
                    (r.t - h.a).trunc()
                )
            })
            .collect();
        let _ = writeln!(
            out,
            "{} {:5.2} rustc {:2}  {}",
            r.utc.get(11..).unwrap_or_default(),
            r.used,
            r.rustc,
            live.join("; ")
        );
    }
    out
}

// One holder's reading: the GiB it added, the top sample, the most rustc inside, its seconds, the top's stamp, its slot, its
// crates and its base.
struct Reading {
    added: f64,
    top: f64,
    rustc: u64,
    secs: f64,
    when: String,
    slot: &'static str,
    crates: String,
    base: f64,
}

// The reading of the `i`th span, none where it is short or no sample falls inside it or in the base's window.
fn reading(spans: &[Span], rows: &[Row], i: usize) -> Option<Reading> {
    let h = &spans[i];
    if h.b - h.a < SHORTEST_S {
        return None;
    }
    let (j0, j1) = (
        rows.partition_point(|r| r.t < h.a),
        rows.partition_point(|r| r.t <= h.b),
    );
    let inside = rows.get(j0..j1).filter(|s| !s.is_empty())?;
    let before = &rows[rows.partition_point(|r| r.t < h.a - BASE_S)..j0];
    let base = before.iter().map(|r| r.used).reduce(f64::min)?;
    let top = inside
        .iter()
        .reduce(|m, r| if r.used > m.used { r } else { m })?;
    Some(Reading {
        added: top.used - base,
        top: top.used,
        rustc: inside.iter().map(|r| r.rustc).max().unwrap_or(0),
        secs: h.b - h.a,
        when: top.utc.clone(),
        slot: h.slot,
        crates: crates(h).chars().take(40).collect(),
        base,
    })
}

// A reading's name and the class of span beside it that keeps a span out of it.
type Rule = (&'static str, fn(&Span) -> bool);

// The three readings: ALONE counts a span only where no other span overlaps it, NO-WIDE only where no wide slot's does, ANY always.
const READS: [Rule; 3] = [
    ("ALONE", |_| true),
    ("NO-WIDE", |o| o.slot == "wide"),
    ("ANY", |_| false),
];

// Values counted, in the order first seen; the kinds' tables keep that order for their ties.
fn counted<'a>(items: impl Iterator<Item = &'a str>) -> Vec<(&'a str, usize)> {
    let mut out: Vec<(&str, usize)> = Vec::new();
    for x in items {
        match out.iter_mut().find(|(k, _)| *k == x) {
            Some(e) => e.1 += 1,
            None => out.push((x, 1)),
        }
    }
    out
}

fn table(
    out: &mut String,
    name: &str,
    kinds: &[(&str, usize)],
    slots: &BTreeMap<&str, String>,
    got: &BTreeMap<&str, Vec<&Reading>>,
) {
    let _ = writeln!(out, "\n{name}: GiB added over the span's base");
    let _ = writeln!(
        out,
        "{:<28} {:>5} {:<18} {:>5} {:>24} {:>5} {:>5} {:>5}  the max's span",
        "kind", "spans", "slots", "n", "added p50 / p90 / max", "rustc", "base", "top"
    );
    let peak = |k: &str| {
        got.get(k)
            .and_then(|v| v.iter().map(|r| r.added).reduce(f64::max))
            .unwrap_or(-9.0)
    };
    let mut order: Vec<&(&str, usize)> = kinds.iter().collect();
    order.sort_by(|a, b| peak(b.0).total_cmp(&peak(a.0)));
    for &&(k, all) in &order {
        let sl = slots.get(k).map_or("", String::as_str);
        let Some(v) = got.get(k).filter(|v| !v.is_empty()) else {
            let _ = writeln!(out, "{k:<28} {all:>5} {sl:<18} {:>5}", 0);
            continue;
        };
        let mut inc: Vec<f64> = v.iter().map(|r| r.added).collect();
        inc.sort_by(f64::total_cmp);
        let q = |p: usize| inc[(p * inc.len() / 10).min(inc.len() - 1)];
        // the largest by what it added, a tie by the top, the rustc, the seconds and the stamp
        let key = |r: &Reading| (r.added, r.top, r.rustc, r.secs, r.when.clone());
        let w = v
            .iter()
            .copied()
            .reduce(|m, r| {
                if key(r)
                    .partial_cmp(&key(m))
                    .is_some_and(std::cmp::Ordering::is_gt)
                {
                    r
                } else {
                    m
                }
            })
            .unwrap_or(v[0]);
        let _ = writeln!(
            out,
            "{k:<28} {all:>5} {sl:<18} {:>5} {:>7.2} {:>7.2} {:>7.2} {:>5} {:>5.2} {:>5.2}  {} {}s {} [{}]",
            v.len(),
            q(5),
            q(9),
            w.added,
            w.rustc,
            w.base,
            w.top,
            w.when,
            w.secs.trunc(),
            w.slot,
            w.crates
        );
    }
}

// The report: the window line, the three readings' tables, the regression and the high samples.
pub(super) fn report(spans: &[Span], rows: &[Row], (from, to): (&str, &str)) -> String {
    let long: Vec<&Span> = spans.iter().filter(|h| h.b - h.a >= SHORTEST_S).collect();
    let kinds = counted(long.iter().map(|h| h.kind.as_str()));
    let mut slots = BTreeMap::new();
    for &(k, _) in &kinds {
        let mut by_slot = counted(long.iter().filter(|h| h.kind == k).map(|h| h.slot));
        // most first, ties in the order first seen
        by_slot.sort_by(|a, b| b.1.cmp(&a.1));
        let line: Vec<String> = by_slot.iter().map(|(s, n)| format!("{s} {n}")).collect();
        slots.insert(k, line.join(" "));
    }
    let mut out = format!(
        "window {from} .. {to}; {} samples; {} spans of 20 s or more\n",
        rows.len(),
        long.len()
    );
    let index = Index::new(spans);
    let readings: Vec<Option<Reading>> =
        (0..spans.len()).map(|i| reading(spans, rows, i)).collect();
    for (name, counts) in READS {
        let mut got: BTreeMap<&str, Vec<&Reading>> = BTreeMap::new();
        for (i, r) in readings.iter().enumerate() {
            if let Some(r) = r.as_ref().filter(|_| !index.beside(i).any(counts)) {
                got.entry(spans[i].kind.as_str()).or_default().push(r);
            }
        }
        table(&mut out, name, &kinds, &slots, &got);
    }
    super::regression::write(&mut out, spans, rows, &|t| index.live(t).collect());
    high(&mut out, spans, rows, &index);
    out
}

// The high samples: past each edge, how many had a coverage build live; the highest with none, and what was live at each; the
// coverage builds by size.
fn high(out: &mut String, spans: &[Span], rows: &[Row], index: &Index) {
    let cov = |t: f64| index.live(t).any(|h| h.kind.starts_with("coverage build"));
    let _ = writeln!(
        out,
        "\nTHE HIGH SAMPLES: with a coverage build live, or none"
    );
    for edge in EDGES {
        let past: Vec<&Row> = rows.iter().filter(|r| r.used >= edge).collect();
        let with = past.iter().filter(|r| cov(r.t)).count();
        let pct = if past.is_empty() {
            0.0
        } else {
            100.0 * f64::from(u32::try_from(with).unwrap_or(u32::MAX))
                / f64::from(u32::try_from(past.len()).unwrap_or(u32::MAX))
        };
        let _ = writeln!(
            out,
            "  >= {edge:.1} GiB: {:4} samples, {with:4} with a coverage build live ({pct:.0}%)",
            past.len()
        );
    }
    let _ = writeln!(out, "  the highest with none live:");
    let mut none: Vec<&Row> = rows.iter().filter(|r| !cov(r.t)).collect();
    none.sort_by(|a, b| b.used.total_cmp(&a.used));
    for r in none.into_iter().take(HIGHEST) {
        let live: Vec<String> = index
            .live(r.t)
            .filter(|h| h.slot != "none")
            .map(|h| format!("{} {} {}", h.kind, h.slot, tree(h)))
            .collect();
        let live = if live.is_empty() {
            "-".to_owned()
        } else {
            live.join("; ")
        };
        let _ = writeln!(
            out,
            "    {} {:5.2} rustc {:2}  {live}",
            r.utc, r.used, r.rustc
        );
    }
    let mut sizes: BTreeMap<(&str, String), usize> = BTreeMap::new();
    for h in spans
        .iter()
        .filter(|h| h.kind.starts_with("coverage build"))
    {
        let size = if h.crates.len() >= 20 {
            "workspace".to_owned()
        } else {
            format!("{} crates", h.crates.len())
        };
        *sizes.entry((h.kind.as_str(), size)).or_default() += 1;
    }
    let line: Vec<String> = sizes
        .iter()
        .map(|((k, s), n)| format!("{k} {s} {n}"))
        .collect();
    let _ = writeln!(out, "  coverage builds by size: {}", line.join("; "));
}
