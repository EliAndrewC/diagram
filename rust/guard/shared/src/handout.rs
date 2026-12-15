// PROCESS: `POOL_TREES_KEPT_BUSY.no_handout_passes`
//! THE HANDOUT'S REFUSAL, ONE DECISION (470 T157): whether `make builder-tree` would refuse a new tree to a pick, asked by the
//! handout itself (the task crate's `builder_tree/memuse.rs` and `count.rs`) and by the pool-idle Stop guard, so the two never
//! disagree. WHY: at 2026-12-06 ~01:35Z the Stop held the coordinator's Stops naming 468 T247, T245 and T243 while every handout was
//! refused for two reasons it did not read - 470 T140 had re-read the count and the memory line alone: the yield of an ordinary
//! handout to a lane repair owed that holds no tree ("the lane's owed repair main r266 holds no tree yet ... memory in use 3.91 of
//! 10.00 GiB"), and `origin/main` not merging onto `develop` (`pool-base-refused.json` stood) for picks the ranking flags blocking
//! but whose handout starts at `develop`.
//!
//! - THE MEMORY LINE AND THE YIELD ([`memory`], 470 T25, T28, T38, T47): past the line every ordinary handout is refused; within a
//!   compile's [`COMPILE_GIB`] of it an ordinary handout yields to a repair the lane owes ([`owed`]) that is not its own; a
//!   measurement takes a warm tree up to its share past the line, a cold one refused as any.
//! - THE COUNT ([`counted`], 470 T66): the builders' trees held at or past the builder count refuse every handout but an owed
//!   repair's own.
//! - THE BASE ([`refusal`], 470 T108): at `develop`'s start (no `staging_start` reason, the handout's own rule, 468 T49) a standing
//!   refusal of `origin/main`'s merge onto `develop` refuses it; a lane repair starts at its ref, never there.
//! - THE CLONE'S OWN COMMITS ([`refusal`], 477 T134): asked first, as the take asks it first - while `make builder-tree` stands
//!   refused for commits the clone holds and its hand-in's base lacks (`crate::clone_refused`, 477 T133), every pick is refused, a
//!   lane repair's too. WHY: 477 T133 taught the pool-idle Stop alone to read it, so `make builder-next` and the lane's offer, both
//!   asking this decision, still named a pick no take would serve.
// GUARD_EDIT_OK: feature 470 T157 - adding an operation, the handout's refusal decided once for make builder-tree and the pool-idle Stop
// GUARD_EDIT_OK: feature 477 T134 - the take's standing refusal for the clone's own commits asked first of every pick

use std::path::Path;

use crate::base_refused::{self, Refused};
use crate::builder_pool::Tree;
use crate::builder_queue::repairs::{self, Repair};
use crate::builder_queue::staging_start::{staging_start, task_line};
use crate::checks::arbiter;
use crate::clone_refused;
use crate::memuse::{self, Use};

/// A wide compile's measured peak, GiB (461 T249): the room an ordinary handout leaves under the line while a lane repair waits.
pub const COMPILE_GIB: f64 = 2.54;

/// GiB as bytes.
fn bytes(gib: f64) -> u64 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive GiB figure far under 2^52 bytes"
    )]
    let b = (gib * memuse::GIB) as u64;
    b
}

/// The reading from which an ordinary handout yields to an owed repair: `line` less a compile.
#[must_use]
pub fn yields_from(line: u64) -> u64 {
    line.saturating_sub(bytes(COMPILE_GIB))
}

/// The reading up to which a measurement's warm handout stands: `line` and its share past it (470 T47).
#[must_use]
pub fn share_to(line: u64) -> u64 {
    line.saturating_add(bytes(memuse::MEASURE_SHARE_GIB))
}

/// THE REPAIRS THE LANE OWES A TREE NOW under `common`, `held` the trees not free: `repairs::offer`'s ready entries, then each
/// entry it passes over only as the lane's runner's (`repairs::runner_owned`, 468 T141) that no tree in `held` holds - the runner
/// briefs it, at its gate's end for a fix-up filed early, and that brief takes its tree (468 T155). WHY: a fix-up filed early is
/// written `owed` moved and deferred, so the queue passed it over and the count read it as no repair: at lane-168's gate's end
/// (2026-12-05 01:54:11Z, 2 trees held, 2 builders) the runner's own brief of r218 was count-refused. A repair the offer passes over
/// as held (`make pool-hold TASKS=r<n>`), set aside by a `SCHED_OK` or waiting on a tooling fix (468 T163) is owed nothing here.
/// (Moved from the task crate's `builder_tree/count.rs` by 470 T157, so the pool-idle Stop reads the same list.)
#[must_use]
pub fn owed(common: &Path, held: &[Tree]) -> Vec<Repair> {
    owed_in(&crate::lane_wake::Reading::new(common.to_path_buf()), held)
}

// GUARD_EDIT_OK: feature 477 T249 - the owed repairs over the caller's one reading of the lane
/// [`owed`] over the caller's reading `read` (477 T249): the pool-idle Stop asked it twice, each call parsing the lane's and the
/// pool's logs twice more and building the open repairs again - 1.29G of a 5.1G-instruction Stop (callgrind, 2026-12-09).
#[must_use]
pub fn owed_in(read: &crate::lane_wake::Reading, held: &[Tree]) -> Vec<Repair> {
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
/// Whether `line` names a lane repair's id, a word `r<digits>` (477 T18's `remember::Waits`, 477 T19's pool-idle Stop): a pass's line
/// with none waits on no repair.
#[must_use]
pub fn names_id(line: &str) -> bool {
    line.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| {
        w.strip_prefix('r')
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    })
}

/// The repair of `owed` whose handout `tasks` of `feature` is: its own, which yields to none and passes the count.
#[must_use]
pub fn own<'a>(owed: &'a [Repair], feature: &str, tasks: &[String]) -> Option<&'a Repair> {
    owed.iter()
        .find(|r| r.key == feature && tasks.iter().any(|t| r.tasks.contains(t)))
}

// GUARD_EDIT_OK: feature 477 T230 - adding an operation, whether a pick builds a round-arbiter tooling fix still open
/// THE ARBITER TOOLING FIX'S HANDOUT YIELDS TO NO OWED REPAIR (477 T230): the trigger of `tasks` of feature `key` whose line in the
/// coordinator's tree `clone` names a round-arbiter trigger (a word `ask:<trigger>`) with its tooling fix open in that ask's
/// feature's `arbiter.jsonl` there (`checks::arbiter::open_fixes_in`), or in any feature's file for an ask naming no feature
/// ([`fix_open`], 477 T236); none otherwise. Such a handout yields to no repair the lane
/// owes, as a repair's own does not ([`own`]), and keeps the line. WHY: at 2026-12-08 ~20:45Z 477 T229's brief, the fix
/// `ask:lane-ejects-develop-ticks` ruled, was refused "the lane's owed repair 484 T37 (r394); 477 T199 (r399); 477 T211 (r401)
/// holds no tree yet" - the very repairs that fix answers, closed only once it stands; the session mooted all twelve to break the
/// deadlock. A line naming a trigger whose fix is settled or never asked passes nothing.
#[must_use]
pub fn arbiter_fix(clone: &Path, key: &str, tasks: &[String]) -> Option<String> {
    let dir = crate::speckit::feature_dirs(&clone.join("specs"))
        .into_iter()
        .find(|d| {
            d.file_name()
                .is_some_and(|n| n.to_string_lossy().split('-').next() == Some(key))
        })?;
    let all = crate::speckit::tasks::all_text(&dir).ok()?;
    tasks.iter().find_map(|t| {
        let line = task_line(&all, t)?;
        line.match_indices("ask:").find_map(|(at, _)| {
            let word: String = line[at..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, ':' | '-' | '_'))
                .collect();
            let filed = arbiter::asked_feature(clone, &word).map_or_else(
                || crate::speckit::feature_dirs(&clone.join("specs")),
                |feature| vec![feature],
            );
            filed
                .iter()
                .any(|feature| fix_open(feature, &word))
                .then_some(word)
        })
    })
}

/// Whether `feature`'s `arbiter.jsonl` holds `trigger`'s tooling fix open. An ask naming no feature number and not `ask:lane-`
/// (`ask:handouts-blocked-stray-test-commits`, filed in 484) is read in every feature's file: `arbiter::asked_feature` has no
/// directory for it (477 T236, the tier review of lane-334's f407).
fn fix_open(feature: &Path, trigger: &str) -> bool {
    std::fs::read_to_string(feature.join("arbiter.jsonl")).is_ok_and(|rows| {
        arbiter::open_fixes_in(&rows)
            .iter()
            .any(|(t, _)| t == trigger)
    })
}

/// Why the memory refuses a handout: past the line, or yielding to a repair the lane owes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Past {
    Line,
    Yield,
}

/// What the memory says of a handout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Memory {
    /// Handed out.
    Clear,
    /// A measurement on its share (470 T47): a warm tree handed out, a cold one refused where it says why.
    Share(Option<Past>),
    /// Refused.
    Refused(Past),
}

/// THE MEMORY'S DECISION: `used` against the handout's `line`, for a `measurement` or not; `others` - asked only within a compile of
/// the line - whether a repair the lane owes, not this handout's own, waits for its tree.
pub fn memory(used: u64, line: u64, measurement: bool, others: impl FnOnce() -> bool) -> Memory {
    if used <= yields_from(line) {
        return Memory::Clear;
    }
    let others = others();
    if measurement && used <= share_to(line) {
        let cold = if used > line {
            Some(Past::Line)
        } else {
            others.then_some(Past::Yield)
        };
        return Memory::Share(cold);
    }
    if !measurement && others {
        return Memory::Refused(Past::Yield);
    }
    if used <= line {
        Memory::Clear
    } else {
        Memory::Refused(Past::Line)
    }
}

/// THE COUNT'S DECISION: refused where `held` builders' trees are at `builders` or past it and the handout is not an owed repair's
/// own (`own`, asked only then).
pub fn counted(held: usize, builders: usize, own: impl FnOnce() -> bool) -> bool {
    held >= builders && !own()
}

/// A pick as the handout reads it: its feature's key, its tasks, whether it is a measurement and whether a lane repair (which starts
/// at its own ref, never at `develop`'s base).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pick {
    pub key: String,
    pub tasks: Vec<String>,
    pub measurement: bool,
    pub repair: bool,
}

/// The pool as a handout of a pick meets it: the git common directory and the clone, the trees held (not free), how many of them
/// count against `builders`, and the memory reading with its handout line (none unread).
pub struct Pool<'a> {
    pub common: &'a Path,
    pub clone: &'a Path,
    pub held: &'a [Tree],
    pub counted: usize,
    pub builders: usize,
    pub memory: Option<(Use, u64)>,
    // GUARD_EDIT_OK: feature 477 T249 - the caller's one reading, the owed repairs read over it
    /// The caller's reading of the lane under `common`, which the repairs owed are read over ([`owed_in`]); none reads afresh.
    pub read: Option<&'a crate::lane_wake::Reading>,
}

/// Why the handout would refuse a pick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    Count {
        held: usize,
        builders: usize,
    },
    Line {
        at: Use,
        line: u64,
        measurement: bool,
    },
    Yield {
        at: Use,
        line: u64,
        owed: Vec<String>,
    },
    Base(Refused),
    // GUARD_EDIT_OK: feature 477 T134 - adding an operation, the take's standing refusal for the clone's own commits
    /// Every take refused for the clone's own commits (477 T134).
    Clone(clone_refused::Refused),
}

impl Refusal {
    /// The refusal as the pool-idle Stop records it, in the handout's words.
    #[must_use]
    pub fn said(&self) -> String {
        match self {
            Self::Count { held, builders } => format!("builder-tree refuses every tree: {held} builders' trees are held, at or past the builder count of {builders} (470 T66)"),
            Self::Line { at, line, measurement } => format!(
                "builder-tree refuses every tree: memory in use is {} of {} GiB, past the line of {} GiB{} (470 T25, T38)",
                memuse::gib(at.used),
                memuse::gib(at.max),
                memuse::gib(*line),
                if *measurement { " and a measurement's share past it" } else { "" }
            ),
            Self::Yield { at, line, owed } => format!(
                "builder-tree refuses every ordinary tree: the lane's owed repair {} holds no tree yet, and memory in use is {} of {} GiB, less than a compile's {COMPILE_GIB} GiB under the line of {} GiB: the next tree is the lane's (470 T28)",
                owed.join("; "),
                memuse::gib(at.used),
                memuse::gib(at.max),
                memuse::gib(*line)
            ),
            Self::Base(r) => r.line(),
            // GUARD_EDIT_OK: feature 477 T134 - adding an operation, the clone's refusal in the take's words
            Self::Clone(r) => r.take(),
        }
    }

    // GUARD_EDIT_OK: feature 470 T164 - the per-pick wording moved here from the pool-idle Stop, so make builder-next says it too
    /// The refusal as it is said beside a lower pick the walk named in its place (470 T160, T164): the refused base as that pick's
    /// start at `develop` (its own line, [`Refused::line`], is the pool's wait, said where every pick waits), the rest in the
    /// handout's words less their task reference.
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

// GUARD_EDIT_OK: feature 470 T164 - the handout's memory reading read once here, for the pool-idle Stop, make builder-next and the lane's offer
/// THE HANDOUT'S MEMORY READING under the git common directory `common` at `now` (epoch seconds), with its line (470 T157, moved
/// here from the pool-idle Stop by 470 T164): `cgroup` this container's own where the sampler's row is stale, `proc` the runners'
/// reserve's walk - taken only from a compile under the line, where a refusal is possible; none unread.
#[must_use]
pub fn reading(common: &Path, cgroup: &Path, proc: &Path, now: u64) -> Option<(Use, u64)> {
    let at = memuse::reading(&common.join(memuse::SAMPLES), cgroup, now)?;
    let floor = yields_from(at.line(memuse::REFUSE_FRAC)).saturating_sub(2 * memuse::RESERVE_BYTES);
    let reserve = if at.used > floor {
        memuse::reserve(proc, common)
    } else {
        0
    };
    Some((at, at.handout_line(reserve)))
}

// GUARD_EDIT_OK: feature 470 T164 - adding an operation, the SCHED_OK's form moved from the pool-idle Stop for make builder-next
/// A pick's `command` as it is briefed below the work `passed` the handout refuses (470 T160, moved here by 470 T164): a `make
/// builder-brief` command carries `SCHED_OK="<names> refused by the handout"`, since the brief's departure test ranks that work
/// first and would refuse the pick without it; any other command, or none passed, as it is.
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

/// The cgroup directory a reading outside the Stop falls back to (470 T164): `/sys/fs/cgroup`, none in a `test` - the container's
/// own figure is no world a test builds.
#[must_use]
pub fn cgroup(test: bool) -> std::path::PathBuf {
    std::path::PathBuf::from(Some("/sys/fs/cgroup").filter(|_| !test).unwrap_or_default())
}

/// THE HANDOUT'S DECISION over a warm tree for `pick` in `pool`, in the handout's order: the memory (the line, the yield), the
/// count, the base. None where it would hand the tree out.
#[must_use]
pub fn refusal(pool: &Pool, pick: &Pick) -> Option<Refusal> {
    refusal_in(pool, pick, &mut None)
}

// GUARD_EDIT_OK: feature 470 T160 - the owed repairs read once over the pool-idle Stop's walk of the ranked work
/// [`refusal`], the repairs the lane owes read once into `owed` and kept there for the next pick asked of the same pool (470 T160:
/// the pool-idle Stop asks each ranked pick in turn).
pub fn refusal_in(pool: &Pool, pick: &Pick, owed: &mut Option<Vec<Repair>>) -> Option<Refusal> {
    // GUARD_EDIT_OK: feature 477 T134 - adding an operation, the clone's standing refusal asked first, as the take asks it first
    if let Some(r) = clone_refused::standing(pool.common) {
        return Some(Refusal::Clone(r));
    }
    let mut ask = || {
        // GUARD_EDIT_OK: feature 477 T249 - over the caller's reading where it gave one
        owed.get_or_insert_with(|| match pool.read {
            Some(r) => owed_in(r, pool.held),
            None => self::owed(pool.common, pool.held),
        })
        .clone()
    };
    if let Some((at, line)) = pool.memory {
        let mut others = Vec::new();
        let said = memory(at.used, line, pick.measurement, || {
            let all = ask();
            // GUARD_EDIT_OK: feature 477 T230 - an arbiter tooling fix's pick yields to no owed repair, as a repair's own
            if own(&all, &pick.key, &pick.tasks).is_some()
                || arbiter_fix(pool.clone, &pick.key, &pick.tasks).is_some()
            {
                return false;
            }
            others = all.iter().map(Repair::name).collect();
            !others.is_empty()
        });
        match said {
            Memory::Refused(Past::Yield) => {
                return Some(Refusal::Yield {
                    at,
                    line,
                    owed: others,
                })
            }
            Memory::Refused(Past::Line) => {
                return Some(Refusal::Line {
                    at,
                    line,
                    measurement: pick.measurement,
                })
            }
            Memory::Clear | Memory::Share(_) => {}
        }
    }
    if counted(pool.counted, pool.builders, || {
        own(&ask(), &pick.key, &pick.tasks).is_some()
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
