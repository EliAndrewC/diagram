// Whether a wake of the coordinator's watchdog was right, for `make watchdog-report`. A wake is correct where the session acted
// within the window after it (`LANE_WATCHDOG_ACT_S`):
//
// - it closed an item of the owed list (the item's `done` stamp);
// - it briefed a builder (a `brief` line of the pool's log);
// - it filed a task (a commit on `develop` or `staging` that adds an open box to a feature's `tasks.md`, or a task's own file, by its
//   commit time); or
// - it made the dispatch the wake named (the clone's event logs hold it since the wake).
//
// The runner and its builders brief and file at all hours, so nearly every wake has one of those in its window: 5 of the 8 of 2026-12-28 from
// 12:00Z to 14:00Z had a brief and nothing of the session's. The wakes an hour that nobody acted on ([`idle_rate`]) go by the first and
// the last of the four alone, so a wake the session answered otherwise is counted there: it may read too high, never too low for that.
//
// A wake whose window has not passed is pending and not judged. A filing is seen only once it is committed (`make file-staged`),
// so one committed after the window counts as no act, and the share reported is a lower bound.

use std::path::Path;

use karo_gate_core::scatter;
use karo_records::features::task_diff;
use serde_json::Value;

use super::{lines, stamp};

// The commit times (epoch seconds) of the commits on `develop` and `staging` under `common` from `since` to `until` that add an
// open box (`- [ ] T<n>`) to a feature's `tasks.md`, or a task's own file to its `tasks/`: the session's filings. None where git reads
// none.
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
        "--no-renames",
        "--format=commit-at %ct",
        &since,
        &until,
        "--ignore-missing",
        "develop",
        "staging",
        "--",
    ]);
    // the `tasks.md` and the task files of every feature, open or closed, and the standalone tasks' files
    git.args(karo_gate_core::spec_dir::pathspecs("tasks.md"));
    git.args(karo_gate_core::spec_dir::pathspecs(task_diff::FILES[0]));
    git.arg(task_diff::STANDALONE_FILES[0]);
    let out = karo_os::spawn::output(&mut git)
        .map(|o| task_diff::as_lines(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default();
    let mut at = 0.0;
    let mut found = Vec::new();
    for l in out.lines() {
        if let Some(t) = l.strip_prefix("commit-at ") {
            at = t.parse().unwrap_or_default();
        } else if l.starts_with("+- [ ] T") || l.starts_with("+- [ ] S") {
            found.push(at);
        }
    }
    found
}

// Whether the session acted in `window` (epoch seconds, inclusive) under `common` (the event logs in `events`), `filed` the
// filings' times, the wake's dispatch `bundle` (if any); and whether by what is the session's alone, no brief and no filing.
fn acted(
    common: &Path,
    events: &Path,
    window: (f64, f64),
    filed: &[f64],
    bundle: Option<&str>,
) -> (bool, bool) {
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
    let closed = read(&common.join(karo_lane::owed_due::FILE))
        .iter()
        .any(|r| within(r, "done"));
    let briefed = || {
        read(&common.join(karo_text::names::POOL_LOG))
            .iter()
            .any(|r| r["event"] == "brief" && within(r, "utc"))
    };
    let filing = || filed.iter().any(|&f| window.0 <= f && f <= window.1);
    let dispatched =
        || bundle.is_some_and(|b| karo_lane::lane_wake::owed::logged(events, b, &from));
    let own = closed || dispatched();
    (own || briefed() || filing(), own)
}

// The report over the watchdog's log under `common` from `since` to `now`, with the event logs in `events` and `act_s` the window: the wakes
// judged and the share correct, how many an hour the session did not act on, each kind's count, the wakes pending, the stops recorded and
// what was kept without a wake.
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub fn report(common: &Path, events: &Path, act_s: f64, (since, now): (f64, f64)) -> Vec<String> {
    let mut all = lines(common);
    all.retain(|l| since <= 0.0 || l["t"].as_f64().is_some_and(|t| t >= since));
    let stops = all.iter().filter(|l| l["event"] == "stop").count();
    let freed = all
        .iter()
        .filter(|l| l["event"] == super::heal::EVENT)
        .count();
    let (mut judged, mut correct, mut pending, mut idle) = (0_usize, 0_usize, 0_usize, 0_usize);
    let mut kinds: Vec<(String, usize, usize)> = Vec::new();
    // the stand-in's findings and those the desk's helper took woke no session, so none is judged
    let wakes: Vec<&Value> = all
        .iter()
        .filter(|l| l["event"] == "wake")
        .filter(|l| l[super::state::UNATTENDED] != true && l[super::state::DESK] != true)
        .collect();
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
        let (right, own) = acted(common, events, (t, t + act_s), &filed, bundle);
        judged += 1;
        correct += usize::from(right);
        idle += usize::from(!own);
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
    let from = if since > 0.0 { since } else { first };
    out.push(idle_rate(idle, now - from));
    out.extend(super::kept::tally(common, &all, since, now));
    out.push("watchdog: correct = the session acted within the window (LANE_WATCHDOG_ACT_S) - an owed item closed, a builder briefed, a filing, or the owed dispatch made".to_owned());
    out.push(format!("watchdog: slow runs: {}", super::flag::tally(&all)));
    out.push(format!(
        "watchdog: stalls of the machine: {}",
        super::hooks::stall::tally(common, now)
    ));
    let slow = super::hooks::tally(common, now);
    out.push(format!("watchdog: slow hooks: {slow}"));
    out.extend(restarts(common, &all));
    out
}

// The line of the wakes an hour that the session did not act on: `idle` of them in `secs`.
fn idle_rate(idle: usize, secs: f64) -> String {
    let hours = secs / 3600.0;
    #[expect(
        clippy::cast_precision_loss,
        reason = "counts of wakes, far below 2^52"
    )]
    let rate = if hours > 0.0 {
        idle as f64 / hours
    } else {
        0.0
    };
    format!("watchdog: UNACTED {rate:.2}{} wake(s) an hour acted on by nobody, {idle} in {hours:.1} hours", scatter::behind(scatter::rate(idle, hours)))
}

// The runner restarts since the watch last started: a head line counting them, then one line for each `restart` and `gave-up`
// line of the lane's log since the last `start` line of the watchdog's log `watch`, written by a supervisor (`crate::supervised`)
// or by the correctness tier's revive. Nothing where the watch never started. They are reported here because no wake tells of a
// restart, which asks nothing of the session; a runner given up on does wake it, by the wait's own line (`gave_up` in `wake.rs`).
fn restarts(common: &Path, watch: &[Value]) -> Vec<String> {
    use crate::supervised::{Which, GAVE_UP, RESTART};
    let Some((utc, since)) = watch
        .iter()
        .rev()
        .find(|l| l["event"] == "start")
        .and_then(|l| Some((l["utc"].as_str()?.to_owned(), l["t"].as_f64()?)))
    else {
        return Vec::new();
    };
    let lane = crate::log::read(common);
    let rows: Vec<String> = lane
        .iter()
        .filter(|l| l["event"] == RESTART || l["event"] == GAVE_UP)
        .filter_map(|l| {
            let at = l["utc"].as_str()?;
            (karo_os::iso::parse(at)? >= since).then_some((at, l))
        })
        .map(|(at, l)| {
            let which = if l["tier"] == crate::tier::TIER {
                Which::Check
            } else {
                Which::Lane
            };
            let how = match (l["event"] == GAVE_UP, l["outcome"].as_str()) {
                (true, _) => "not restarted again, its supervisor gave up".to_owned(),
                (false, None | Some("restarted")) => "restarted".to_owned(),
                (false, Some(o)) => format!("restart {o}"),
            };
            let died = l["died"].as_u64().or_else(|| l["killed"].as_u64());
            let pid = died.map(|p| format!(" (pid {p} died)")).unwrap_or_default();
            let why = l["why"]
                .as_str()
                .map(|w| format!(": {w}"))
                .unwrap_or_default();
            format!("  {at} {} {how}{pid}{why}", which.said())
        })
        .collect();
    let tail = if rows.is_empty() {
        ""
    } else {
        " - make lane shows the lane"
    };
    let head = format!(
        "watchdog: {} runner restart line(s) since the watch's start at {utc}{tail}",
        rows.len()
    );
    [head].into_iter().chain(rows).collect()
}
