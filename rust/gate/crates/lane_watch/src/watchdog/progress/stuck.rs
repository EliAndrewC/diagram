// `develop` stands still: changes wait on `staging`, and promotion has passed no batch since. Only a batch that `develop` takes ends such a
// standstill; a cause found, or a mend that waits on `staging`, does not.
//
// - The ALARM ([`DEVELOP`]) is said once a standstill, after [`DEVELOP_S`]. The desk gives it to one helper, who owns the standstill: the
//   reds of its batches start no other helper from then on ([`given`]). A red before it has its own alarm.
// - Still standing [`STUCK_S`] later, it wakes the session ([`STUCK`], which skips the desk), and again each hour. The first such wake
//   puts the news for the GM on the owed list ([`GM`]), once a standstill.
//
// Both name the batches gone red since and the mends recorded (`make promotion-mend`), none of which a batch has yet proved.
//
// PROCESS: COORDINATOR_KEPT_AWAKE.standstill_owned

use std::path::Path;

use karo_lane::lane_wake::watchdog as state;
use serde_json::{json, Value};

use super::super::stall::{period, said};
use super::super::{stamp, Finding};
use super::{Bounds, Branch, CHECK, DEVELOP};

// GUESS knob (`LANE_WATCHDOG_DEVELOP_S`): how long `develop` may take none of the work that waits before a helper is given it. It is about
// twice promotion's usual check of 9 to 14 minutes, and a red batch with its search takes longer.
// PROCESS: `COORDINATOR_KEPT_AWAKE.standstill_owned`
pub const DEVELOP_S: f64 = 30.0 * 60.0;
pub const DEVELOP_KNOB: &str = "LANE_WATCHDOG_DEVELOP_S";
// GUESS knob (`LANE_WATCHDOG_STUCK_S`): how long after that the session is woken, a helper's whole time (`desk::BOUND_S`).
// PROCESS: `COORDINATOR_KEPT_AWAKE.standstill_owned`
pub const STUCK_S: f64 = 30.0 * 60.0;
pub const STUCK_KNOB: &str = "LANE_WATCHDOG_STUCK_S";

// The kind of the session's wake in the watchdog's log.
pub const STUCK: &str = "develop-stuck";
// The field of a finding's evidence that holds what the GM is to be told of it at once.
pub const GM: &str = "gm";

// What a mend of it is asked, and where it is recorded.
const ASKED: &str = "before you call anything its mend, answer docs/process/question-lists/promotion-red.md: make promotion-mend \
     C=<commit> prints its questions with what the log knows, and keeps the answers. No word of it says fixed before a batch that holds \
     the mend has passed";

// The findings of the standstill of `br` at `now`, by the lane's `lines`, that `log` has not said: its alarm, its wake, or neither.
#[must_use]
pub fn found(
    br: &Branch,
    lines: &[Value],
    log: &[Value],
    now: f64,
    b: &Bounds,
    mends: &[String],
) -> Vec<Finding> {
    let Some(since) = br.moved.filter(|_| br.behind > 0) else {
        return Vec::new();
    };
    let at = stamp(since);
    let head = format!(
        "watchdog: develop has taken no waiting work for {:.0} minutes (since {at}) while {} stands {} commit(s) ahead of it; {}; {}",
        ((now - since) / 60.0).floor(),
        br.over,
        br.behind,
        reds(lines, since),
        owed(mends)
    );
    let find = |kind, bound: f64, again: f64, line: String| {
        let key = format!("{at}#{}", period(since, now, bound, again)?);
        let evidence = json!({"key": key, "since": at, "behind": br.behind});
        (!said(log, kind, &key)).then_some(Finding {
            kind,
            line,
            evidence,
        })
    };
    let own = format!("{head} - THIS STANDSTILL IS YOURS until develop takes the work: find which check is red and why, and {ASKED}");
    let alarm = find(DEVELOP, b.develop_s, 0.0, own);
    let ask = format!("{head} - a helper has had it and develop still stands: it is this session's now. Read what the helper found (make lane; \
         the last desk lines of karo-lane/watchdog.jsonl), weigh make develop-fix, and {ASKED}");
    let mut stuck = find(STUCK, b.develop_s + b.stuck_s, b.again_s, ask);
    if let Some(f) = stuck.as_mut().filter(|_| !told(log, &at)) {
        let news = news(since);
        f.line = format!("{} - TELL THE GM: {news}", f.line);
        f.evidence[GM] = json!(news);
    }
    alarm.into_iter().chain(stuck).collect()
}

// Whether the last standstill that the log under `common` gave to a helper still stands: promotion has moved `develop` at no time since it began.
#[must_use]
pub fn given(common: &Path) -> bool {
    let since = |l: &Value| {
        let found = l["found"].as_array()?;
        let f = found.iter().find(|f| f["kind"] == DEVELOP)?;
        f["evidence"]["since"].as_str().map(str::to_owned)
    };
    let gave = |l: &Value| l["event"] == "wake" && since(l).is_some();
    let Some(began) = state::newest(common, &gave).as_ref().and_then(since) else {
        return false;
    };
    let log = karo_text::names::lane_dir(common).join(karo_text::names::LANE_LOG);
    let moves = karo_lane::lane_log::lines_with(&log, &["\"moved\""]);
    let since_then = |l: &Value| l["utc"].as_str().is_some_and(|t| t > began.as_str());
    let mut own = moves
        .iter()
        .filter(|l| l["event"] == "moved" && CHECK.holds(l));
    !own.any(since_then)
}

// Whether a wake of `log` has told the GM of the standstill that began at `at`.
fn told(log: &[Value], at: &str) -> bool {
    let mut found = log
        .iter()
        .flat_map(|l| l["found"].as_array().into_iter().flatten());
    found.any(|f| f["kind"] == STUCK && f["evidence"]["since"] == at)
}

// What the GM is told of a standstill since `since`, its hour by their clock.
fn news(since: f64) -> String {
    #[expect(clippy::cast_precision_loss, reason = "a clock's hours")]
    let here = stamp(since + karo_os::iso::gm_utc_offset_hours() as f64 * 3600.0);
    let clock = here.get(11..16).unwrap_or_default();
    format!("Finished work has not been getting through our automatic checks since {clock} your time, and waits. Nothing is lost, and I am looking into what stops it.")
}

// The batches of promotion that ended red since `since`, each once, by `lines`.
fn reds(lines: &[Value], since: f64) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut ids: Vec<&str> = Vec::new();
    for l in lines.iter().filter(|l| l["event"] == CHECK.end) {
        let after = l["utc"].as_str().and_then(karo_os::iso::parse);
        let id = l[CHECK.id].as_str().unwrap_or_default();
        if !CHECK.holds(l)
            || super::green(l)
            || after.is_none_or(|t| t < since)
            || ids.contains(&id)
        {
            continue;
        }
        ids.push(id);
        let red = l["red"].as_array().into_iter().flatten();
        let red: Vec<&str> = red.filter_map(Value::as_str).collect();
        out.push(format!("{id} ({})", red.join(", ")));
    }
    if out.is_empty() {
        return "no batch of promotion has ended red since, and none has passed".to_owned();
    }
    format!("red since: {}", out.join("; "))
}

fn owed(mends: &[String]) -> String {
    if mends.is_empty() {
        return "no mend of it is recorded".to_owned();
    }
    format!("mends no batch has proved: {}", mends.join("; "))
}

#[cfg(test)]
mod tests;
