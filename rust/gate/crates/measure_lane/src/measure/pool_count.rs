// `make pool-count`: the builder trees held against the builder count, replayed from the pool's log.
//
// The pool's log (`<git common dir>/builder-pool.log`) carries each `take` (a `rehold`, a freed tree put back, is read as one), `release`, `done` and `brief` line, and each line's
// `builders` is the count the handout read. Over a window this says:
// - the takes the count does not bound, left out of every figure below but the hold past a hand-in, as the handout's own count leaves
//   them out (`builder_tree::count::held`): a light builder's tree, by its directory's name, and a repair's or fix-up's, by its brief;
// - each other take against that count: how many found the builders' trees already held at it or past it, by the class of the take's
//   brief (a measurement, a `SCHED_OK` departure, ordinary, or no brief), and by the count read;
// - how long a tree stayed held past its holder's hand-in (`done` to `release`);
// - the trees held, time-weighted, by the count in force (the last line's `builders`): as they were, and under the rule that a new tree
//   is taken only under the count. The rule is replayed event by event: a take past the count waits
//   until a release brings the trees held under the count, and its hold then lasts as long as it did. The waits are an upper bound,
//   since with fewer builders at work a hold would wait less on build slots and end sooner.
//
// One kind the handout passes over is counted here: a tree still held once its builder ended (`handout::idle`), since whether such an end
// stands is read from the lane's log and the builder's transcript, not from this log.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use karo_check_rounds::checks::arbiter::epoch_iso;
use karo_gate_core::cohort::truthy;
use karo_gate_core::record::args::{parse, Spec};
use karo_text::builder_pool::is_light;
use serde_json::Value;

use super::{median, reply};
use crate::Reply;

// The window when none is given: the two days before `--until`.
const DEFAULT_SECS: f64 = 2.0 * 86_400.0;
// How far before the window the rule's replay starts its holds, so that the trees held as the window opens are in it.
const LEAD_SECS: f64 = 86_400.0;
// The count a replayed handout reads where no line has given one yet, or the line gave 0: more than any pool, so no bound.
const NO_COUNT: u64 = 99;

const USAGE: &str =
    "usage: karo-gate measure pool-count --log <builder-pool.log> [--since ISO] [--until ISO]\n";

// The classes of the trees the count does not bound.
const LIGHT: &str = "light";
const REPAIR: &str = "repair/fix-up";

// One tree's hold: from its take to its release (or the window's end), the class of its brief, the count the take read and the
// builders' trees the count bounds held beside it then.
#[derive(Clone)]
struct Hold {
    start: f64,
    end: f64,
    detail: String,
    class: &'static str,
    count: Option<u64>,
    before: usize,
}

impl Hold {
    // Whether the builder count bounds this hold.
    // PROCESS: MEASURED_MAX_BUILDERS.light_counted_apart
    // PROCESS: MEASURED_MAX_BUILDERS.repair_tree_uncounted
    fn counted(&self) -> bool {
        self.class != LIGHT && self.class != REPAIR
    }
}

// The class of a take of `tree` by its brief.
fn class(tree: &str, brief: Option<&Value>) -> &'static str {
    match brief {
        _ if is_light(Path::new(tree)) => LIGHT,
        None => "no brief",
        Some(b) if truthy(&b["repair"]) => REPAIR,
        Some(b) if b["kind"] == "measurement" => "measurement",
        // ESCAPE OWES NO RECORD: SCHED_OK - counts past starts
        Some(b) if truthy(&b["sched_ok"]) => "SCHED_OK",
        Some(_) => "ordinary",
    }
}

// The log's lines with a time, oldest first, each with its epoch seconds.
fn events(text: &str) -> Vec<(f64, Value)> {
    let mut ev: Vec<(f64, Value)> = text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| Some((epoch_iso(v.get("utc")?.as_str()?), v)))
        .collect();
    ev.sort_by(|a, b| a.0.total_cmp(&b.0));
    ev
}

fn text_of<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_default()
}

// Every hold the log records (one still held ends at `until`), its class by the last brief of its own tree and task before its release,
// so that a task's later repair in the same tree does not make its first hold a repair's; and the seconds each hand-in's tree stayed held past it.
fn holds(ev: &[(f64, Value)], until: f64) -> (Vec<Hold>, Vec<f64>) {
    let mut briefs = HashMap::<(&str, &str), &Value>::new();
    let (mut held, mut done_at) = (BTreeMap::<&str, Hold>::new(), HashMap::<&str, f64>::new());
    let (mut out, mut since_done, mut count) = (Vec::new(), Vec::new(), None);
    for (t, d) in ev {
        count = d["builders"].as_u64().or(count);
        let (tree, detail) = (text_of(d, "tree"), text_of(d, "detail"));
        match d["event"].as_str().unwrap_or_default() {
            "take" | "rehold" => {
                let before = held
                    .iter()
                    .filter(|(k, h)| **k != tree && h.counted())
                    .count();
                let class = class(tree, briefs.get(&(tree, detail)).copied());
                held.insert(
                    tree,
                    Hold {
                        start: *t,
                        end: until,
                        detail: detail.to_owned(),
                        class,
                        count,
                        before,
                    },
                );
            }
            "brief" => {
                briefs.insert((tree, detail), d);
                if let Some(h) = held.get_mut(tree).filter(|h| h.detail == detail) {
                    h.class = class(tree, Some(d));
                }
            }
            "release" => {
                briefs.remove(&(tree, detail));
                if let Some(mut h) = held.remove(tree) {
                    h.end = *t;
                    out.push(h);
                    if let Some(d) = done_at.remove(tree) {
                        since_done.push(t - d);
                    }
                }
            }
            "done" if held.contains_key(tree) => {
                done_at.insert(tree, *t);
            }
            _ => {}
        }
    }
    out.extend(held.into_values());
    (out, since_done)
}

// The count in force at `t`: the `builders` of the last line at or before it.
fn count_at(counts: &[(f64, u64)], t: f64) -> Option<u64> {
    let j = counts.partition_point(|c| c.0 <= t);
    j.checked_sub(1).map(|j| counts[j].1)
}

// The trees held, time-weighted over the window, by the count in force: each count's mean trees held and its hours. Each count line is a
// point of its own, so that a stretch in which no tree is taken or freed is split where the count changes.
fn weighted(
    hs: &[(f64, f64)],
    counts: &[(f64, u64)],
    window: (f64, f64),
) -> BTreeMap<Option<u64>, (f64, f64)> {
    let mut pts: Vec<(f64, i32)> = hs
        .iter()
        .flat_map(|&(s, e)| [(s, 1), (e, -1)])
        .chain(counts.iter().map(|c| (c.0, 0)))
        .collect();
    pts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let (mut n, mut last) = (0_i32, None::<f64>);
    let mut acc = BTreeMap::<Option<u64>, (f64, f64)>::new();
    for (t, step) in pts {
        if let Some(l) = last {
            let (a, b) = (l.max(window.0), t.min(window.1));
            if b > a {
                let e = acc.entry(count_at(counts, a)).or_default();
                e.0 += f64::from(n) * (b - a);
                e.1 += b - a;
            }
        }
        n += step;
        last = Some(t);
    }
    acc.into_iter()
        .filter(|(_, v)| v.1 > 0.0)
        .map(|(c, v)| (c, (v.0 / v.1, v.1 / 3600.0)))
        .collect()
}

// The holds under the rule (the file's opening comment): the holds as replayed, each deferred take's wait, and the count of takes never
// started.
fn under_rule(mut hs: Vec<Hold>, counts: &[(f64, u64)]) -> (Vec<(f64, f64)>, Vec<f64>, usize) {
    hs.sort_by(|a, b| {
        a.start
            .total_cmp(&b.start)
            .then(a.end.total_cmp(&b.end))
            .then(a.detail.cmp(&b.detail))
    });
    let bound = |t: f64| match count_at(counts, t) {
        Some(c) if c > 0 => usize::try_from(c).unwrap_or(usize::MAX),
        _ => usize::try_from(NO_COUNT).unwrap_or(usize::MAX),
    };
    let (mut out, mut waiting, mut live, mut waits) = (
        Vec::new(),
        std::collections::VecDeque::<(f64, f64)>::new(),
        Vec::<f64>::new(),
        Vec::new(),
    );
    let mut free_until = |t: f64,
                          out: &mut Vec<(f64, f64)>,
                          waiting: &mut std::collections::VecDeque<(f64, f64)>,
                          live: &mut Vec<f64>| {
        while let Some((i, &end)) = live
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(b.1))
            .filter(|(_, e)| **e <= t)
        {
            live.swap_remove(i);
            while live.len() < bound(end) {
                let Some((ws, wd)) = waiting.pop_front() else {
                    break;
                };
                live.push(end + wd);
                out.push((end, end + wd));
                waits.push(end - ws);
            }
        }
    };
    for h in &hs {
        free_until(h.start, &mut out, &mut waiting, &mut live);
        if live.len() < bound(h.start) {
            live.push(h.end);
            out.push((h.start, h.end));
        } else {
            waiting.push_back((h.start, h.end - h.start));
        }
    }
    free_until(f64::INFINITY, &mut out, &mut waiting, &mut live);
    (out, waits, waiting.len())
}

// An epoch second as `YYYY-MM-DDTHH:MM:SSZ`.
fn stamp(t: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds of the window, whole and after 1970"
    )]
    let (year, month, day, hour, min, sec) = karo_os::log::civil(t as u64);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{min:02}:{sec:02}Z")
}

#[expect(
    clippy::cast_precision_loss,
    reason = "counts of takes, far below 2^52"
)]
fn pct(n: usize, of: usize) -> f64 {
    100.0 * n as f64 / of as f64
}

// The takes past the count, by the class of each brief (with its class's takes in the window) and by the count read.
fn over_lines(out: &mut String, day: &[&Hold], over: &[&&Hold]) {
    let mut by_class: Vec<(&str, usize)> = Vec::new();
    for h in over {
        match by_class.iter_mut().find(|c| c.0 == h.class) {
            Some(c) => c.1 += 1,
            None => by_class.push((h.class, 1)),
        }
    }
    by_class.sort_by(|a, b| b.1.cmp(&a.1));
    for (c, n) in by_class {
        let _ = writeln!(
            out,
            "  {c:14} {n:4} of its {}",
            day.iter().filter(|h| h.class == c).count()
        );
    }
    let mut by_count = BTreeMap::<u64, usize>::new();
    for h in over {
        *by_count.entry(h.count.unwrap_or_default()).or_default() += 1;
    }
    let read: Vec<String> = by_count.iter().map(|(c, n)| format!("{c}: {n}")).collect();
    let _ = writeln!(out, "  by the count read: {{{}}}", read.join(", "));
}

// The report over `text` (the pool's log) for the window.
fn report(text: &str, window: (f64, f64)) -> String {
    let ev = events(text);
    let counts: Vec<(f64, u64)> = ev
        .iter()
        .filter_map(|(t, d)| Some((*t, d["builders"].as_u64()?)))
        .collect();
    let (all, since_done) = holds(&ev, window.1);
    let taken = |h: &&Hold| window.0 <= h.start && h.start < window.1;
    let of = |c: &str| all.iter().filter(taken).filter(|h| h.class == c).count();
    let bounded: Vec<&Hold> = all.iter().filter(|h| h.counted()).collect();
    let day: Vec<&Hold> = bounded.iter().copied().filter(taken).collect();
    let mut out = format!(
        "takes {}..{}: {}\nleft out, as the count does not bound them: light builders' trees {}, repair and fix-up builders' trees {}\n",
        stamp(window.0),
        stamp(window.1),
        all.iter().filter(taken).count(),
        of(LIGHT),
        of(REPAIR)
    );
    let over: Vec<&&Hold> = day
        .iter()
        .filter(|h| {
            h.count
                .is_some_and(|c| u64::try_from(h.before).unwrap_or(u64::MAX) >= c)
        })
        .collect();
    if !day.is_empty() {
        let _ = writeln!(
            out,
            "the other takes with the trees already held at or past the count the handout read: {} ({:.0}%)",
            over.len(),
            pct(over.len(), day.len())
        );
    }
    over_lines(&mut out, &day, &over);
    let longest = since_done.iter().copied().fold(0.0_f64, f64::max);
    let _ = writeln!(
        out,
        "a tree held past its hand-in (done line to release): {} hand-ins, max {longest:.0} s, over 60 s: {}",
        since_done.len(),
        since_done.iter().filter(|s| **s > 60.0).count()
    );
    let spans = |hs: &[&Hold]| hs.iter().map(|h| (h.start, h.end)).collect::<Vec<_>>();
    let win: Vec<&Hold> = bounded
        .iter()
        .copied()
        .filter(|h| h.end > window.0 && h.start < window.1)
        .collect();
    let actual = weighted(&spans(&win), &counts, window);
    let lead: Vec<Hold> = bounded
        .iter()
        .filter(|h| h.start < window.1 && h.end > window.0 - LEAD_SECS)
        .map(|h| (*h).clone())
        .collect();
    let (ruled, waits, left) = under_rule(lead, &counts);
    let ruled = weighted(&ruled, &counts, window);
    out.push_str("trees held, time-weighted, by the count in force (the count the last pool line read):\n  count  hours   actual  under the rule\n");
    for (c, (mean, hours)) in actual.iter().filter_map(|(c, v)| Some((c.as_ref()?, v))) {
        let rule = ruled.get(&Some(*c)).map_or(f64::NAN, |v| v.0);
        let _ = writeln!(out, "  {c:5} {hours:6.1}   {mean:5.2}   {rule:5.2}");
    }
    let total = |m: &BTreeMap<Option<u64>, (f64, f64)>| {
        let hours: f64 = m.values().map(|v| v.1).sum();
        m.values().map(|v| v.0 * v.1).sum::<f64>() / hours
    };
    if !actual.is_empty() {
        let _ = writeln!(
            out,
            "  all         actual {:.2}, under the rule {:.2}",
            total(&actual),
            total(&ruled)
        );
    }
    if !waits.is_empty() {
        let mut w = waits.clone();
        #[expect(
            clippy::cast_precision_loss,
            reason = "a count of waits, far below 2^52"
        )]
        let mean = waits.iter().sum::<f64>() / waits.len() as f64;
        let _ = writeln!(
            out,
            "deferred takes: {}, wait median {:.1} min, mean {:.1} min, max {:.0} min; never started by the window end: {left}",
            waits.len(),
            median(&mut w) / 60.0,
            mean / 60.0,
            waits.iter().copied().fold(0.0_f64, f64::max) / 60.0
        );
    }
    out
}

fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("{USAGE}karo-gate measure pool-count: error: {why}\n"),
        2,
    )
}

// `karo-gate measure pool-count --log <path> [--since ISO] [--until ISO]`, `now` the window's end when `--until` is not given.
#[must_use]
pub fn cli(args: &[String], now: f64) -> Reply {
    let p = match parse(
        args,
        &[
            Spec::value("--log"),
            Spec::value("--since"),
            Spec::value("--until"),
        ],
    ) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    let at = |name: &str| (!p.text(name, "").is_empty()).then(|| epoch_iso(p.text(name, "")));
    let until = at("--until").unwrap_or(now);
    let since = at("--since").unwrap_or(until - DEFAULT_SECS);
    if since <= 0.0 || until <= since {
        return usage("--since and --until take ISO UTC stamps, --since the earlier");
    }
    let log = Path::new(p.text("--log", ""));
    match std::fs::read_to_string(log) {
        Ok(text) => reply(report(&text, (since, until)), String::new(), 0),
        Err(e) => usage(&format!("--log {}: {e}", log.display())),
    }
}

#[cfg(test)]
mod tests;
