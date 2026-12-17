// PROCESS: `POOL_TREES_KEPT_BUSY.no_handout_passes`
// THE HANDOUT WOULD REFUSE EVERY PICK (470 T140; the GM 2026-12-05, of a Stop held over 468 T221 at 21:46Z: "it makes me nervous
// that we are once again falling into the trap of making a hook to address a problem that we saw, but then having that hook create
// a whole bunch of extra turns"): where `make builder-tree` itself would refuse the pick the Stop names, the Stop passes on its first
// try, its reason recorded (`handout-refused`), as the handout reads it:
//
// - THE COUNT: the builders' trees held, the lane's runners' own left out (468 T219), at or past the builder count
//   (`builder_queue::builders`, the recorded count lowered to the sampler's stepped one, 470 T66) - `builder_queue::idle` already
//   passed it, unrecorded; now said with the handout's words.
// - NO MEMORY LINE (477 T631): the handout reads no memory, so neither does the Stop (470 T25, T38's line and 470 T47's share,
//   read here until then).
// - ONE `SCHED_OK` NAMING THE TOOL'S REFUSAL: its ground says `refused`, and the pool's log's newest line of a tree released or a
//   handout refused (`count-refused`) is a refusal - no tree freed since - so the one line passes every pick, not
//   one a Stop. A release after it is a slot freed, and the next pick is held: at 21:46Z 468 T222's hand-in (21:45:31) came after
//   the brief's count refusal (21:45:12), the slot was real, and 470 T140 took it at 21:48:22.
//
// THE HANDOUT'S OWN DECISION (470 T157): after the ranking the pick is asked of `shared::handout::refusal`, the decision `make
// builder-tree` makes - the count and the REFUSED BASE where the pick's handout starts at `develop` (the handout's
// `staging_start`, not the ranking's blocking flag).
// GUARD_EDIT_OK: feature 470 T140 - the pool-idle Stop passes where the handout would refuse every pick (count, memory line, a standing refusal)

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;

use serde_json::Value;

use crate::shared::builder_pool;
use crate::shared::builder_queue::{self, repairs, Walk};
use crate::shared::handout;
use crate::shared::lane_wake::Reading;

// The bytes read back from the pool's log's end for its newest release or refusal. GUESS: about 40 lines of 400 bytes (a `done`
// line with its `built_on` list runs to 3 KB); an hour of handouts on 2026-12-05.
const TAIL: u64 = 16 << 10;

// Before the ranking (the slow part), under the git common directory `common`: the count reached with a tree free, or a `SCHED_OK`
// ground (`skip`) naming the tool's refusal that stands - each refuses every pick.
// The runners' trees are counted over the Stop's one reading `read` of the lane's and the pool's logs (470 T143: they parsed the
// lane's log twice and the pool's once more, 654M of a 913M-instruction Stop on 2026-12-05).
// GUARD_EDIT_OK: feature 470 T143 - the runners' trees counted over the Stop's one reading of the logs
pub(super) fn before(read: &Reading, builders: usize, skip: &str) -> Option<String> {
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
    standing(common, skip)
}

// GUARD_EDIT_OK: feature 470 T157 - after the ranking the handout's own decision is asked of the pick (shared::handout::refusal)
// GUARD_EDIT_OK: feature 470 T160 - asked of each ranked pick in turn, the first it serves the Stop's (builder_queue::idle_walk_in)
// The ranking, past what `skip` (a `SCHED_OK` ground) names, WALKED (470 T160) to the first pick the handout serves: each asked of
// its own refusal (`shared::handout::refusal`, 470 T157) - the count, the refused base at `develop`'s start - over the Stop's
// reading `read`, `builders` the count; the repairs the lane owes read once over the walk.
pub(super) fn walk(
    read: &Reading,
    clone: &Path,
    builders: usize,
    skip: &str,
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
        // GUARD_EDIT_OK: feature 477 T249 - the owed repairs read over the Stop's one reading
        read: Some(read),
    };
    let mut owed = None;
    builder_queue::idle_walk_in(clone, builders, skip, read, |pick| {
        handout::refusal_in(&pool, pick, &mut owed)
    })
}

// GUARD_EDIT_OK: feature 477 T19 - the repairs the lane owes a tree now, for the SCHED_OK line the held Stop offers and checks
// THE REPAIRS THE LANE OWES A TREE NOW (`shared::handout::owed`, the handout's yield) over the Stop's reading `read`, the pool's
// held trees as the handout counts them: what a `SCHED_OK` set aside on the yield must name by id (477 T19), so its pass ends once
// the repair holds its tree (477 T18).
pub(super) fn owed(read: &Reading) -> Vec<repairs::Repair> {
    let held: Vec<_> = builder_pool::read(read.common())
        .into_iter()
        .filter(|t| !t.free())
        .collect();
    // GUARD_EDIT_OK: feature 477 T249 - over the Stop's one reading, its logs parsed once
    handout::owed_in(read, &held)
}

// A `SCHED_OK` ground that names the tool's refusal (`refused`), where the pool's log's newest release or refusal is a refusal.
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
        .find(|v| matches!(v["event"].as_str(), Some("release" | "count-refused")))?;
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
