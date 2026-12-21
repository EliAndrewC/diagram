// THE WEEKS' OWNERS (497 T47): whose week a reading in the login's file is, kept at `l7r-events/usage/weeks.json` beside the log, a
// week (when it resets, as a line writes it) to the account a line names. The hook files every session's reading under the account
// the login names, so a session still on the account before a `/login` files that account's week under the login's: on 2026-12-20
// Eli's file held Julie's 88% (her week resetting 2026-12-21T04:00Z) turn about with his own 70 to 81% (resetting 12-24T03:00Z)
// every 10 s, and either account's file held the other's week (the log to then, its lines counted by reset and name: 12-21T04:00Z
// 1,063 lines as Julie and 406 as Eli, 12-24T03:00Z 3,158 as Eli and 566 as Julie - observed 2026-12-20, method: `grep -o`, `uniq -c`).
// No other account's file is asked: it may hold the login's week the same way.
//
// A WEEK NOT KEPT YET is given, in this order, to the account of the week that reset 7 days before it (an account's week resets at
// one hour of one weekday); to the login's account where it has no week still running; to the one other account with none; else to
// the login's. An account has one week running at a time, so a new week is the account's whose week has ended.
//
// THE FIRST READ, the file missing, seeds it from the log: each week to the account that logged it most, the first by id on a tie
// (the log's lines before 497 T47 named the login's account, the majority its own: the counts above). A week ended 5 weeks since is
// dropped. A file that cannot be written fails nothing: the next read decides again.

use std::collections::BTreeMap;
use std::path::Path;

use l7r_base::iso;
use l7r_base::soft_cap::object;
use serde_json::{Map, Value};

// The file, under the git common directory.
pub const WEEKS: &str = "l7r-events/usage/weeks.json";
// A week, in seconds.
// PROCESS: NONE (the length of the hook's weekly limit)
const WEEK: u64 = 7 * 86_400;
// How long an ended week is kept: the 7-day rule reads the week before.
// PROCESS: GUESS (any span past one week serves)
const KEPT: u64 = 5 * WEEK;

// The account, as a line names it, whose week resets at `resets`; `login` the login's account, as a line names it.
pub fn owner(common: &Path, resets: u64, login: &Value, now: u64) -> Value {
    let file = common.join(WEEKS);
    let kept = file.is_file();
    let mut weeks = if kept {
        object(&file)
    } else {
        seed(&super::log(common))
    };
    let key = iso::utc(resets);
    if let Some(who) = weeks.get(&key).filter(|_| kept) {
        return who.clone();
    }
    let who = weeks
        .get(&key)
        .cloned()
        .unwrap_or_else(|| new(&weeks, resets, login, now));
    weeks.insert(key, who.clone());
    weeks.retain(|k, _| iso::parse(k).is_some_and(|t| t + secs(KEPT) >= secs(now)));
    save(&file, &weeks);
    who
}

// Whose a week not kept yet is (this file's header).
fn new(weeks: &Map<String, Value>, resets: u64, login: &Value, now: u64) -> Value {
    if let Some(who) = weeks.get(&iso::utc(resets.saturating_sub(WEEK))) {
        return who.clone();
    }
    let running = |who: &Value| {
        let theirs = weeks.iter().filter(|(_, w)| w["id"] == who["id"]);
        theirs
            .filter_map(|(k, _)| iso::parse(k))
            .any(|t| t >= secs(now))
    };
    if !running(login) {
        return login.clone();
    }
    let mut idle: BTreeMap<String, &Value> = BTreeMap::new();
    for who in weeks.values().filter(|w| !running(w)) {
        idle.insert(who["id"].to_string(), who);
    }
    match idle.values().collect::<Vec<_>>()[..] {
        [one] => (*one).clone(),
        _ => login.clone(),
    }
}

// The weeks of the log's `rows`, each to the account that logged it most.
fn seed(rows: &[Map<String, Value>]) -> Map<String, Value> {
    let mut count: BTreeMap<(&str, String), (usize, &Value)> = BTreeMap::new();
    for row in rows.iter().filter(|r| !r.contains_key("filled")) {
        let (Some(resets), Some(id)) = (
            row.get("resets").and_then(Value::as_str),
            row.get("account").and_then(|a| a["id"].as_str()),
        ) else {
            continue;
        };
        if resets != super::UNKNOWN && row.get("percent").is_some_and(Value::is_number) {
            count
                .entry((resets, id.to_owned()))
                .or_insert((0, &row["account"]))
                .0 += 1;
        }
    }
    let mut most: BTreeMap<&str, (usize, &Value)> = BTreeMap::new();
    for ((resets, _), (n, who)) in count {
        let held = most.entry(resets).or_insert((n, who));
        if n > held.0 {
            *held = (n, who);
        }
    }
    most.into_iter()
        .map(|(k, (_, who))| (k.to_owned(), who.clone()))
        .collect()
}

#[expect(clippy::cast_precision_loss, reason = "epoch seconds")]
fn secs(t: u64) -> f64 {
    t as f64
}

// `weeks` written whole: a file beside it renamed over it, so a reader never meets half of it.
fn save(file: &Path, weeks: &Map<String, Value>) {
    let _ = file.parent().map(std::fs::create_dir_all);
    let part = file.with_extension(format!("json.{}.tmp", std::process::id()));
    let text = Value::Object(weeks.clone()).to_string();
    let _ = std::fs::write(&part, text).and_then(|()| std::fs::rename(&part, file));
}

#[cfg(test)]
mod tests;
