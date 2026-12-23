// The review checks' tooling, a module for each part:
//
// - what a delta owes (`owed`), what a review's dispatch asks first and a review's verdict record (`prereq`), and the files a reviewer
//   is given (`snapshot`);
// - the glyph clock (`glyph`) and the feature's hourly checkpoint (`checkpoint`), whose decisions take what they read by command from
//   `readings`, so that a test hands the answers in and starts no process;
// - the review ledger: its command lines (`ledger`), the row every check's pass owes in it (`ledger_passes`), and what it says of each
//   check (`census`) and of each reviewer (`calibration`);
// - the queue of what waits for the GM's review (`gm_review`), which adds the rows of `gm-review.jsonl` and the GM's box, and why a
//   feature may not close (`closing`);
// - the coverage check's bundles and verdicts (`coverage`), the tier review's findings (`tier_review`), the generated part of the
//   modal checks' agent files (`agent_sync`), and the lock on commits made in one tree (`clone_lock`).
//
// The command line `l7r-gate reviews <verb>` is in `rust/gate/programs/reviews/src/reviews.rs`.

pub mod agent_sync;
pub mod calibration;
pub mod census;
pub mod checkpoint;
pub mod clone_lock;
pub mod closing;
pub mod coverage;
pub mod glyph;
pub mod gm_review;
pub mod ledger;
pub mod ledger_passes;
pub mod owed;
pub mod prereq;
pub mod readings;
pub mod snapshot;
pub mod tier_review;

use std::path::{Component, Path, PathBuf};
use std::process::Command;

use serde_json::{Map, Value};

use crate::record::repo::universal;
use crate::Reply;

#[must_use]
pub fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// What `git -C root args...` prints, trimmed, or None where git cannot start or refuses.
#[must_use]
pub fn git(root: &Path, args: &[&str]) -> Option<String> {
    let done = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .ok()?;
    done.status.success().then(|| {
        universal(&String::from_utf8_lossy(&done.stdout))
            .trim()
            .to_owned()
    })
}

// The repository's absolute common git directory, or None outside a repository. In a linked worktree (a builder's pool tree, the
// landing worktree) it is the main checkout's, on purpose: the state read through here - the review verdicts and discharges, the
// pairing state, the glyph clock and landing marker, the checkpoint's mark, the feature's event log - is written there and nowhere
// else. The layout resolver reads it from the files and starts no `git`, since every reader asks for it at every call.
pub fn gitdir(root: &Path) -> Option<PathBuf> {
    l7r_base::layout::common_dir(root)
}

// The top of the work tree `path` stands in, as `git rev-parse --show-toplevel` answers but with no process started: the nearest
// directory of its real path holding a `.git`. None outside a repository, or where `path` is no directory.
#[must_use]
pub fn top_of(path: &Path) -> Option<PathBuf> {
    let real = std::fs::canonicalize(path).ok().filter(|p| p.is_dir())?;
    real.ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}

// `text` as a path with its `.` components and trailing slash dropped; `.` for an empty one.
#[must_use]
pub fn py_path(text: &str) -> PathBuf {
    let kept: PathBuf = Path::new(text)
        .components()
        .filter(|c| !matches!(c, Component::CurDir))
        .collect();
    if kept.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        kept
    }
}

// The file's JSON object, or an empty one where it is unreadable, not JSON or not an object.
#[must_use]
pub fn read_object(path: Option<&Path>) -> Map<String, Value> {
    path.and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| match v {
            Value::Object(m) => Some(m),
            _ => None,
        })
        .unwrap_or_default()
}

// The number a JSON value holds, a number written as a string read too; `true` is 1, and anything else is 0.
#[must_use]
pub fn as_float(value: Option<&Value>) -> f64 {
    match value {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::Bool(true)) => 1.0,
        Some(Value::String(s)) => s.trim().parse().unwrap_or(0.0),
        _ => 0.0,
    }
}

// The whole seconds of an epoch time, cut toward zero.
#[expect(
    clippy::cast_possible_truncation,
    reason = "an epoch time fits an i64, as Python's int() of one does"
)]
#[must_use]
pub fn int_of(at: f64) -> i64 {
    at.trunc() as i64
}

// The epoch time `at` in the local time zone, as `date` prints it with `fmt`: the standard library reads no time zone.
#[must_use]
pub fn local_time(at: f64, fmt: &str) -> String {
    let secs = int_of(at.floor());
    Command::new("date")
        .args(["-d", &format!("@{secs}"), &format!("+{fmt}")])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default()
}

// The epoch time now, in seconds with their fraction.
#[must_use]
pub fn now() -> f64 {
    l7r_base::iso::now()
}

// Writes `value` to `path` as JSON indented by one space, with a newline at the end.
//
// # Errors
//
// The file cannot be written.
pub fn write_json(path: &Path, value: &Value) -> std::io::Result<()> {
    std::fs::write(path, l7r_base::pyjson::dumps(value, Some(1), true) + "\n")
}

// An ISO time's epoch seconds, a trailing `Z` read as UTC; None where the value is no such time.
#[must_use]
pub fn iso_seconds(t: Option<&Value>) -> Option<f64> {
    let text = t?.as_str()?.replace('Z', "+00:00");
    crate::measure::popup_rounds::iso::parse(&text)
}

#[cfg(test)]
mod tests;
