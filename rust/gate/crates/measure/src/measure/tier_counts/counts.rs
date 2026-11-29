//! The counts of one setting's pieces of the window (the parent module's doc, "THE COUNTS").

use serde_json::Value;

use super::super::events::fixed;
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
}

/// Whether `v[key]` is an array holding the text `sha`.
fn holds(v: &Value, key: &str, sha: &str) -> bool {
    v[key]
        .as_array()
        .is_some_and(|a| a.iter().any(|x| x.as_str() == Some(sha)))
}

/// The time of the first successful push, at or after `after`, of a batch whose `batch` line's `changes` hold `sha`.
fn pushed(lane: &[(f64, Value)], sha: &str, after: f64) -> Option<f64> {
    lane.iter()
        .filter(|(_, v)| v["event"] == "batch" && holds(v, "changes", sha))
        .filter_map(|(_, b)| {
            lane.iter()
                .find(|(t, v)| {
                    *t >= after
                        && v["event"] == "push"
                        && v["batch"] == b["batch"]
                        && v["code"] == 0
                        && v["failed"] != true
                })
                .map(|(t, _)| *t)
        })
        .reduce(f64::min)
}

/// The first `moved` line of the correctness tier, at or after `after`, whose snapshot's `changes` hold `sha`.
fn moved(lane: &[(f64, Value)], sha: &str, after: f64) -> Option<f64> {
    lane.iter()
        .filter(|(t, v)| *t >= after && v["event"] == "moved" && v["tier"] == "check")
        .find(|(_, m)| {
            lane.iter().any(|(_, s)| {
                s["event"] == "snapshot"
                    && s["tier"] == "check"
                    && s["id"] == m["id"]
                    && holds(s, "changes", sha)
            })
        })
        .map(|(t, _)| *t)
}

/// The counts of the setting `setting` over its `pieces` of the window.
#[must_use]
pub fn counts(logs: &Logs, setting: &str, pieces: &[(f64, f64)]) -> Counts {
    let inside = |t: f64| pieces.iter().any(|(a, b)| *a <= t && t < *b);
    let word = |v: &Value, k: &str| v[k].as_str().unwrap_or("").to_owned();
    let staged = setting == "staged";
    let mut c = Counts::default();
    for (t, v) in logs.pool.iter().filter(|(t, _)| inside(*t)) {
        match v["event"].as_str() {
            Some("done") if v["handed_in"] == true => {
                let (base, sha) = (word(v, "base"), word(v, "commit"));
                if base == "start" || (base == "staged") != staged {
                    continue;
                }
                let landed = pushed(&logs.lane, &sha, *t);
                c.hand_in_to_main.add(*t, landed);
                if staged {
                    let at = moved(&logs.lane, &sha, *t);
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
                c.returned.push(word(v, "why"))
            }
            Some("built-on-refused") => c.built_on.push(became(v)),
            Some("landed") if v["hold"].is_object() => hold(logs, (*t, v), &mut c.hold),
            _ => {}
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

/// What became of a `built-on-refused` line's tree: its `became`, else "not yet handed in".
fn became(v: &Value) -> String {
    v["became"]
        .as_str()
        .unwrap_or("not yet handed in")
        .to_owned()
}

/// A `landed` line ended by a hold: counted where it is the FIRST batch that hold ended (its `rows` and first held change), from
/// its batch's `owed` line (else the `landed` line) to the held change's landing or its `integrate` entry (`why` `hold`).
fn hold(logs: &Logs, (t, v): (f64, &Value), span: &mut Span) {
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
    let end = [pushed(&logs.lane, first, from), integrated]
        .into_iter()
        .flatten()
        .reduce(f64::min);
    span.add(from, end);
}
