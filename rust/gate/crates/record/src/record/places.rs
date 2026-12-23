// THE RECORD'S HEAVY COMMANDS TAKE TURNS ON THE MACHINE (511 T04): at 2026-12-23 01:41Z seven `record check-bundle` runs of 208 to
// 228 MB each started within a minute for two research sessions, the container stood at 11.1 of its 12 GB, and memguard killed the
// promotion's runner and two builders' rustc. Each command of [`HEAVY`] holds one of the machine's places before it reads anything, so a
// call that waits holds neither the record nor any lock of the check state or the tree.
//
// A place is the `flock(2)` of `place-<i>` in the directory `L7R_RECORD_PLACES_DIR` names, which `scripts/gates/l7r-gate.sh` sets
// from the account's own home, so every tree's calls meet the same ones and one is freed however its process ends; as many as the knob
// `record-places` says (`make tiers`). Where nothing names the directory (a verb run in process, a test) no place is held. The
// archive searches' places (`rust/embed/src/places.rs`) are the same means, kept apart: that crate builds on none of the gate's.
//
// A WAIT HAS NO END but a landing's: calls started together would run out of patience together, and start together, the burst the
// places are there to stop. A longest wait ([`MOST_VAR`], seconds) is named by `scripts/gates/entry-gate.sh` and by the gate's preflight
// (`rust/gate/crates/measure/src/preflight.rs`) alone, since a landing waits there with the lane held; past it that one call runs with
// no place, saying so. A directory that cannot be used holds no place either.

use std::fs::File;
use std::io::{Read as _, Seek as _, Write as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

// The commands that hold a place, each as `l7r-gate` is given it: every one measured past about 150 MB, the bar of 511 T93 (a GUESS).
// `record check` runs any command it is handed under its stamp, which may be a heavy one itself: only its own site build,
// `record check record`, holds one, or that command would wait on the place its own caller holds. The arbiter's bundle asks the
// record's checks what is owed, as a check bundle does. A record verb in neither this list nor the tests' `LIGHT`, which gives each
// one's peak, fails `places/tests.rs`: until T93 a heavy verb left out was found by memguard killing a process.
const HEAVY: [&str; 12] = [
    "record check-bundle",
    "record record-owed",
    "record apply-edits",
    "record modal-bundle",
    "record site",
    "record site-stale",
    "record check record",
    "record translation-owed",
    "record open-questions",
    "record modal-triage",
    "record agent-census",
    "arbiter bundle",
];

pub const DIR_VAR: &str = "L7R_RECORD_PLACES_DIR";
// The longest wait in seconds, set by a landing's own calls; unset or no number, the wait has no end.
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

// The command of [`HEAVY`] that `l7r-gate <area> <args>` is; None for one that needs no place.
fn heavy(area: &str, args: &[String]) -> Option<&'static str> {
    HEAVY.into_iter().find(|command| {
        let mut words = command.split(' ');
        words.next() == Some(area)
            && words
                .enumerate()
                .all(|(i, word)| args.get(i).is_some_and(|a| a == word))
    })
}

// The place `l7r-gate <area> <args>` holds while it runs; None for a command that needs none.
#[must_use]
pub fn held(
    area: &str,
    args: &[String],
    var: &dyn Fn(&str) -> String,
    cwd: &Path,
    say: &dyn Fn(&str),
) -> Option<File> {
    let command = heavy(area, args)?;
    let dir = Some(PathBuf::from(var(DIR_VAR))).filter(|d| !d.as_os_str().is_empty())?;
    let who = format!(
        "pid {} ({command} in {})",
        std::process::id(),
        cwd.display()
    );
    let wait = Wait {
        poll: POLL,
        notice: NOTICE,
        most: var(MOST_VAR).parse().ok().map(Duration::from_secs),
        say,
    };
    take(&dir, l7r_lane::tiers::record_places_at(cwd), &who, &wait)
}

// [`held`] for this process: its own environment and directory, its waits said on stderr.
#[must_use]
pub fn held_here(area: &str, args: &[String]) -> Option<File> {
    held(
        area,
        args,
        &|k| std::env::var(k).unwrap_or_default(),
        &std::env::current_dir().unwrap_or_default(),
        &|line| eprintln!("{line}"),
    )
}

#[cfg(test)]
mod tests;
