// PROCESS: `POOL_TREES_KEPT_BUSY.no_handout_passes`
// THE HANDOUT'S REFUSAL, ONE DECISION (470 T157): whether `make builder-tree` would refuse a new tree to a pick, asked by the
// handout itself (the task crate's `builder_tree/count.rs`) and by the pool-idle Stop guard, so the two never
// disagree. WHY: at 2026-12-06 ~01:35Z the Stop held the coordinator's Stops naming 468 T247, T245 and T243 while every handout was
// refused for two reasons it did not read - 470 T140 had re-read the count and the memory line alone: the yield of an ordinary
// handout to a lane repair owed that holds no tree ("the lane's owed repair main r266 holds no tree yet ... memory in use 3.91 of
// 10.00 GiB"), and `origin/main` not merging onto `develop` (`pool-base-refused.json` stood) for picks the ranking flags blocking
// but whose handout starts at `develop`.
//
// - NO MEMORY LINE (477 T631, retiring 470 T25, T28, T38, T47's line, yield and share): a builder held adds 0.10 GiB on the mean
//   and the rustc-0 floor reads p50 3.23-3.77 GiB at 0 to 5 trees, while a reading's next five minutes rose up to 6.02 GiB, so no
//   line on an instant reading bounds a handout; its compiles wait on the build slots' fixed -j (477 T628) instead
//   (`docs/records/measurements/2026-12-16/477-t621-compile-memory/results.md`).
// - THE COUNT ([`counted`], 470 T66): the builders' trees held at or past the builder count refuse every handout but an owed
//   repair's own, and the task building its feature's open tooling fix ([`passes`], 477 T643).
// - THE BASE ([`refusal`], 470 T108): at `develop`'s start (no `staging_start` reason, the handout's own rule, 468 T49) a standing
//   refusal of `origin/main`'s merge onto `develop` refuses it; a lane repair starts at its ref, never there.
// - THE CLONE'S OWN COMMITS ([`refusal`], 477 T134): asked first, as the take asks it first - while `make builder-tree` stands
//   refused for commits the clone holds and its hand-in's base lacks (`l7r_lane::clone_refused`, 477 T133), every pick is refused, a
//   lane repair's too. WHY: 477 T133 taught the pool-idle Stop alone to read it, so `make builder-next` and the lane's offer, both
//   asking this decision, still named a pick no take would serve.
// GUARD_EDIT_OK: feature 470 T157 - adding an operation, the handout's refusal decided once for make builder-tree and the pool-idle Stop
// GUARD_EDIT_OK: feature 477 T134 - the take's standing refusal for the clone's own commits asked first of every pick

// GUARD_EDIT_OK: feature 477 T698 - adding an operation: the held-idle trees, outside the count
pub mod idle;

use std::path::Path;

use crate::builder_queue::repairs::{self, Repair};
use crate::builder_queue::staging_start::staging_start;
use l7r_base::builder_pool::Tree;
use l7r_lane::base_refused::{self, Refused};
use l7r_lane::clone_refused;

// THE REPAIRS THE LANE OWES A TREE NOW under `common`, `held` the trees not free: `repairs::offer`'s ready entries, then each
// entry it passes over only as the lane's runner's (`repairs::runner_owned`, 468 T141) that no tree in `held` holds - the runner
// briefs it, at its gate's end for a fix-up filed early, and that brief takes its tree (468 T155). WHY: a fix-up filed early is
// written `owed` moved and deferred, so the queue passed it over and the count read it as no repair: at lane-168's gate's end
// (2026-12-05 01:54:11Z, 2 trees held, 2 builders) the runner's own brief of r218 was count-refused. A repair the offer passes over
// as held (`make pool-hold TASKS=r<n>`), set aside by a `SCHED_OK` or waiting on a tooling fix (468 T163) is owed nothing here.
// (Moved from the task crate's `builder_tree/count.rs` by 470 T157, so the pool-idle Stop reads the same list.)
#[must_use]
pub fn owed(common: &Path, held: &[Tree]) -> Vec<Repair> {
    owed_in(
        &l7r_lane::lane_wake::Reading::new(common.to_path_buf()),
        held,
    )
}

// GUARD_EDIT_OK: feature 477 T249 - the owed repairs over the caller's one reading of the lane
// [`owed`] over the caller's reading `read` (477 T249): the pool-idle Stop asked it twice, each call parsing the lane's and the
// pool's logs twice more and building the open repairs again - 1.29G of a 5.1G-instruction Stop (callgrind, 2026-12-09).
#[must_use]
pub fn owed_in(read: &l7r_lane::lane_wake::Reading, held: &[Tree]) -> Vec<Repair> {
    let offer = repairs::offer_in(held, read);
    let runners: Vec<String> = repairs::runner_owned_read(read)
        .into_iter()
        .map(|(r, _)| r)
        .collect();
    let holds = |r: &Repair| {
        held.iter()
            .any(|t| t.feature == r.key && t.tasks.iter().any(|x| r.tasks.contains(x)))
    };
    let mut owed = offer.ready;
    owed.extend(
        offer
            .passed
            .into_iter()
            .map(|(r, _)| r)
            .filter(|r| runners.contains(&r.id) && !holds(r)),
    );
    owed
}

// GUARD_EDIT_OK: feature 477 T19 - adding an operation, whether a line names a repair's id, which the pass and the Stop both ask
// Whether `line` names a lane repair's id, a word `r<digits>` (477 T18's `remember::Waits`, 477 T19's pool-idle Stop): a pass's line
// with none waits on no repair.
#[must_use]
pub fn names_id(line: &str) -> bool {
    line.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| {
        w.strip_prefix('r')
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    })
}

// The repair of `owed` whose handout `tasks` of `feature` is: its own, which yields to none and passes the count.
#[must_use]
pub fn own<'a>(owed: &'a [Repair], feature: &str, tasks: &[String]) -> Option<&'a Repair> {
    owed.iter()
        .find(|r| r.key == feature && tasks.iter().any(|t| r.tasks.contains(t)))
}

// GUARD_EDIT_OK: feature 477 T643 - the task that builds its feature's open tooling fix passes the count as an owed repair does
// Whether a handout of `tasks` of `feature` passes the builder count: it is an owed repair's own ([`own`], over `owed`), or one of
// its tasks builds its feature's open round-arbiter tooling fix (`repairs::builds_fix`, 477 T643), which every other hand-in of
// the feature waits on. WHY: on 2026-12-16 477 T625, ask:lane-551-dead-attempt's fix, got no tree at the stepped count of 2, the
// trees held by 477 builders whose hand-ins that fix refused.
pub fn passes(
    common: &Path,
    owed: impl FnOnce() -> Vec<Repair>,
    feature: &str,
    tasks: &[String],
) -> bool {
    own(&owed(), feature, tasks).is_some() || repairs::builds_fix(common, feature, tasks)
}

// THE COUNT'S DECISION: refused where `held` builders' trees are at `builders` or past it and the handout is not an owed repair's
// own (`own`, asked only then).
pub fn counted(held: usize, builders: usize, own: impl FnOnce() -> bool) -> bool {
    held >= builders && !own()
}

// A pick as the handout reads it: its feature's key, its tasks and whether a lane repair (which starts
// at its own ref, never at `develop`'s base).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pick {
    pub key: String,
    pub tasks: Vec<String>,
    pub repair: bool,
}

// The pool as a handout of a pick meets it: the git common directory and the clone, the trees held (not free), how many of them
// count against `builders`.
pub struct Pool<'a> {
    pub common: &'a Path,
    pub clone: &'a Path,
    pub held: &'a [Tree],
    pub counted: usize,
    pub builders: usize,
    // GUARD_EDIT_OK: feature 477 T249 - the caller's one reading, the owed repairs read over it
    // The caller's reading of the lane under `common`, which the repairs owed are read over ([`owed_in`]); none reads afresh.
    pub read: Option<&'a l7r_lane::lane_wake::Reading>,
}

// Why the handout would refuse a pick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    Count { held: usize, builders: usize },
    Base(Refused),
    // GUARD_EDIT_OK: feature 477 T134 - adding an operation, the take's standing refusal for the clone's own commits
    // Every take refused for the clone's own commits (477 T134).
    Clone(clone_refused::Refused),
}

impl Refusal {
    // The refusal as the pool-idle Stop records it, in the handout's words.
    #[must_use]
    pub fn said(&self) -> String {
        match self {
            Self::Count { held, builders } => format!("builder-tree refuses every tree: {held} builders' trees are held, at or past the builder count of {builders} (470 T66)"),
            Self::Base(r) => r.line(),
            // GUARD_EDIT_OK: feature 477 T134 - adding an operation, the clone's refusal in the take's words
            Self::Clone(r) => r.take(),
        }
    }

    // GUARD_EDIT_OK: feature 470 T164 - the per-pick wording moved here from the pool-idle Stop, so make builder-next says it too
    // The refusal as it is said beside a lower pick the walk named in its place (470 T160, T164): the refused base as that pick's
    // start at `develop` (its own line, [`Refused::line`], is the pool's wait, said where every pick waits), the rest in the
    // handout's words less their task reference.
    #[must_use]
    pub fn passed(&self) -> String {
        let short = |s: &str| s.get(..10).unwrap_or(s).to_owned();
        match self {
            Self::Base(b) => format!(
                "its handout starts at develop, and origin/main {} does not merge onto develop's tip {}",
                short(&b.main),
                short(&b.develop)
            ),
            other => {
                let said = other.said();
                said.rfind(" (470 T")
                    .map_or(said.clone(), |at| said[..at].to_owned())
            }
        }
    }
}

// GUARD_EDIT_OK: feature 470 T164 - adding an operation, the SCHED_OK's form moved from the pool-idle Stop for make builder-next
// A pick's `command` as it is briefed below the work `passed` the handout refuses (470 T160, moved here by 470 T164): a `make
// builder-brief` command carries `SCHED_OK="<names> refused by the handout"`, since the brief's departure test ranks that work
// first and would refuse the pick without it; any other command, or none passed, as it is.
#[must_use]
pub fn sched_ok(command: &str, passed: &[&str]) -> String {
    if passed.is_empty() || !command.starts_with("make builder-brief ") {
        return command.to_owned();
    }
    format!(
        "{command} SCHED_OK=\"{} refused by the handout\"",
        passed.join(", ")
    )
}

// THE HANDOUT'S DECISION over a warm tree for `pick` in `pool`, in the handout's order: the count, the base. None where it would hand the tree out.
#[must_use]
pub fn refusal(pool: &Pool, pick: &Pick) -> Option<Refusal> {
    refusal_in(pool, pick, &mut None)
}

// GUARD_EDIT_OK: feature 470 T160 - the owed repairs read once over the pool-idle Stop's walk of the ranked work
// [`refusal`], the repairs the lane owes read once into `owed` and kept there for the next pick asked of the same pool (470 T160:
// the pool-idle Stop asks each ranked pick in turn).
pub fn refusal_in(pool: &Pool, pick: &Pick, owed: &mut Option<Vec<Repair>>) -> Option<Refusal> {
    // GUARD_EDIT_OK: feature 477 T134 - adding an operation, the clone's standing refusal asked first, as the take asks it first
    if let Some(r) = clone_refused::standing(pool.common) {
        return Some(Refusal::Clone(r));
    }
    let ask = || {
        // GUARD_EDIT_OK: feature 477 T249 - over the caller's reading where it gave one
        owed.get_or_insert_with(|| match pool.read {
            Some(r) => owed_in(r, pool.held),
            None => self::owed(pool.common, pool.held),
        })
        .clone()
    };
    if counted(pool.counted, pool.builders, || {
        passes(pool.common, ask, &pick.key, &pick.tasks)
    }) {
        return Some(Refusal::Count {
            held: pool.counted,
            builders: pool.builders,
        });
    }
    if pick.repair {
        return None;
    }
    let r = base_refused::standing(pool.common)?;
    staging_start(pool.clone, &pick.key, &pick.tasks)
        .is_none()
        .then_some(Refusal::Base(r))
}

#[cfg(test)]
mod tests;
