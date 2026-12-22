// The review checks' tooling (feature 449 T89, `ask:449-T89-reviews`), ported from `scripts/reviews/`: what a delta owes (`owed`,
// `review_owed.py`), the glyph clock (`glyph`, its hour half), a dispatch's prerequisites and a review's verdict record (`prereq`,
// `review_prereq.py`), and the feature's hourly checkpoint (`checkpoint`, `checkpoint.py`), which the step-back bundle (`l7r-gate measure
// step-back`) reads in process since feature 449 T120 removed its door (`reviews-door`). `hm_approval._state_at` is the guard's `feature_approval_hooks::at_rev`, reused.
// The review ledger (feature 449 T83, `ask:449-T83-scope`): `ledger`, the command lines of `ledger_lint.py` and `review_cost.py` over the
// guard's `l7r_records::ledger`, and `ledger_passes`, `ledger_owed.py`'s port.
// The GM-review queue (feature 449 T91, `ask:449-T82-claims`): `gm_review`, `scripts/gm_review.py`'s port behind `l7r-gate gm-review`, the one
// writer of `gm-review.jsonl` and the GM's box, which the round arbiter and the claims tools call in process.
// The reviewer's snapshot (feature 449 T132): `snapshot`, `scripts/reviews/review_snapshot.py`'s port behind `l7r-gate reviews snapshot`.
// The review census and the agent sync (feature 449 T136, `ask:449-phase3-remainder`): `census`, `review_census.py`'s port behind
// `l7r-gate reviews census`, and `agent_sync`, `agent_sync.py`'s port behind `l7r-gate reviews agent-sync`, the one writer of the modal
// checks' agent files' generated guidelines.
// The closing check (feature 449 T127): `closing`, the reasons of `scripts/gates/close_check.py`'s port, which `gm_review` asks in process and
// `cohort`'s `l7r-gate close-check` serves to the push and `make tick`.
// The command line `l7r-gate reviews <verb>` is the program's (`rust/gate/programs/reviews/src/reviews.rs`), and the wait for an agent's
// reply the `wait_reply` crate's, both out of this one since 501 T93.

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

// `_git`: `git -C root args...`'s stdout, stripped, or None when git refused.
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

// `_gitdir`: the repository's absolute COMMON git directory - in a linked worktree of the clone (a builder's pool tree, the landing
// worktree) the clone's own, since every state read through here is the clone's: the review verdicts and discharges, the pairing
// state, the glyph clock and landing marker, the checkpoint's mark and the feature's event log, each written there by the review, the
// hooks or the clone's session (451 T442; T275 moved the prerequisite's own readers). None outside a repository. Read from the files
// by the layout resolver, no `git` started (491 T44): each reader asked it at every call, a fifth of the crate's tests' `git` starts.
pub fn gitdir(root: &Path) -> Option<PathBuf> {
    l7r_base::layout::common_dir(root)
}

// The top of the work tree `path` stands in, the answer `git rev-parse --show-toplevel` gives, with no process started: the nearest
// directory of its real path holding a `.git`. None outside a repository, or where `path` is no directory.
#[must_use]
pub fn top_of(path: &Path) -> Option<PathBuf> {
    let real = std::fs::canonicalize(path).ok().filter(|p| p.is_dir())?;
    real.ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}

// `Path(text)` as pathlib reads it: `.` components and a trailing slash dropped, `.` for nothing.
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

// `_read_json`: the file's JSON object, or an empty one where it is unreadable, not JSON or not an object.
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

// `float(value)` of a JSON value already known truthy-or-zero (`float(x or 0)`).
#[must_use]
pub fn as_float(value: Option<&Value>) -> f64 {
    match value {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::Bool(true)) => 1.0,
        Some(Value::String(s)) => s.trim().parse().unwrap_or(0.0),
        _ => 0.0,
    }
}

// `int(float)`: toward zero.
#[expect(
    clippy::cast_possible_truncation,
    reason = "an epoch time fits an i64, as Python's int() of one does"
)]
#[must_use]
pub fn int_of(at: f64) -> i64 {
    at.trunc() as i64
}

// `time.strftime(fmt, time.localtime(at))`: the standard library reads no time zone, so `date` answers, as `passes.rs` asks it.
#[must_use]
pub fn local_time(at: f64, fmt: &str) -> String {
    let secs = int_of(at.floor());
    Command::new("date")
        .args(["-d", &format!("@{secs}"), &format!("+{fmt}")])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .unwrap_or_default()
}

// The epoch seconds now, as `time.time()`.
#[must_use]
pub fn now() -> f64 {
    l7r_base::iso::now()
}

// `json.dumps(value, indent=1) + "\n"` written to `path`, as `Path.write_text` writes it.
//
// # Errors
//
// Where what it reads, writes or runs fails: the error says which and why.
pub fn write_json(path: &Path, value: &Value) -> std::io::Result<()> {
    std::fs::write(path, l7r_base::pyjson::dumps(value, Some(1), true) + "\n")
}

// An ISO time's epoch seconds as `datetime.fromisoformat(str(t).replace("Z", "+00:00")).timestamp()` reads one, or None.
#[must_use]
pub fn iso_seconds(t: Option<&Value>) -> Option<f64> {
    let text = t?.as_str()?.replace('Z', "+00:00");
    crate::measure::popup_rounds::iso::parse(&text)
}

#[cfg(test)]
mod tests;
