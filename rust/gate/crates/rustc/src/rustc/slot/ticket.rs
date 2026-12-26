// THE LONGEST WAITER FIRST. Calls waiting for a first token each look on a timer of their own. Were a freed token whoever's looked
// next, a call come late, or one just starting, would take it past calls that had waited for half an hour. So each waiter stands in
// line by a TICKET: a file `wait-<kind>-<start>-<pid>-<n>` beside the tokens, its flock held for the wait, and a call takes a first
// token only while no older ticket of its KIND is living. A call that has only just come has no ticket, so every living one is older.
//
// A KIND is the calls that may take the same tokens (`Pool::kind`): the rank, the count and what the policy gives. A waiter whose
// settings moved is of another kind from its next look on, and takes its ticket there, its start kept ([`Ticket::stand`]). So a critical
// build never stands behind an ordinary one, nor a short one behind a long one, and no call is held back from a token that the one
// ahead of it may not take: the line leaves no token idle. What a rank gives way to is `Pool::first_free`'s to say.
//
// NOBODY HOLDS THE LINE UP: a ticket whose lock can be taken is a dead waiter's, and is removed. A stopped process keeps its lock, so
// a waiter also touches its ticket at each look, and one untouched for [`STALE`] is passed over but left standing: its waiter has
// its place again once it runs on. The shell's own wait (`build-slot-pool.sh`, `_build_slot_behind`) stands in the same line by the same
// names, a builder's gate build in one of its own; an older build of either knows no tickets and takes any free token.

use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::pool::{locked, LOCK_EX, LOCK_NB, LOCK_SH};

// PROCESS: COMPILER_PLACES_SHARED.longest_waiter_first
// How long a living waiter's ticket may go untouched before it is passed over (GUESS): sixty of its looks (`slot.rs`'s `POLL`), so that a
// loaded machine passes over none that runs.
pub(in crate::rustc) const STALE: Duration = Duration::from_secs(30);

// Each ticket's number within this process.
// PROCESS: NONE
static NEXT: AtomicUsize = AtomicUsize::new(0);

// A waiter's place in line, given up when dropped.
pub(in crate::rustc) struct Ticket {
    pub(in crate::rustc) path: PathBuf,
    pub(in crate::rustc) file: File,
    // Its name past the kind, the start first.
    since: String,
}

impl Ticket {
    // A ticket of `kind` under `dir`, from now; none where it cannot be made, and the call then waits as one just come.
    pub(in crate::rustc) fn new(dir: &Path, kind: &str) -> Option<Self> {
        let since = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        // the start at a fixed width, so that the names sort by it
        let since = format!("{since:020}-{}-{n}", std::process::id());
        let name = format!("{kind}{since}");
        // locked before it has its name: another's look would else find it unlocked and remove it as a dead waiter's
        let new = dir.join(format!("new-{name}"));
        let path = dir.join(name);
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&new)
            .ok()?;
        (locked(&file, LOCK_EX | LOCK_NB) && std::fs::rename(&new, &path).is_ok()).then_some(Self {
            path,
            file,
            since,
        })
    }

    // This ticket in the line of `kind`, behind those there that have waited longer. Its lock is the open file's, so no look finds it
    // unlocked; one whose file someone removed only compares by its new name.
    pub(in crate::rustc) fn stand(&mut self, dir: &Path, kind: &str) {
        let path = dir.join(format!("{kind}{}", self.since));
        let _ = std::fs::rename(&self.path, &path);
        self.path = path;
    }
}

impl Drop for Ticket {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

// Whether a living waiter of `kind` under `dir` stands ahead of the call whose ticket is `own`, which is touched; with none, ahead of
// a call just come.
pub(in crate::rustc) fn behind(dir: &Path, kind: &str, own: Option<&Ticket>) -> bool {
    if let Some(t) = own {
        let _ = t.file.set_modified(SystemTime::now());
    }
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(kind))
        .map(|e| e.path())
        .any(|p| own.is_none_or(|t| p < t.path) && living(&p))
}

// Whether the ticket at `path` is a waiter's that still looks; a dead one's is removed. The look's lock is shared, so that two looks
// at once never read each other as the waiter.
fn living(path: &Path) -> bool {
    File::open(path).is_ok_and(|file| {
        if locked(&file, LOCK_SH | LOCK_NB) {
            let _ = std::fs::remove_file(path);
            return false;
        }
        file.metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|at| at.elapsed().is_ok_and(|e| e < STALE))
    })
}
