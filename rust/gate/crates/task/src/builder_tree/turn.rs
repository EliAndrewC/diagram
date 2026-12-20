// THE REGISTRY'S TURN (477 T195, T199): `flock` on the pool's lock file, waited for while its holder lives; moved out of
// `builder_tree.rs` by 477 T199, which took that file past the 1,000-line bar.

use std::path::{Path, PathBuf};

use l7r_base::builder_pool;
use l7r_gate_core::Reply;

use super::{holds, Env, Pool};
use crate::builder_brief::run_held;

// The registry's turn (477 T195): a new name, so a gate built before it, which deletes `builder-pool.lock` at its turn's end, never
// deletes the file a newer one holds; a `.lock` still, which the cutover's inventory leaves with the clone by form.
const LOCK: &str = "builder-pool-turn.lock";

// The registry's turn, given back when dropped: the open lock file `flock(1)` took, none where this thread already held the turn
// (a turn asked inside another is the outer one's) or the file could not be opened (then the registry cannot be written either).
pub struct Lock(pub(super) Option<(PathBuf, std::fs::File)>);

impl Drop for Lock {
    fn drop(&mut self) {
        if let Some((path, file)) = self.0.take() {
            HELD.with(|h| h.borrow_mut().remove(&path));
            // let go by `flock -u`, not by the close alone: a child another thread forked before its exec holds a copy a moment
            let _ = l7r_base::tool::flock(&file, "-u");
        }
    }
}

std::thread_local! {
    // The lock files this thread holds the turn on, so a turn asked inside one is never a wait on itself.
    static HELD: std::cell::RefCell<std::collections::HashSet<PathBuf>> = std::cell::RefCell::default();
}

// This command's turn on the registry, waited for while its holder lives (477 T195): `flock` on the lock file, which the kernel
// gives back when its holder ends, so no turn is ever taken from a live one. After `tries` tenths of a second the wait is said on
// stderr and goes on. WHY: the turn was a file made with `create_new` and, after 10 s, taken whatever held it; on 2026-12-08 a
// take whose turn outlasted that (git calls on each free tree) wrote its earlier read over four releases made meanwhile, and the
// registry kept their trees held for 1-2.7 hours.
#[must_use]
pub fn lock(common: &Path, tries: u32) -> Lock {
    lock_by(common, tries, l7r_base::tool::flock_within)
}

// [`lock`] by `take` (`flock_within`), so a test can make its first wait one in which no `flock` could be started.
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
    // only a file that cannot be opened holds no turn (then the registry cannot be written either, and its write says why); an error
    // with the file open is no `flock` started by the deadline (464 T26, under load), so the wait goes on as for a held turn (477 T199)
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

// THE BRIEFING LOCKS OF A RELEASE (494 T49, `run_held::turn`): those of every task of the trees `tasks` of `feature` hold, so no tree
// is freed while the runner briefs its task into it, nor briefed while it is freed; none where they hold no tree. Taken before the
// registry's turn, which the brief it waits for asks in its own run. The wait is `run_held::TURN_WAIT_S` at the live `lock_tries`
// (100), a test's shorter with it.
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

// Whether the lock file at `path` can be opened as `flock_within` opens it (its directory made): an error from a wait on one that can
// is no `flock` started, not a turn that can never be had.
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
