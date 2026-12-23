// THE UNITS A QUEUE'S ARBITER RULINGS CLOSED, ANSWERED AT ITS END (477 T534): `record record-owed --ruled-since <epoch>`, run by a
// page-session queue's end before its filing (`l7r_gate_pages`' `runner/work.rs`). Each ruling noted in the common directory's
// `arbiter-ruled.jsonl` at or after `<epoch>` (the queue's start) is read from its feature's `arbiter.jsonl` - the tree's own and the
// coordinator's, where a ruling is recorded whatever tree asked (`l7r_check_rounds::checks::arbiter::rulings_at`) - and an ACCEPT closes:
// a round's ruling its `<check>|q:<NNNN>` unit, an ask's each `round:<check>|q:<NNNN>@<n>` its words name in full. A closed unit is
// answered as `make record-checked REASON=` answers one (`answers::answer`, the bypass log the reason's record) where it is still
// owed, the ruled round read it - the latest batch of dispatches of the ruled check on its question between the queue's start and
// the ruling, from the dispatch log `checks-open.json` - and its fingerprint now is the one it held at the last commit at or before
// the ruling (its block unedited since); any other is said and left owed.
//
// WHY: 487's queue 1 (4 units) and queue 2 (22 units) each ended with the units its rulings closed still unanswered, so the lane's
// RECORD GATE refused the next batch on them, and each was recorded by hand from the rulings (2026-12-14). A continue lets a round
// run and closes nothing; a unit no round read had no round to accept (ask:487-c2-round3-pages-tree: ball-1848 "is still owed its
// own source-reader dispatch"); "a later edit to either block owes its checks again" (ask:487-source-reader-0360-cap).

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::iso::epoch;
use l7r_base::pyjson::py_text;
use l7r_check_rounds::checks::arbiter::{rulings_at, unit_of};
use serde_json::Value;

use super::answers::{answer, bypass_log, unanswered_in, Named};
use super::{fingerprints_at, units_in, FAMILIES};
use crate::record::delta::Delta;
use crate::record::repo::{git, Fail};
use crate::record::units::{question, re};
use crate::Reply;

// A round trigger named in full in an ask's words.
static ROUND: LazyLock<Regex> = LazyLock::new(|| re(r"round:[a-z]+(?:-[a-z]+)*\|q:\d{4}@\d+"));

// One unit a ruling closed: its check and question, the ruling's trigger and the time it was ruled.
struct Closing {
    check: String,
    q: String,
    trigger: String,
    utc: String,
}

// The `(feature, trigger)` of each ruling noted at or after `since` in the common directory's `arbiter-ruled.jsonl`.
fn noted(root: &Path, since: f64) -> Vec<(String, String)> {
    let path = l7r_check_rounds::checks::common_dir(root).join(l7r_check_rounds::checks::RULED);
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|r| {
            r.get("t")
                .and_then(Value::as_f64)
                .is_some_and(|t| t >= since)
        })
        .map(|r| (field(&r, "feature"), field(&r, "trigger")))
        .collect()
}

fn field(row: &Value, key: &str) -> String {
    row.get(key).map(py_text).unwrap_or_default()
}

// Every unit an ACCEPT of this queue closed.
fn closings(root: &Path, since: f64) -> Vec<Closing> {
    let mut out = Vec::new();
    for (feature, trigger) in noted(root, since) {
        let rows = rulings_at(root, &l7r_gate_core::spec_dir::dir(root, &feature));
        let Some(row) = rows
            .get(&trigger)
            .filter(|r| field(r, "ruling") == "accept")
        else {
            continue;
        };
        let closed: Vec<String> = if trigger.starts_with("round:") {
            vec![trigger.clone()]
        } else {
            ROUND
                .find_iter(&field(row, "asked"))
                .map_while(Result::ok)
                .map(|m| m.as_str().to_owned())
                .collect()
        };
        for round in closed {
            if let Some((check, q)) = unit_of(&round).split_once("|q:") {
                out.push(Closing {
                    check: check.to_owned(),
                    q: q.to_owned(),
                    trigger: trigger.clone(),
                    utc: field(row, "utc"),
                });
            }
        }
    }
    out
}

// The most a dispatch of the ruled round stands apart from the next of it, in seconds: a round is one batch of dispatches, sent
// together (487's source-reader rounds on q:0361 at 12:52:07-12:55:33 and 15:16:57-15:17:26, 2026-12-14, the dispatch log), so the
// ruled round is the latest dispatch before the ruling and every one within this of the one after it. GUESS: no measured bound.
// PROCESS: GUESS
const ROUND_GAP_S: f64 = 600.0;

// The units the ruled round read: the latest batch of dispatches of `check` on question `q` between `since` and `until` (the
// common directory's dispatch log, `checks-open.json`, each dispatch's owed units), as [`ROUND_GAP_S`] joins them.
fn covered(root: &Path, check: &str, q: &str, since: f64, until: f64) -> HashSet<String> {
    let state = l7r_check_rounds::checks::state_path(&root.to_string_lossy())
        .map(|p| l7r_check_rounds::checks::store::load_all(&p))
        .unwrap_or_default();
    let subject = format!("q:{q}");
    let mut sent: Vec<(f64, &Value)> = state
        .get("dispatches")
        .and_then(Value::as_object)
        .into_iter()
        .flat_map(|d| d.values())
        .filter(|d| field(d, "check") == check)
        .filter(|d| {
            d.get("subjects")
                .and_then(Value::as_array)
                .is_some_and(|s| s.iter().any(|v| v.as_str() == Some(subject.as_str())))
        })
        .filter_map(|d| d.get("t").and_then(Value::as_f64).map(|t| (t, d)))
        .filter(|(t, _)| *t >= since && *t <= until)
        .collect();
    sent.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut round = Vec::new();
    for (t, d) in sent {
        if round
            .last()
            .is_some_and(|(last, _): &(f64, &Value)| last - t > ROUND_GAP_S)
        {
            break;
        }
        round.push((t, d));
    }
    round
        .iter()
        .flat_map(|(_, d)| {
            d.get("owed")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
        })
        .filter_map(|o| {
            o.as_str()
                .map(|s| s.split(" - ").next().unwrap_or(s).trim().to_owned())
        })
        .collect()
}

// `{slug: fingerprint}` of the units as they stood at the last commit at or before `utc`, or None where no commit stands there.
fn at_ruling(delta: &mut Delta, utc: &str) -> Result<Option<HashMap<String, String>>, Fail> {
    let rev = git(
        delta.root(),
        &["rev-list", "-1", &format!("--before={utc}"), "HEAD"],
    );
    let rev = rev.trim();
    if rev.is_empty() {
        return Ok(None);
    }
    fingerprints_at(delta, rev).map(Some)
}

// `record record-owed --ruled-since <epoch>`: the units this queue's ACCEPTs closed, answered; what was left owed, said.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn run(root: &Path, since: &str) -> Result<Reply, Fail> {
    let Ok(since) = since.parse::<f64>() else {
        return Ok(Reply {
            stdout: String::new(),
            stderr: format!("_record_owed: --ruled-since takes the queue's start in epoch seconds, not {since}\n"),
            code: 2,
        });
    };
    let closings = closings(root, since);
    if closings.is_empty() {
        return Ok(said(
            "ruled: no round-arbiter ACCEPT of this queue closes a record unit\n".to_owned(),
        ));
    }
    let delta = &mut Delta::new(root);
    let rows = units_in(delta, None, None, &FAMILIES, "")?;
    let owed = unanswered_in(delta, rows)?;
    let mut out = String::new();
    // per check, the subjects each trigger closed: one answer a check, one reason a trigger
    let mut by_check: BTreeMap<String, BTreeMap<String, BTreeSet<String>>> = BTreeMap::new();
    for c in &closings {
        let ran = covered(root, &c.check, &c.q, since, epoch(&c.utc));
        let then = at_ruling(delta, &c.utc)?;
        for u in owed
            .iter()
            .filter(|u| u.check() == c.check && question(u.subject()) == c.q)
        {
            let left = if ran.contains(&u.slug) {
                match &then {
                    None => Some("no commit stands at or before the ruling"),
                    Some(fps) if fps.get(&u.slug) != Some(&u.fingerprint) => {
                        Some("its text was edited since the ruling")
                    }
                    Some(_) => None,
                }
            } else {
                Some("the ruled round, the latest dispatches of its check on its question before the ruling, did not read it")
            };
            if let Some(why) = left {
                let _ = writeln!(
                    out,
                    "ruled: {} left owed under {} - {why}",
                    u.slug, c.trigger
                );
                continue;
            }
            by_check
                .entry(c.check.clone())
                .or_default()
                .entry(c.trigger.clone())
                .or_default()
                .insert(u.subject().to_owned());
        }
    }
    for (check, triggers) in by_check {
        for (trigger, subjects) in triggers {
            let kind = subjects.iter().cloned().collect::<Vec<_>>().join(",");
            let named = Named {
                q: "",
                notes: "",
                key: "",
                kind: &kind,
            };
            let result = format!("closed by the round arbiter's {trigger} (accept)");
            let done = answer(root, &check, &result, "", &named, "")?;
            bypass_log(
                root,
                "record-checked",
                &format!(
                    "{check} on {}: {trigger} (accept), the page-session queue's end (477 T534)",
                    done.join(" ")
                ),
            )?;
            let _ = writeln!(out, "ruled: {trigger} answered {}", done.join(" "));
        }
    }
    Ok(said(out))
}

fn said(stdout: String) -> Reply {
    Reply {
        stdout,
        stderr: String::new(),
        code: 0,
    }
}
