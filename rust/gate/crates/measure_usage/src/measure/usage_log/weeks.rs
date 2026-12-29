// THE WEEKS' OWNERS: whose week a reading in the login's file is, kept at `karo-events/usage/weeks.json` beside the log, a week (when it
// resets, as a line writes it) to the account a line names. The usage hook files every session's reading under the account the login
// names, so a session still on the account before a `/login` files that account's week under the login's, turn about with the login's
// own. No other account's file is asked: it may hold the login's week the same way.
//
// A WEEK NOT KEPT YET is given, in this order, to the account of the week that reset 7 days before it (an account's week resets at
// one hour of one weekday); to the login's account where it has no week still running; to the one other account with none; else to
// the login's. An account has one week running at a time, so a new week is the account's whose week has ended.
//
// THE FIRST READ, the file missing, seeds it from the log: each week to the account that logged it most, the first by id on a tie. The
// log's oldest lines name the login's account whatever the week, but most name the right one. A week ended 5 weeks since is
// dropped. A file that cannot be written fails nothing: the next read decides again.

use std::collections::BTreeMap;
use std::path::Path;

use karo_base::soft_cap::object;
use karo_os::iso;
use serde_json::{Map, Value};

// The file, under the git common directory.
pub const WEEKS: &str = "karo-events/usage/weeks.json";
// A week, in seconds.
// PROCESS: NONE (the length of the hook's weekly limit)
const WEEK: u64 = 7 * 86_400;
// How long an ended week is kept: the 7-day rule reads the week before.
// PROCESS: GUESS (any span past one week serves)
const KEPT: u64 = 5 * WEEK;

// The account, as a line names it, whose week resets at `resets`; `login` the login's account, as a line names it.
// PROCESS: TASK_USAGE_LOGGED.account_never_email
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
