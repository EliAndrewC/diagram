//! WAS THE WAKE RIGHT? (477 T398: every wake recorded and later judged correct or not - the session's words in T398's brief of
//! 2026-12-12, relaying additions after RN-188 that 477's request.md does not hold): a wake of the
//! coordinator watchdog is CORRECT where the session acted within the window after it (`LANE_WATCHDOG_ACT_S`) - an item of the owed
//! list closed (its `done` stamp in the window), a builder briefed (a `brief` line of the pool's log in the window), a task filed
//! (a commit on `develop` or `staging` adding an open box to a feature's `tasks.md`, its commit time in the window - a filing is
//! among the acts that brief listed, "a dispatch, a filing, an owed item closed", the session's words, not the GM's), or the
//! lane's owed dispatch the wake named made (the clone's event
//! logs hold it since the wake). A wake whose window has not passed is pending, judged by no rule yet. A filing is read once
//! committed (`make file-staged`), so one committed after the window counts as none - the share a floor; a tick adds no open box
//! and is none.

use std::path::Path;

use serde_json::Value;

use super::{lines, stamp};

/// The commit times (epoch seconds) of the commits on `develop` and `staging` under `common` from `since` to `until` that add an
/// open box (`- [ ] T<n>`) to a feature's `tasks.md`: the session's filings. None where git reads none.
fn filings(common: &Path, since: f64, until: f64) -> Vec<f64> {
    let (since, until) = (
        format!("--since=@{since:.0}"),
        format!("--until=@{until:.0}"),
    );
    let mut git = std::process::Command::new("git");
    git.arg("-C").arg(common).args([
        "log",
        "--no-merges",
        "-p",
        "-U0",
        "--format=commit-at %ct",
        &since,
        &until,
        "--ignore-missing",
        "develop",
        "staging",
        "--",
        "specs/*/tasks.md",
    ]);
    let out = l7r_shared::spawn::output(&mut git)
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    let mut at = 0.0;
    let mut found = Vec::new();
    for l in out.lines() {
        if let Some(t) = l.strip_prefix("commit-at ") {
            at = t.parse().unwrap_or_default();
        } else if l.starts_with("+- [ ] T") {
            found.push(at);
        }
    }
    found
}

/// Whether the session acted in `window` (epoch seconds, inclusive) under `common` (the event logs in `events`), `filed` the
/// filings' times, the wake's dispatch `bundle` (if any).
fn acted(
    common: &Path,
    events: &Path,
    window: (f64, f64),
    filed: &[f64],
    bundle: Option<&str>,
) -> bool {
    let (from, to) = (stamp(window.0), stamp(window.1));
    let within = |v: &Value, key: &str| {
        let at = v[key].as_str().unwrap_or_default();
        !at.is_empty() && from.as_str() <= at && at <= to.as_str()
    };
    let read = |file: &Path| -> Vec<Value> {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        text.lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect()
    };
    let closed = read(&common.join(l7r_shared::owed_due::FILE))
        .iter()
        .any(|r| within(r, "done"));
    let briefed = || {
        read(&common.join(l7r_shared::builder_queue::LOG))
            .iter()
            .any(|r| r["event"] == "brief" && within(r, "utc"))
    };
    let filing = || filed.iter().any(|&f| window.0 <= f && f <= window.1);
    let dispatched =
        || bundle.is_some_and(|b| l7r_shared::lane_wake::owed::logged(events, b, &from));
    closed || briefed() || filing() || dispatched()
}

/// The report over the watchdog's log under `common` at `now` (the event logs in `events`), `act_s` the window: the wakes judged and the share correct, each
/// kind's count, the wakes pending and the stops recorded.
#[must_use]
/// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake` - The coordinating session never ends a turn with work owed and nothing set to wake it
pub fn report(common: &Path, events: &Path, act_s: f64, now: f64) -> Vec<String> {
    let all = lines(common);
    let stops = all.iter().filter(|l| l["event"] == "stop").count();
    let freed = all
        .iter()
        .filter(|l| l["event"] == super::heal::EVENT)
        .count();
    let (mut judged, mut correct, mut pending) = (0_usize, 0_usize, 0_usize);
    let mut kinds: Vec<(String, usize, usize)> = Vec::new();
    let wakes: Vec<&Value> = all.iter().filter(|l| l["event"] == "wake").collect();
    let first = wakes
        .iter()
        .map(|w| w["t"].as_f64().unwrap_or_default())
        .fold(now, f64::min);
    let filed = filings(common, first, now);
    for w in wakes {
        let t = w["t"].as_f64().unwrap_or_default();
        if now < t + act_s {
            pending += 1;
            continue;
        }
        let found = w["found"].as_array().cloned().unwrap_or_default();
        let bundle = found.iter().find_map(|f| f["evidence"]["bundle"].as_str());
        let right = acted(common, events, (t, t + act_s), &filed, bundle);
        judged += 1;
        correct += usize::from(right);
        for f in &found {
            let kind = f["kind"].as_str().unwrap_or("?").to_owned();
            match kinds.iter_mut().find(|(k, ..)| *k == kind) {
                Some((_, n, c)) => {
                    *n += 1;
                    *c += usize::from(right);
                }
                None => kinds.push((kind, 1, usize::from(right))),
            }
        }
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "counts of wakes, far below 2^52"
    )]
    let share = if judged == 0 {
        0.0
    } else {
        100.0 * correct as f64 / judged as f64
    };
    let mut out = vec![format!(
        "watchdog: {judged} wake(s) judged, {correct} correct ({share:.0}%); {pending} pending (inside the {act_s:.0} s window); {stops} stop(s) recorded; {freed} tree(s) freed by the watch itself"
    )];
    out.extend(
        kinds
            .iter()
            .map(|(k, n, c)| format!("  {k}: {c} of {n} correct")),
    );
    out.push("watchdog: correct = the session acted within the window (LANE_WATCHDOG_ACT_S) - an owed item closed, a builder briefed, a filing, or the owed dispatch made".to_owned());
    out
}
