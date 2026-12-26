// The pairing's own state: the pairing state with its dispatch record (`.git/pairing-state.json`), the review rounds
// (`.git/review-rounds.json`), the bypass log (the run records' `bypass-log/<YYYY-MM>/`, `l7r_records::records`), the engine key's
// cache (`.git/pairing-key`) and the gate's freshness.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Map, Value};

use l7r_base::sha256;
use l7r_event_log::guards::event_log_hooks::own_git_dir;
use l7r_os::tool::{ask, ask_gate};
use l7r_text::layout::common_git_dir;

// A JSON object read from `p`, or an empty one where the file is missing or holds none.
fn object(p: &Path) -> Map<String, Value> {
    std::fs::read_to_string(p)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default()
}

// `v` as JSON, one entry a line, each level indented by `indent` spaces.
fn dumps(v: &Value, indent: usize) -> String {
    let mut out = Vec::new();
    let pad = vec![b' '; indent];
    let mut writer = serde_json::Serializer::with_formatter(
        &mut out,
        serde_json::ser::PrettyFormatter::with_indent(&pad),
    );
    // a Value always serializes; an error would leave the buffer as far as it got
    let _ = serde::Serialize::serialize(v, &mut writer);
    String::from_utf8_lossy(&out).into_owned()
}

// The pairing state file of `clone`.
#[must_use]
pub fn pairing_file(clone: &Path) -> PathBuf {
    // in the clone's common git directory, so that the reviews crate reads the same file from any tree of it
    common_git_dir(clone).join("pairing-state.json")
}

// Set `field` to `value` in the pairing state, its other fields kept.
pub fn write_pairing(clone: &Path, field: &str, value: &str) {
    let p = pairing_file(clone);
    let mut d = object(&p);
    d.insert(field.to_owned(), Value::String(value.to_owned()));
    let _ = l7r_os::file_swap::put(&p, dumps(&Value::Object(d), 2).as_bytes());
}

// The clock, which a test can set: `PAIR_NOW`, read only where the clone is a temporary tree.
#[must_use]
pub fn now(clone: &Path) -> i64 {
    let c = clone.to_string_lossy();
    let fixture = c.contains("/test-") || c.contains("/tmp.") || c.starts_with("/tmp/");
    if fixture {
        // `l7r_text::env`: a test's own environment, so the clock it sets never reaches another test's
        if let Some(n) = l7r_text::env::opt("PAIR_NOW").and_then(|n| n.trim().parse().ok()) {
            return n;
        }
    }
    wall()
}

// The span, in seconds, under which the owed dispatches count as sent together. A definition, not a measurement: calls sent in one
// message land within seconds, and one sent after another's answer is a model turn later.
// PROCESS: REVIEW_ONE_UNIT_PER_DISPATCH.span_recorded
const PARALLEL_SPAN_S: i64 = 60;

// Record `map`'s dispatch at `key`; "parallel <span>" or "serialized <span>" when the last of the `owed` maps was just dispatched.
#[must_use]
pub fn record_dispatch(clone: &Path, map: &str, key: &str, at: i64, owed: &[String]) -> String {
    let p = pairing_file(clone);
    let mut d = object(&p);
    let mut disp = d
        .get("dispatched")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let complete = |disp: &Map<String, Value>| {
        !owed.is_empty()
            && owed.iter().all(|m| {
                disp.get(m)
                    .and_then(|e| e.get("key"))
                    .and_then(Value::as_str)
                    == Some(key)
            })
    };
    let before = complete(&disp);
    disp.insert(map.to_owned(), json!({"key": key, "at": at}));
    let after = complete(&disp);
    d.insert("dispatched".to_owned(), Value::Object(disp.clone()));
    let _ = l7r_os::file_swap::put(&p, dumps(&Value::Object(d), 2).as_bytes());
    if !after || before {
        return String::new();
    }
    let ats: Vec<i64> = owed
        .iter()
        .filter_map(|m| {
            disp.get(m)
                .and_then(|e| e.get("at"))
                .and_then(Value::as_i64)
        })
        .collect();
    let span = ats.iter().max().unwrap_or(&0) - ats.iter().min().unwrap_or(&0);
    format!(
        "{} {span}",
        if span < PARALLEL_SPAN_S {
            "parallel"
        } else {
            "serialized"
        }
    )
}

// The active feature's directory (`.tooling/feature.json`), or "none".
fn feature(clone: &Path) -> String {
    object(&l7r_os::tooling_home::pointer(clone))
        .get("feature_directory")
        .and_then(Value::as_str)
        .filter(|f| !f.is_empty())
        .unwrap_or("none")
        .to_owned()
}

// The round this dispatch of `unit` at `key` would be: the rounds recorded since the feature's tasks last landed, plus this one when
// its key is new.
#[must_use]
pub fn round_number(clone: &Path, unit: &str, key: &str) -> usize {
    let f = feature(clone);
    let d = object(&common_git_dir(clone).join("review-rounds.json"));
    let landed = ask(
        clone,
        "git",
        &[
            "-C",
            &clone.to_string_lossy(),
            "log",
            "-1",
            "--format=%ct",
            l7r_os::work_base::of(clone),
            "--",
            &format!("{f}/tasks.md"),
            // where a long tasks.md is split, its parts land in its place
            &format!("{f}/{}/", l7r_records::features::archive::tasks_parts::DIR),
        ],
        "",
    )
    .out
    .trim()
    .parse::<i64>()
    .unwrap_or(0);
    let at = |k: &str| {
        k.rsplit_once('@')
            .map_or(0, |(_, t)| t.parse::<i64>().unwrap_or(0))
    };
    let keys: Vec<&str> = d
        .get(&f)
        .and_then(|u| u.get(unit))
        .and_then(Value::as_array)
        .map(|ks| {
            ks.iter()
                .filter_map(Value::as_str)
                .filter(|k| at(k) >= landed)
                .map(|k| k.split('@').next().unwrap_or(k))
                .collect()
        })
        .unwrap_or_default();
    keys.len() + usize::from(!keys.contains(&key))
}

// Count this dispatch's round of `unit` at `key`, a key once.
pub fn record_round(clone: &Path, unit: &str, key: &str, at: i64) {
    let p = common_git_dir(clone).join("review-rounds.json");
    let f = feature(clone);
    let mut d = object(&p);
    let mut units = d
        .get(&f)
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut keys = units
        .get(unit)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    if !keys
        .iter()
        .filter_map(Value::as_str)
        .any(|k| k.split('@').next() == Some(key))
    {
        keys.push(Value::String(format!("{key}@{at}")));
    }
    units.insert(unit.to_owned(), Value::Array(keys));
    d.insert(f, Value::Object(units));
    let _ = l7r_os::file_swap::put(&p, dumps(&Value::Object(d), 1).as_bytes());
}

// An override's reason, kept where `make audit` reads it, the run records' store; nothing where the tree has no git directory.
pub fn log_bypass(clone: &Path, why: &str, what: &str, at: SystemTime) {
    if !l7r_check_rounds::checks::common_dir(clone).is_dir() {
        return;
    }
    let dir = l7r_records::records::log_dir(clone, l7r_records::records::BYPASS);
    let secs = at.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (y, mo, d, h, mi, s) = l7r_os::log::civil(secs);
    let dir = dir.join(format!("{y:04}-{mo:02}"));
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let stamp = format!("{y:04}{mo:02}{d:02}T{h:02}{mi:02}{s:02}Z");
    let name = format!(
        "{stamp}-{}.json",
        &sha256::hex(format!("{stamp}{what}").as_bytes())[..6]
    );
    let rec = json!({"utc": stamp, "guard": "pair-hooks", "what": what, "reason": why});
    let _ = std::fs::write(dir.join(name), dumps(&rec, 2));
}

// The working tree's engine key, or "": the cached key while no `.py` under `l7r/` or `pool/` is newer than it, else `make engine-key
// REF=worktree` asked and its answer kept. Asked only on the branches that read it, since it can start `make`.
#[must_use]
pub fn engine_key(clone: &Path) -> String {
    if !clone.is_dir() {
        return String::new();
    }
    // the TREE's cache: the key is of its working files, so a linked worktree keeps its own
    let cache = own_git_dir(clone).join("pairing-key");
    let kept = std::fs::read_to_string(&cache).unwrap_or_default();
    let stamp = std::fs::metadata(&cache).and_then(|m| m.modified()).ok();
    if !kept.is_empty()
        && stamp
            .is_some_and(|t| !newer_py(&clone.join("l7r"), t) && !newer_py(&clone.join("pool"), t))
    {
        return kept.trim_end_matches('\n').to_owned();
    }
    let key: String = ask(clone, "make", &["-s", "engine-key", "REF=worktree"], "")
        .out
        .split_whitespace()
        .collect();
    if !key.is_empty() {
        let _ = l7r_os::file_swap::put(&cache, key.as_bytes());
    }
    key
}

// Whether a `.py` under `dir` was modified after `t`.
fn newer_py(dir: &Path, t: SystemTime) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    entries.filter_map(Result::ok).any(|e| {
        let p = e.path();
        if p.is_dir() {
            newer_py(&p, t)
        } else {
            p.extension().is_some_and(|x| x == "py")
                && e.metadata().and_then(|m| m.modified()).is_ok_and(|m| m > t)
        }
    })
}

// PROCESS: REVIEW_ON_GREEN_GATE.snapshot_judged
// The engine key of `unit`'s snapshot where the review tree took it (`.git/review-snapshot/<unit>/tree.json`, written by `l7r-gate
// reviews snapshot --commit`), or None. Such a unit is keyed and gated by its snapshot, never by the clone's working tree, which every
// builder's edit moves.
#[must_use]
pub fn snapshot_key(clone: &Path, unit: &str) -> Option<String> {
    if unit.is_empty() {
        return None;
    }
    let rec = object(
        &common_git_dir(clone)
            .join("review-snapshot")
            .join(unit)
            .join("tree.json"),
    );
    let has = |k: &str| rec.get(k).and_then(Value::as_str).filter(|v| !v.is_empty());
    has("commit")?;
    has("key").map(str::to_owned)
}

// The seconds since the epoch, by the true clock.
#[must_use]
pub fn wall() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0))
}

// PROCESS: REVIEW_ON_GREEN_GATE.unbuilt_passes
// Whether the clone's gate stamp says the gate is fresh (`l7r-gate stamp --fresh diagram`), asked by `ask_gate`, which shares one walk
// of the sources among this process's gate calls. A gate not built (`tool::UNBUILT`) is read as fresh: the check is skipped.
#[must_use]
pub fn stamp_fresh(clone: &Path) -> bool {
    let gate = clone.join("scripts/gates/l7r-gate.sh");
    let said = ask_gate(clone, &gate, &["stamp", "--fresh", "diagram"], "");
    said.ok() || said.unbuilt()
}

// PROCESS: REVIEW_ON_GREEN_GATE.green_first
// Whether a green gate has seen exactly this content: by the clone's gate stamp where it holds the launcher, else by the engine key its
// last verification recorded.
#[must_use]
pub fn gate_green(clone: &Path, key: &str) -> bool {
    if key.is_empty() {
        return false;
    }
    if clone.join("scripts/gates/l7r-gate.sh").is_file() {
        return stamp_fresh(clone);
    }
    // the tree's own record, where the gate's `tree` crate writes it
    object(&own_git_dir(clone).join("verification-state.json"))
        .get("engine_key")
        .and_then(Value::as_str)
        == Some(key)
}

#[cfg(test)]
mod tests;
