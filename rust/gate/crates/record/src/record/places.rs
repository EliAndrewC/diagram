// THE RECORD'S HEAVY COMMANDS TAKE TURNS ON THE MACHINE (511 T04): at 2026-12-23 01:41Z seven `record check-bundle` runs of 208 to
// 228 MB each started within a minute for two research sessions, the container stood at 11.1 of its 12 GB, and memguard killed the
// promotion's runner and two builders' rustc. Each verb of [`HEAVY`] holds one of the machine's places before it reads anything, so a
// call that waits holds neither the record nor any lock of the check state or the tree.
//
// A place is the `flock(2)` of `place-<i>` in the directory `L7R_RECORD_PLACES_DIR` names, which `scripts/gates/l7r-gate.sh` sets
// from the account's own home, so every tree's calls meet the same ones and one is freed however its process ends; as many as the knob
// `record-places` says (`make tiers`). Where nothing names the directory (a verb run in process, a test) no place is held. The
// archive searches' places (`rust/embed/src/places.rs`) are the same means, kept apart: that crate builds on none of the gate's.
//
// A WAIT HAS NO END but the record gate's: calls started together would run out of patience together, and start together, the burst the
// places are there to stop. `scripts/gates/entry-gate.sh` alone names a longest wait ([`MOST_VAR`], seconds), since a landing waits
// there with the lane held; past it that one call runs with no place, saying so. A directory that cannot be used holds no place either.

use std::fs::File;
use std::io::{Read as _, Seek as _, Write as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

// The verbs that read the record whole, or a good part of it. The last four were outside it until 511 T93: two `record site` of 354 MB
// stood beside a check-bundle on 2026-12-23, at 8.4 of the container's 10 GB, and a builder's test run was killed; the peaks measured
// that day: open-questions 266 MB, translation-owed 238. glossary, footnote-census, record-prepass, style-prepass and canon stayed under
// 70 and take none.
const HEAVY: [&str; 8] = [
    "check-bundle",
    "record-owed",
    "apply-edits",
    "modal-bundle",
    "site",
    "translation-owed",
    "open-questions",
    "modal-triage",
];

pub const DIR_VAR: &str = "L7R_RECORD_PLACES_DIR";
// The longest wait in seconds, set by the record gate's own call; unset or no number, the wait has no end.
pub const MOST_VAR: &str = "L7R_RECORD_PLACES_MOST";

// How a call waits: its looks, its notices, its longest wait (None: no end), and where it says so.
pub struct Wait<'a> {
    pub poll: Duration,
    pub notice: Duration,
    pub most: Option<Duration>,
    pub say: &'a dyn Fn(&str),
}

// How often a waiter looks again.
// PROCESS: GUESS
const POLL: Duration = Duration::from_secs(1);
// How often a wait is said again.
// PROCESS: GUESS
const NOTICE: Duration = Duration::from_secs(60);

// The first free place of `dir`, held and marked with `who`; else what the held ones say of their holders.
fn look(dir: &Path, count: usize, who: &str) -> std::io::Result<Result<File, Vec<String>>> {
    let mut holders = Vec::new();
    for i in 0..count {
        let at = dir.join(format!("place-{i}"));
        if let Some(mut file) = l7r_base::tool::flock_within(&at, 0.0)? {
            file.set_len(0)?;
            file.rewind()?;
            file.write_all(who.as_bytes())?;
            return Ok(Ok(file));
        }
        let mut said = String::new();
        File::open(&at)?.read_to_string(&mut said)?;
        holders.push(said);
    }
    Ok(Err(holders))
}

// One of `dir`'s `count` places, held as `who` until the file is dropped; None where the call runs without one.
pub fn take(dir: &Path, count: usize, who: &str, wait: &Wait) -> Option<File> {
    let began = Instant::now();
    let mut said: Option<Instant> = None;
    loop {
        let holders = match look(dir, count, who) {
            Ok(Ok(file)) => return Some(file),
            Ok(Err(holders)) => holders.join("; "),
            Err(e) => {
                (wait.say)(&format!(
                    "record: running with no place held: {}: {e}",
                    dir.display()
                ));
                return None;
            }
        };
        if let Some(most) = wait.most.filter(|most| began.elapsed() >= *most) {
            (wait.say)(&format!(
                "record: running with no place held, {} s waited on {holders}",
                most.as_secs()
            ));
            return None;
        }
        if said.is_none_or(|at| at.elapsed() >= wait.notice) {
            (wait.say)(&format!("record: waiting - {count} of the record's heavy commands run at once on this machine (make tiers, record-places), held by {holders}"));
            said = Some(Instant::now());
        }
        std::thread::sleep(wait.poll);
    }
}

// The place a `record <verb>` holds while it runs; None for a verb that needs none.
#[must_use]
pub fn held(
    args: &[String],
    var: &dyn Fn(&str) -> String,
    cwd: &Path,
    say: &dyn Fn(&str),
) -> Option<File> {
    let verb = args.first().filter(|v| HEAVY.contains(&v.as_str()))?;
    let dir = Some(PathBuf::from(var(DIR_VAR))).filter(|d| !d.as_os_str().is_empty())?;
    let who = format!("pid {} ({verb} in {})", std::process::id(), cwd.display());
    let wait = Wait {
        poll: POLL,
        notice: NOTICE,
        most: var(MOST_VAR).parse().ok().map(Duration::from_secs),
        say,
    };
    take(&dir, l7r_lane::tiers::record_places_at(cwd), &who, &wait)
}

#[cfg(test)]
mod tests;
