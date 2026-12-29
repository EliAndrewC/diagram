// ONE ARCHIVE SEARCH'S MODEL AT A TIME: the server ([`crate::host`]) holds one of the machine's places while its model is loaded, as a
// compile holds a token. WHY: a loaded model holds 1.13 GB for a question and 1.34 GB for a batch of 8 passages of 1,600 characters, on 4
// threads, so several at once could take the container over its memory cap.
//
// A place is the `flock(2)` of `place-<i>` in one directory the whole machine reads (`KARO_EMBED_PLACES_DIR`, which
// `scripts/gates/karo-gate.sh` sets from the account's home, else `$HOME/.cache/l7r-embed-places`), so it is freed when its process ends,
// however it ends, with nothing to clear. The searches of trees on one code share that server and so its place; a tree whose embedder
// differs waits for it. There are as many places as `L7R_EMBED_PLACES` says (1 unset), which the gate's `semantic` crate sets from the knob
// `embed-places`.
//
// THE COUNT COMES BY THE ENVIRONMENT, not an option: the gate can be a newer build than the tree's embedder, which refuses an option it
// does not know and passes over a variable.
//
// A WAIT HAS NO CEILING, and says who holds the place as it starts and each minute after: past one, a second model would load, which is
// what the place is there to stop. Each look marks `wanted`, which the holder reads ([`wanted`]) to go sooner. A directory that cannot be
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
// How long a waiter's mark says that one waits: past the time between two looks on a loaded machine.
// PROCESS: GUESS
const FRESH: Duration = Duration::from_secs(3);

// The file each waiter writes at each of its looks.
const WANTED: &str = "wanted";

// How a call waits: its looks and its notices.
pub struct Wait<'a> {
    pub poll: Duration,
    pub notice: Duration,
    pub say: &'a dyn Fn(&str),
}

impl<'a> Wait<'a> {
    // A server's wait, said by `say`.
    #[must_use]
    pub fn saying(say: &'a dyn Fn(&str)) -> Self {
        Self {
            poll: POLL,
            notice: NOTICE,
            say,
        }
    }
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
    let named = var("KARO_EMBED_PLACES_DIR");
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
// PROCESS: MEMORY_BOUGHT_WITH_TIME.search_model_one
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
// PROCESS: MEMORY_BOUGHT_WITH_TIME.search_model_one
pub fn take(dir: &Path, count: usize, who: &str, wait: &Wait) -> Option<File> {
    let mut said: Option<Instant> = None;
    loop {
        let looked = std::fs::create_dir_all(dir).and_then(|()| look(dir, count, who));
        let holders = match looked {
            Ok(Ok(file)) => return Some(file),
            Ok(Err(holders)) => holders,
            Err(e) => {
                (wait.say)(&format!(
                    "l7r-embed: this search holds no place, so another may run beside it: {}: {e}",
                    dir.display()
                ));
                return None;
            }
        };
        let _ = std::fs::write(dir.join(WANTED), who);
        if said.is_none_or(|at| at.elapsed() >= wait.notice) {
            (wait.say)(&format!("l7r-embed: waiting - {count} archive search(es) run at once on this machine (make tiers, embed-places), and the place is held by {}", holders.join("; ")));
            said = Some(Instant::now());
        }
        std::thread::sleep(wait.poll);
    }
}

// Whether another waits for a place of the directory `var` names: its mark is `FRESH`.
#[must_use]
pub fn wanted(var: &dyn Fn(&str) -> String) -> bool {
    dir(var)
        .and_then(|d| std::fs::metadata(d.join(WANTED)).ok()?.modified().ok())
        .is_some_and(|at| at.elapsed().unwrap_or_default() < FRESH)
}

// The place this process's server holds, by the environment `var` reads; `L7R_EMBED_FROM` names the tree whose search started it.
#[must_use]
pub fn held(var: &dyn Fn(&str) -> String, say: &dyn Fn(&str)) -> Option<File> {
    let who = format!(
        "pid {}, the shared server a search in {} started",
        std::process::id(),
        var("L7R_EMBED_FROM")
    );
    take(&dir(var)?, count(var), &who, &Wait::saying(say))
}

#[cfg(test)]
mod tests;
