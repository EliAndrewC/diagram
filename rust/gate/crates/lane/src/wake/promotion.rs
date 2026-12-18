// THE PROMOTION'S HEARTBEAT (feature 477 T104): the lane's heartbeat (464 T160, `l7r_shared::lane_wake::heartbeat`) watches
// `origin/main` alone, so a correctness tier that stops taking snapshots while `staging` stands ahead of `develop` wakes no one.
// From 13:51Z to past 14:50Z on 2026-12-07 the tier took no snapshot after check-1636 while `staging` stood 70 commits ahead of
// `develop` and its runner rebuilt in place 10 times (`l7r-lane/lane.jsonl`, the 26 `stop`/`start` pairs and 50 rebuilds between
// check-1636 and check-1637 at 15:00:52Z), and the GM had to notice it. And the same day the lane sat with hand-ins waiting on a
// repair no builder could be briefed for (r329, 477 T108). So, in `make lane-wait` beside the heartbeat, two more stalls are said as
// `owed` lines, which end the wait and which the prompt hook (`clone-sync-hooks`, by the read mark) shows as it shows every one:
//
// - THE TIER FROZEN ([`frozen`]): `staging` ahead of `develop` and no `snapshot` line of the tier for [`FROZEN_S`], its clock the
//   later of the tier's last snapshot and the oldest waiting change's commit time (the heartbeat's reading of 468 T145: a change
//   carried keeps the time it was made, so an old one reads older - a wake early, never one missed). Its line names the oldest wait
//   and why the tier stands, read from the tier's own lines since that snapshot: its runner not running, a snapshot unfinished or
//   ended red, a cut that waits on a repair, a repair it owes, its runner's restarts. Said once a ceiling the freeze lasts, keyed by
//   the clock's start and the ceiling's count ([`FROZEN`]; not `develop`'s tip, which a filing moves, 477 T486).
// - A REPAIR NO BUILDER HOLDS ([`unheld`]): an open repair entry no pool tree holds and the lane's runner does not own, filed
//   [`UNHELD_S`] or more ago, with why `make builder-next` passes it over (or `ready` where it does not). Said once a repair: a repair
//   set aside on purpose would otherwise wake the session each ceiling, and the GM's question is the one wake ([`UNHELD`]). The
//   open entries are asked at most once each [`ASK_S`]: `repairs::offer` reads the lane's and the pool's logs.
//
// Both are asked only where nothing is stranded and the heartbeat said nothing, as the heartbeat is (464 T169).

use std::path::Path;

use serde_json::{json, Value};

use crate::log;
use crate::snapshot::TIER;

// GUESS knob (`LANE_TIER_FROZEN_S`, 477 T104): how long the correctness tier may take no snapshot while `staging` stands ahead of
// `develop` before the wait says so, and the period it is said again. WHY half an hour: of the tier's 1,725 `run` lines (2026-11-29
// to 2026-12-07, read 2026-12-07) a snapshot ran a median 1.2 minutes, 10.4 at the 95th percentile, 78.5 the longest; with
// `check-tier-wait-s` at 0 a healthy tier starts one within a poll of `staging` moving, so 30 minutes is three times the 95th
// percentile's run - and the freeze of 2026-12-07 would have been said by 14:21Z, half an hour before the GM saw it.
// PROCESS: GUESS
pub const FROZEN_S: f64 = 30.0 * 60.0;
// The knob's variable.
pub const FROZEN_KNOB: &str = "LANE_TIER_FROZEN_S";
// GUESS knob (`LANE_REPAIR_UNHELD_S`, 477 T104): how long an open repair entry may stand with no builder's tree holding it before
// the wait says so. WHY half an hour: of 280 entries briefed (`repairs.jsonl` against the pool log's `brief` lines, 2026-11-26 to
// 2026-12-07, read 2026-12-07) the brief came a median 1 minute after the filing, 11 at the 90th percentile.
// PROCESS: GUESS
pub const UNHELD_S: f64 = 30.0 * 60.0;
// The knob's variable.
pub const UNHELD_KNOB: &str = "LANE_REPAIR_UNHELD_S";
// GUESS: the least seconds between two askings of the open repairs ([`Watch::unheld`]), which read two logs and some git; a repair
// waits its [`UNHELD_S`] anyway, so a minute more is nothing.
// PROCESS: GUESS
pub const ASK_S: f64 = 60.0;
// The `why` of the frozen tier's `owed` line, the key - with `since` and `period` - of "said once a ceiling" (477 T486: not
// `develop`, which a spec-only filing moves under one freeze - its 30-minute ceiling of 2026-12-13 14:04Z was said four times).
pub const FROZEN: &str = "frozen";
// What an unheld repair `make builder-next` would offer is said to wait on.
pub const READY: &str = "ready: no builder briefed for it";
// The `why` of the unheld repairs' `owed` line, its `repairs` the key of "said once a repair".
pub const UNHELD: &str = "unheld";

// What the wait asks for these wakes, handed in so a test drives them.
#[derive(Clone, Copy)]
pub struct Watch<'a> {
    // [`FROZEN_S`], or its knob.
    pub frozen_s: f64,
    // [`UNHELD_S`], or its knob.
    pub unheld_s: f64,
    // Whether the correctness tier's runner holds its lock.
    pub tier_alive: &'a dyn Fn() -> bool,
    // The open repair entries no builder holds and the lane's runner does not own, each id with why ([`unheld_of`]).
    pub unheld: &'a dyn Fn() -> Vec<(String, String)>,
}

// A change `staging` holds that `develop` does not: its sha, commit time (seconds) and subject.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub sha: String,
    pub at: f64,
    pub subject: String,
}

// `git -C common <args>`'s stdout, none where it fails.
fn git(common: &Path, args: &[&str]) -> Option<String> {
    let out = l7r_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(common)
            .args(args),
    )
    .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

// `develop`'s tip and the first-parent chain `develop..staging` under `common`, oldest first; none where either branch is missing.
#[must_use]
pub fn ahead(common: &Path) -> Option<(String, Vec<Change>)> {
    let develop = git(
        common,
        &["rev-parse", "-q", "--verify", "refs/heads/develop^{commit}"],
    )?;
    let range = "refs/heads/develop..refs/heads/staging";
    let chain = git(
        common,
        &[
            "log",
            "--first-parent",
            "--reverse",
            "--format=%H%x09%ct%x09%s",
            range,
            "--",
        ],
    )?;
    let changes = chain
        .lines()
        .filter_map(|l| {
            let mut f = l.splitn(3, '\t');
            let (sha, at, subject) = (
                f.next()?,
                f.next()?.parse().ok()?,
                f.next().unwrap_or_default(),
            );
            Some(Change {
                sha: sha.to_owned(),
                at,
                subject: subject.to_owned(),
            })
        })
        .collect();
    Some((develop.trim().to_owned(), changes))
}

// A line's `utc` as epoch seconds.
fn at(l: &Value) -> Option<f64> {
    l7r_shared::iso::parse(l["utc"].as_str()?)
}

// The first ten characters of a sha.
fn short(s: &str) -> &str {
    s.get(..10).unwrap_or(s)
}

// The index of the tier's last `snapshot` line of `full` (the lane's log whole, the tier's lines kept).
fn last_snapshot(full: &[Value]) -> Option<usize> {
    full.iter()
        .rposition(|l| l["event"] == "snapshot" && l["tier"] == TIER)
}

// Why the tier stands, read from its lines of `full` since its last snapshot (all of them where it took none) and its runner.
fn why(full: &[Value], tier_alive: bool, now: f64) -> Vec<String> {
    let last = last_snapshot(full);
    let after: Vec<&Value> = full[last.map_or(0, |i| i + 1)..]
        .iter()
        .filter(|l| l["tier"] == TIER)
        .collect();
    let mut why = Vec::new();
    if !tier_alive {
        why.push(
            "the correctness tier's runner is not running (make lane-start starts it)".to_owned(),
        );
    }
    if let Some(s) = last.map(|i| &full[i]) {
        let id = s["id"].as_str().unwrap_or_default();
        let run = after
            .iter()
            .rev()
            .find(|l| l["event"] == "run" && l["id"] == id);
        match run {
            None => why.push(format!(
                "its snapshot {id} has not finished ({:.0} minutes since it started; its attempt file l7r-lane/attempts/{id}.log)",
                at(s).map_or(0.0, |t| (now - t) / 60.0)
            )),
            Some(r) if r["red"].as_array().is_some_and(|a| !a.is_empty()) => why.push(format!(
                "its snapshot {id} ended red ({}) and was not run again",
                r["red"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")
            )),
            Some(_) => {}
        }
    }
    if let Some(w) = after.iter().rev().find(|l| l["event"] == "waits") {
        why.push(format!(
            "its snapshot is cut short at {}, which waits on repair {}",
            short(w["change"].as_str().unwrap_or_default()),
            w["repair"].as_str().unwrap_or("?")
        ));
    }
    let mut owes: Vec<String> = Vec::new();
    for o in after.iter().filter(|l| l["event"] == "owed") {
        let said = match o["repair"].as_str() {
            Some(r) => format!("repair {r} ({})", o["why"].as_str().unwrap_or("?")),
            None => o["why"].as_str().unwrap_or("?").to_owned(),
        };
        if !owes.contains(&said) {
            owes.push(said);
        }
    }
    if !owes.is_empty() {
        why.push(format!("it owes {}", owes.join(", ")));
    }
    let starts = after.iter().filter(|l| l["event"] == "start").count();
    if starts > 0 {
        why.push(format!(
            "its runner started {starts} time(s) since with no snapshot taken"
        ));
    }
    if why.is_empty() {
        why.push("no line of the tier says why".to_owned());
    }
    why
}

// The frozen tier's `owed` fields at `now` where one is owed: `changes` (`develop..staging`, oldest first, `develop` at `develop`)
// not empty, no snapshot of the tier in `full` for `bound` seconds - counted from the later of its last snapshot and the oldest
// change's commit time - and this ceiling of this freeze not yet said.
#[must_use]
pub fn frozen(
    full: &[Value],
    develop: &str,
    changes: &[Change],
    tier_alive: bool,
    now: f64,
    bound: f64,
) -> Option<Value> {
    let oldest = changes.first()?;
    let snap = last_snapshot(full).map(|i| &full[i]);
    let since = snap.and_then(at).map_or(oldest.at, |t| t.max(oldest.at));
    let quiet = now - since;
    if quiet < bound {
        return None;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "quiet >= bound > 0 here, so the floored ratio is a small positive count"
    )]
    let period = (quiet / bound).floor() as u64;
    let said = full.iter().any(|l| {
        l["event"] == "owed"
            && l["why"] == FROZEN
            && l["period"] == period
            && l["since"].as_f64() == Some(since)
    });
    if said {
        return None;
    }
    let last = snap.map_or("none in the log".to_owned(), |s| {
        format!(
            "its last {} at {}",
            s["id"].as_str().unwrap_or("?"),
            s["utc"].as_str().unwrap_or("?")
        )
    });
    let subject: String = oldest.subject.chars().take(60).collect();
    let line = format!(
        "lane: the correctness tier has taken no snapshot for {:.0} minutes ({last}) while staging stands {} commit(s) ahead of develop ({}) - the oldest waiting: {} {subject} ({:.0} minutes); why: {} - make lane shows its state; this line comes again each {:.0} minutes the freeze lasts (477 T104)",
        quiet / 60.0,
        changes.len(),
        short(develop),
        short(&oldest.sha),
        (now - oldest.at) / 60.0,
        why(full, tier_alive, now).join("; "),
        bound / 60.0
    );
    Some(json!({"why": FROZEN, "develop": develop, "since": since, "period": period, "line": line}))
}

// The unheld repairs' `owed` fields at `now` where one is owed: each of `open` (id, why it is not held) whose first entry in
// `entries` (`repairs.jsonl`) was filed `bound` seconds or more ago and that no [`UNHELD`] line of `lane` has named. An entry whose
// filing time does not read is not said.
#[must_use]
pub fn unheld(
    entries: &[Value],
    open: &[(String, String)],
    lane: &[Value],
    now: f64,
    bound: f64,
) -> Option<Value> {
    let said = |id: &str| {
        lane.iter().any(|l| {
            l["event"] == "owed"
                && l["why"] == UNHELD
                && l["repairs"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|r| r == id))
        })
    };
    let due: Vec<(&str, f64, &str)> = open
        .iter()
        .filter(|(id, _)| !said(id))
        .filter_map(|(id, why)| {
            let filed = entries
                .iter()
                .find(|e| e["repair"] == id.as_str())
                .and_then(at)?;
            (now - filed >= bound).then_some((id.as_str(), now - filed, why.as_str()))
        })
        .collect();
    if due.is_empty() {
        return None;
    }
    let named: Vec<String> = due
        .iter()
        .map(|(id, age, why)| format!("{id} (filed {:.0} minutes ago; {why})", age / 60.0))
        .collect();
    let said_line = format!(
        "lane: {} repair(s) owed with no builder holding them past {:.0} minutes: {} - make builder-next names what can be handed out, make lane lists the lane's repairs (477 T104)",
        due.len(),
        bound / 60.0,
        named.join(", ")
    );
    let ids: Vec<&str> = due.iter().map(|(id, _, _)| *id).collect();
    Some(json!({"why": UNHELD, "repairs": ids, "line": said_line}))
}

// Whether the correctness tier's runner is alive under `common`: its lock held ([`Watch::tier_alive`]).
pub fn tier_alive_of(common: &Path) -> impl Fn() -> bool + '_ {
    move || l7r_shared::lane_wake::lock_held(common, l7r_shared::lane_wake::CHECK_LOCK)
}

// The open repair entries under `common` no builder's tree holds and the lane's runner does not own (`repairs::offer` over the
// pool's held trees), each id with why it is passed over - `ready` where `make builder-next` would offer it.
pub fn unheld_of(common: &Path) -> impl Fn() -> Vec<(String, String)> + '_ {
    use l7r_shared::builder_queue::repairs::{offer, RUNNER_DUE, RUNNER_OWNS};
    move || {
        let held: Vec<_> = l7r_shared::builder_pool::read(common)
            .into_iter()
            .filter(|t| !t.free())
            .collect();
        let o = offer(common, &held);
        // one chain over both, so every closure runs on any one entry: a ready one's words pass the filter
        let ready = o.ready.into_iter().map(|r| (r, READY.to_owned()));
        ready
            .chain(o.passed)
            .filter(|(_, w)| !w.starts_with("in flight") && w != RUNNER_OWNS && w != RUNNER_DUE)
            .map(|(r, w)| (r.id, w))
            .collect()
    }
}

// The repair entries of `repairs.jsonl` under `common`.
fn entries(common: &Path) -> Vec<Value> {
    log::lines_of(&common.join(log::DIR).join(crate::repairs::FILE))
}

// One poll's step ([`super::wait`]'s, after the heartbeat): the frozen tier's line, else the unheld repairs' (asked where
// [`ASK_S`] has passed since `asked`, which it moves), written to the lane's log as an `owed` line; whether one was.
//
// # Errors
//
// The line that could not be written.
pub fn step(
    common: &Path,
    p: &Watch,
    full: &[Value],
    now: f64,
    asked: &mut f64,
) -> Result<bool, String> {
    let mut fields = ahead(common).and_then(|(develop, changes)| {
        frozen(full, &develop, &changes, (p.tier_alive)(), now, p.frozen_s)
    });
    if fields.is_none() && now - *asked >= ASK_S {
        *asked = now;
        fields = unheld(&entries(common), &(p.unheld)(), full, now, p.unheld_s);
    }
    let Some(mut fields) = fields else {
        return Ok(false);
    };
    // 477 T750: under a recorded lane hold the tier resting is the hold working - the line kept, waking no one
    if super::stopped(common) {
        fields[l7r_shared::lane_wake::INFO] = serde_json::json!(true);
    }
    log::append(
        common,
        &l7r_gate_core::record::repo::utc_now(),
        "owed",
        &fields,
    )?;
    Ok(true)
}

#[cfg(test)]
mod tests;
