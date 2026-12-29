// The weekly soft cap's pause of the pool, which lifts itself. The cap is kept by the user's own hook, `usage_cap.py`, whose files
// are read here and never written. `make pool-pause SOFT_CAP=1` records, beside the pause's reason, what the cap stood at when it
// stopped the run: the account, its 7-day figure and its cap ([`SoftCap`], the pause's `"soft_cap"`). Once the cap in force for
// that account (`caps.json`, [`DEFAULT_CAP`] where it names none, as the hook reads it) is above that figure, or the week the figure
// covers has reset ([`lifted`]), the pause stands no more (`karo_lane::pool_hold::paused`), and the coordinator's next Stop takes it out of the file, said once
// (`karo_lane::pool_hold::lift_raised`). The figures are recorded because a reason in words can be compared with nothing, and the
// pause would stand on after the cap was raised.
//
// A pause made with a reason alone (`make pool-pause REASON=`, the GM's own stop) records nothing here and never lifts itself.

use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

// The cap where `caps.json` names none for the account, as `usage_cap.py` reads it (its `DEFAULT_CAP`).
// PROCESS: NONE (the user's hook's own default, read as it reads it; no setting of this project's)
pub const DEFAULT_CAP: f64 = 90.0;

// What a pause for the weekly soft cap records: the account whose cap stopped the run, its 7-day figure and its cap then.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SoftCap {
    // The account's uuid, as `latest-<session>.json` names it.
    pub account: String,
    // The 7-day figure, in percent, when the pause was made: the pause lifts once the cap in force is above it.
    pub usage: f64,
    // The cap in force then, in percent (said when the pause lifts).
    pub cap: f64,
    // When the week the figure covers resets, epoch seconds: the pause lifts past it too. None where the reading did not say, or the
    // pause was made before this was recorded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resets: Option<f64>,
}

// figures read from JSON numbers, never NaN, so equality is total
impl Eq for SoftCap {}

// The pause's record as the hold's file stores it.
#[must_use]
pub fn value(s: &SoftCap) -> Value {
    let mut v = json!({"account": s.account, "usage": s.usage, "cap": s.cap});
    if let Some(r) = s.resets {
        v["resets"] = json!(r);
    }
    v
}

// The record a pause's `"soft_cap"` holds, none where it holds no account and figures.
#[must_use]
pub fn of(v: &Value) -> Option<SoftCap> {
    Some(SoftCap {
        account: v["account"].as_str()?.to_owned(),
        usage: v["usage"].as_f64()?,
        cap: v["cap"].as_f64()?,
        resets: v["resets"].as_f64(),
    })
}

// The cap's state directory, as `usage_cap.py` reads it: `USAGE_CAP_DIR`, else `~/.claude/usage-cap`.
pub fn cap_dir(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    env("USAGE_CAP_DIR")
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            env("HOME")
                .filter(|h| !h.is_empty())
                .map(|h| PathBuf::from(h).join(".claude/usage-cap"))
        })
}

// A session id as `usage_cap._sid_file` names its files: each character not `[A-Za-z0-9_-]` an underscore.
#[must_use]
pub fn safe(sid: &str) -> String {
    sid.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

// The JSON object a file holds, empty where it cannot be read or is no object.
#[must_use]
pub fn object(p: &Path) -> Map<String, Value> {
    std::fs::read_to_string(p)
        .ok()
        .and_then(|t| serde_json::from_str::<Map<String, Value>>(&t).ok())
        .unwrap_or_default()
}

// The soft cap in force for `account` under the state directory `dir`: `caps.json`'s, else [`DEFAULT_CAP`]; infinite
// where it says the account's cap is off (`usage_cap._soft_cap`).
#[must_use]
pub fn cap_in_force(dir: &Path, account: &str) -> f64 {
    let caps = object(&dir.join("caps.json"));
    let own = caps.get(account);
    // `cap off`, read before the number as the hook reads it: no figure reaches it (2026-12-24: read as 90, it paused the pool)
    if own.is_some_and(|a| a["off"] == true) {
        return f64::INFINITY;
    }
    own.and_then(|a| a.get("cap"))
        .and_then(Value::as_f64)
        .unwrap_or(DEFAULT_CAP)
}

// A session's own usage reading: its account and that account's name, and its 7-day figure.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    // The account's uuid.
    pub account: String,
    // The account's name, empty where the reading names none.
    pub name: String,
    // The 7-day figure, in percent.
    pub usage: f64,
    // GUARD_EDIT_OK: feature 511 T23 - adding an operation, the week's end read beside its figure
    // When its week resets, epoch seconds; none where the reading does not say.
    pub resets: Option<f64>,
}

// The newest live reading under the cap's directory `dir` at `now` (epoch seconds): of its `latest-<session>.json` files, the one
// last written that names an account and whose week has not reset; none where none does.
#[must_use]
pub fn newest(dir: &Path, now: f64) -> Option<Reading> {
    let mut files: Vec<(std::time::SystemTime, String)> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let sid = name
                .strip_prefix("latest-")?
                .strip_suffix(".json")?
                .to_owned();
            Some((e.metadata().ok()?.modified().ok()?, sid))
        })
        .collect();
    files.sort_by(|a, b| b.0.cmp(&a.0));
    files.iter().find_map(|(_, sid)| reading(dir, sid, now))
}

// The reset of the account's week by the newest live reading ([`newest`]), epoch seconds; none where no reading gives one.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "epoch seconds"
)]
pub fn resets(dir: &Path, now: f64) -> Option<u64> {
    newest(dir, now)?.resets.map(|r| r as u64)
}

// The session `sid`'s reading under `dir` (`latest-<session>.json`) at `now` (epoch seconds); none where it has none, names no
// account, or its week has reset - last week's figure decides nothing, as `usage_cap._live_pct` reads it.
#[must_use]
pub fn reading(dir: &Path, sid: &str, now: f64) -> Option<Reading> {
    let latest = object(&dir.join(format!("latest-{}.json", safe(sid))));
    let usage = latest.get("seven_day").and_then(Value::as_f64)?;
    let resets = latest.get("seven_day_resets_at").and_then(Value::as_f64);
    if resets.is_some_and(|r| now > r) {
        return None;
    }
    let account = latest.get("account")?;
    Some(Reading {
        account: account.get("uuid")?.as_str()?.to_owned(),
        name: account["name"].as_str().unwrap_or_default().to_owned(),
        usage,
        resets,
    })
}

// The cap in force under `dir` where it is above the figure the pause `s` was made at; none while it is not.
#[must_use]
pub fn raised(s: &SoftCap, dir: &Path) -> Option<f64> {
    let now = cap_in_force(dir, &s.account);
    (now > s.usage).then_some(now)
}

// Why the pause `s` stands no more at `now` (epoch seconds), in words: the week its figure covers has reset, or the cap in force under
// `caps` (none: not read) is above the figure ([`raised`]); none while it stands.
#[must_use]
pub fn lifted(s: &SoftCap, caps: Option<&Path>, now: f64) -> Option<String> {
    if s.resets.is_some_and(|r| now > r) {
        return Some("the account's week has reset".to_owned());
    }
    raised(s, caps?).map(|cap| format!("the cap now {}", cap_said(cap)))
}

// A percentage as the hook says one: `60`, `61.5`; `off` for the cap of an account whose cap is off ([`cap_in_force`]).
#[must_use]
pub fn pct(v: f64) -> String {
    if v.is_infinite() {
        return "off".to_owned();
    }
    let s = format!("{v:.1}");
    s.trim_end_matches(".0").to_owned()
}

// A cap as a message says one: `60%`, or `off` where the account has none in force.
#[must_use]
pub fn cap_said(v: f64) -> String {
    let sign = if v.is_infinite() { "" } else { "%" };
    format!("{}{sign}", pct(v))
}

#[cfg(test)]
mod tests;
