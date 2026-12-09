//! The counts of one setting's pieces of the window (the parent module's doc, "THE COUNTS").

use std::collections::HashMap;

use l7r_shared::lane_log::{hand_ins, names, superseded, HandIn, Mentions};
use serde_json::Value;

use super::super::events::{fixed, ts};
use super::Logs;

/// A duration count: each start's minutes to its end, and the starts with no end yet.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Span {
    /// Minutes, one a start that ended.
    pub minutes: Vec<f64>,
    /// Starts with no end in the logs yet.
    pub open: usize,
}

impl Span {
    fn add(&mut self, from: f64, to: Option<f64>) {
        match to {
            Some(t) => self.minutes.push((t - from).max(0.0) / 60.0),
            None => self.open += 1,
        }
    }

    /// `n, median, total` in minutes, the open starts named; `0` where there are none.
    #[must_use]
    pub fn said(&self) -> String {
        let mut m = self.minutes.clone();
        m.sort_by(f64::total_cmp);
        let open = if self.open > 0 {
            format!(" ({} open)", self.open)
        } else {
            String::new()
        };
        if m.is_empty() {
            return format!("0{open}");
        }
        let n = m.len();
        let median = if n % 2 == 1 {
            m[n / 2]
        } else {
            f64::midpoint(m[n / 2 - 1], m[n / 2])
        };
        format!(
            "{n}, median {} min, total {} min{open}",
            fixed(median, 1),
            fixed(m.iter().sum::<f64>(), 1)
        )
    }
}

/// One setting's counts.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Counts {
    /// A staged hand-in to the correctness tier's `moved` line holding it.
    pub to_develop: Span,
    /// That `moved` line to the push of the batch that lands it.
    pub to_main: Span,
    /// A hand-in to the push of the batch that lands it.
    pub hand_in_to_main: Span,
    /// Each `hand-in-conflict` line's holder (`<feature> <tasks>`).
    pub conflicts_in: Vec<String>,
    /// Each conflict returned later, by its `why` (an `integrate` entry's `integrate <why>`).
    pub returned: Vec<String>,
    /// Each `built-on-refused` line's outcome.
    pub built_on: Vec<String>,
    /// A hold's first owed line to the held change's landing or its `integrate` entry.
    pub hold: Span,
    /// Each episode of handouts refused because `origin/main` would not merge onto `develop` (468 T221): its first `base-refused`
    /// line of the pool's log to the `base-cleared` line ending it.
    pub main_blocked: Span,
    /// The `base-refused` lines of the episodes `main_blocked` counts.
    pub main_refusals: usize,
}

/// Whether `v[key]` is an array holding the text `sha`.
fn holds(v: &Value, key: &str, sha: &str) -> bool {
    v[key]
        .as_array()
        .is_some_and(|a| a.iter().any(|x| x.as_str() == Some(sha)))
}

/// THE LANE'S LOG BY WHAT THE COUNTS ASK OF IT (477 T297): read once a column, so a hand-in's questions - its batch's push, its
/// `landed` line, its `moved` line, whether it was ejected - read only the lines that answer them. WHY: each of the 939 staged
/// hand-ins of 2026-12-02T12Z to 12-09T12Z read the 19,930-line log again for each question, a `moved` line's snapshots once a
/// `moved` line: 42 s of the report's 90 s once the tie was mended (477 T297's figures). Each answer is the one the whole log gave.
struct Lane<'a> {
    /// Its lines alone, for `lane_log`'s questions.
    values: &'a [Value],
    /// Who names each commit, for [`Mentions::ejected`].
    mentions: Mentions,
    /// Each commit to the batches whose `batch` line's `changes` hold it, each batch's line in the log's order.
    batched: HashMap<&'a str, Vec<&'a Value>>,
    /// Each batch (its `batch` value, as JSON) to the times of its successful pushes, in the log's order.
    pushes: HashMap<String, Vec<f64>>,
    /// Each commit to the ids (as JSON) of the correctness tier's snapshots whose `changes` hold it.
    snapped: HashMap<&'a str, Vec<String>>,
    /// Each id (as JSON) to the correctness tier's `moved` lines naming it: (its place in the log, its time).
    moved: HashMap<String, Vec<(usize, f64)>>,
    /// The `landed` lines, in the log's order.
    landed: Vec<(f64, &'a Value)>,
}

impl<'a> Lane<'a> {
    /// One pass over `lines`, whose values `values` are, in the same order.
    fn new(lines: &'a [(f64, Value)], values: &'a [Value]) -> Self {
        let mut l = Lane {
            values,
            mentions: Mentions::new(values),
            batched: HashMap::new(),
            pushes: HashMap::new(),
            snapped: HashMap::new(),
            moved: HashMap::new(),
            landed: Vec::new(),
        };
        let changes = |v: &'a Value| {
            v["changes"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
        };
        for (i, (t, v)) in lines.iter().enumerate() {
            read_one();
            match v["event"].as_str() {
                Some("batch") => changes(v).for_each(|c| l.batched.entry(c).or_default().push(v)),
                Some("push") if v["code"] == 0 && v["failed"] != true => {
                    l.pushes.entry(v["batch"].to_string()).or_default().push(*t);
                }
                Some("snapshot") if v["tier"] == "check" => {
                    for c in changes(v) {
                        l.snapped.entry(c).or_default().push(v["id"].to_string());
                    }
                }
                Some("moved") if v["tier"] == "check" => {
                    l.moved
                        .entry(v["id"].to_string())
                        .or_default()
                        .push((i, *t));
                }
                Some("landed") => l.landed.push((*t, v)),
                _ => {}
            }
        }
        l
    }

    /// The time of the first successful push, at or after `after`, of a batch whose `batch` line's `changes` hold `sha`.
    fn pushed(&self, sha: &str, after: f64) -> Option<f64> {
        self.batched
            .get(sha)?
            .iter()
            .filter_map(|b| {
                self.pushes
                    .get(&b["batch"].to_string())?
                    .iter()
                    .inspect(|_| read_one())
                    .find(|t| **t >= after)
                    .copied()
            })
            .reduce(f64::min)
    }

    /// The first `moved` line of the correctness tier, at or after `after`, whose snapshot's `changes` hold `sha`.
    fn moved(&self, sha: &str, after: f64) -> Option<f64> {
        let ids = self.snapped.get(sha)?;
        ids.iter()
            .filter_map(|id| {
                self.moved
                    .get(id)?
                    .iter()
                    .inspect(|_| read_one())
                    .find(|(_, t)| *t >= after)
            })
            .min_by_key(|(i, _)| *i)
            .map(|(_, t)| *t)
    }

    /// The first `landed` line, at or after `after`, listing `sha` as landed.
    fn listed(&self, sha: &str, after: f64) -> Option<f64> {
        self.landed
            .iter()
            .inspect(|_| read_one())
            .find(|(t, v)| {
                *t >= after
                    && v["landed"]
                        .as_array()
                        .is_some_and(|a| a.iter().filter_map(Value::as_str).any(|s| names(sha, s)))
            })
            .map(|(t, _)| *t)
    }
}

/// WHEN THE HAND-IN `h` (handed in at `after`) REACHED MAIN (464 T13), read from the lane's state (`l7r_shared::lane_log`) as well
/// as a batch's push - the earliest of: the successful push of a batch holding it ([`Lane::pushed`]); a `landed` line listing it, or
/// the first `origin/main` that held it ([`Logs::main`], a hand `make land` or the session's carry), either unless the lane's log
/// reads it ejected (`lane_log::ejected`, 461 T136); and, where a later hand-in of its task supersedes it (`lane_log::superseded`),
/// that later one's landing, whose commit carried its work (461 plan D14). Until T13 the push alone was read, so over
/// 2026-11-28T00:49Z to 11-29T00:07Z 69 of 111 origin hand-ins read open: 13 landed by a `landed` line after a push that exited 2,
/// 18 on main by hand, 35 superseded.
fn landed(logs: &Logs, lane: &Lane, all: &[HandIn], h: &HandIn, after: f64) -> Option<f64> {
    let sha = h.commit.as_str();
    let held = [lane.listed(sha, after), logs.main.get(sha).copied()]
        .into_iter()
        .flatten()
        .reduce(f64::min)
        .filter(|_| !lane.mentions.ejected(sha, lane.values));
    // the first later hand-in `superseded` reads as superseding it, asked one candidate at a time so the rule stays lane_log's
    let later = all
        .iter()
        .skip_while(|o| o.commit != h.commit)
        .skip(1)
        .find(|o| superseded(h, &[h.clone(), (*o).clone()]))
        .and_then(|o| landed(logs, lane, all, o, ts(&o.at).unwrap_or(after)));
    [lane.pushed(sha, after), held, later]
        .into_iter()
        .flatten()
        .reduce(f64::min)
}

#[cfg(test)]
thread_local! {
    /// The lane log's lines the counts read on this thread: a test's count of the work a column does (477 T297).
    /// PROCESS: NONE (a test build's counter)
    pub(super) static READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// One lane line read, counted in a test build ([`READ`]); nothing otherwise.
fn read_one() {
    #[cfg(test)]
    READ.set(READ.get() + 1);
}

/// The counts of the setting `setting` over its `pieces` of the window.
#[must_use]
pub fn counts(logs: &Logs, setting: &str, pieces: &[(f64, f64)]) -> Counts {
    let inside = |t: f64| pieces.iter().any(|(a, b)| *a <= t && t < *b);
    let word = |v: &Value, k: &str| v[k].as_str().unwrap_or("").to_owned();
    let staged = setting == "staged";
    let mut c = Counts::default();
    let values: Vec<Value> = logs.lane.iter().map(|(_, v)| v.clone()).collect();
    let lane = Lane::new(&logs.lane, &values);
    let pool: Vec<Value> = logs.pool.iter().map(|(_, v)| v.clone()).collect();
    let all = hand_ins(&pool);
    for (t, v) in logs.pool.iter().filter(|(t, _)| inside(*t)) {
        match v["event"].as_str() {
            Some("done") if v["handed_in"] == true => {
                let (base, sha) = (word(v, "base"), word(v, "commit"));
                if base == "start" || (base == "staged") != staged {
                    continue;
                }
                let landed = match all.iter().find(|h| h.commit == sha) {
                    Some(h) => landed(logs, &lane, &all, h, *t),
                    None => lane.pushed(&sha, *t),
                };
                c.hand_in_to_main.add(*t, landed);
                if staged {
                    let at = lane.moved(&sha, *t);
                    c.to_develop.add(*t, at);
                    if let Some(m) = at {
                        c.to_main.add(m, landed);
                    }
                }
            }
            Some("hand-in-conflict") => c.conflicts_in.push(word(v, "detail")),
            Some("built-on-refused") => c.built_on.push(became(v)),
            _ => {}
        }
    }
    let returned: &[&str] = if staged {
        &["conflict", "carry", "with"]
    } else {
        &["conflict", "carry"]
    };
    for (t, v) in logs.lane.iter().filter(|(t, _)| inside(*t)) {
        match v["event"].as_str() {
            Some("eject") if returned.contains(&word(v, "why").as_str()) => {
                c.returned.push(word(v, "why"));
            }
            Some("built-on-refused") => c.built_on.push(became(v)),
            Some("landed") if v["hold"].is_object() => hold(logs, &lane, (*t, v), &mut c.hold),
            _ => {}
        }
    }
    for (from, to, n) in main_episodes(&logs.pool) {
        if inside(from) {
            c.main_blocked.add(from, to);
            c.main_refusals += n;
        }
    }
    if staged {
        for (_, v) in logs.repairs.iter().filter(|(t, _)| inside(*t)) {
            if v["kind"] == "integrate" && v["why"] == "main" {
                c.returned.push("integrate main".to_owned());
            }
        }
    }
    c
}

/// THE EPISODES OF HANDOUTS REFUSED ON MAIN NOT MERGING ONTO DEVELOP (468 T221), over the whole pool's log so one begun before a
/// window still ends inside it: each from its first `base-refused` line to the `base-cleared` line that ends it (none while it is
/// open), with its refusals; a `base-cleared` line with no refusal open before it ends nothing.
fn main_episodes(pool: &[(f64, Value)]) -> Vec<(f64, Option<f64>, usize)> {
    let mut out: Vec<(f64, Option<f64>, usize)> = Vec::new();
    let mut open = false;
    for (t, v) in pool {
        match v["event"].as_str() {
            Some("base-refused") if open => {
                if let Some(last) = out.last_mut() {
                    last.2 += 1;
                }
            }
            Some("base-refused") => {
                out.push((*t, None, 1));
                open = true;
            }
            Some("base-cleared") if open => {
                if let Some(last) = out.last_mut() {
                    last.1 = Some(*t);
                }
                open = false;
            }
            _ => {}
        }
    }
    out
}

/// What became of a `built-on-refused` line's tree: its `became`, else "not yet handed in".
fn became(v: &Value) -> String {
    v["became"]
        .as_str()
        .unwrap_or("not yet handed in")
        .to_owned()
}

/// A `landed` line ended by a hold: counted where it is the FIRST batch that hold ended (its `rows` and first held change), from
/// its batch's `owed` line (else the `landed` line) to the held change's landing or its `integrate` entry (`why` `hold`).
fn hold(logs: &Logs, lane: &Lane, (t, v): (f64, &Value), span: &mut Span) {
    let h = &v["hold"];
    let Some(first) = h["held"].get(0).and_then(Value::as_str) else {
        return;
    };
    let earlier = logs.lane.iter().any(|(u, x)| {
        *u < t
            && x["event"] == "landed"
            && x["hold"]["rows"] == h["rows"]
            && x["hold"]["held"].get(0) == h["held"].get(0)
    });
    if earlier {
        return;
    }
    let from = logs
        .lane
        .iter()
        .find(|(u, x)| *u >= t && x["event"] == "owed" && x["batch"] == v["batch"])
        .map_or(t, |(u, _)| *u);
    let integrated = logs
        .repairs
        .iter()
        .find(|(u, x)| {
            *u >= from
                && x["kind"] == "integrate"
                && x["why"] == "hold"
                && (holds(x, "held", first) || holds(x, "ejected", first) || x["change"] == first)
        })
        .map(|(u, _)| *u);
    let end = [lane.pushed(first, from), integrated]
        .into_iter()
        .flatten()
        .reduce(f64::min);
    span.add(from, end);
}
