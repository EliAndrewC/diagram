// THE RECORD'S HEAVY COMMANDS TAKE TURNS ON THE MACHINE. Each takes hundreds of MB, and research sessions start several within a minute:
// together they fill the container's memory, and memguard then kills other work, a builder's compiler or the lane's runner. Each command
// of [`HEAVY`] holds one of the machine's places before it reads anything, so a call that waits holds neither the record nor any lock
// of the check state or the tree.
//
// A place is the `flock(2)` of `place-<i>` in the directory `L7R_RECORD_PLACES_DIR` names, which `scripts/gates/l7r-gate.sh` sets
// from the account's own home, so every tree's calls meet the same ones and one is freed however its process ends; as many as the knob
// `record-places` says (`make tiers`). Where nothing names the directory (a verb run in process, a test) no place is held. The
// archive searches' places (`rust/embed/src/places.rs`) are the same means, kept apart: that crate builds on none of the gate's.
//
// The push checks build the record in their own process and no `record` command, so their row asks [`held_in_push`].
//
// A WAIT HAS NO END but a landing's: calls started together would run out of patience together, and start together, the burst the
// places are there to stop. A longest wait ([`MOST_VAR`], seconds) is named by `scripts/gates/entry-gate.sh`, by the gate's preflight
// (`rust/gate/crates/measure/src/preflight.rs`) and by [`held_in_push`] alone, since a landing waits there with the lane held; past it that one call runs with
// no place, saying so. A directory that cannot be used holds no place either.

use std::fs::File;
use std::io::{Read as _, Seek as _, Write as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use l7r_os::tool::Held;

// The commands that hold a place, each as `l7r-gate` is given it: every one measured past about 150 MB, the bar of 511 T93 (a GUESS).
// `record check` runs any command it is handed under its stamp, which may be a heavy one itself: only its own site build,
// `record check record`, holds one, or that command would wait on the place its own caller holds. The arbiter's bundle asks the
// record's checks what is owed, as a check bundle does. A record verb in neither this list nor the tests' `LIGHT`, which gives each
// one's peak, fails `places/tests.rs`: until T93 a heavy verb left out was found by memguard killing a process.
const HEAVY: &[&str] = &[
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

// The longest wait of a landing's push checks, in seconds: 15 minutes, as `scripts/gates/entry-gate.sh`'s.
// PROCESS: MEMORY_BOUGHT_WITH_TIME.record_takes_turns
const PUSH_MOST: &str = "900";

// How a call waits: its looks, its notices, its longest wait (None: no end), where it says so, and what passes the time between two looks.
pub struct Wait<'a> {
    pub poll: Duration,
    pub notice: Duration,
    pub most: Option<Duration>,
    pub say: &'a dyn Fn(&str),
    pub pause: &'a dyn Fn(Duration),
}

// How often a waiter looks again.
// PROCESS: GUESS
const POLL: Duration = Duration::from_secs(1);
// How often a wait is said again.
// PROCESS: GUESS
const NOTICE: Duration = Duration::from_secs(60);

// The first free place of `dir`, held and marked with `who`; else what the held ones say of their holders.
fn look(dir: &Path, count: usize, who: &str) -> std::io::Result<Result<Held, Vec<String>>> {
    let mut holders = Vec::new();
    for i in 0..count {
        let at = dir.join(format!("place-{i}"));
        if let Some(file) = l7r_os::tool::flock_within(&at, 0.0)? {
            let mut held = Held(file);
            let file = &mut held.0;
            file.set_len(0)?;
            file.rewind()?;
            file.write_all(who.as_bytes())?;
            return Ok(Ok(held));
        }
        let mut said = String::new();
        File::open(&at)?.read_to_string(&mut said)?;
        holders.push(said);
    }
    Ok(Err(holders))
}

// PROCESS: MEMORY_BOUGHT_WITH_TIME.record_takes_turns
// One of `dir`'s `count` places, held as `who` until it is dropped, and free then at once, whatever child another thread is
// starting (it has a copy of the open file until its exec); None where the call runs without one.
pub fn take(dir: &Path, count: usize, who: &str, wait: &Wait) -> Option<Held> {
    let began = Instant::now();
    let mut said: Option<Instant> = None;
    loop {
        let holders = match look(dir, count, who) {
            Ok(Ok(held)) => return Some(held),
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
        (wait.pause)(wait.poll);
    }
}

// The command of [`HEAVY`] that `l7r-gate <area> <args>` is; None for one that needs no place.
fn heavy(area: &str, args: &[String]) -> Option<&'static str> {
    HEAVY.iter().copied().find(|command| {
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
    (say, pause): (&dyn Fn(&str), &dyn Fn(Duration)),
) -> Option<Held> {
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
        pause,
    };
    take(&dir, l7r_lane::tiers::record_places_at(cwd), &who, &wait)
}

// A wait's line, on stderr.
fn said(line: &str) {
    eprintln!("{line}");
}

fn env(key: &str) -> String {
    std::env::var(key).unwrap_or_default()
}

// [`held`] for this process: its own environment and directory, its waits said on stderr.
#[must_use]
pub fn held_here(area: &str, args: &[String]) -> Option<Held> {
    let cwd = std::env::current_dir().unwrap_or_default();
    held(area, args, &env, &cwd, (&said, &std::thread::sleep))
}

// [`held_here`] for a row the push checks run in their own process, `words` its command form. A hand-in names its base in
// `L7R_DELTA_BASE` and waits with no end; without one the call is a landing's, the lane held, and waits [`PUSH_MOST`].
#[must_use]
pub fn held_in_push(words: &[&str]) -> Option<Held> {
    let (area, args) = words.split_first()?;
    let args: Vec<String> = args.iter().map(|&a| a.to_owned()).collect();
    let cwd = std::env::current_dir().unwrap_or_default();
    let var = |k: &str| push_var(&env, k);
    held(area, &args, &var, &cwd, (&said, &std::thread::sleep))
}

// `key` as the push checks read it from `var`: a landing's longest wait where the call names none.
fn push_var(var: &dyn Fn(&str) -> String, key: &str) -> String {
    let said = var(key);
    if key == MOST_VAR && said.is_empty() && var(l7r_gate_core::delta_base::VAR).is_empty() {
        PUSH_MOST.to_owned()
    } else {
        said
    }
}

#[cfg(test)]
mod tests;
