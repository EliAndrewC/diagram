// Hand-ins take turns at the last step. A hand-in onto `staging` reads its tip, applies the work there, checks it and moves `staging`,
// which takes a minute at the median and can take ten. Several at once would each send the others back to start again. So one at a time
// does those steps, from the reading of the tip to the won swap, and the others wait in the order they came. A hand-in that stops, at a
// conflict or a refusal, ends its turn as its process ends, so a builder resolving one holds nobody up.
//
// The line is a directory of tickets, `<git common dir>/l7r-hand-in-turn/<n>`, each locked (`flock`) by its hand-in while it runs. A
// new hand-in takes the number past the highest, under the directory's own lock, and waits for each lower ticket's lock in turn. A
// hand-in that was killed holds no lock, so its ticket stops nobody. A number below a standing ticket is never given again, so a
// waiter's open tickets are always those that came before it.
//
// A hand-in that builds its own tools takes its ticket only once they are built and its work is a commit, and reads the tip again in
// its turn (`Hand::wait` in `hand_in.rs`), so that a compile, and the wait for a place to compile, stand in nobody's way.
//
// The turn saves work and guards nothing: `staging` still moves by the swap alone (`branches::advance`). So a hand-in that has waited
// [`TURN_WAIT_S`], or whose ticket could not be made, says so and goes on without a turn, at worst losing a swap.

use std::cell::Cell;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::Instant;

use l7r_base::tool::{flock, flock_within};

// The tickets' directory in the git common directory, and its lock.
pub(super) const DIR: &str = "l7r-hand-in-turn";
const LOCK: &str = "lock";
// How long the directory's lock is waited for, in seconds: it is held for a listing and one file's making. A GUESS knob.
// PROCESS: GUESS
const LOCK_WAIT_S: f64 = 10.0;
// How long a hand-in waits for those before it, in seconds, before it goes on without a turn. A GUESS knob: an hour is past the 33
// minutes of the 99th percentile hand-in (`docs/process/audits/hand-in-turn.md`), so that only a hung hand-in is waited out.
// PROCESS: GUESS
pub const TURN_WAIT_S: u64 = 3600;

thread_local! {
    // Whether this thread's hand-in holds a turn: one it runs inside itself (a test's second writer) waits for none.
    static HELD: Cell<bool> = const { Cell::new(false) };
}

// A hand-in's turn, given up as it is dropped.
pub(super) struct Turn {
    ticket: PathBuf,
    // The lock lasts as long as this open file.
    _lock: File,
}

impl Drop for Turn {
    fn drop(&mut self) {
        HELD.with(|h| h.set(false));
        let _ = std::fs::remove_file(&self.ticket);
    }
}

// The turn of a hand-in in the clone whose git common directory is `common`, once every hand-in that came before it has ended; none
// where it goes on without one, which is said on stderr unless it runs inside another hand-in's turn.
pub(super) fn taken(common: &Path) -> Option<Turn> {
    taken_within(common, TURN_WAIT_S)
}

// [`taken`], those before it waited for at most `wait` seconds in all.
pub(super) fn taken_within(common: &Path, wait: u64) -> Option<Turn> {
    if HELD.with(Cell::get) {
        return None;
    }
    let (turn, before) = match ticket(&common.join(DIR)) {
        Ok(got) => got,
        Err(why) => {
            eprintln!("hand-in: goes on without a turn among the hand-ins: {why}");
            return None;
        }
    };
    if !ended(before, wait) {
        eprintln!(
            "hand-in: a hand-in before it has not ended in {wait} s, so it goes on without a turn"
        );
        return None;
    }
    HELD.with(|h| h.set(true));
    Some(turn)
}

// Whether each hand-in of the tickets `before` ended within `wait` seconds in all. A ticket's lock is let go as soon as it is had. If
// this hand-in kept it, a hand-in standing between the two, which waits for the same ticket, could not go on; and since this one waits
// for that one, neither would.
fn ended(before: Vec<File>, wait: u64) -> bool {
    let (began, ahead) = (Instant::now(), before.len());
    let mut told = false;
    for file in before {
        if flock(&file, "-n") {
            continue;
        }
        if !told {
            eprintln!("hand-in: waiting its turn, up to {ahead} hand-in(s) before it (501 T91)");
            told = true;
        }
        let left = wait.saturating_sub(began.elapsed().as_secs());
        if !flock(&file, &format!("--timeout={left}")) {
            return false;
        }
    }
    true
}

// A new ticket in `dir`, locked, and the open files of those before it, lowest first.
fn ticket(dir: &Path) -> Result<(Turn, Vec<File>), String> {
    let said = |e: std::io::Error| format!("{}: {e}", dir.display());
    let _listing = flock_within(&dir.join(LOCK), LOCK_WAIT_S)
        .map_err(said)?
        .ok_or_else(|| format!("{} is held", dir.join(LOCK).display()))?;
    let mut standing: Vec<u64> = std::fs::read_dir(dir)
        .map_err(said)?
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.parse().ok())
        .collect();
    standing.sort_unstable();
    // one that ended since the listing is gone, and waited for no more
    let open = |n: &u64| File::open(dir.join(n.to_string())).ok();
    let before = standing.iter().filter_map(open).collect();
    let mine = dir.join((standing.last().unwrap_or(&0) + 1).to_string());
    let lock = File::create(&mine).map_err(said)?;
    // left unlocked where no `flock` could be started, it stops nobody
    let _ = flock(&lock, "-n");
    let turn = Turn {
        ticket: mine,
        _lock: lock,
    };
    Ok((turn, before))
}

#[cfg(test)]
mod tests;
