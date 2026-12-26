// ONE WAIT FOR A RUN'S BUILDS. A run that owes several builds took and gave back its place at every cargo call, and stood in line for
// a compiler token again at each: one `make builder-checks` over twelve crates waited 46 minutes in a dozen waits
// (`docs/process/audits/build-slot/part-7.md`, "A request's builds in one wait"). So while a run makes the builds it owes
// (`once.rs`) its stay is OPEN: the place its first compiling call takes is kept, and each call after it compiles on that place,
// with no wait. The place is let go when the last of those builds ends, before any test runs.
//
// - A CRITICAL RUN'S LINTS keep their place in the same way, from the first crate's first pass to the last's (`once.rs`'s `lints`).
// - ONLY WHILE BUILDS FOLLOW ONE ANOTHER. Nothing is taken ahead of a build, and what compiles nothing - the asks of crates a joined
//   build made, the tests, reading the tree for the next run - comes after the stay is closed.
// - THE TOKENS: the calls share the first one's join (`pool.rs`), as the passes of a joined lint do (`lint/joined.rs`). Between two
//   calls it holds its first token alone, the ones it grew by given back.
// - A SHORT BUILD'S PLACE SERVES SHORT BUILDS. A place in the small lane, or its overflow's, is let go where a build told wide comes
//   next, which then waits for its own, so no long build stands on the lane's token. `once.rs` asks the wide ones first, so this is
//   the odd case of a telling that changed.
// - A CRITICAL BUILD GOES FIRST: an ordinary run's kept place is let go at its next build where a critical build waits for a slot or a
//   token, as it was when each build took its own, and the run stands in line again.
// - EACH BUILD IS STILL MARKED (`mark.rs`): a further one on the kept place writes its own `Hold` line and its `Token` line, which the
//   readers join to its `Phase` line, and no `slot-wait`, since it waited for nothing.
// PROCESS: COMPILER_PLACES_SHARED.one_wait_a_run

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use super::{critical, jobs, mark, pool, Hold, MARK};
use crate::rustc::World;

// A slot and token held for a cargo call, by the call and by the run's stay while that is open.
pub(in crate::rustc) type Held = Arc<Hold>;

// Where a place was taken: the slot's directory and name for its start mark, none for a call that holds no slot, and whether it is a
// short build's.
pub(in crate::rustc) struct At {
    pub(in crate::rustc) slot: Option<(PathBuf, String)>,
    pub(in crate::rustc) short: bool,
}

// A place kept: its hold, where it was taken, and what its first call's environment got from it.
struct Kept {
    hold: Held,
    at: At,
    env: Vec<(String, String)>,
}

#[derive(Default)]
struct State {
    open: bool,
    kept: Option<Kept>,
}

// A run's stay; closed until `open`.
#[derive(Default)]
pub(in crate::rustc) struct Stay(Mutex<State>);

// An open stay, closed and its place let go when dropped.
pub(in crate::rustc) struct Open<'a>(&'a Stay);

impl Drop for Open<'_> {
    fn drop(&mut self) {
        let kept = self.0.with(std::mem::take).kept;
        drop(kept);
    }
}

impl Stay {
    fn with<T>(&self, go: impl FnOnce(&mut State) -> T) -> T {
        go(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    pub(in crate::rustc) fn open(&self) -> Open<'_> {
        self.with(|s| s.open = true);
        Open(self)
    }

    // Whether the place is let go before `world`'s next build, `short` or not (the module's doc).
    fn gives_up(world: &World, at: &At, short: bool) -> bool {
        let critical = || {
            let token = world.slots.pool.as_ref();
            critical::waiting(&world.slots) || token.is_some_and(pool::Pool::critical_wanted)
        };
        (at.short && !short) || (world.critical.count == 0 && critical())
    }

    // The kept place for a call of `step` over `crates`, `short` or not, its environment given to `env` and the build marked; none
    // where there is none, or it is given up.
    pub(super) fn again(
        &self,
        world: &World,
        short: bool,
        (step, crates): (&str, &[String]),
        env: &mut BTreeMap<String, String>,
    ) -> Option<Held> {
        self.with(|s| {
            s.kept.take_if(|k| Self::gives_up(world, &k.at, short));
            let kept = s.kept.as_ref()?;
            env.extend(kept.env.iter().cloned());
            if let Some((dir, slot)) = &kept.at.slot {
                mark::held(world, dir, slot, step, crates);
            }
            if let (Some(j), Some(p)) = (&kept.hold.pool, &world.slots.pool) {
                mark::token(world, &p.dir, j.first());
            }
            Some(Arc::clone(&kept.hold))
        })
    }

    // The place `hold` a call just took, its `env` made, kept too where the stay is open.
    pub(super) fn keep(
        &self,
        hold: Option<Hold>,
        at: At,
        env: &BTreeMap<String, String>,
    ) -> Option<Held> {
        let hold = Arc::new(hold?);
        self.with(|s| {
            if s.open {
                let marked = env.get(MARK).map(|v| (MARK.to_owned(), v.clone()));
                let env = jobs::carried(env).into_iter().chain(marked).collect();
                let hold = Arc::clone(&hold);
                s.kept = Some(Kept { hold, at, env });
            }
        });
        Some(hold)
    }
}
