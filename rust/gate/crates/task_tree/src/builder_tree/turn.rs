// The registry's turn: `flock` on the pool's lock file, waited for while its holder lives.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool;
use l7r_gate_core::Reply;

use super::{holds, Env, Pool};
use crate::run_held;

// The lock file. Its name ends in `.lock`, by which the branch layout's cutover knows it for a file that stays with the clone.
const LOCK: &str = "builder-pool-turn.lock";

// The registry's turn, given back when dropped: the open lock file that `flock(1)` took. None where this thread already held the
// turn (a turn asked for inside another is the outer one's), or where the file could not be opened, since the registry cannot be
// written then either.
pub struct Lock(pub(super) Option<(PathBuf, std::fs::File)>);

impl Drop for Lock {
    fn drop(&mut self) {
        if let Some((path, file)) = self.0.take() {
            HELD.with(|h| h.borrow_mut().remove(&path));
            // let go by `flock -u` and not by the close alone: a child that another thread has forked holds a copy of the
            // descriptor until its exec
            let _ = l7r_base::tool::flock(&file, "-u");
        }
    }
}

std::thread_local! {
    // The lock files this thread holds the turn on, so that a turn asked for inside another does not wait on itself.
    static HELD: std::cell::RefCell<std::collections::HashSet<PathBuf>> = std::cell::RefCell::default();
}

// This command's turn on the registry, waited for while its holder lives. The kernel gives the `flock` back when its holder ends,
// so a turn is never taken from a live command: one that was would let the holder write an earlier reading of the registry over
// what others had written meanwhile. After `tries` tenths of a second the wait is said on stderr, and goes on.
#[must_use]
pub fn lock(common: &Path, tries: u32) -> Lock {
    lock_by(common, tries, l7r_base::tool::flock_within)
}

// [`lock`] by `take` (`flock_within`), so that a test can make the first wait one in which no `flock` could be started.
pub(crate) fn lock_by(
    common: &Path,
    tries: u32,
    take: impl Fn(&Path, f64) -> std::io::Result<Option<std::fs::File>>,
) -> Lock {
    let path = common.join(LOCK);
    if HELD.with(|h| h.borrow().contains(&path)) {
        return Lock(None);
    }
    let mut got = take(&path, f64::from(tries) / 10.0);
    // only a file that cannot be opened means no turn is held: the registry cannot be written then either, and its write says why.
    // An error where the file does open means that no `flock` started before the deadline, as under a heavy load, so the wait goes
    // on as for a held turn
    let why = match &got {
        Ok(None) => Some("another pool command holds it"),
        Err(_) if opens(&path) => Some("no flock could be started yet"),
        _ => None,
    };
    if let Some(why) = why {
        eprintln!(
            "builder-tree: waiting for the registry's turn ({}): {why}",
            path.display()
        );
        got = take(&path, f64::INFINITY);
    }
    let Ok(Some(file)) = got else {
        return Lock(None);
    };
    HELD.with(|h| h.borrow_mut().insert(path.clone()));
    Lock(Some((path, file)))
}

// The briefing locks (`run_held::turn`) of every task of the trees that `tasks` of `feature` hold, so that no tree is freed while
// the lane's runner briefs its task into it, nor briefed while it is freed; none where they hold no tree. Taken before the
// registry's turn, because the brief it waits for asks for that turn in its own run. The wait is `run_held::TURN_WAIT_S` at the
// live `lock_tries` (100), and shorter in proportion in a test that sets fewer.
//
// # Errors
//
// The refusal, nothing freed, where another command still holds one.
pub(super) fn briefing_turn(
    p: &Pool,
    tasks: &[String],
    feature: &str,
    env: &Env,
) -> Result<Vec<run_held::Briefing>, Reply> {
    let wait = run_held::TURN_WAIT_S * f64::from(env.lock_tries) / 100.0;
    builder_pool::read(&p.common)
        .iter()
        .filter(|t| holds(t, tasks, feature))
        .map(|t| {
            run_held::turn(
                &p.common,
                &env.proc,
                (&t.feature, &t.tasks),
                (run_held::FREES, wait),
            )
        })
        .collect::<Result<_, _>>()
        .map_err(|why| {
            let said = format!("builder-tree: nothing freed - {why}\n");
            crate::reply(String::new(), said, 1)
        })
}

// Whether the lock file at `path` can be opened as `flock_within` opens it, its directory made first. Where it can, an error from a
// wait means that no `flock` was started, not that the turn can never be had.
fn opens(path: &Path) -> bool {
    path.parent()
        .is_some_and(|d| std::fs::create_dir_all(d).is_ok())
        && std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .is_ok()
}
