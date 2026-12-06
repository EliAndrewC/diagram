//! NO NEW TREE PAST THE CONTAINERS' MEMORY LINE (470 T25): a handout that would give a tree to a task holding none is refused
//! while the memory in use (`l7r_shared::memuse::reading`: anon + kernel, the containers' shared slice where the clone's sampler
//! read it fresh, else this container's own) is past `l7r_shared::memuse::REFUSE_FRAC` of its cap. At 2026-12-02 about 01:40Z,
//! six builders and the tier runner took the containers to 9.3 GB in use against the 10 GB cap and memguard killed the tier
//! runner; the process slots (`pids.rs`, 463 T108) were the handout's only reading of the container. A tree the tasks already hold
//! is handed back as ever; unread or uncapped is no reading, never refused. No escape: the reading clears itself as compiles end.
//!
//! THE LANE'S REPAIR FIRST (470 T28): while a repair the lane owes (`repairs::offer`'s ready entries: open, holding no tree, a kind
//! `make builder-brief` takes; and one the lane's runner is to brief, `count::owed`, 468 T155) waits for its tree, an ORDINARY
//! handout yields to it from one compile's room ([`COMPILE_GIB`]) under the line, so the room a running compile frees is the
//! repair's; the repair's own handout keeps the line itself, memguard's, and
//! is told the ordinary ones yield. WHY: r129 (lane-84, 2026-12-02) was refused at 6.33 and 6.05 GiB as any task was, while five
//! ordinary builders held the memory, and the lane waited on work any of them could have yielded to. The task line offered a
//! reserved headroom too; raising the repair's line was declined, since 6.33 GiB plus a compile's peak passes the 9.3 GB kill.
//! The lane's files are read only near the line, where a refusal is possible.
//! THE RUNNER'S OWN BRIEF YIELDS TO NONE (468 T219): the runner's own brief (`env.lane_agent`) yields to no repair - it starts
//! outside the builder count - and keeps the line itself. An ordinary handout still yields to a fix-up the runner defers to its
//! gate's end (468 T155): were that room given to ordinary builders during the gate, the runner's brief at the gate's end would be
//! refused at the line, its owed line written unmoved for the session to brief by hand - the step T155 and 470 T28 (r129) removed.
//!
//! EACH REFUSAL A LINE OF THE POOL'S LOG (470 T32): `memory-refused`, its `detail` the tasks refused as a holder reads, its `why`
//! `line` (past the line) or `yield` (an ordinary handout yielding to a lane repair), with the reading that refused them as
//! `mem_use` (the sample's own field). r129's two refusals at 6.33 and 6.05 GiB (2026-12-02 about 05:35Z) left no line anywhere,
//! so the handouts held were read from the session's transcript.
//!
//! THE TIER'S AND THE LANE GATE'S PEAK RESERVED (470 T38): the line is `REFUSE_FRAC` of the cap less
//! `l7r_shared::memuse::reserve` - each of the clone's two runners' peak (about 1.6 GB) less what its session already holds - read
//! under `env.proc`. At 2026-12-02 about 09:43 laptop time memguard killed the tier runner at 9.0 GB in use with five builders, the
//! lane's gate and the tier running, the 0.6 line held: trees handed out while the two sat idle took the room they then needed.
//!
//! A MEASUREMENT'S SMALL SHARE PAST THE LINE (470 T47): a `measurement` handout (`make builder-brief KIND=measurement`'s word)
//! compiles nothing at the handout, so from one compile under the line it takes a WARM tree up to [`MEASURE_SHARE_GIB`] past it,
//! unwarmed (no pre-warm) and yielding to no lane repair; a cold tree, whose guard is built, is refused as any - past the line, and
//! under it yielding to an owed repair (lane-90's f140, 470 T52: the share's early return had let a cold handout in that band compile). A build the
//! measurement runs later takes its build slot as any builder's. 470 T45's brief was refused at 3.32 GiB in use under T38's line of
//! 3.31 on 2026-12-02, a log-reading measurement held back as a compiling builder. Passing the line whole was declined: a
//! measurement may still run a build, and the share keeps its pass under memguard's kill.

use std::path::Path;

use l7r_shared::builder_pool::Tree;
use l7r_shared::builder_queue::repairs::Repair;
use l7r_shared::memuse::{self, Use};
use serde_json::json;

use super::{log_in, refused, Env};
use crate::Reply;

/// A wide compile's measured peak, GiB (461 T249): the room an ordinary handout leaves under the line while a lane repair waits.
const COMPILE_GIB: f64 = 2.54;

// The share past the line a measurement's warm handout takes (470 T47): `memuse::MEASURE_SHARE_GIB`, which the pool-idle Stop reads too.
use memuse::MEASURE_SHARE_GIB;

/// A measurement's pass on its share (470 T47): the note its handout says, and - past the line - the refusal it meets where no warm
/// tree is free, with its log line.
pub(super) struct Share {
    pub(super) said: String,
    cold: Option<(Reply, serde_json::Value)>,
}

impl Share {
    /// The refusal of a cold tree on the share, logged as a refusal past the line; none under the line, where a cold tree is made
    /// as any handout's.
    pub(super) fn cold(self, common: &Path) -> Option<Reply> {
        let (reply, line) = self.cold?;
        log_in(common, &line);
        Some(reply)
    }
}

/// The refusal while the reading at `common`'s samples file and `env.cgroup` is past the line (the reserve read under `env.proc`) - or, for a handout of `tasks` of
/// `feature` that is no owed lane repair's while one waits, within a compile of it; a `measurement`'s pass on its share past either;
/// `Ok(None)` otherwise. `trees` is the pool.
pub(super) fn refusal(
    env: &Env,
    common: &Path,
    trees: &[Tree],
    tasks: &[String],
    feature: &str,
    measurement: bool,
) -> Result<Option<Share>, Reply> {
    let samples = common.join(memuse::SAMPLES);
    let Some(at) = memuse::reading(&samples, &env.cgroup, crate::now_secs()) else {
        return Ok(None);
    };
    let reserve = memuse::reserve(&env.proc, common);
    let line = at.handout_line(reserve);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive GiB figure far under 2^52 bytes"
    )]
    let yields = line.saturating_sub((COMPILE_GIB * memuse::GIB) as u64);
    if at.used <= yields {
        return Ok(None);
    }
    let held: Vec<Tree> = trees.iter().filter(|t| !t.free()).cloned().collect();
    let owed = super::count::owed(common, &held);
    let mine = owed
        .iter()
        .find(|r| r.key == feature && tasks.iter().any(|t| r.tasks.contains(t)));
    // 468 T219: the runner's own brief yields to no repair; an ordinary one still yields to a fix-up the runner defers (468 T155)
    let owed: &[Repair] = if env.lane_agent { &[] } else { &owed };
    let line_log = |why: &str| {
        let holder = format!("{feature} {}", tasks.join(","));
        json!({"utc": env.now, "event": "memory-refused", "detail": holder.trim(), "why": why, "builders": env.builders, "mem_use": at.json(reserve)})
    };
    let logged = |why: &str| log_in(common, &line_log(why));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive GiB figure far under 2^52 bytes"
    )]
    let share = line.saturating_add((MEASURE_SHARE_GIB * memuse::GIB) as u64);
    if measurement && at.used <= share {
        let said = format!(
            "builder-tree: a measurement's handout stands on its share by the memory line: {} GiB in use, the line {} GiB, a measurement's share up to {MEASURE_SHARE_GIB:.2} GiB past it (470 T47) - it compiles nothing at its handout, so its tree is not pre-warmed\n",
            memuse::gib(at.used),
            memuse::gib(line),
        );
        // a cold tree builds its guard, a compile: refused past the line, and under it yielding to an owed repair as any handout
        // (lane-90's f140, 470 T52)
        let cold = if at.used > line {
            let then = "builder-tree: a measurement takes only a warm tree past the line: a cold one builds its guard (470 T47)\n";
            Some((past(&at, line, reserve, then), line_log("line")))
        } else if mine.is_none() && !owed.is_empty() {
            Some((yielded(&at, line, reserve, owed), line_log("yield")))
        } else {
            None
        };
        return Ok(Some(Share { said, cold }));
    }
    if !measurement && mine.is_none() && !owed.is_empty() {
        logged("yield");
        return Err(yielded(&at, line, reserve, owed));
    }
    if at.used <= line {
        return Ok(None);
    }
    logged("line");
    let repair_note = mine.map_or_else(String::new, |r| format!("builder-tree: this is the lane's repair {}: an ordinary handout yields to it from {} GiB in use meanwhile, so the room a running compile frees is its (470 T28)\n", r.name(), memuse::gib(yields)));
    Err(past(&at, line, reserve, &repair_note))
}

/// The refusal past the line, `then` after its figures and its wait.
fn past(at: &Use, line: u64, reserve: u64, then: &str) -> Reply {
    refused(format!(
        "builder-tree: refused - no tree handed out: memory in use is {} of {} GiB (anon + kernel, {}), past the line of {} of the cap less {} GiB held for the lane gate's and tier's peaks ({} GiB); a builder's compile adds up to 2.54 GiB, and at 9.0 GB in use memguard killed the tier runner (2026-12-02, 470 T25, T38)\nbuilder-tree: wait for a running compile to end and ask again (make sampler shows the reading each sample, `mem_use`)\n{then}",
        memuse::gib(at.used),
        memuse::gib(at.max),
        whose(at),
        memuse::REFUSE_FRAC,
        memuse::gib(reserve),
        memuse::gib(line),
    ))
}

/// Whose reading `at` is, as the refusal says it.
fn whose(at: &Use) -> &'static str {
    if at.from == "shared" {
        "the containers' shared cap as the sampler read it"
    } else {
        "this container's own - no fresh sample of the containers' shared cap"
    }
}

/// An ordinary handout's refusal while the lane's `owed` repairs wait for their trees.
fn yielded(at: &Use, line: u64, reserve: u64, owed: &[Repair]) -> Reply {
    let names: Vec<String> = owed.iter().map(Repair::name).collect();
    refused(format!(
        "builder-tree: refused - no tree handed out: the lane's owed repair {} holds no tree yet, and memory in use is {} of {} GiB (anon + kernel, {}), less than a compile's {COMPILE_GIB} GiB under the line of {} of the cap less {} GiB held for the lane gate's and tier's peaks ({} GiB): the next tree is the lane's (470 T28: r129 waited past the line on 2026-12-02 while five ordinary builders held the memory)\nbuilder-tree: brief the repair first (make builder-next prints its command), or ask again once it holds its tree or a running compile ends\n",
        names.join("; "),
        memuse::gib(at.used),
        memuse::gib(at.max),
        whose(at),
        memuse::REFUSE_FRAC,
        memuse::gib(reserve),
        memuse::gib(line),
    ))
}

/// AN IDLE TREE'S PRE-WARM KEEPS A COMPILE'S ROOM UNDER THE LINE (468 T240, `prewarm.rs`): the line said where the memory in use at
/// `common`'s samples file and `env.cgroup` is past the handout's line (the reserve read under `env.proc`) less one compile's
/// [`COMPILE_GIB`] - the room an ordinary handout yields to a lane repair - so a build nobody waits on never takes the room a
/// builder's handout would be refused for; `None` under it, unread or uncapped.
pub(super) fn idle_room(env: &Env, common: &Path) -> Option<String> {
    let at = memuse::reading(
        &common.join(memuse::SAMPLES),
        &env.cgroup,
        crate::now_secs(),
    )?;
    let line = at.handout_line(memuse::reserve(&env.proc, common));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive GiB figure far under 2^52 bytes"
    )]
    let room = line.saturating_sub((COMPILE_GIB * memuse::GIB) as u64);
    (at.used > room).then(|| {
        format!(
            "builder-tree: no pre-warm while it is idle - memory in use is {} of {} GiB, within a compile's {COMPILE_GIB} GiB of the line of {} GiB ({}): the room is left to a builder's handout (468 T240)\n",
            memuse::gib(at.used),
            memuse::gib(at.max),
            memuse::gib(line),
            whose(&at)
        )
    })
}
