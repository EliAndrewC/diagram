//! A RED STAGING'S TIP NO LONGER HAS (feature 465 T20): before a snapshot batch's red owes a repair - a fix-up builder, an ejection's
//! fix entry or an integrate entry where its revert cannot be made - or an eject, its failing check alone runs again over its crates
//! on `staging`'s current tip, ONE run (`make rust-recheck STEP= CRATE=`). WHY: lane-55 (2026-12-01) froze `develop`'s snapshot
//! 554ad8403c, red in three crates' lint on 465 T16; `staging`'s tip by then held T18's re-hand 3739c26c53, which carried the fix-up
//! r94 that mended that lint, yet the lane filed integrate repair r96 and its builder found nothing to do.
//!
//! - WHEN: every unit of the red is a crate's red Phase line of ONE step a re-run answers alone ([`STEPS`]: `lint`, `format`,
//!   `test`), each crate a directory of `staging`'s tip, no several-crate unit cut short (`(+<k> more)`); `staging`'s tip is not the
//!   snapshot (else it holds nothing newer); and the batch has not re-checked at that tip already. That is one run for each
//!   `staging` tip the batch meets, not one a batch: every ejection's revert lands on `staging` too and moves its tip, so a batch
//!   runs at most one more re-check than it has ejections. Any other red (a cover, a build, a hook suite, a failing test's file, a
//!   first-pass row, a review finding) goes on as before: the label is the algorithmically easier route, not a limit of a
//!   crate-scoped run - a `cover-run` or `cover-build` unit names its crates, and a `<file> test` unit's crate is known from its
//!   path, so those two could be re-checked too (tier review lane-57's f94, left for a task of its own).
//! - GREEN on `staging`'s tip: a `recheck` line (`code` 0), the repair DROPPED in the batch's one end line, nothing ejected or filed;
//!   the batch ends with what landed and its changes wait for `develop`'s next snapshot, which holds the fix. No batch forms again on
//!   the same snapshot ([`waits`]): the correctness tier moves `develop` on to the fix.
//! - RED there (or a run that could not start): a `recheck` line with its code, and the red goes on as before.

use std::path::Path;
use std::process::Stdio;

use l7r_gate_land::land::branches::{self, short, STAGING};
use serde_json::{json, Value};

use super::super::{features, git, in_tree, spec_of, HandIn, Lane, Redden};
use crate::log;

/// The lane log's event of a re-check.
pub const EVENT: &str = "recheck";
/// The Makefile's target that runs one step over its crates.
const TARGET: &str = "rust-recheck";
/// The steps a crate-scoped run answers alone.
const STEPS: [&str; 3] = ["lint", "format", "test"];

/// The one step and the crates of `units`, where every unit is `<dir> ... <step>` of one step of [`STEPS`] and no unit is cut short.
fn checkable(units: &[String]) -> Option<(String, Vec<String>)> {
    let mut step: Option<&str> = None;
    let mut crates: Vec<String> = Vec::new();
    for u in units {
        let words: Vec<&str> = u.split_whitespace().collect();
        let (last, dirs) = words.split_last()?;
        if !STEPS.contains(last) || dirs.is_empty() || dirs.iter().any(|d| d.starts_with('(')) {
            return None;
        }
        if step.is_some_and(|s| s != *last) {
            return None;
        }
        step = Some(last);
        for d in dirs {
            if !crates.iter().any(|c| c == d) {
                crates.push((*d).to_owned());
            }
        }
    }
    Some((step?.to_owned(), crates))
}

/// Whether a green re-check ended a batch frozen at `d` (the module's doc): no batch forms again there.
pub(super) fn waits(lane: &[Value], d: &str) -> bool {
    lane.iter()
        .any(|x| x["event"] == EVENT && x["code"] == 0 && x["frozen"] == d)
}

/// The red `r` of batch `id`'s `set`, frozen at `d`, its candidate checked out in `tree` (the module's doc): the batch's end line
/// where its check is green on `staging`'s tip, else none - the tree's HEAD put back where it was either way.
///
/// # Errors
///
/// `staging` unreadable, or a line that could not be written.
pub(super) fn dropped(
    l: &Lane,
    id: &str,
    d: &str,
    tree: &Path,
    set: &[&HandIn],
    r: &Redden,
) -> Result<Option<String>, String> {
    let Some((step, crates)) = checkable(&r.units) else {
        return Ok(None);
    };
    let Some(tip) = branches::tip(tree, STAGING)? else {
        return Ok(None);
    };
    let lines = log::read(l.common);
    let frozen = lines
        .iter()
        .find(|x| x["event"] == "batch" && x["batch"] == id)
        .and_then(|x| x["snapshot"].as_str())
        .unwrap_or(d)
        .to_owned();
    let done = lines
        .iter()
        .any(|x| x["event"] == EVENT && x["batch"] == id && x["staging"] == tip.as_str());
    if tip == d || tip == frozen || done {
        return Ok(None);
    }
    let back = git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned();
    if git(tree, &["checkout", "-q", "--detach", &tip]).0 != Some(0) {
        let _ = git(tree, &["checkout", "-q", "--detach", &back]);
        return Ok(None);
    }
    let code = if crates.iter().all(|c| tree.join(c).is_dir()) {
        Some(run(tree, id, set, &step, &crates, &r.attempt)?)
    } else {
        None
    };
    let _ = git(tree, &["reset", "-q", "--hard"]);
    let _ = git(tree, &["checkout", "-q", "--detach", &back]);
    let Some(code) = code else {
        return Ok(None);
    };
    let kept = format!("{}.recheck.log", r.attempt);
    l.append(
        EVENT,
        &json!({"batch": id, "n": r.n, "snapshot": d, "frozen": frozen, "staging": tip, "units": r.units,
                "step": step, "crates": crates, "code": code, "attempt": kept}),
    )?;
    if code != 0 {
        return Ok(None);
    }
    Ok(Some(format!(
        "lane: batch {id} (develop's snapshot {}) red at attempt {} in {} - green on staging's tip {} ({step} over its crates, one run): repair dropped, nothing ejected; the batch ends and its changes wait for develop's next snapshot: {kept}",
        short(d),
        r.n,
        r.units.join(", "),
        short(&tip)
    )))
}

/// `make rust-recheck STEP= CRATE=` in `tree`, its output kept beside `attempt`: its exit (-1 where it could not start or be kept).
fn run(
    tree: &Path,
    id: &str,
    set: &[&HandIn],
    step: &str,
    crates: &[String],
    attempt: &str,
) -> Result<i32, String> {
    let kept = format!("{attempt}.recheck.log");
    let Ok((out, err)) = std::fs::File::create(&kept).and_then(|f| Ok((f.try_clone()?, f))) else {
        return Ok(-1);
    };
    // the filing feature's, as the landing's own `make` was given it (`flaky::alone`'s rule)
    let features = features(set);
    let spec = spec_of(tree, id, features.first().map_or("", String::as_str))?;
    let spec_dir = format!("specs/{spec}");
    let env = [
        ("SPECIFY_FEATURE", spec.as_str()),
        ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
        ("L7R_LANE_BATCH", id),
    ];
    let words = [
        "--no-print-directory".to_owned(),
        TARGET.to_owned(),
        format!("STEP={step}"),
        format!("CRATE={}", crates.join(" ")),
    ];
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    Ok(in_tree(tree, &words, &env)
        .stdout(Stdio::from(out))
        .stderr(Stdio::from(err))
        .status()
        .map_or(-1, |s| s.code().unwrap_or(-1)))
}

#[cfg(test)]
mod tests;
