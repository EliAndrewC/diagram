// PROCESS: `POOL_TREES_KEPT_BUSY.ready_entry`
// THE BUILDERS' QUEUE: what a free pool tree is offered next, read from the open tasks themselves. No file lists the work: a task's own
// line says its kind and what it waits on (S1534, S1872), the pool's and the lane's logs say what is in flight or handed in, and the
// scheduling policy ranks the rest ([`policy::ranked`]), one rule for the Stop guard ([`idle`]) and for every gate command that hands
// work out (`make queue`, `make builder-next`, `make builder-done`'s last block: `rust/gate/crates/task_brief/src/builder_queue.rs`).
//
// THE OVERLAP RULE ([`overlap`]): two pieces of work overlap where a crate or a path of one is a crate or a path of the other, or lies
// under it by whole path components (`rust/guard` holds `rust/guard/src/lib.rs`, not `rust/guardian`). The ranking checks every piece
// of work against every held tree by the paths its line names ([`policy::held`]).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

// the lane's repair entries, offered before the open tasks
pub mod repairs;
// the facts a ranking is computed from, and the scheduling policy that ranks the work
mod facts;
pub mod policy;
// the set-down hook's readings, here because its guard stands above the queue
pub mod readings;
// the performance tag, below the facts and the readings
pub mod perf;
// the branch refs, below the facts, the repairs and the policy
pub mod branches;
// the open features no start names, walked by the policy
pub mod unqueued;
// one ranking's repeated reads, kept for its length
pub mod hold_on;
pub mod memo;
// what the project has wait, asked of its own program
pub mod parked;
// a wait on a lane condition, which the tool checks
pub mod lane;
// a task line's own waits
mod lined;
// the start at `staging`'s tip, asked by the ranking as by the handout
pub mod staging_start;
// a light task's wait for the build of the command it waited on
pub mod tool_wait;
// the queryable task index: a feature's spec facts, kept by its generation
pub mod task_index;
// what the GM called out, read in a task's title
pub mod called_out;
use facts::key_of;
pub use facts::{facts_in, spec_texts, Reads};
// the settled count and a piece of work as its paths and waits, the lane crate's, so a crate that needs these alone stands below the queue
pub use karo_lane::builder_auto::{recorded, BUILDERS};
pub use karo_lane::piece::Entry;

// The path two pieces of work share (the module's overlap rule), the shorter of the pair; none where they share none.
#[must_use]
pub fn overlap(a: &Entry, b: &Entry) -> Option<String> {
    let under = |p: &str, q: &str| p == q || q.strip_prefix(p).is_some_and(|r| r.starts_with('/'));
    a.paths.iter().find_map(|p| {
        let q = b.paths.iter().find(|q| under(p, q) || under(q, p))?;
        Some(if q.len() < p.len() { q } else { p }.clone())
    })
}

// What the open tasks' waits are judged by, for the feature keyed `key`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Facts {
    pub key: String,
    // The tasks whose boxes are ticked.
    pub ticked: BTreeSet<String>,
    // Each open box of `tasks.md`: its id and the rest of its line.
    pub open: BTreeMap<String, String>,
}

// AN OPEN TASK, with the command that hands it out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unlisted {
    // The task as a reader names it: `451 T341`.
    pub tasks: String,
    // The kind its brief names: `measurement` where its task line implies one, `build-half` where
    // [`karo_lane_facts::builder_brief::mechanism`] reads a new command or guard in it - the test by which `make builder-brief` refuses
    // `KIND=fix` - and `fix` otherwise; in [`Idle::unlisted`] also `tick`.
    pub kind: String,
    // `make builder-brief T=<task> F=<key> KIND=<kind>`, a measurement's `MEASURES=<n>` after it.
    pub command: String,
}

// Every open performance task of every active feature ([`crate::builder_queue::readings::open_performance`], the feature keyed
// `prefer` first). A log that cannot be read names none: the Stop guard is never held on it.
#[must_use]
pub fn unlisted(clone: &Path, common: &Path, prefer: &str) -> Vec<Unlisted> {
    let first = Some(prefer).filter(|p| !p.is_empty()).and_then(|p| {
        karo_records::features::spec_dir::matching(clone, p)
            .first()
            .map(|d| karo_records::features::spec_dir::name(d))
    });
    let open =
        crate::builder_queue::readings::open_performance(clone, common, &first.unwrap_or_default());
    let known = policy::unpromoted::known(clone); // a make target already handed in is no new mechanism
    let mut out = Vec::new();
    for t in open.unwrap_or_default() {
        let key = key_of(Path::new(&t.feature));
        let line = format!("- [ ] {} {}", t.id, t.title);
        // a line that implies a measurement is briefed KIND=measurement with its MEASURES=, as the policy's brief names it
        let (kind, measures) = match karo_lane_facts::builder_brief::measurement(&line) {
            Some(n) => ("measurement", format!(" MEASURES={n}")),
            // PROCESS: BUILDER_BRIEF_FROM_TOOLING.mechanism_split
            None if karo_lane_facts::builder_brief::mechanism(&line, &known).is_some() => {
                ("build-half", String::new())
            }
            None => ("fix", String::new()),
        };
        out.push(Unlisted {
            tasks: format!("{key} {}", t.id),
            kind: kind.to_owned(),
            command: format!(
                "make builder-brief T={} F={key} KIND={kind}{measures}",
                t.id
            ),
        });
    }
    out
}

// The settled builder count of the clone holding `at`: the count recorded there ([`recorded`]), else [`BUILDERS`], either lowered to
// the count the clone's sampler stepped to while another container is busy (`karo_lane::builder_auto`), never raised past it; the
// pool's cap and the sweep's warm trees read [`recorded`] unlowered. It reads the record alone, never the environment: a variable one
// shell exported ran 15 builders past a recorded 6.
// PROCESS: MEASURED_MAX_BUILDERS.count_recorded
// PROCESS: MEASURED_MAX_BUILDERS.filled_to_count
#[must_use]
pub fn builders(at: Option<&Path>) -> usize {
    let stepped = at
        .and_then(karo_text::layout::common_dir)
        .and_then(|c| karo_lane::builder_auto::read(&c));
    karo_lane::builder_auto::within(recorded(at, BUILDERS), stepped)
}

// A pool tree standing idle: the tree (an empty path where the pool would make a new one), the repair that would fill it and its
// command (both empty where the pick is a task), and in that case the task, with the ones after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Idle {
    pub tree: PathBuf,
    // The repair as a reader names it: `451 T313 (repair r266), a FRESH builder`.
    pub tasks: String,
    pub command: String,
    // Why the policy ranks the pick where it stands, its feature left to [`Idle::tasks`] ([`policy::Ranked::short`]).
    pub why: String,
    // Where the pick is a task: it, then the other tasks the policy ranks next, best first, each with the command that hands it out.
    pub unlisted: Vec<Unlisted>,
    // The work the policy ranks after the pick, by name, at most the builder count: what the next free trees would be offered, which
    // the pool-idle Stop's standing escape compares - a tree freed over the same pick and the same next is no new decision.
    pub next: Vec<String>,
    // The pick the Stop names (the first task, else the repair) as the handout reads it - its feature, tasks, a
    // measurement or a lane repair - so the pool-idle Stop asks the handout's own refusal of it (`crate::handout::refusal`).
    pub pick: crate::handout::Pick,
    // The work the policy ranks above the pick that the handout refuses ([`idle_walk_in`]), best first, by name with the refusal as its
    // caller says it; empty where the pick is the ranking's first.
    pub passed: Vec<(String, String)>,
    // The repairs the lane owes a tree now that the pick is not (`crate::handout::owed`, each said as `Repair::name` says it, `451 T9
    // (repair r266)`), set by the pool-idle Stop so its block offers the `SCHED_OK` line naming their ids; empty elsewhere.
    pub owed: Vec<String>,
}

// What [`idle`] finds.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "one verdict a Stop or a command, never stored in bulk; boxing would change every caller's pattern"
)]
pub enum Verdict {
    Quiet,
    Idle(Idle),
}

// THE GIT COMMON DIRECTORY OF THE TREE `clone`, where the pool's registry, its log and the lane's log are: the main checkout holds
// it as its own `.git` directory; a worktree holds a `.git` FILE, resolved by [`karo_text::layout::common_dir`]. A tree with no
// `.git` of its own is never resolved upward, where a scratch directory would reach whatever repository holds it: `<clone>/.git`.
pub(crate) fn common_of(clone: &Path) -> PathBuf {
    memo::kept("common", clone, || {
        let own = clone.join(".git");
        if own.is_file() {
            karo_text::layout::common_dir(clone).unwrap_or(own)
        } else {
            own
        }
    })
}

mod idle;
pub mod light;
pub use idle::{
    at_work, fix_room, held_at, idle, idle_past, idle_past_in, idle_walk_in, runner_walk_in,
    served, Served, Walk,
};

mod remember;
use remember::named;

#[cfg(test)]
mod tests;
