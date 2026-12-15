// PROCESS: `POOL_TREES_KEPT_BUSY.no_handout_passes`
//! THE HANDOUT WOULD REFUSE EVERY PICK (470 T140; the GM 2026-12-05, of a Stop held over 468 T221 at 21:46Z: "it makes me nervous
//! that we are once again falling into the trap of making a hook to address a problem that we saw, but then having that hook create
//! a whole bunch of extra turns"): where `make builder-tree` itself would refuse the pick the Stop names, the Stop passes on its first
//! try, its reason recorded (`handout-refused`), as the handout reads it:
//!
//! - THE COUNT: the builders' trees held, the lane's runners' own left out (468 T219), at or past the builder count
//!   (`builder_queue::builders`, the recorded count lowered to the sampler's stepped one, 470 T66) - `builder_queue::idle` already
//!   passed it, unrecorded; now said with the handout's words.
//! - THE MEMORY LINE (470 T25, T38): the reading (`memuse::reading`: the sampler's fresh shared row, else this container's own) past
//!   `REFUSE_FRAC` of the cap less the runners' reserve - every ordinary handout refused; a measurement pick is held up to its share
//!   past the line (470 T47), where its warm handout stands.
//! - ONE `SCHED_OK` NAMING THE TOOL'S REFUSAL: its ground says `refused`, and the pool's log's newest line of a tree released or a
//!   handout refused (`count-refused`, `memory-refused`) is a refusal - no tree freed since - so the one line passes every pick, not
//!   one a Stop. A release after it is a slot freed, and the next pick is held: at 21:46Z 468 T222's hand-in (21:45:31) came after
//!   the brief's count refusal (21:45:12), the slot was real, and 470 T140 took it at 21:48:22.
//!
//! THE HANDOUT'S OWN DECISION (470 T157): after the ranking the pick is asked of `shared::handout::refusal`, the decision `make
//! builder-tree` makes - the line, the YIELD of an ordinary handout to a repair the lane owes and no tree holds (the runner's own,
//! which the policy passes over: at 2026-12-06 ~01:35Z "the lane's owed repair main r266 holds no tree yet" refused every handout
//! while the Stop held three in a row), the count, and the REFUSED BASE where the pick's handout starts at `develop` (the handout's
//! `staging_start`, not the ranking's blocking flag).
// GUARD_EDIT_OK: feature 470 T140 - the pool-idle Stop passes where the handout would refuse every pick (count, memory line, a standing refusal)

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::shared::builder_pool;
use crate::shared::builder_queue::{self, repairs, Walk};
use crate::shared::handout;
use crate::shared::lane_wake::Reading;
use crate::shared::memuse::Use;

/// The bytes read back from the pool's log's end for its newest release or refusal. GUESS: about 40 lines of 400 bytes (a `done`
/// line with its `built_on` list runs to 3 KB); an hour of handouts on 2026-12-05.
const TAIL: u64 = 16 << 10;

/// The memory reading at the clone and the handout's line under it.
pub(super) struct Memory {
    at: Use,
    line: u64,
}

impl Memory {
    /// The handout's reading under the git common directory `common`: `cgroup` this container's own where the sampler's row is
    /// stale, `proc` the runners' reserve's walk - taken only near the line, where a refusal is possible; none unread.
    pub(super) fn read(common: &Path, cgroup: &Path, proc: &Path) -> Option<Self> {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "epoch seconds"
        )]
        let now = crate::shared::checks::now() as u64;
        // GUARD_EDIT_OK: feature 470 T164 - the reading moved to shared::handout::reading, which make builder-next and the lane's offer read too
        let (at, line) = handout::reading(common, cgroup, proc, now)?;
        Some(Self { at, line })
    }

    // GUARD_EDIT_OK: feature 470 T157 - the line read by the handout's own decision (shared::handout::memory)
    /// The refusal past the share - every pick's, a measurement's too - none under it.
    fn past_share(&self) -> Option<String> {
        let refused = handout::memory(self.at.used, self.line, true, || false);
        matches!(refused, handout::Memory::Refused(_)).then(|| {
            handout::Refusal::Line {
                at: self.at,
                line: self.line,
                measurement: true,
            }
            .said()
        })
    }
}

/// The cgroup directory the reading falls back to: `POOL_IDLE_CGROUP` where set, else none in a test or a suite (`suite`: it names
/// its clone) - the container's own figure is no world a case builds - else `/sys/fs/cgroup`.
pub(super) fn cgroup(suite: bool) -> PathBuf {
    // (no branch: a test never reads the live figure, so a branch of its own is a line no test reaches)
    let live = Some("/sys/fs/cgroup")
        .filter(|_| !suite && !cfg!(test))
        .unwrap_or_default();
    crate::shared::env::opt("POOL_IDLE_CGROUP").map_or_else(|| PathBuf::from(live), PathBuf::from)
}

/// Before the ranking (the slow part), under the git common directory `common`: the count reached with a tree free, the memory line
/// passed by a measurement's share, or a `SCHED_OK` ground (`skip`) naming the tool's refusal that stands - each refuses every pick.
/// The runners' trees are counted over the Stop's one reading `read` of the lane's and the pool's logs (470 T143: they parsed the
/// lane's log twice and the pool's once more, 654M of a 913M-instruction Stop on 2026-12-05).
// GUARD_EDIT_OK: feature 470 T143 - the runners' trees counted over the Stop's one reading of the logs
pub(super) fn before(
    read: &Reading,
    builders: usize,
    skip: &str,
    memory: Option<&Memory>,
) -> Option<String> {
    let common = read.common();
    let trees = builder_pool::read(common);
    let free = trees.iter().any(|t| t.free() && t.tree.is_dir());
    // GUARD_EDIT_OK: 477 T323 - the runners' trees counted only with a tree free and every held tree at the count
    let held = free
        .then(|| builder_queue::held_at(read, &trees, builders))
        .flatten();
    if let Some(held) = held {
        return Some(format!(
            "builder-tree refuses every tree: {held} builders' trees are held, at or past the builder count of {builders} (470 T66)"
        ));
    }
    memory
        .and_then(Memory::past_share)
        .or_else(|| standing(common, skip))
}

// GUARD_EDIT_OK: feature 470 T157 - after the ranking the handout's own decision is asked of the pick (shared::handout::refusal)
// GUARD_EDIT_OK: feature 470 T160 - asked of each ranked pick in turn, the first it serves the Stop's (builder_queue::idle_walk_in)
/// The ranking, past what `skip` (a `SCHED_OK` ground) names, WALKED (470 T160) to the first pick the handout serves: each asked of
/// its own refusal (`shared::handout::refusal`, 470 T157) - the memory line (a measurement held on its share), the yield to a repair
/// the lane owes, the count, the refused base at `develop`'s start - over the Stop's reading `read`, `builders` the count, `memory`
/// the reading; the repairs the lane owes read once over the walk.
pub(super) fn walk(
    read: &Reading,
    clone: &Path,
    builders: usize,
    skip: &str,
    memory: Option<&Memory>,
) -> Walk<handout::Refusal> {
    let common = read.common();
    let trees = builder_pool::read(common);
    let held: Vec<_> = trees.iter().filter(|t| !t.free()).cloned().collect();
    let pool = handout::Pool {
        common,
        clone,
        // GUARD_EDIT_OK: 477 T323 - the count where it is reached; under it (0) it refuses no pick, as the walk then reads it
        counted: builder_queue::held_at(read, &trees, builders).unwrap_or(0),
        held: &held,
        builders,
        memory: memory.map(|m| (m.at, m.line)),
        // GUARD_EDIT_OK: feature 477 T249 - the owed repairs read over the Stop's one reading
        read: Some(read),
    };
    let mut owed = None;
    builder_queue::idle_walk_in(clone, builders, skip, read, |pick| {
        handout::refusal_in(&pool, pick, &mut owed)
    })
}

// GUARD_EDIT_OK: feature 477 T19 - the repairs the lane owes a tree now, for the SCHED_OK line the held Stop offers and checks
/// THE REPAIRS THE LANE OWES A TREE NOW (`shared::handout::owed`, the handout's yield) over the Stop's reading `read`, the pool's
/// held trees as the handout counts them: what a `SCHED_OK` set aside on the yield must name by id (477 T19), so its pass ends once
/// the repair holds its tree (477 T18).
pub(super) fn owed(read: &Reading) -> Vec<repairs::Repair> {
    let held: Vec<_> = builder_pool::read(read.common())
        .into_iter()
        .filter(|t| !t.free())
        .collect();
    // GUARD_EDIT_OK: feature 477 T249 - over the Stop's one reading, its logs parsed once
    handout::owed_in(read, &held)
}

/// A `SCHED_OK` ground that names the tool's refusal (`refused`), where the pool's log's newest release or refusal is a refusal.
fn standing(common: &Path, skip: &str) -> Option<String> {
    if !skip.to_lowercase().contains("refused") {
        return None;
    }
    let mut file = std::fs::File::open(common.join(builder_queue::LOG)).ok()?;
    let len = file.metadata().ok()?.len();
    file.seek(SeekFrom::Start(len.saturating_sub(TAIL))).ok()?;
    let mut tail = Vec::new();
    file.read_to_end(&mut tail).ok()?;
    let last = String::from_utf8_lossy(&tail)
        .lines()
        .rev()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|v| {
            matches!(
                v["event"].as_str(),
                Some("release" | "count-refused" | "memory-refused")
            )
        })?;
    let text = |k: &str| last[k].as_str().unwrap_or_default().to_owned();
    let event = text("event");
    (event != "release").then(|| {
        format!(
            "SCHED_OK: {skip} - the pool's log holds {event} of {} at {}, no tree released since",
            text("detail"),
            text("utc")
        )
    })
}
