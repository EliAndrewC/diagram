//! PROCESS: `COORDINATOR_KEPT_AWAKE` - The coordinating session never ends a turn with work owed and nothing set to wake it
//! PROCESS: `POOL_TREES_KEPT_BUSY`, `MEASURED_MAX_BUILDERS`, `BUILDER_SCHEDULING_POLICY`, `LANE_HOLD_RELEASED`
//!
//! `pool-idle-hooks` (feature 451 T313; the GM, 2026-11-26: "what you are doing sounds like something that we want our tooling to
//! actually enforce. Because otherwise you just have to remember to keep our tasks in flight"): THE COORDINATING SESSION DOES NOT END
//! A TURN OVER A FREE POOL TREE AND A READY TASK. WHY: measured 2026-11-27 (`docs/records/measurements/2026-11-27/tree-idle/results.md`), the
//! three warm pool trees stood idle 336 of 1,440 tree-minutes (23%) of an eight-hour window with the queue never short - 46 of them
//! with the session stopped, its turn ended.
//!
//! A THIN RULE OVER THE QUEUE: everything it judges is `shared::builder_queue::idle`, which `make builder-next` and `make
//! builder-done` read too - a pool tree of the session's clone stands free, fewer than the settled count of trees are held
//! (`L7R_BUILDERS`, 3, a GUESS knob), and a queue of the clone (`specs/<feature>/queue.txt`) holds a READY entry that overlaps no
//! task in flight. Then the `Stop` is answered `decision: block`, naming the tree, the task and the one command. Where the
//! coordination moves (the GM is weighing a primary session that only orchestrates), the rule moves with the queue: this module
//! holds no state and no reading of its own.
//!
//! IT DOES NOT FIRE: in a builder or any subagent (the event is `Stop`, and a payload with an `agent_id` passes); in a session the
//! lane's runner started (468 T78: its environment marker, `shared::lane_wake::agent`); in a session
//! whose clone has no pool, which is not a feature's coordinator; with every tree held or the count reached; when the queue's open
//! entries wait (on a task, a carry, the GM), or the only READY ones are `waits=alone` while a tree is held; on a queue that cannot
//! be read - a malformed line is `make queue`'s error, recorded here and never a held session.
//!
//! THE GUARD PASSES A DECISION, NOT A WORD (470 T133; the GM 2026-12-05, his reading the session confirmed): a pick that is briefed,
//! or held by a recorded decision - its queue line's `waits=` (a task, a GM question, a lane batch, `alone`), withdrawn, `make
//! pool-hold`, a `SCHED_OK` naming why (kept until its pick changes, 470 T158) - is no pick the policy names, so it holds nothing. A line of the final
//! message that STARTS `POOL_IDLE_OK: <reason of two words or more>` is recorded where the policy names no pick, and never clears one
//! it names: that stop is held, its reason recorded, with the pick's brief and the routes that record why not. WHY: on 2026-12-05
//! from ~18:40Z the coordinator ended turns with `POOL_IDLE_OK: ... nothing else can be briefed` over tasks filed since (468 T209,
//! T211, 470 T132), unbriefed until the GM asked. 468 T107's standing escape, which let one `POOL_IDLE_OK` pass every later stop over
//! the same pick, is retired with it. The token starts its line, as `BUILDER_BRIEF_OK` does: a mention in a sentence, after a bullet
//! or in backticks is not taken.
// GUARD_EDIT_OK: feature 470 T133 - the module's doc: POOL_IDLE_OK passes no standing undecided pick
//!
//! THE POOL'S PAUSE (468 T140; `shared::pool_hold::paused`): while `make pool-pause REASON=` stands the coordinator's Stop is not held
//! by the pool or hold rule, the pass recorded (`pool-paused`); the lane rule, every wake layer, still holds it (477 T400). WHY: from
//! 15:40Z on 2026-12-03, the run stopped, each newly filed task held a Stop once, ~10 forced turns of the coordinator's whole context.
//! The coordinator's Stop is still noted for `make coordinator-handover` under it (`handover`; its hold retired by 477 T269).
//!
//! A REFUSED BASE (470 T108; `shared::base_refused`): where `make builder-tree` recorded that `origin/main` does not merge onto
//! `develop`'s tip and both tips are unchanged, every handout at `develop` would be refused, so a free tree and a pick that must
//! start there hold no Stop; the pass is recorded (`base-refused`) and the wait printed once a session. A lane repair, or a pick
//! whose handout starts at `staging`'s tip by the handout's own rule (`staging_start`: a `[blocking]` line, 468 T49), still holds
//! it (470 T157: the ranking's blocking flag, which a `[bugfix]` naming a stop carries, starts no handout at `staging`).
//!
//! A TAKE REFUSED FOR THE CLONE'S OWN COMMITS (477 T133; `shared::clone_refused`): where `make builder-tree` recorded that it
//! refuses every take before a tree is touched - the clone's commits `staging` (or `origin/main`) lacks - and `staging`'s and
//! `origin/main`'s tips are unchanged, every handout, a repair's too, would be refused, so a free tree holds no Stop; the pass is
//! recorded (`clone-refused`) and the refusal with its route printed once a session. WHY: from 17:36Z to 18:05Z on 2026-12-07 the
//! Stop named r336, 477 T131 and T132 in turn over one such refusal, each answered by a `SCHED_OK`, until `make pool-pause`.
//!
//! A BRIEF STILL RUNNING IS THE HANDOUT (477 T253; `briefing`): where the policy names a pick and a `make builder-brief` of the clone
//! still runs - in `/proc`, or a Bash call of this session's transcript whose background task has no notice yet - the Stop is not
//! held, the pass recorded (`brief-running`): the brief takes the tree when it gets there. WHY: on 2026-12-09 ~05Z, while the gate
//! tool rebuilt under the briefs of 477 T246, T248 and T250, the Stop said the same "Hand it out" block over each running brief,
//! and the session answered each with a `SCHED_OK` that set the pick aside 4 h (477 T240).
// GUARD_EDIT_OK: feature 477 T253 - the module's doc names a running brief as the handout
// GUARD_EDIT_OK: feature 477 T133 - the module's doc names the take's refusal for the clone's own commits
// GUARD_EDIT_OK: feature 470 T108 - the module's doc names the refused base
// GUARD_EDIT_OK: feature 468 T140 - the module's doc names the pool's pause
// GUARD_EDIT_OK: feature 468 T130 - the module's doc names the next picks and make pool-hold
// GUARD_EDIT_OK: feature 468 T107 - the module's doc names the standing escape
//!
//! THE LANE'S HOLD (461 T152; `shared::lane_hold`): where hand-ins wait under a `make lane-hold` older than `LANE_HOLD_STALE_S` (30
//! minutes, a GUESS knob) the coordinator's Stop is HELD with `make lane-release`, so a hold placed for a hand landing is not
//! forgotten once the landing ends; a line that starts `LANE_HOLD_OK: <reason>` escapes, recorded. A hold with nothing waiting
//! under it holds no Stop however old: it delays no one's work. A PASSING Stop says nothing of a hold - a Stop hook's plain output
//! is not read by the model, so the standing hold is named at every PROMPT instead (`clone-sync-hooks`, the lane's lines there) -
//! and where another rule of this guard holds the Stop, its block ends with the hold's ONE line (`lane_hold::Standing::line`: its
//! age, holder and reason, the hand-ins waiting under it and the release command).
//!
//! AN OWED REVIEW DISPATCH (464 T66; FR-012 as amended 2026-11-29): while the lane's open batch awaits a tier review or a fix-up
//! check whose reply is not recorded and neither this session's transcript nor the clone's event logs (464 T85) hold a dispatch of
//! its bundle (`shared::lane_wake::owed`), the Stop is held naming the `owed` line - a `make lane-wait` running or not, since that line was already shown and wakes nothing
//! again - and `LANE_WAIT_OK` passes it only with a reason naming a stop the GM asked for or the soft cap's set-down, recorded.
//!
//! THE HEARTBEAT (464 T160, T158's part 3): while `origin/main` has not moved for `LANE_HEARTBEAT_S` (an hour, a GUESS knob) and the
//! lane has work - `develop` ahead of it, a batch open, a hand-in waiting (`shared::lane_wake::heartbeat`) - the Stop is held naming
//! what the lane waits on, unless a `make lane-wait` of the clone runs (it writes the stall's line each ceiling, and so wakes the
//! session); `LANE_WAIT_OK` passes it only on the GM's stop or the soft cap's set-down, never on a claim that the runners will wake
//! the session - lane-43 held the lane 12 h with no runner's line said.
//!
//! THE OWED LIST NEEDS A WAKE SOURCE (477 T385; `unwoken`): where the lane is otherwise quiet and the owed list holds an open item,
//! the Stop is held naming `make lane-wait` unless a wait of the clone, or an agent or background task of the session, runs to wake
//! it; `LANE_WAIT_OK: <reason>` passes it, under the pool's pause too (477 T400). WHY: the coordinator idle about 15 hours from
//! 2026-12-11 ~12:50Z over owed #234 with nothing running to wake it; all 78 coordinator Stops after it landed passed under a pause.
// GUARD_EDIT_OK: feature 477 T385 - the module's doc names the owed list's wake source
//!
//! THIS REVERSES A RETIREMENT: 451 T88's rolling-dispatch Stop block and its `L7R_BUILDERS` were retired by 451 T183 (D10) on the
//! GM's "does nothing and adds nothing to the context if we are still active". T313's words are later and ask for the refusal; it
//! is narrower than T88's - it reads a written queue and the pool's registry, never a transcript, and says one command.
// GUARD_EDIT_OK: feature 451 T313 - adding a guard, the pool-idle Stop check over the builders' queue

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use crate::guards::stall_watchdog_hooks::pass;
use crate::protocol::{Answer, Event, Guard};
use crate::shared::base_refused::Refused;
// GUARD_EDIT_OK: feature 477 T133 - the take's standing refusal for the clone's own commits read by the Stop
use crate::shared::builder_pool; // GUARD_EDIT_OK: 477 T346 - a free tree asked of the pool first
use crate::shared::builder_queue::{self, repairs, Idle, Verdict, Walk};
use crate::shared::clone_refused;
use crate::shared::escape::enough;
use crate::shared::guards::event_log_hooks;
use crate::shared::handout;
use crate::shared::lane_hold;
use crate::shared::lane_wake;
use crate::shared::layout;
use crate::shared::log::fire;
use crate::shared::pool_hold;
use crate::shared::session::Session;
use crate::shared::state::field;

/// The guard.
pub const GUARD: Guard = Guard {
    name: "pool-idle-hooks",
    // GUARD_EDIT_OK: feature 468 T216 - PreToolUse: a second make lane-wait of the clone refused while one runs
    // GUARD_EDIT_OK: feature 477 T269 - SessionStart dropped with the /clear hand-off it served
    events: &["Stop", "PreToolUse"],
    matcher: "*",
    decide,
};

const TOKEN: &str = "POOL_IDLE_OK";
// GUARD_EDIT_OK: feature 461 T82 - the departure's escape, its ground FR-011's: the pick cannot be worked yet for a reason the tool cannot see
const SCHED: &str = "SCHED_OK";

/// The departure's escape, which STARTS its line as [`ESCAPE`] does: its reason names the pick passed over and why.
static SCHED_ESCAPE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^[ \t]*SCHED_OK[ \t]*[=:][ \t]*(.*)$"));

// GUARD_EDIT_OK: feature 451 T313 - adding a guard, the pool-idle Stop check: its pattern's builder on one line, as builder_brief_hooks' is
fn re(pattern: &str) -> Regex {
    crate::shared::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

/// The escape, which STARTS its line (only blanks before it), its reason captured.
static ESCAPE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^[ \t]*POOL_IDLE_OK[ \t]*[=:][ \t]*(.*)$"));

/// What the guard says of one stop.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Said {
    /// Not held, nothing recorded.
    Quiet,
    /// Not held, recorded: the escape's reason.
    Escaped(String),
    /// The escape with no reason: held.
    NoReason,
    // GUARD_EDIT_OK: feature 461 T82 - a SCHED_OK line with no ground is held, as POOL_IDLE_OK with no reason is
    /// `SCHED_OK` with no ground: held.
    NoGround,
    // GUARD_EDIT_OK: feature 477 T19 - a SCHED_OK citing a repair with no id while one is owed is held, naming the id
    /// `SCHED_OK` citing a repair with no `r<n>` while the lane owes one a tree (477 T19): held, its pass not recorded - the owed
    /// repairs as `Repair::name` says each, their ids, and the line's ground.
    Unnamed {
        owed: Vec<String>,
        ids: Vec<String>,
        line: String,
    },
    /// Not held, recorded: a queue that cannot be read.
    Unread(String),
    /// Held: the free tree and the entry that would fill it.
    Held(Idle),
    // GUARD_EDIT_OK: feature 470 T133 - a POOL_IDLE_OK over a pick no decision holds is held (468 T107's standing escape retired)
    /// Held: a `POOL_IDLE_OK` over a pick no recorded decision holds (no `waits=`, `make pool-hold` or `SCHED_OK` passes it over) -
    /// the free tree and the pick, and the escape's reason, recorded.
    Undecided(Idle, String),
    // GUARD_EDIT_OK: feature 470 T108 - the handout's base refused over develop and main as they are: no handout can serve the tree
    /// Not held, recorded and named once: a tree is free and a pick READY, but the handout's own base check stands refused over
    /// `develop` and `origin/main` as they are (`shared::base_refused`), so every handout would be refused - the refusal, and the git
    /// common directory whose said-once record names it once.
    Waits(Refused, PathBuf),
    // GUARD_EDIT_OK: feature 477 T133 - every take refused for the clone's own commits: no handout can serve the tree
    /// Not held, recorded and named once: a tree is free, but `make builder-tree` stands refused before any tree is touched for the
    /// clone's own commits, against `staging` and `origin/main` as they are (`shared::clone_refused`), so every take - a repair's
    /// too - would be refused - the refusal with its route, and the git common directory whose said-once record names it once.
    Unfiled(clone_refused::Refused, PathBuf),
    // GUARD_EDIT_OK: feature 470 T140 - the handout would refuse every pick (the count, the memory line, or a SCHED_OK naming a refusal that stands)
    /// Not held, recorded: `make builder-tree` itself would refuse every pick - the builder count reached, the memory line passed, or
    /// a `SCHED_OK` naming the tool's refusal that the pool's log holds with no tree released since ([`full`]) - its reason.
    Refused(String),
    // GUARD_EDIT_OK: feature 477 T253 - a running make builder-brief of the clone is the pick's handout
    /// Not held, recorded: the policy names a pick, but a `make builder-brief` of the clone still runs (`briefing`) - the handout
    /// the block would ask for - its pid or background task.
    Briefing(String),
    // GUARD_EDIT_OK: feature 477 T344 - the run list done: nothing else is handed out until a new list or its end
    /// Not held, recorded and named once: a run list (`make pool-run`, `shared::pool_hold::run`) stands and every task it names is
    /// ticked or handed in, so nothing is handed out - its line, and the git common directory whose said-once record names it once.
    RunDone(String, PathBuf),
}

/// The lane rule's escape, which starts its line as [`ESCAPE`] does.
static LANE_ESCAPE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^[ \t]*LANE_WAIT_OK[ \t]*[=:][ \t]*(.*)$"));

const LANE_TOKEN: &str = "LANE_WAIT_OK";

/// What the lane rule (461 T21, D9) says of one stop: its `Held` and `Stalled` holds are `COORDINATOR_KEPT_AWAKE.lane_wait_running`,
/// its `Unwoken` hold `COORDINATOR_KEPT_AWAKE.unwoken_stop`, its `Owed` hold `COORDINATOR_KEPT_AWAKE.owed_dispatch_stop`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Lane {
    /// Not held, nothing recorded.
    Quiet,
    /// Not held, recorded: the escape's reason.
    Escaped(String),
    /// The escape with no reason: held.
    NoReason,
    /// Held: what the lane holds, and the clone whose `make lane-wait` would wake the session.
    Held { why: String, clone: PathBuf },
    // GUARD_EDIT_OK: feature 464 T66 - an owed tier review or fix-up check dispatch holds the Stop
    /// Held: a tier review or fix-up check is owed and this session has not dispatched it - the lane's `owed` line naming it.
    Owed(String),
    // GUARD_EDIT_OK: feature 464 T160 - origin/main unmoved past the heartbeat's ceiling while the lane has work holds the Stop
    /// Held: `origin/main` has not moved for the heartbeat's ceiling while the lane has work (`shared::lane_wake::heartbeat`) and no
    /// `make lane-wait` of the clone runs, or a `LANE_WAIT_OK` claims the runners will wake the session - the stall's line, the clone.
    Stalled { line: String, clone: PathBuf },
    // GUARD_EDIT_OK: feature 477 T385 - adding an operation: open owed items with nothing to wake the session hold the Stop
    /// Held: the owed list holds open items (their ids) and nothing runs to wake the session - no `make lane-wait` of the clone, no
    /// agent or background task of the session's own (477 T385) - the ids, and the clone whose `make lane-wait` would wake it.
    Unwoken { ids: Vec<usize>, clone: PathBuf },
}

/// Whether a `LANE_WAIT_OK` reason names what passes an owed dispatch (464 T66, FR-012: "save a stop the GM asked for or the soft
/// cap's set-down"): the GM, or the soft cap or its set-down.
fn excuses(why: &str) -> bool {
    let low = why.to_lowercase();
    why.contains("GM")
        || [
            "soft cap",
            "soft-cap",
            "set-down",
            "set down",
            "setting down",
        ]
        .iter()
        .any(|w| low.contains(w))
}

/// The verdict of the lane rule on one stop of the session whose clone is `clone`, `/proc` at `proc`: held where the clone's lane holds
/// an open batch or a waiting hand-in (`shared::lane_wake::holds`) and no `make lane-wait` of the clone runs - its `make` (from its
/// start, while `l7r-gate.sh` may still build the binary) or `l7r-gate lane wait` itself, its working directory in the clone. Any
/// process of the clone counts, not only the session's own: one session a clone (the plan's Scale; several, feature 459).
#[cfg(test)]
pub(crate) fn judge_lane(input: &Value, clone: Option<&Path>, proc: &Path) -> Lane {
    let read = clone.map(|c| lane_wake::Reading::new(common_of(c)));
    judge_lane_in(input, clone, proc, read.as_ref())
}

// GUARD_EDIT_OK: feature 470 T141 - the lane rule asks the Stop's one reading of the lane (`read`, the clone's), parsed once a Stop
/// [`judge_lane`] asking `read`, the Stop's one reading of the clone's lane (470 T141), which the hold rule shares.
fn judge_lane_in(
    input: &Value,
    clone: Option<&Path>,
    proc: &Path,
    read: Option<&lane_wake::Reading>,
) -> Lane {
    if !field(input, "agent_id").is_empty() {
        return Lane::Quiet;
    }
    let (Some(clone), Some(read)) = (clone, read) else {
        return Lane::Quiet;
    };
    // GUARD_EDIT_OK: feature 464 T66 - the owed dispatch read first: a lane-wait running does not pass it, the escape only on its ground
    let transcript = Path::new(field(input, "transcript_path"));
    // GUARD_EDIT_OK: feature 464 T85 - the dispatch also read from the clone's event logs, any session's or agent's
    let events = event_log_hooks::log_path(clone, "");
    let events = events.parent().unwrap_or(clone);
    // GUARD_EDIT_OK: feature 463 T021 - the common directory from the layout resolver: a tree of the new layout has a `.git` FILE
    let owed = lane_wake::owed::dispatch_owed_in(read).filter(|o| {
        // GUARD_EDIT_OK: 477 T323 - the transcript read back to the owed line's time, as the event logs are
        !lane_wake::owed::dispatched(transcript, &o.bundle, &o.since)
            && !lane_wake::owed::logged(events, &o.bundle, &o.since)
    });
    // GUARD_EDIT_OK: feature 464 T160 - the heartbeat: main unmoved past its ceiling while the lane has work, read once a stop
    // GUARD_EDIT_OK: feature 464 T168 - a held stall records its ceiling as shown, so the wait its block asks for stays quiet
    let stalled = |s: lane_wake::heartbeat::Stall| {
        // the block shows the line: that ceiling said, so the wait it asks for sleeps to the next (lane-45's f78); a log that cannot
        // be written costs only the wake the wait then gives
        let _ = s.record_shown_in(read, crate::shared::checks::now());
        Lane::Stalled {
            line: s.line(),
            clone: clone.to_path_buf(),
        }
    };
    let stall = || {
        lane_wake::heartbeat::stall_in(
            read,
            crate::shared::checks::now(),
            lane_wake::heartbeat::bound(),
        )
    };
    // GUARD_EDIT_OK: feature 470 T33 - a lane-wait the transcript says still runs counts: `/proc` read after it exited, its notice on its way
    let waiting = || waits(proc, clone) || launched::launched(transcript, clone, proc);
    if let Some(why) = reason(&LANE_ESCAPE, field(input, "last_assistant_message")) {
        return match owed {
            _ if !enough(&why) => Lane::NoReason,
            Some(o) if !excuses(&why) => Lane::Owed(o.line),
            // while the stall stands, a claim that the runners will wake the session is refused: no line of theirs has for an hour -
            // unless a lane-wait of the clone runs, which wakes it each ceiling (464 T170, lane-45's f80)
            None if !excuses(&why) && !waiting() => stall().map_or(Lane::Escaped(why), stalled),
            _ => Lane::Escaped(why),
        };
    }
    if let Some(o) = owed {
        return Lane::Owed(o.line);
    }
    // a lane-wait running passes the stall too: the wait writes its line each ceiling the stall lasts, and so wakes the session
    // (one match, r93: a `let ... else` after the checks above was a branch no input reaches)
    match (stall(), lane_wake::holds_in(read)) {
        // GUARD_EDIT_OK: feature 477 T385 - a quiet lane with open owed items and no wake source holds the Stop
        (None, None) => unwoken(read, clone, transcript, &waiting),
        _ if waiting() => Lane::Quiet,
        (Some(s), _) => stalled(s),
        (None, Some(why)) => Lane::Held {
            why,
            clone: clone.to_path_buf(),
        },
    }
}

// GUARD_EDIT_OK: feature 477 T385 - adding an operation: the owed list's open items need a wake source at the coordinator's Stop
// GUARD_EDIT_OK: feature 477 T399 - citations only (here, the module's and the lane rule's): the wake rules cite COORDINATOR_KEPT_AWAKE
/// PROCESS: `COORDINATOR_KEPT_AWAKE` - The coordinating session never ends a turn with work owed and nothing set to wake it
///
/// THE OWED LIST NEEDS A WAKE SOURCE (477 T385; `COORDINATOR_KEPT_AWAKE.unwoken_stop`): where the lane is otherwise quiet and the owed list
/// under `read`'s common directory holds an open item - due or not: one that waits on an event is the session's to act on when the event comes - the Stop is held
/// unless something runs to wake the session: a `make lane-wait` of `clone` (`waiting`: `/proc`, or the transcript's background
/// call with no notice yet), or an agent or background task of the session's own (`set_down_hooks::running_briefs`), whose notice
/// wakes it. The cheap reads first: the list (one file), then the wait, then the transcript's kept reading. A scheduled wakeup is not
/// read: `wakeup_hooks` refuses one outside a live `/loop`, and a cron is said by `LANE_WAIT_OK`. WHY: on 2026-12-11 the coordinator
/// ended its turn about 12:50Z with owed #234 waiting on 477 T384's line reaching develop, no builder and no wait running, and sat
/// idle about 15 hours until the GM asked (477 request.md).
fn unwoken(
    read: &lane_wake::Reading,
    clone: &Path,
    transcript: &Path,
    waiting: &dyn Fn() -> bool,
) -> Lane {
    let ids = crate::shared::owed_due::open_ids(read.common());
    let own = || {
        let path = Some(transcript).filter(|t| !t.as_os_str().is_empty());
        path.is_some_and(|t| {
            crate::shared::guards::set_down_hooks::running_briefs(t).is_ok_and(|b| !b.is_empty())
        })
    };
    if ids.is_empty() || waiting() || own() {
        return Lane::Quiet;
    }
    Lane::Unwoken {
        ids,
        clone: clone.to_path_buf(),
    }
}

// GUARD_EDIT_OK: feature 463 T021 - the clone's git common directory asked of the layout resolver, never `.git` joined onto it
/// The git common directory of the session's clone or coordinator's tree, from the layout resolver (463 T021): `<clone>/.git` today,
/// the checkout's `.git` in the develop branch layout, whose trees' `.git` is a file; `<clone>/.git` where no repository holds it.
fn common_of(clone: &Path) -> PathBuf {
    layout::common_dir(clone).unwrap_or_else(|| clone.join(".git"))
}

/// The work tree the directory `cwd` stands in (the nearest ancestor holding a `.git`), or None for an empty `cwd` or none above it.
// GUARD_EDIT_OK: feature 470 T88 - the handover rule's reading of the session's own tree
fn own_tree(cwd: &str) -> Option<PathBuf> {
    Path::new(cwd)
        .ancestors()
        .filter(|_| !cwd.is_empty())
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}

/// Whether a `make lane-wait`, or the `l7r-gate lane wait` it runs, works in `clone` (461 T47's and T12's matchers).
fn waits(proc: &Path, clone: &Path) -> bool {
    waiter(proc, clone).is_some()
}

// GUARD_EDIT_OK: feature 468 T216 - the running wait's pid, which a second start's refusal names
/// The lowest pid of a `make lane-wait`, or the `l7r-gate lane wait` it runs, working in `clone` (the make, which starts first).
fn waiter(proc: &Path, clone: &Path) -> Option<u64> {
    process(proc, clone, &|argv| {
        pass::waits_on_lane(argv) || pass::lane_wait_make(argv)
    })
}

// GUARD_EDIT_OK: feature 477 T253 - the /proc reading shared by the lane-wait and the brief, each naming the argv it wants
/// The lowest pid in `proc` whose argv `is` takes and whose working directory lies in `clone`.
fn process(proc: &Path, clone: &Path, is: &dyn Fn(&[String]) -> bool) -> Option<u64> {
    let all = std::fs::read_dir(proc).into_iter().flatten().flatten();
    all.filter_map(|d| {
        let pid = d.file_name().to_string_lossy().parse::<u64>().ok()?;
        Some((pid, d))
    })
    .filter(|(_, d)| {
        let bytes = std::fs::read(d.path().join("cmdline")).unwrap_or_default();
        let argv: Vec<String> = bytes
            .split(|c| *c == 0)
            .map(|a| String::from_utf8_lossy(a).into_owned())
            .collect();
        is(&argv) && std::fs::read_link(d.path().join("cwd")).is_ok_and(|c| c.starts_with(clone))
    })
    .map(|(pid, _)| pid)
    .min()
}

/// The lane rule's block; none where the stop passes.
pub(crate) fn lane_refusal(lane: &Lane) -> Option<String> {
    match lane {
        Lane::Quiet | Lane::Escaped(_) => None,
        Lane::NoReason => Some(format!(
            "pool-idle: {LANE_TOKEN} with no reason. Start a line with: {LANE_TOKEN}: <why nothing need wake this session, two words or more>\n"
        )),
        Lane::Held { why, clone } => Some(format!(
            "pool-idle: {why} on the lane, and no make lane-wait of this clone runs, so nothing wakes this session when the lane owes it a line. Start it before this turn ends, with run_in_background: true:\n  make -C {} lane-wait\nOr start a line of your final message with: {LANE_TOKEN}: <why not, two words or more>\n",
            clone.display()
        )),
        Lane::Owed(owed) => Some(format!(
            "pool-idle: a tier review dispatch is owed on the lane, and this session has not made it - the batch's critical path waits on it (464 T66):\n  {owed}\nDispatch it before this turn ends. {LANE_TOKEN} passes it only with a reason naming a stop the GM asked for or the soft cap's set-down.\n"
        )),
        // GUARD_EDIT_OK: feature 464 T160 - the stall's block: its line, the wait that wakes the session each ceiling, the escape's one ground
        Lane::Stalled { line, clone } => Some(format!(
            "pool-idle: the lane has stalled, and no runner's line has said so (464 T160):\n  {line}\nAct on what it waits on, and start the wait that wakes this session each hour the stall lasts, with run_in_background: true:\n  make -C {} lane-wait\n{LANE_TOKEN} passes it only with a reason naming a stop the GM asked for or the soft cap's set-down.\n",
            clone.display()
        )),
        // GUARD_EDIT_OK: feature 477 T385 - the owed list's block: the open ids, the wait that wakes the session, the escape (message-check's cuts)
        Lane::Unwoken { ids, clone } => {
            let ids: Vec<String> = ids.iter().map(|i| format!("#{i}")).collect();
            Some(format!(
                "pool-idle: the owed list holds open item(s) {} (make owed names them), and nothing will wake this session (no lane-wait, agent or background task). Start the wait now, with run_in_background: true:\n  make -C {} lane-wait\nOr start a line of your final message with: {LANE_TOKEN}: <why nothing need wake this session, two words or more>\n",
                ids.join(", "),
                clone.display()
            ))
        }
    }
}

// GUARD_EDIT_OK: feature 461 T152 - adding an operation, the lane's hold: the Stop held once hand-ins wait under an old one, its line ending any block
/// The hold rule's escape, which starts its line as [`ESCAPE`] does.
static HOLD_ESCAPE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^[ \t]*LANE_HOLD_OK[ \t]*[=:][ \t]*(.*)$"));

const HOLD_TOKEN: &str = "LANE_HOLD_OK";

/// What the hold rule (461 T152) says of one stop.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Hold {
    /// No hold stands (or the stop is a subagent's, or of no clone): nothing said.
    Quiet,
    /// A hold stands and this rule passes the stop: its one line, said only as the last line of another rule's block.
    Named(String),
    /// A stale hold's escape with its reason: this rule passes the stop, recorded; its line as [`Hold::Named`]'s.
    Escaped { why: String, line: String },
    /// The escape with no reason: held.
    NoReason,
    /// Held: hand-ins wait under a hold past the bound - what it is, how many wait, and the clone whose `make lane-release` lifts it.
    Held {
        said: String,
        waiting: usize,
        clone: PathBuf,
    },
}

/// The bound a hold with hand-ins waiting may reach before the stop is held: `LANE_HOLD_STALE_S`, else [`lane_hold::STALE_S`] (a
/// GUESS knob); a value that is no number is the default's.
fn stale_s() -> f64 {
    crate::shared::env::opt("LANE_HOLD_STALE_S")
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(lane_hold::STALE_S)
}

/// The verdict of the hold rule on one stop of the session whose clone is `clone`, at `now` (seconds since the epoch), the bound
/// `bound` seconds: a standing hold (`shared::lane_hold::standing`, one read of a missing file where none stands) carries its one
/// line for another rule's block, and where hand-ins wait under one past the bound the stop is held with the release command.
#[cfg(test)]
pub(crate) fn judge_hold(input: &Value, clone: Option<&Path>, now: f64, bound: f64) -> Hold {
    let read = clone.map(|c| lane_wake::Reading::new(common_of(c)));
    judge_hold_in(input, clone, now, bound, read.as_ref())
}

// GUARD_EDIT_OK: feature 470 T141 - the hold rule asks the Stop's one reading of the lane, the lane rule's
/// [`judge_hold`] asking `read`, the Stop's one reading of the clone's lane (470 T141), the lane rule's.
fn judge_hold_in(
    input: &Value,
    clone: Option<&Path>,
    now: f64,
    bound: f64,
    read: Option<&lane_wake::Reading>,
) -> Hold {
    if !field(input, "agent_id").is_empty() {
        return Hold::Quiet;
    }
    let (Some(clone), Some(read)) = (clone, read) else {
        return Hold::Quiet;
    };
    let Some(s) = lane_hold::standing_in(read, now) else {
        return Hold::Quiet;
    };
    let line = format!("pool-idle: {}", s.line(clone));
    if !s.stale(bound) {
        return Hold::Named(line);
    }
    match reason(&HOLD_ESCAPE, field(input, "last_assistant_message")) {
        Some(why) if enough(&why) => Hold::Escaped { why, line },
        Some(_) => Hold::NoReason,
        None => Hold::Held {
            said: s.said,
            waiting: s.waiting,
            clone: clone.to_path_buf(),
        },
    }
}

/// The hold rule's block; none where the stop passes.
pub(crate) fn hold_refusal(hold: &Hold) -> Option<String> {
    match hold {
        Hold::Quiet | Hold::Named(_) | Hold::Escaped { .. } => None,
        Hold::NoReason => Some(format!(
            "pool-idle: {HOLD_TOKEN} with no reason. Start a line with: {HOLD_TOKEN}: <why the lane stays held, two words or more>\n"
        )),
        Hold::Held { said, waiting, clone } => Some(format!(
            "pool-idle: the lane is HELD ({said}) and {waiting} hand-in(s) wait under it. Release it before this turn ends (it starts the runner):\n  make -C {} lane-release\nOr start a line of your final message with: {HOLD_TOKEN}: <why the lane stays held, two words or more>\n",
            clone.display()
        )),
    }
}

/// The reason after an escape token that starts a line of `message`, quotes trimmed; none where no line starts with it.
fn reason(escape: &Regex, message: &str) -> Option<String> {
    let m = escape.captures(message).ok().flatten()?;
    let why = m.get(1).map_or("", |g| g.as_str()).trim();
    Some(why.trim_matches(['"', '\'']).to_owned())
}

// GUARD_EDIT_OK: feature 468 T140 - the pool's pause (make pool-pause): the pool, lane and hold rules say nothing while it stands, recorded; the handover rule still holds
/// The pool's pause standing under the coordinator's `clone` (none for a subagent), its pass recorded.
fn paused(event: &Event, session: &Session, clone: Option<&Path>) -> Option<pool_hold::Pause> {
    let coordinator = field(&event.input, "agent_id").is_empty();
    let paused = clone
        .filter(|_| coordinator)
        .and_then(|c| pool_hold::paused(&common_of(c)));
    if let Some(z) = &paused {
        fire(
            "pool-idle",
            "passed",
            &z.reason,
            "pool-paused",
            &event.input,
            session,
        );
    }
    paused
}

/// The coordinator's Stop noted for `make coordinator-handover` (470 T59; its hold retired by 477 T269). (Out of `decide`, which
/// outgrew clippy's line bar: lane-161's fix-up r210.)
fn handover_stop(event: &Event, root: Option<&Path>, clone: Option<&Path>) {
    let now = crate::shared::checks::now();
    // GUARD_EDIT_OK: feature 470 T88 - the session's own tree, the work tree its `cwd` stands in (a suite's: its named clone): in the
    // new layout `clone_dir` answers the coordinator's tree from every tree, so it cannot tell the coordinator from another session
    let here = root
        .map(Path::to_path_buf)
        .or(own_tree(field(&event.input, "cwd")));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds, whole and after 1970"
    )]
    note_stop(
        &event.input,
        clone.map(common_of).as_deref(),
        here.as_deref(),
        now as u64,
    );
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    // GUARD_EDIT_OK: feature 468 T78 - a session the lane's runner started (its environment marker) is no coordinator, as a
    // subagent is not: its Stop held over the pool, the lane or the heartbeat would hold the runner's own dispatch
    if lane_wake::agent::started() {
        return Vec::new();
    }
    // a suite names its clone; a session's is the one it resolves to
    let root = crate::shared::env::opt("POOL_IDLE_ROOT").map(std::path::PathBuf::from);
    // (said eagerly: the suites always name their clone, so a closure here is a line no test reaches)
    let clone = root.as_deref().or(session.clone_dir());
    // GUARD_EDIT_OK: feature 468 T216 - a second make lane-wait of the clone refused while one runs
    if event.name == "PreToolUse" {
        // GUARD_EDIT_OK: feature 477 T216 - a session's tier-cycle over the runner's running or recorded one refused
        let mut answers = again::decide(event, session, clone);
        answers.extend(twice::decide(event, session, clone));
        // GUARD_EDIT_OK: feature 477 T295 - a session's second spec-cycle on a feature refused while one runs
        answers.extend(amending::decide(event, session));
        return answers;
    }
    let paused = paused(event, session, clone);
    // GUARD_EDIT_OK: feature 477 T400 - the pause silences the pool and hold rules alone (each quiet with no clone); the lane rule reads it
    let ruled = clone.filter(|_| paused.is_none());
    // the clone's recorded count (make builders-set, 461 T161), L7R_BUILDERS over it
    // GUARD_EDIT_OK: feature 470 T143 - one reading of the clone's lane and pool logs for every rule of the Stop, the pool rule's first
    let read = clone.map(|c| lane_wake::Reading::new(common_of(c)));
    let said = judge_in(
        &event.input,
        ruled.zip(read.as_ref()),
        builder_queue::builders(clone),
    );
    // GUARD_EDIT_OK: feature 461 T82 - every SCHED_OK ground recorded, whatever the verdict it leads to (FR-011: "stated with the reason")
    let ground = reason(&SCHED_ESCAPE, field(&event.input, "last_assistant_message"));
    if let Some(why) = ground.filter(|w| enough(w) && field(&event.input, "agent_id").is_empty()) {
        fire("pool-idle", "escaped", &why, SCHED, &event.input, session);
    }
    let log = |kind: &str, detail: &str, rule: &str| {
        fire("pool-idle", kind, detail, rule, &event.input, session);
    };
    match &said {
        Said::Quiet => {}
        Said::Escaped(why) => log("escaped", why, TOKEN),
        Said::NoReason => log(
            "blocked",
            "POOL_IDLE_OK with no reason",
            "POOL_IDLE_OK-no-reason",
        ),
        Said::NoGround => log("blocked", "SCHED_OK with no ground", "SCHED_OK-no-ground"),
        // GUARD_EDIT_OK: feature 477 T19 - a SCHED_OK citing a repair with no id recorded as held
        Said::Unnamed { line, .. } => log("blocked", line, "SCHED_OK-repair-unnamed"),
        Said::Unread(why) => log("passed", why, "queue-unread"),
        // GUARD_EDIT_OK: feature 470 T133 - a POOL_IDLE_OK over an undecided pick recorded as held
        Said::Undecided(i, why) => log(
            "blocked",
            &format!("{} READY, {TOKEN}: {why}", pick(i)),
            "POOL_IDLE_OK-undecided",
        ),
        // GUARD_EDIT_OK: feature 470 T108 - a refused base's pass recorded
        Said::Waits(r, _) => log("passed", r.said.trim(), "base-refused"),
        // GUARD_EDIT_OK: feature 477 T133 - the take's refusal for the clone's own commits recorded as the pass's reason
        Said::Unfiled(r, _) => log("passed", r.said.trim(), "clone-refused"),
        // GUARD_EDIT_OK: feature 470 T140 - the handout's own refusal of every pick recorded as the pass's reason
        Said::Refused(why) => log("passed", why, "handout-refused"),
        // GUARD_EDIT_OK: feature 477 T344 - a run list done recorded as the pass's reason
        Said::RunDone(line, _) => log("passed", line, "run-done"),
        // GUARD_EDIT_OK: feature 477 T253 - a running brief's pass recorded, its pid or background task
        Said::Briefing(which) => log("passed", which, "brief-running"),
        Said::Held(i) => log(
            "blocked",
            &format!("{} free, {} READY", i.tree.display(), i.tasks),
            "tree-idle",
        ),
    }
    // the lane rule (461 T21, D9): a suite names its `/proc`
    let proc = crate::shared::env::opt("POOL_IDLE_PROC").unwrap_or_else(|| "/proc".to_owned());
    // GUARD_EDIT_OK: feature 470 T141 - the lane and hold rules share one reading of the clone's lane, its logs parsed once a Stop
    // (470 T143: the pool rule's, made above)
    let lane = judge_lane_in(&event.input, clone, Path::new(&proc), read.as_ref());
    match &lane {
        Lane::Quiet => {}
        Lane::Escaped(why) => log("escaped", why, LANE_TOKEN),
        Lane::NoReason => log(
            "blocked",
            "LANE_WAIT_OK with no reason",
            "LANE_WAIT_OK-no-reason",
        ),
        Lane::Held { why, .. } => log("blocked", why, "lane-unwatched"),
        Lane::Owed(owed) => log("blocked", owed, "lane-dispatch-owed"),
        Lane::Stalled { line, .. } => log("blocked", line, "lane-stalled"),
        // GUARD_EDIT_OK: feature 477 T385 - open owed items with no wake source recorded as held
        Lane::Unwoken { ids, .. } => log("blocked", &format!("{ids:?}"), "owed-unwoken"),
    }
    // GUARD_EDIT_OK: feature 461 T152 - the hold rule: the stop held once hand-ins wait under an old hold, a standing one's line ending another rule's block
    let hold_said = judge_hold_in(
        &event.input,
        ruled,
        crate::shared::checks::now(),
        stale_s(),
        read.as_ref(),
    );
    let named = match &hold_said {
        Hold::Quiet | Hold::NoReason | Hold::Held { .. } => None,
        Hold::Named(one) | Hold::Escaped { line: one, .. } => Some(one),
    };
    // GUARD_EDIT_OK: feature 468 T230 - fix-up r264: the hold rule's record in `hold_logged`, `decide` under clippy's line bar
    hold_logged(&hold_said, &log);
    handover_stop(event, root.as_deref(), clone);
    // ONE block for every rule: each refused stop is a wake of the coordinator's whole context (540k-966k tokens, D9)
    let mut block: String = [
        refusal(&said),
        lane_refusal(&lane),
        hold_refusal(&hold_said),
    ]
    .into_iter()
    .flatten()
    .collect();
    // the hold's one line ends the block where another rule holds the stop; a passing stop says nothing of it (a Stop's plain
    // output is not read by the model: the prompt names a standing hold, `clone-sync-hooks`)
    if let Some(one) = named.filter(|_| !block.is_empty()) {
        let _ = writeln!(block, "{one}");
    }
    // GUARD_EDIT_OK: feature 470 T108 - the wait named once a pair of tips (printed: a passing Stop's line forces no turn)
    let wait = waits_once(&event.input, &said).map(Answer::Print);
    // GUARD_EDIT_OK: feature 477 T257 - the Stop's reading left to the process's exit, its decisions unchanged
    // THE READING IS NOT FREED (477 T257): freeing the two logs' parsed values was 113M of a 2.42G-instruction Stop (callgrind,
    // 2026-12-09), and the hook's process ends with its answer; it holds no file or lock, so leaving it to the exit loses nothing.
    std::mem::forget(read);
    (!block.is_empty())
        .then_some(Answer::StopBlock(block))
        .into_iter()
        .chain(wait)
        .collect()
}

// GUARD_EDIT_OK: feature 468 T230 - fix-up r264 (lane-220): the hold rule's record moved out of `decide`, past clippy's line bar
/// The hold rule's answer on the guard log (`log`, [`decide`]'s): an escape, a missing reason or a stale hold's block; a quiet or
/// named hold records nothing.
fn hold_logged(said: &Hold, log: &dyn Fn(&str, &str, &str)) {
    match said {
        Hold::Quiet | Hold::Named(_) => {}
        Hold::Escaped { why, .. } => log("escaped", why, HOLD_TOKEN),
        Hold::NoReason => log(
            "blocked",
            "LANE_HOLD_OK with no reason",
            "LANE_HOLD_OK-no-reason",
        ),
        Hold::Held { said, .. } => log("blocked", said, "lane-held-stale"),
    }
}

// GUARD_EDIT_OK: feature 477 T133 - the take's refusal for the clone's own commits named once, as the refused base's wait is
/// A refused base's wait line, or a take's refusal for the clone's own commits (477 T133), said once while its text is unchanged
/// (`shared::once`: the same tips say nothing again).
fn waits_once(input: &Value, said: &Said) -> Option<String> {
    let (line, common, key) = match said {
        Said::Waits(r, common) => (r.line(), common, "pool-idle-base"),
        Said::Unfiled(r, common) => (r.line(), common, "pool-idle-clone"),
        // GUARD_EDIT_OK: feature 477 T344 - the run list's done line said once while its text is unchanged
        Said::RunDone(line, common) => (format!("pool-idle: {line}"), common, "pool-idle-run"),
        _ => return None,
    };
    #[expect(clippy::cast_possible_truncation, reason = "epoch seconds")]
    let now = crate::shared::checks::now() as i64;
    let file = crate::shared::once::file(common, input);
    crate::shared::once::repeat(file.as_deref(), key, &line, now)
        .is_none()
        .then_some(line)
}

/// The verdict on one stop of the session whose clone is `clone`, the settled count `builders`.
#[cfg(test)]
pub(crate) fn judge(input: &Value, clone: Option<&Path>, builders: usize) -> Said {
    let read = clone.map(|c| lane_wake::Reading::new(common_of(c)));
    judge_in(input, clone.zip(read.as_ref()), builders)
}

// GUARD_EDIT_OK: feature 470 T143 - the full and idle rules count the runners' trees over the Stop's one reading of the logs
/// [`judge`] over the Stop's one reading of the clone's lane and pool logs (`ruled`: the clone and its reading), which the lane and
/// hold rules share after it (470 T141, T143).
pub(crate) fn judge_in(
    input: &Value,
    ruled: Option<(&Path, &lane_wake::Reading)>,
    builders: usize,
) -> Said {
    // a builder or any subagent is not the coordinator
    if !field(input, "agent_id").is_empty() {
        return Said::Quiet;
    }
    let Some((clone, read)) = ruled else {
        return Said::Quiet;
    };
    // GUARD_EDIT_OK: feature 470 T133 - POOL_IDLE_OK is no decision: the policy's pick is read first, the escape passing only where none stands
    let message = field(input, "last_assistant_message");
    let escape = reason(&ESCAPE, message);
    if escape.as_deref().is_some_and(|w| !enough(w)) {
        return Said::NoReason;
    }
    // GUARD_EDIT_OK: feature 461 T82 - SCHED_OK's ground passes over the pick it names (FR-011), the next the policy ranks said instead
    let skip = reason(&SCHED_ESCAPE, message).unwrap_or_default();
    if !skip.is_empty() && !enough(&skip) {
        return Said::NoGround;
    }
    // where nothing stands to hand out the escape passes, recorded with its reason
    let passed = |said: Said| escape.clone().map_or(said, Said::Escaped);
    // GUARD_EDIT_OK: 477 T346 - no builder tree free: nothing to hand out, quiet before the take's refusal, the memory line, the
    // count and the ranking (the old Stop read them all, the runners' trees counted over the lane's repairs, 88M of a 576M
    // no-free-tree Stop, callgrind 2026-12-10, before the walk found no tree)
    let common = common_of(clone);
    if !builder_pool::read(&common)
        .iter()
        .any(|t| t.free() && t.tree.is_dir())
    {
        return passed(Said::Quiet);
    }
    // GUARD_EDIT_OK: feature 477 T19 - a ground citing a repair with no id, while one is owed, is held naming the id: its pass
    // would else outlast the repair's wait (477 T18 ends it only where the line names the id)
    if skip.to_lowercase().contains("repair") && !handout::names_id(&skip) {
        let owed = full::owed(read);
        if !owed.is_empty() {
            return Said::Unnamed {
                owed: owed.iter().map(repairs::Repair::name).collect(),
                ids: owed.into_iter().map(|r| r.id).collect(),
                line: skip,
            };
        }
    }
    // GUARD_EDIT_OK: feature 470 T140 - the handout's own refusal of every pick (the count, the memory line, a SCHED_OK naming a refusal that stands) passes the Stop
    // GUARD_EDIT_OK: feature 477 T133 - every take refused for the clone's own commits: read first, as the take reads it first
    if let Some(r) = clone_refused::standing(&common) {
        return passed(Said::Unfiled(r, common));
    }
    let env = |n: &str| crate::shared::env::opt(n);
    let proc = PathBuf::from(env("POOL_IDLE_PROC").unwrap_or_else(|| "/proc".to_owned()));
    let memory = full::Memory::read(
        &common,
        &full::cgroup(env("POOL_IDLE_ROOT").is_some()),
        &proc,
    );
    if let Some(why) = full::before(read, builders, &skip, memory.as_ref()) {
        return Said::Refused(why);
    }
    // GUARD_EDIT_OK: feature 470 T140 - past the memory line the pick's handout is refused (a measurement's on its share held)
    // GUARD_EDIT_OK: feature 470 T157 - the handout's own decision asked of the pick (shared::handout::refusal): the line, the
    // yield to an owed repair, the count, and the refused base where the pick's handout starts at develop
    // GUARD_EDIT_OK: feature 470 T160 - asked of each ranked pick in turn: the first the handout serves is held, those above it said
    let Walk {
        verdict,
        passed: over,
        refused,
        run_done,
    } = full::walk(read, clone, builders, &skip, memory.as_ref());
    match (verdict, refused) {
        // GUARD_EDIT_OK: feature 470 T108 - a refused base holds no stop over a pick that must start at develop's base
        (_, Some(handout::Refusal::Base(r))) => passed(Said::Waits(r, common)),
        (_, Some(why)) => Said::Refused(why.said()),
        // GUARD_EDIT_OK: feature 477 T344 - a run list done holds no stop: its line said once
        (Verdict::Quiet, None) => {
            passed(run_done.map_or(Said::Quiet, |l| Said::RunDone(l, common)))
        }
        (Verdict::Unread(why), None) => passed(Said::Unread(why)),
        (Verdict::Idle(mut i), None) => {
            // GUARD_EDIT_OK: feature 477 T253 - a brief of the clone still running is the handout: read last, only over a pick it would hold
            if let Some(which) = briefing::running(input, clone, &proc) {
                return passed(Said::Briefing(which));
            }
            i.passed = over
                .into_iter()
                // GUARD_EDIT_OK: feature 470 T164 - the per-pick wording is shared::handout::Refusal::passed, make builder-next's too
                .map(|(n, r)| (n, r.passed()))
                .collect();
            // GUARD_EDIT_OK: feature 477 T19 - the repairs the lane owes a tree, not the pick's own, for the SCHED_OK line offered
            if !i.pick.repair {
                i.owed = full::owed(read)
                    .iter()
                    .filter(|r| {
                        r.key != i.pick.key || !i.pick.tasks.iter().any(|t| r.tasks.contains(t))
                    })
                    .map(repairs::Repair::name)
                    .collect();
            }
            // GUARD_EDIT_OK: feature 470 T133 - a pick no decision holds is held over a POOL_IDLE_OK, its reason recorded
            match escape {
                Some(why) => Said::Undecided(i, why),
                None => Said::Held(i),
            }
        }
    }
}

/// The block a held stop reads; none where the stop passes.
pub(crate) fn refusal(said: &Said) -> Option<String> {
    match said {
        // GUARD_EDIT_OK: feature 470 T108 - a refused base says no block
        // GUARD_EDIT_OK: feature 470 T140 - the handout's refusal of every pick says no block
        // GUARD_EDIT_OK: feature 477 T133 - every take refused for the clone's own commits says no block
        Said::Quiet
        | Said::Escaped(_)
        | Said::Unread(_)
        | Said::Waits(..)
        | Said::Unfiled(..)
        | Said::Refused(_)
        | Said::RunDone(..)
        // GUARD_EDIT_OK: feature 477 T253 - a running brief says no block
        | Said::Briefing(_) => None,
        // GUARD_EDIT_OK: feature 470 T133 - a POOL_IDLE_OK over an undecided pick: the pick named, then the held block (its reason in the log alone, message-check r2)
        Said::Undecided(i, _) => Some(format!(
            "pool-idle: {TOKEN} does not clear {} - only a recorded decision does.\n{}",
            pick(i),
            held(i)
        )),
        Said::NoReason => Some(format!(
            "pool-idle: {TOKEN} with no reason. Start a line with: {TOKEN}: <why the free tree stays free, two words or more>\n"
        )),
        Said::NoGround => Some(format!(
            "pool-idle: {SCHED} with no ground. Start a line with: {SCHED}: <the pick's name, as 461 T83> <why it cannot be worked yet, two words or more>\n"
        )),
        // GUARD_EDIT_OK: feature 477 T19 - the line again, the owed repair's id appended
        Said::Unnamed { owed, ids, line } => Some(format!(
            "pool-idle: {SCHED} cites a repair but names no id, so its pass would outlast the wait. The lane owes {}, holding no tree. Start the line again with the id:\n  {SCHED}: {line} (repair {})\n",
            owed.join("; "),
            ids.join(", ")
        )),
        Said::Held(i) => Some(held(i)),
    }
}

/// A held stop's block: the policy's pick and its one command - an open task no queue line names, by its `make builder-brief` (451
/// T313's round-3 ruling; since 461 T178 briefed directly, FR-012's builder tier), or the READY entry or repair.
fn held(i: &Idle) -> String {
    let tree = i.tree.display();
    let mut out = match i.unlisted.first() {
        None => format!("pool-idle: {tree} is free and "),
        Some(u) => {
            let more = match i.unlisted.len() - 1 {
                0 => String::new(),
                n => format!(" ({n} more: make builder-next names them)"),
            };
            // GUARD_EDIT_OK: feature 461 T82 - the unlisted work named is what the scheduling policy ranks first, of any class or form
            // GUARD_EDIT_OK: feature 461 T82 - message-check's fidelity finding: the command carries the placeholders the prose names
            // GUARD_EDIT_OK: feature 461 T178 - the unlisted pick is handed out by its brief, as a READY entry is (FR-012's builder tier)
            // GUARD_EDIT_OK: message-check a416c192fa5c3dd41 - the policy's ranking and the unchecked-files clause cut: neither changes what the reader runs
            format!("pool-idle: {tree} is free. {} has no queue line and is the scheduling policy's pick{more}. Hand it out before this turn ends:\n  {}\n", u.tasks, brief(i, &u.command))
        }
    };
    if !i.command.is_empty() {
        // GUARD_EDIT_OK: feature 461 T178 - an unlisted pick carries no entry command, so a READY entry is never said after one
        let _ = writeln!(out, "{} is READY, overlapping no task in flight - the policy's pick ({}). Hand it out before this turn ends:", i.tasks, i.why);
        // GUARD_EDIT_OK: feature 451 T481 - a fix command make builder-brief refuses is said with make queue's flag under it
        // GUARD_EDIT_OK: feature 461 T82 - in the flag's place, not above it: a fix command certain to be refused is not said
        if i.flag.is_empty() {
            let _ = writeln!(out, "  {}", brief(i, &i.command));
        }
        out.push_str(&i.flag);
    }
    // GUARD_EDIT_OK: feature 470 T133 - the routes are decisions recorded: an unlisted pick's waits= by make queue-add, or a SCHED_OK; POOL_IDLE_OK no longer one
    // GUARD_EDIT_OK: feature 470 T139 - the queue-add is the pick's own brief's words (its T=, F=, KIND=, MEASURES=, JOBS=, each
    // a queue-add field), so a measurement's MEASURES= is never dropped and queue-add takes the line as printed
    if let Some(u) = i.unlisted.first() {
        let add = u
            .command
            .replacen("make builder-brief ", "make queue-add ", 1);
        let _ = writeln!(
            out,
            "Or record what it waits on:\n  {add} WAITS=\"<T<n>, GM:<f>#<row>, lane:<batch> or alone>\""
        );
    }
    // GUARD_EDIT_OK: feature 470 T160 - the work ranked above the pick that the handout refuses, each with its refusal
    for (name, said) in &i.passed {
        let _ = writeln!(
            out,
            "{name}, ranked above it, the handout refuses ({said})."
        );
    }
    let _ = writeln!(out, "Or, if the pick cannot be worked yet, start a final-message line with: {SCHED}: <N TN> <why, two words or more> - the next the policy ranks is named in its place");
    // GUARD_EDIT_OK: feature 477 T19 - the line to copy where the handout yields to an owed repair, its id in it (477 T18's end)
    if !i.owed.is_empty() {
        let _ = writeln!(
            out,
            "If its handout yields to the lane's owed repair, this line sets it aside until that repair holds its tree:\n  {SCHED}: {} yields to the lane's owed repair {}, which holds no tree yet",
            pick(i),
            i.owed.join("; ")
        );
    }
    out
}

// GUARD_EDIT_OK: feature 470 T160 - a pick below work the handout refuses is briefed with its SCHED_OK, so the brief's departure
// test (policy::departs, which ranks the refused work first) does not refuse it
// GUARD_EDIT_OK: feature 470 T164 - the per-pick wording and the SCHED_OK's form moved to shared::handout, make builder-next's too
/// The pick's `make builder-brief` command, its `SCHED_OK` naming the work ranked above it that the handout refuses where there is
/// any (470 T160): the brief's departure test ranks that work first and would refuse the pick without it.
fn brief(i: &Idle, command: &str) -> String {
    let names: Vec<&str> = i.passed.iter().map(|(n, _)| n.as_str()).collect();
    handout::sched_ok(command, &names)
}

// GUARD_EDIT_OK: feature 468 T216 - a second lane-wait's refusal, its own module
mod again;
/// The pick a held stop names: the first unlisted task, else the READY entry or repair.
fn pick(i: &Idle) -> &str {
    i.unlisted.first().map_or(&i.tasks, |u| &u.tasks)
}

// GUARD_EDIT_OK: feature 470 T33 - the transcript's reading of a background lane-wait, its own module
mod launched;
// GUARD_EDIT_OK: feature 477 T253 - a running make builder-brief is the pick's handout, its own module
mod briefing;
// GUARD_EDIT_OK: feature 477 T216 - adding an operation, a second tier-cycle of a batch refused
mod twice;
// GUARD_EDIT_OK: feature 477 T295 - adding an operation, a second spec-cycle on a feature refused
mod amending;

// GUARD_EDIT_OK: feature 470 T140 - the handout's refusal of every pick read as the handout reads it, its own module
mod full;

// GUARD_EDIT_OK: feature 470 T59 - the handover rule, its own module
mod handover;
use handover::note_stop;

#[cfg(test)]
mod tests;
