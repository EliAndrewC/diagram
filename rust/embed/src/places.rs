// ONE ARCHIVE SEARCH AT A TIME (501 T97; the GM 2026-12-22: "several research tasks running, but only one of them can be doing an
// archive search at any given time"): `serve` holds one of the machine's places while its model is loaded, as a compile holds a token.
// A place is the `flock(2)` of `place-<i>` in one directory the whole machine reads (`L7R_EMBED_PLACES_DIR`, which
// `scripts/gates/l7r-gate.sh` sets from the account's home, else `$HOME/.cache/l7r-embed-places`), so it is freed when its process
// ends, however it ends, with no daemon and nothing to clear. As many as `L7R_EMBED_PLACES` says (the knob `embed-places`, read by the
// gate's `semantic` crate; 1 unset). WHY: a loaded model holds 1.13 GB for a question and 1.34 GB for a batch of 8 passages of 1,600
// characters, on 4 threads (measured 2026-12-22).
//
// THE COUNT COMES BY THE ENVIRONMENT, not an option: the gate can be a newer build than the tree's embedder, which refuses an option it
// does not know and passes over a variable.
//
// A WAIT HAS NO CEILING, and says who holds the place as it starts and each minute after: past one, a second model would load, which is
// what the place is there to stop. It ends early where the caller has gone, so a killed search loads nothing. A directory that cannot be
// made holds no place, and the search runs, saying so: a place is worth memory, never the search.

use std::fs::File;
use std::io::{Read, Seek, Write};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

// How often a waiter looks again.
// PROCESS: GUESS
const POLL: Duration = Duration::from_millis(500);
// How often a wait is said again.
// PROCESS: GUESS
const NOTICE: Duration = Duration::from_secs(60);

// How a call waits: its looks, its notices, and whether its caller has gone.
pub struct Wait<'a> {
    pub poll: Duration,
    pub notice: Duration,
    pub orphaned: &'a dyn Fn() -> bool,
    pub say: &'a dyn Fn(&str),
}

extern "C" {
    fn flock(fd: i32, operation: i32) -> i32;
}

fn locked(file: &File) -> bool {
    // SAFETY: flock(2) (LOCK_EX 2 | LOCK_NB 4) on a descriptor this process holds open touches no memory
    unsafe { flock(file.as_raw_fd(), 2 | 4) == 0 }
}

// The places' directory by the environment; None where it names neither one nor a home.
#[must_use]
pub fn dir(var: &dyn Fn(&str) -> String) -> Option<PathBuf> {
    let named = var("L7R_EMBED_PLACES_DIR");
    let home = var("HOME");
    if !named.is_empty() {
        Some(PathBuf::from(named))
    } else if home.is_empty() {
        None
    } else {
        Some(Path::new(&home).join(".cache/l7r-embed-places"))
    }
}

// The places by the environment: `L7R_EMBED_PLACES`, 1 where it is unset or no count.
#[must_use]
pub fn count(var: &dyn Fn(&str) -> String) -> usize {
    var("L7R_EMBED_PLACES").parse().unwrap_or(1).max(1)
}

// Place `i` of `dir`, opened; it is made where it is not there, and never emptied here, since another may hold it.
fn open(dir: &Path, i: usize) -> std::io::Result<File> {
    let at = dir.join(format!("place-{i}"));
    let mut how = File::options();
    how.read(true).write(true).create(true).truncate(false);
    how.open(at)
}

// The first free place, held and marked with `who`; else what the held ones say of their holders.
fn look(dir: &Path, count: usize, who: &str) -> std::io::Result<Result<File, Vec<String>>> {
    let mut holders = Vec::new();
    for i in 0..count {
        let mut file = open(dir, i)?;
        if locked(&file) {
            file.set_len(0)?;
            file.rewind()?;
            file.write_all(who.as_bytes())?;
            return Ok(Ok(file));
        }
        let mut said = String::new();
        file.read_to_string(&mut said)?;
        holders.push(said);
    }
    Ok(Err(holders))
}

// One of `dir`'s `count` places held as `who` until the file is dropped, waited for as `wait` says; None where the directory holds none.
//
// # Errors
// The caller went while this waited.
pub fn take(dir: &Path, count: usize, who: &str, wait: &Wait) -> Result<Option<File>, String> {
    let mut said: Option<Instant> = None;
    loop {
        let looked = std::fs::create_dir_all(dir).and_then(|()| look(dir, count, who));
        let holders = match looked {
            Ok(Ok(file)) => return Ok(Some(file)),
            Ok(Err(holders)) => holders,
            Err(e) => {
                (wait.say)(&format!(
                    "l7r-embed: this search holds no place, so another may run beside it: {}: {e}",
                    dir.display()
                ));
                return Ok(None);
            }
        };
        if (wait.orphaned)() {
            return Err("its caller ended while it waited for a place".to_owned());
        }
        if said.is_none_or(|at| at.elapsed() >= wait.notice) {
            (wait.say)(&format!("l7r-embed: waiting - {count} archive search(es) run at once on this machine (make tiers, embed-places), and the place is held by {}", holders.join("; ")));
            said = Some(Instant::now());
        }
        std::thread::sleep(wait.poll);
    }
}

// The place this process's `serve` holds, by the environment `var` reads.
//
// # Errors
// [`take`]'s.
pub fn held(var: &dyn Fn(&str) -> String, say: &dyn Fn(&str)) -> Result<Option<File>, String> {
    let Some(dir) = dir(var) else {
        return Ok(None);
    };
    let parent = std::os::unix::process::parent_id();
    let cwd = std::env::current_dir().unwrap_or_default();
    let who = format!("pid {} in {}", std::process::id(), cwd.display());
    let wait = Wait {
        poll: POLL,
        notice: NOTICE,
        orphaned: &|| std::os::unix::process::parent_id() != parent,
        say,
    };
    take(&dir, count(var), &who, &wait)
}

#[cfg(test)]
mod tests;
