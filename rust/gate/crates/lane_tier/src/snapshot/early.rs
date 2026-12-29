// A snapshot's checks run (step 3): the quick ones first (`order.rs`), all of them, and the ones that can compile after them.
//
// A quick check that fails is said at once, in a `failed` line. Then `develop` is asked that check, in the tier's one tree, before
// anything compiles, and an `asked-develop` line says whether the same findings stand there
// (`lane_base/src/attribute/alike.rs`). Where they do, no change of the snapshot brought them and the run goes on: the rest of its
// results are wanted. Where they do not, the snapshot cannot be promoted, and the run ends there: `red.rs` deals with the failure
// as with any other, and the next snapshot shows what else is wrong.
//
// The checks left so are named on the `run` line (`unrun`) beside what ended it (`ended`), so nothing takes them for passed.

use std::path::Path;
use std::time::SystemTime;

use karo_event_log::guards::event_log_hooks::now_stamp;
use serde_json::{json, Value};

use super::asked::{self, Answer};
use super::{line, minutes_since, order, timed, untested, Tier, REPORTED};
use crate::attribute::alike::alike;

// A snapshot about to be checked.
pub(super) struct At<'a> {
    pub id: &'a str,
    pub s: &'a str,
    pub d: &'a str,
    pub tree: &'a Path,
    pub attempt: &'a Path,
    // the commit its Rust tests are taken from in place of `develop` (`untested.rs`)
    pub since: Option<&'a str>,
    // when the snapshot was taken up, by the tier's clock
    pub began: f64,
}

// What a snapshot's checks came to.
#[derive(Default)]
pub(super) struct Ran {
    // the first red check's exit, 0 for none
    pub code: i32,
    pub red: Vec<String>,
    pub reported: Vec<String>,
    // each check's entry on the `run` line, in the order they ran
    pub checks: Vec<Value>,
    // what ended the run before its last check, and the checks so left, a reported one not among them
    pub ended: Option<Vec<String>>,
    pub unrun: Vec<String>,
    // where the run ended early, when its own last check did, `develop`'s answer after it: the events log is read up to here
    pub until: Option<String>,
    // the tier's clock as the last check ended, before the wait for `develop`'s answers
    pub over: Option<f64>,
    // what `develop` answered beside the run (`asked.rs`)
    pub asked: Vec<Answer>,
}

impl Ran {
    // The snapshot held by the runner's own questions (`questions.rs`), red in `held`: no check is run.
    pub(super) fn held(t: &Tier, held: &[String]) -> Self {
        Self {
            code: 1,
            red: held.to_vec(),
            ended: Some(held.to_vec()),
            unrun: judged(t.checks),
            ..Self::default()
        }
    }

    // Runs `target` on the snapshot and keeps what it came to: its exit and its own output where it is red, a reported check's left out.
    fn run(&mut self, t: &Tier, at: &At, target: &str) -> Option<(i32, String)> {
        let before = len(at.attempt);
        let words = untested::words(target, at.since);
        let (exit, said) = timed(t, at.tree, &words, at.attempt);
        self.checks.push(said);
        if exit == 0 {
            return None;
        }
        if REPORTED.contains(&target) {
            self.reported.push(target.to_owned());
            return None;
        }
        self.red.push(target.to_owned());
        if self.code == 0 {
            self.code = exit;
        }
        Some((exit, untested::output(at.attempt, before)))
    }
}

// `checks` without the reported ones, whose red holds no snapshot.
fn judged(checks: &[String]) -> Vec<String> {
    let judged = checks.iter().filter(|c| !REPORTED.contains(&c.as_str()));
    judged.cloned().collect()
}

// How long the attempt file `at` is now.
fn len(at: &Path) -> usize {
    std::fs::metadata(at).map_or(0, |m| usize::try_from(m.len()).unwrap_or(0))
}

// The snapshot's checks run.
//
// # Errors
//
// A line that could not be written, or a tree that could not be brought to `develop` and back.
// PROCESS: GATE_PREFLIGHT_FIRST.promotion_cheap_first
pub(super) fn checks(t: &Tier, at: &At) -> Result<Ran, String> {
    let order = order::of(t, at.tree, t.checks);
    let mut ran = Ran::default();
    let mut failed: Vec<(&String, String)> = Vec::new();
    for target in &order.quick {
        if let Some((code, output)) = ran.run(t, at, target) {
            line(
                t.common,
                "failed",
                &json!({"id": at.id, "snapshot": at.s, "check": target, "code": code,
                        "minutes": minutes_since(t, at.began), "attempt": at.attempt.to_string_lossy()}),
            )?;
            failed.push((target, output));
        }
    }
    let until = now_stamp(SystemTime::now());
    let mine = brought(t, at, &failed)?;
    if !mine.is_empty() {
        ran.ended = Some(mine);
        ran.unrun = judged(&order.slow);
        ran.until = Some(until);
        return Ok(ran);
    }
    let run = || {
        for target in &order.slow {
            ran.run(t, at, target);
        }
        (now_stamp(SystemTime::now()), (t.now)())
    };
    let ((until, over), asked) = asked::beside(t, at, run)?;
    (ran.until, ran.over, ran.asked) = (Some(until), Some(over), asked);
    Ok(ran)
}

// Those of the `failed` quick checks that `develop` does not fail alike. The tree is brought to `develop` for them and back to the snapshot.
fn brought(t: &Tier, at: &At, failed: &[(&String, String)]) -> Result<Vec<String>, String> {
    let mut mine = Vec::new();
    if failed.is_empty() {
        return Ok(mine);
    }
    let tree = (t.tree)(at.d)?;
    let attempt = at.attempt.with_file_name(format!("{}-asked.log", at.id));
    crate::tier::at(&attempt, std::fs::File::create(&attempt).map(drop))?;
    for (target, output) in failed {
        let before = len(&attempt);
        let (code, said) = timed(t, &tree, target, &attempt);
        let theirs = untested::output(&attempt, before);
        let same = code != 0 && alike(output, &theirs);
        line(
            t.common,
            "asked-develop",
            &json!({"id": at.id, "snapshot": at.s, "develop": at.d, "check": target, "code": code, "same": same,
                    "minutes": said["minutes"], "attempt": attempt.to_string_lossy()}),
        )?;
        if !same {
            mine.push((*target).clone());
        }
    }
    (t.tree)(at.s).map(|_| mine)
}
