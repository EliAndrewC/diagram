// PROCESS: `POOL_TREES_KEPT_BUSY.no_handout_passes`
// THE HANDOUT'S REFUSAL, ONE DECISION: whether `make builder-tree` would refuse a new tree to a pick. The handout itself asks it (the task
// crate's `builder_tree/count.rs`), and so do `make builder-next` and the lane's offer, so none of them names a pick that no take would
// serve.
//
// - THE CLONE'S OWN COMMITS ([`refusal`]), asked first, as the take asks it first: while `make builder-tree` stands refused for commits
//   the clone holds and its hand-in's base lacks (`l7r_lane::clone_refused`), every pick is refused, a lane repair's too.
// - THE COUNT ([`counted`]): the builders' trees held at or past the builder count refuse every handout but an owed repair's own, and
//   that of the task building its feature's open tooling fix ([`passes`]). The handout itself also lets by a brief of the lane's runner
//   and a close-out's fix round.
// - NO MEMORY LINE: a held builder itself adds little, while the memory in use can rise by gigabytes in the minutes after a reading, so
//   no line on an instant reading bounds a handout. Its compiles wait on the build slots instead
//   (`docs/records/measurements/2026-12-16/477-t621-compile-memory/results.md`).
// - NO BASE: a handout at `develop` merges nothing of main, so no pair of tips refuses one.

pub mod idle;

use crate::builder_queue::light::{self, Lights};
use std::path::Path;

use crate::builder_queue::repairs::{self, Repair};
use crate::sched_escape;
use l7r_lane::clone_refused;
use l7r_text::builder_pool::Tree;

// THE REPAIRS THE LANE OWES A TREE NOW under `common`, `held` the trees not free: `repairs::offer`'s ready entries, then each
// entry it passes over only because the lane's runner briefs it (`repairs::runner_owned`) and that no tree in `held` holds. The runner's
// brief takes a tree like any other, so without the second kind the count would refuse the runner its own repair. A repair the
// offer passes over as held (`make pool-hold TASKS=r<n>`), set aside by a `SCHED_OK` or waiting on a tooling fix is owed nothing here.
#[must_use]
pub fn owed(common: &Path, held: &[Tree]) -> Vec<Repair> {
    owed_in(
        &l7r_lane::lane_wake::Reading::new(common.to_path_buf()),
        held,
    )
}

// [`owed`] over the caller's reading `read`: a reading parses the lane's and the pool's logs, which is too much work to do again for
// each question of one command.
#[must_use]
pub fn owed_in(read: &l7r_lane::lane_wake::Reading, held: &[Tree]) -> Vec<Repair> {
    let _tips = l7r_os::ref_tips::Reading::begin(); // as `repairs::offer`'s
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

// Whether `line` names a lane repair's id, a word `r<digits>`: a pass whose line has none waits on no repair
// (`builder_queue::remember`).
#[must_use]
pub fn names_id(line: &str) -> bool {
    line.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| {
        w.strip_prefix('r')
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    })
}

// The repair of `owed` whose handout `tasks` of `feature` is: its own, which passes the count.
#[must_use]
pub fn own<'a>(owed: &'a [Repair], feature: &str, tasks: &[String]) -> Option<&'a Repair> {
    owed.iter()
        .find(|r| r.key == feature && tasks.iter().any(|t| r.tasks.contains(t)))
}

// Whether a handout of `tasks` of `feature` passes the builder count: it is an owed repair's own ([`own`], over `owed`), or one of
// its tasks builds its feature's open round-arbiter tooling fix (`repairs::builds_fix`). Every other hand-in of the feature waits on that
// fix, so at the count, with the trees held by builders waiting to hand in, none would ever come free for it.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.work_a_fix_refuses_waits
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
// PROCESS: MEASURED_MAX_BUILDERS.refused_at_count
pub fn counted(held: usize, builders: usize, own: impl FnOnce() -> bool) -> bool {
    held >= builders && !own()
}

// A pick as the handout reads it: its feature's key, its tasks and whether a lane repair.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Pick {
    pub key: String,
    pub tasks: Vec<String>,
    pub repair: bool,
}

// The pool as a handout of a pick meets it: the git common directory, the trees held (not free), how many of them count
// against `builders`.
pub struct Pool<'a> {
    pub common: &'a Path,
    pub held: &'a [Tree],
    pub counted: usize,
    pub builders: usize,
    // The caller's reading of the lane under `common`, which the repairs owed are read over ([`owed_in`]); none reads afresh.
    pub read: Option<&'a l7r_lane::lane_wake::Reading>,
    // Which picks are a light builder's: asked against the light trees of `held`, never against `builders`.
    pub lights: &'a Lights,
}

// Why the handout would refuse a pick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    Count { held: usize, builders: usize },
    // The light builders' own count, `lights`, reached by the light trees `held`.
    Light { held: usize, lights: usize },
    // Every take refused for the clone's own commits.
    Clone(clone_refused::Refused),
}

impl Refusal {
    // The refusal in the handout's words.
    #[must_use]
    pub fn said(&self) -> String {
        match self {
            Self::Count { held, builders } => format!("builder-tree refuses every tree: {held} builders' trees are held, at or past the builder count of {builders} (470 T66)"),
            Self::Light { held, lights } => format!("builder-tree refuses a light tree: {held} light builders' trees are held, at or past their count of {lights} (builders-light, make tiers)"),
            Self::Clone(r) => r.take(),
        }
    }

    // The refusal as it is said beside a lower pick the walk named in its place: the handout's words less their task reference.
    #[must_use]
    pub fn passed(&self) -> String {
        let said = self.said();
        said.rfind(" (470 T")
            .map_or(said.clone(), |at| said[..at].to_owned())
    }
}

// A pick's `command` as it is briefed below the work `passed` that the handout refuses: a `make builder-brief` command carries
// `SCHED_OK="<the task it starts> past <names>: refused by the handout"` (`crate::sched_escape`), the task read off the command, since the brief's departure test ranks that work first and would refuse the pick
// without it; any other command, or none passed, as it is.
#[must_use]
pub fn sched_ok(command: &str, passed: &[&str]) -> String {
    if passed.is_empty() || !command.starts_with("make builder-brief ") {
        return command.to_owned();
    }
    let word = |k: &str| command.split(' ').find_map(|w| w.strip_prefix(k));
    let started = format!(
        "{} {}",
        word("F=").unwrap_or_default(),
        word("T=").unwrap_or_default()
    );
    let ground = sched_escape::text(&started, passed, sched_escape::REFUSED);
    format!("{command} SCHED_OK=\"{ground}\"")
}

// THE HANDOUT'S DECISION over a warm tree for `pick` in `pool`, in the handout's order: the clone's own commits, then the count; none
// where it would hand the tree out.
#[must_use]
pub fn refusal(pool: &Pool, pick: &Pick) -> Option<Refusal> {
    refusal_in(pool, pick, &mut None)
}

// [`refusal`], the repairs the lane owes read once into `owed` and kept there for the next pick asked of the same pool: a walk of the
// ranked work asks each pick in turn.
pub fn refusal_in(pool: &Pool, pick: &Pick, owed: &mut Option<Vec<Repair>>) -> Option<Refusal> {
    if let Some(r) = clone_refused::standing(pool.common) {
        return Some(Refusal::Clone(r));
    }
    let ask = || {
        owed.get_or_insert_with(|| match pool.read {
            Some(r) => owed_in(r, pool.held),
            None => self::owed(pool.common, pool.held),
        })
        .clone()
    };
    let passes = || passes(pool.common, ask, &pick.key, &pick.tasks);
    // a light pick is asked against the light count alone, which an owed repair's own passes as it does the other
    if pool.lights.pick(pick) {
        let held = light::held(pool.common, Path::new(idle::PROC), pool.held).len();
        let lights = pool.lights.count;
        return counted(held, lights, passes).then_some(Refusal::Light { held, lights });
    }
    counted(pool.counted, pool.builders, passes).then_some(Refusal::Count {
        held: pool.counted,
        builders: pool.builders,
    })
}

#[cfg(test)]
mod tests;
