// THE HEAVY COMMANDS TAKE TURNS ON THE MACHINE. Each takes hundreds of MB, and sessions start several within a minute: together they fill
// the container's memory, and memguard then kills other work, a builder's compiler or the lane's runner. Each command of the project's list
// [`LIST`] holds one of the machine's places before it reads anything, so a call that waits holds neither what it reads nor any lock of the
// check state or the tree.
//
// A place is the `flock(2)` of `place-<i>` in the directory `KARO_RECORD_PLACES_DIR` names, which `scripts/gates/karo-gate.sh` sets
// from the account's own home, so every tree's calls meet the same ones and one is freed however its process ends; as many as the knob
// `record-places` says (`make tiers`). Where nothing names the directory (a verb run in process, a test) no place is held. The searches'
// embedder has places of its own, the same means kept apart: it builds on none of the gate's crates.
//
// The push checks run some rows in their own process and as no command, so such a row asks [`held_in_push`].
//
// A WAIT HAS NO END but a landing's: calls started together would run out of patience together, and start together, the burst the
// places are there to stop. A longest wait ([`MOST_VAR`], seconds) is named by the landing's own gate scripts, by the gate's preflight
// (`rust/gate/crates/measure/src/preflight.rs`) and by [`held_in_push`] alone, since a landing waits there with the lane held; past it that one call runs with
// no place, saying so. A directory that cannot be used holds no place either.

use std::fs::File;
use std::io::{Read as _, Seek as _, Write as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use karo_os::tool::Held;

// The project's list of the commands that hold a place (`.settings/project/names.toml`), each as `karo-gate` is given it. Which are heavy is
// the project's to say, since what they read is its own.
pub const LIST: &str = "heavy-commands";

pub const DIR_VAR: &str = "KARO_RECORD_PLACES_DIR";
// The longest wait in seconds, set by a landing's own calls; unset or no number, the wait has no end.
pub const MOST_VAR: &str = "KARO_RECORD_PLACES_MOST";

// The longest wait of a landing's push checks, in seconds: 15 minutes, as in the landing's own gate scripts.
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
        if let Some(file) = karo_os::tool::flock_within(&at, 0.0)? {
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
            (wait.say)(&format!("record: waiting - {count} heavy commands run at once on this machine (make tiers, record-places), held by {holders}"));
            said = Some(Instant::now());
        }
        (wait.pause)(wait.poll);
    }
}

// The command of `list` that `karo-gate <area> <args>` is; None for one that needs no place.
#[must_use]
pub fn heavy<'a>(list: &'a [String], area: &str, args: &[String]) -> Option<&'a str> {
    list.iter().map(String::as_str).find(|command| {
        let mut words = command.split(' ');
        words.next() == Some(area)
            && words
                .enumerate()
                .all(|(i, word)| args.get(i).is_some_and(|a| a == word))
    })
}

// The place `karo-gate <area> <args>` holds while it runs, where `list` has it; None for a command that needs none.
#[must_use]
pub fn held(
    list: &[String],
    (area, args): (&str, &[String]),
    var: &dyn Fn(&str) -> String,
    cwd: &Path,
    (say, pause): (&dyn Fn(&str), &dyn Fn(Duration)),
) -> Option<Held> {
    let command = heavy(list, area, args)?;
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
    take(&dir, karo_lane::tiers::record_places_at(cwd), &who, &wait)
}

// A wait's line, on stderr.
fn said(line: &str) {
    eprintln!("{line}");
}

fn env(key: &str) -> String {
    std::env::var(key).unwrap_or_default()
}

// The tree the launcher started this program for, whose verbs these are, or `cwd` where it names none.
fn tools_tree(cwd: &Path) -> PathBuf {
    std::env::var_os("KARO_GATE_TREE").map_or_else(|| cwd.to_owned(), PathBuf::from)
}

// The commands that the project of the tree at `tree` lists as heavy ([`LIST`]). One whose base is older than the list has its checkout's:
// read as none, its calls would hold no place, and start together.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.never_read_as_unset
#[must_use]
pub fn listed(tree: &Path) -> Vec<String> {
    karo_project::Names::at(tree).list_kept(LIST)
}

// [`held`] for this process: its own environment and directory, its waits said on stderr.
#[must_use]
pub fn held_here(area: &str, args: &[String]) -> Option<Held> {
    let cwd = std::env::current_dir().unwrap_or_default();
    held(
        &listed(&tools_tree(&cwd)),
        (area, args),
        &env,
        &cwd,
        (&said, &std::thread::sleep),
    )
}

// [`held_here`] for a row the push checks run in their own process, `words` its command form. A hand-in names its base in
// `KARO_DELTA_BASE` and waits with no end; without one the call is a landing's, the lane held, and waits [`PUSH_MOST`].
#[must_use]
pub fn held_in_push(words: &[&str]) -> Option<Held> {
    let (area, args) = words.split_first()?;
    let args: Vec<String> = args.iter().map(|&a| a.to_owned()).collect();
    let cwd = std::env::current_dir().unwrap_or_default();
    let var = |k: &str| push_var(&env, k);
    held(
        &listed(&tools_tree(&cwd)),
        (area, &args),
        &var,
        &cwd,
        (&said, &std::thread::sleep),
    )
}

// `key` as the push checks read it from `var`: a landing's longest wait where the call names none.
fn push_var(var: &dyn Fn(&str) -> String, key: &str) -> String {
    let said = var(key);
    if key == MOST_VAR && said.is_empty() && var(karo_gate_core::delta_base::VAR).is_empty() {
        PUSH_MOST.to_owned()
    } else {
        said
    }
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
