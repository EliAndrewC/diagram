// The knobs of the three branches (`staging`, `develop`, `main`), one record read in one place. Each knob is an axis of
// `docs/settings/switches.json`, `{"state", "why", "who", "utc"}` as the research switch's is, set by
// `make tiers SET=<knob>=<value> REASON="<why>"` and read here from the coordinator's tree's file ([`clone_of`]). It is never
// read from a tree's own checkout, since a builder's tree stands at an older commit, and never from the environment, since a
// variable on one `make` line reaches one process: the hand-in would move to another base while the Stop rule, `make lane-wait`
// and the handout kept the old one. It is in the guard's library because the Stop rule reads it and the guard reaches no gate
// crate; it spawns no git, since the Stop hook would pay for that every turn.
//
// A missing file or entry reads the knob's default. A file missing from a tree of this project is no unset record, since that
// tree tracks it: a layout may have moved it past the build reading it (`l7r_base::settings`), so it is refused. A file or an
// entry that does not parse, and a value the knob does not take, are refused with the knob's values, and each caller says what it
// does with a refusal: the hand-in stops, while the handout and the Stop rule keep their stricter reading.
//
// The list of the knobs is a settings file beside the record ([`knobs`]). A new knob is a row of that file, and its name stands where
// it is read, as the text handed to [`value`], [`whole`] or [`seconds`]: a constant here would compile every crate built on this one.
//
// Two values are refused together: `start-base` `develop` with `hand-in-base` `origin` ([`set`]). Knobs have audit entries under
// `docs/process/audits/`.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{json, Map, Value};

use crate::switches::FILE;
use l7r_base::builder_pool::Base;

pub mod knobs;
pub use knobs::{Knob, Knobs, Takes};

// Where a hand-in applies the work: `l7r_base::builder_pool::Base`.
pub const HAND_IN_BASE: &str = "hand-in-base";
// Where a builder's tree starts: [`Start`].
pub const START_BASE: &str = "start-base";
// The correctness tier's checks.
pub const CHECK_TIER_CHECKS: &str = "check-tier-checks";
// The seconds the correctness tier waits before a snapshot.
pub const CHECK_TIER_WAIT_S: &str = "check-tier-wait-s";
// The landing tier's checks.
pub const LAND_TIER_CHECKS: &str = "land-tier-checks";
// The seconds the lane waits before a batch forms.
pub const LAND_TIER_WAIT_S: &str = "land-tier-wait-s";
// Where a task's review is asked: [`ReviewTier`].
//
// PROCESS: BUILDER_PRE_REVIEW.set_to_builder
pub const REVIEW_TIER: &str = "review-tier";

// The builders at once: the count the queue, the pool-idle guard and the cache sweep read, and with [`TREE_SPARE`] beside it the
// pool's cap.
pub const BUILDER_COUNT: &str = "builders";

// The trees the pool holds past the builder count: its cap is [`BUILDER_COUNT`] plus this, read by [`tree_spare_at`].
pub const TREE_SPARE: &str = "tree-spare";
// GUARD_EDIT_OK: feature 511 T23 - adding an operation, the light builders' count on the record
// The light builders at once, the documents' and measurements' (497 T07, 511 T23): counted beside [`BUILDER_COUNT`], never in it.
pub const BUILDERS_LIGHT: &str = "builders-light";

// Whether the session keeps a builder warm across tasks or dispatches a fresh one a task: [`Reuse`].
pub const BUILDER_REUSE: &str = "builder-reuse";

// Who dispatches a batch's owed tier review or fix-up check, and its fix-up and repair builders: [`runner_dispatches`].
pub const LANE_DISPATCH: &str = "lane-dispatch";

// Whether the build-slot waits only report, stepping no builder down and holding none up: [`slot_wait_report_only`].
pub const SLOT_WAIT_REPORT_ONLY: &str = "slot-wait-report-only";

// Whether the host's io full only reports, stepping no builder down and holding none up: [`host_io_report_only`].
pub const HOST_IO_REPORT_ONLY: &str = "host-io-report-only";

// GUARD_EDIT_OK: feature 501 T67 - adding an operation, the size of the sampler's step up on the record
// The most builders one step up of the sampler adds, 0 for all the way: [`step_up_builders`].
pub const STEP_UP_BUILDERS: &str = "step-up-builders";

// Where a hand-in's commit is kept, under a done ref a task or on its handout's task branch: [`hand_in_branch`].
pub const HAND_IN_REF: &str = "hand-in-ref";

// How many levels of a listed task's follow-ups join a run list under `make pool-run FOLLOW=1`, for a task with no kind of
// change. A tagged task takes its kind's depth, and a task's own `:<n>` in the list stands over either. Two is unmeasured, a
// GUESS.
//
// PROCESS: BUILDER_SCHEDULING_POLICY.follow_by_kind
pub const RUN_FOLLOW_DEPTH: &str = "run-follow-depth";
// How many follow-ups of the tasks with no kind of change may join a run list before the next is held; a tagged task's follow-ups
// count against its kind's cap. Ten is unmeasured, a GUESS.
//
// PROCESS: BUILDER_SCHEDULING_POLICY.follow_by_kind
pub const RUN_FOLLOW_CAP: &str = "run-follow-cap";

// Who dispatches the run list's next task (`make pool-run`) as a pool tree frees: [`run_dispatches`].
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
pub const RUN_DISPATCH: &str = "run-dispatch";

// The seconds within which a dead lane or tier runner is started again by its supervisor. Five minutes is unmeasured, a GUESS;
// the supervisor's own wait, `LANE_DEAD_GRACE_S` (30 s) plus the start's `START_WAIT_S` (5 s), stays under it.
//
// PROCESS: GUESS
pub const RESTART_S: &str = "restart-s";
// How many restarts of one runner within [`RESTART_WINDOW_S`] its supervisor makes before it gives up and wakes the session once,
// since a runner that dies on every start would otherwise restart forever. Three is unmeasured, a GUESS.
//
// PROCESS: GUESS
pub const RESTART_MAX: &str = "restart-max";
// The window [`RESTART_MAX`] counts restarts in. An hour is unmeasured, a GUESS.
//
// PROCESS: GUESS
pub const RESTART_WINDOW_S: &str = "restart-window-s";

// Whether the process checks build, test and run the map code, `rust/mode_a` and `rust/phases`, which can be switched off while
// only process work runs: [`crate::map_work`].
pub const MAP_WORK: &str = "map-work";

// Whether the landing tier validates: forms batches, runs gate attempts, dispatches fix-ups, tier reviews and repairs
// ([`crate::validation`]).
pub const VALIDATION: &str = "validation";

// Whether the lane's runner restarts the coordinating session onto a Claude Code update at a quiet moment: [`crate::respawn`].
// PROCESS: `COORDINATOR_KEPT_AWAKE.restart_on_update`
pub const SESSION_RESTART: &str = "session-restart";

// The bytes of files one call of a pool builder may read, all its reads together: [`read_bar`].
pub const BUILDER_READ_BAR: &str = "builder-read-bar";

// The account the lane's runner starts a builder on: [`builder_account`].
pub const BUILDER_ACCOUNT: &str = "builder-account";

// How many archive searches hold the embedder's model at once, machine-wide ([`embed_places_at`]). One, since each holds over a
// gigabyte of memory.
pub const EMBED_PLACES: &str = "embed-places";
// How many of the record's heavy commands run at once, machine-wide ([`record_places_at`]). Three is unmeasured, a GUESS.
//
// PROCESS: GUESS
pub const RECORD_PLACES: &str = "record-places";
// How many research queues run at once, each in a pages tree of its own ([`research_trees`]). Three is unmeasured, a GUESS.
//
// PROCESS: GUESS
pub const RESEARCH_TREES: &str = "research-trees";
// The account a builder runs on where the record names none: the logged-in one.
pub const INHERIT: &str = "inherit";
// The memory a builder's start asks free under the container's limit, MiB ([`start_room`]).
pub const START_ROOM_MIB: &str = "start-room-mib";
// The percent of the last minute stalled on memory past which no builder is started ([`start_room`]).
pub const START_STALL_PCT: &str = "start-stall-pct";
// PROCESS: GUESS
// The room a builder's start asks under the container's own limit, MiB. A start was seen to grow by up to 0.9 GiB, and past 7.25
// GiB of 10 in use the disk stood stalled a fifth of the time, the programs' own code being read back in. The default of
// the setting [`START_ROOM_MIB`].
pub const START_ROOM_MIB_UNREAD: u64 = 2560;
// PROCESS: GUESS
// The share of the last minute, in percent, for which every task of the container stood waiting on memory, past which no builder
// is started. At 26% with 8.5 GB in use the machine did almost no work. The default of the setting [`START_STALL_PCT`].
pub const START_STALL_PCT_UNREAD: u32 = 10;

// The seconds a foreground Bash call of the coordinating session holds its turn before Claude Code moves it to the background:
// [`foreground_s`].
pub const COORDINATOR_FOREGROUND_S: &str = "coordinator-foreground-s";
// The cap where the record names none, or does not read: the GM's "like, five seconds probably" (2026-12-21), a GUESS to tune by
// guess and check.
//
// PROCESS: GUESS
pub const FOREGROUND_S: u64 = 5;

// The seconds a foreground Bash call of the coordinating session may hold its turn ([`COORDINATOR_FOREGROUND_S`]) in the clone whose
// git common directory is `common`, None for no cap (0); a record that does not read is the default.
#[must_use]
pub fn foreground_s(common: &Path) -> Option<u64> {
    let set = value(&clone_of(common), COORDINATOR_FOREGROUND_S);
    let s = set
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(FOREGROUND_S);
    Some(s).filter(|s| *s > 0)
}

// The bytes of files one call of a pool builder may read ([`BUILDER_READ_BAR`]) in the clone whose git common directory is
// `common`, None for no bar (0); a record that does not read is the default.
#[must_use]
pub fn read_bar(common: &Path) -> Option<u64> {
    let state = value(&clone_of(common), BUILDER_READ_BAR).unwrap_or_else(|_| "8000".to_owned());
    state.parse::<u64>().ok().filter(|n| *n > 0)
}

// The account the lane's runner starts a builder on ([`BUILDER_ACCOUNT`]) in the clone whose git common directory is `common`; a
// record that does not read is [`INHERIT`], the default.
#[must_use]
pub fn builder_account(common: &Path) -> String {
    value(&clone_of(common), BUILDER_ACCOUNT).unwrap_or_else(|_| INHERIT.to_owned())
}

// The archive searches at once ([`EMBED_PLACES`]) in the repository holding `at`; its default where `at` is in no git tree or the
// record does not read.
#[must_use]
pub fn embed_places_at(at: &Path) -> usize {
    common_of(at).map_or(1, |common| count(&common, EMBED_PLACES, 1))
}

// The record's heavy commands at once ([`RECORD_PLACES`]) in the repository holding `at`; its default as [`embed_places_at`]'s.
#[must_use]
pub fn record_places_at(at: &Path) -> usize {
    common_of(at).map_or(3, |common| count(&common, RECORD_PLACES, 3))
}

// The research queues at once ([`RESEARCH_TREES`]) in the clone whose git common directory is `common`; its default where the record
// does not read.
#[must_use]
pub fn research_trees(common: &Path) -> usize {
    count(common, RESEARCH_TREES, 3)
}

// The memory a builder's start asks in the clone of `common` (`l7r_gate_memory::mem_limit::start_room`): the MiB free under the
// container's limit, and the percent of the last minute stalled past which none starts. Where the record does not read, they are
// [`START_ROOM_MIB_UNREAD`] and [`START_STALL_PCT_UNREAD`].
#[must_use]
pub fn start_room(common: &Path) -> (u64, u32) {
    let read = |name: &str| value(&clone_of(common), name).ok();
    (
        read(START_ROOM_MIB)
            .and_then(|v| v.parse().ok())
            .unwrap_or(START_ROOM_MIB_UNREAD),
        read(START_STALL_PCT)
            .and_then(|v| v.parse().ok())
            .unwrap_or(START_STALL_PCT_UNREAD),
    )
}

// The count the knob `name` records, `unread` where the record does not read.
fn count(common: &Path, name: &str, unread: usize) -> usize {
    let state = value(&clone_of(common), name).ok();
    state.and_then(|v| v.parse().ok()).unwrap_or(unread)
}

// Whether a hand-in's commit is kept on its handout's task branch ([`HAND_IN_REF`] `branch`) in the clone whose git common
// directory is `common`; a record that does not read is the done refs, the default.
#[must_use]
pub fn hand_in_branch(common: &Path) -> bool {
    value(&clone_of(common), HAND_IN_REF).is_ok_and(|v| v == "branch")
}

// Whether the lane's runner itself dispatches a batch's tier-cycle agent, and its fix-up and repair builders ([`LANE_DISPATCH`]
// `runner`); a record that does not read is the session's dispatch, the default.
#[must_use]
pub fn runner_dispatches(common: &Path) -> bool {
    value(&clone_of(common), LANE_DISPATCH).is_ok_and(|v| v == "runner")
}

// Whether the lane's runner briefs and starts the run list's next task itself ([`RUN_DISPATCH`] `runner`); a record that does not
// read is the session's dispatch, the default.
#[must_use]
pub fn run_dispatches(common: &Path) -> bool {
    value(&clone_of(common), RUN_DISPATCH).is_ok_and(|v| v == "runner")
}

// Whether the lane's runner restarts the coordinating session onto an update ([`SESSION_RESTART`] `on`); a record that does not
// read is off, the default.
#[must_use]
pub fn session_restarts(common: &Path) -> bool {
    value(&clone_of(common), SESSION_RESTART).is_ok_and(|v| v == "on")
}

// Whether a batch's attempt after its fix-up re-runs only what the fix-up's commit reaches ([`LAND_TIER_CHECKS`]
// `fixup-partial`); a record that does not read is the whole gate, the default.
#[must_use]
pub fn fixup_partial(common: &Path) -> bool {
    value(&clone_of(common), LAND_TIER_CHECKS).is_ok_and(|v| v == "fixup-partial")
}

// The knob `name` of the tree `clone`'s list, else the refusal listing every knob.
//
// # Errors
// [`Knobs::of`]'s and [`Knobs::knob`]'s.
pub fn knob(clone: &Path, name: &str) -> Result<Knob, String> {
    Knobs::of(clone)?.knob(name)
}

// The tree whose `docs/settings/switches.json` is the record that every tree of the repository whose git common directory is
// `common` reads: the layout resolver's switch home. It is the coordinator's tree as the registry names it, and the common
// directory's parent only where it names none.
#[must_use]
pub fn clone_of(common: &Path) -> PathBuf {
    l7r_base::layout::Layout::from_common(common).switch_home()
}

thread_local! {
    // The record's last text and its entries ([`l7r_base::kept_text`]).
    static RECORD: knobs::Last = const { RefCell::new(None) };
}

// The record's file parsed: an empty object where there is none, but refused where `clone` is a tree of this project, which
// tracks the record ([`l7r_base::settings::missing`]): a record that was moved would otherwise be read as one never set.
fn record(clone: &Path) -> Result<Arc<Map<String, Value>>, String> {
    if let Some(why) = l7r_base::settings::missing(clone, FILE) {
        return Err(why);
    }
    let path = clone.join(FILE);
    let Ok(body) = std::fs::read_to_string(&path) else {
        return Ok(Arc::default());
    };
    let entries = RECORD.with(|last| l7r_base::kept_text::kept(last, body, knobs::rows));
    entries.ok_or_else(|| {
        format!(
            "{} is MALFORMED (no JSON object): mend it, or set a switch again (make switches)",
            path.display()
        )
    })
}

// How a knob is set, the fix every refusal of a value ends on.
fn setting(name: &str) -> String {
    format!("make tiers SET={name}=<value> REASON=\"<why>\"")
}

// The knob `name`'s value in the clone `clone`'s record: its entry's `state`, the default where the file or the entry is
// missing.
//
// # Errors
// A name that is no knob; a file or an entry that does not parse; a value the knob does not take - each with the values.
pub fn value(clone: &Path, name: &str) -> Result<String, String> {
    let knob = knob(clone, name)?;
    let all = record(clone)?;
    let Some(entry) = all.get(name) else {
        return Ok(knob.default);
    };
    let file = clone.join(FILE);
    let Some(state) = entry["state"].as_str() else {
        return Err(format!(
            "the {name} entry of {} is MALFORMED (no state): {name} takes {} - {}",
            file.display(),
            knob.values(),
            setting(name)
        ));
    };
    match knob.takes(state) {
        Ok(()) => Ok(state.to_owned()),
        Err(why) => Err(format!("{why} ({}) - {}", file.display(), setting(name))),
    }
}

// The hand-in's base, for every tree of the clone whose git common directory is `common`: the one reading that the hand-in, its
// runner start, the handout, `make lane-wait` and the Stop rule share.
//
// # Errors
// [`value`]'s.
pub fn hand_in_base(common: &Path) -> Result<Base, String> {
    let state = value(&clone_of(common), HAND_IN_BASE)?;
    l7r_base::builder_pool::hand_in_base(Some(&state))
}

// Where a builder's tree starts ([`START_BASE`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    // `origin`: the clone's HEAD, which the handout holds equal to `origin/main`.
    Origin,
    // `develop`: `develop`'s tip, with main taken into the tree's own base.
    Develop,
}

// The builder's start base, read as [`hand_in_base`] is.
//
// # Errors
// [`value`]'s.
pub fn start_base(common: &Path) -> Result<Start, String> {
    let state = value(&clone_of(common), START_BASE)?;
    Ok(if state == "develop" {
        Start::Develop
    } else {
        Start::Origin
    })
}

// Where a task's review is asked ([`REVIEW_TIER`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewTier {
    // `builder`: each builder writes its plan section, runs `make decide` and has its plan review CLEAR before it hands in.
    Builder,
    // `staged-to-develop`: nothing of the review is a builder's; the correctness tier asks it of each snapshot before it moves
    // `develop` (`rust/gate/crates/lane_tier/src/snapshot/review.rs`).
    StagedToDevelop,
    // `develop-to-main`, the default: nothing of the review is a builder's; it is batched at the landing tier's run.
    DevelopToMain,
}

impl ReviewTier {
    // Is the review the builder's own: a plan section, `make decide` and the plan review owed of each task.
    #[must_use]
    pub fn at_builder(self) -> bool {
        self == Self::Builder
    }

    // The knob's word for the tier.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Builder => "builder",
            Self::StagedToDevelop => "staged-to-develop",
            Self::DevelopToMain => "develop-to-main",
        }
    }
}

// The review tier, read as [`hand_in_base`] is.
//
// # Errors
// [`value`]'s.
pub fn review_tier(common: &Path) -> Result<ReviewTier, String> {
    Ok(match value(&clone_of(common), REVIEW_TIER)?.as_str() {
        "builder" => ReviewTier::Builder,
        "staged-to-develop" => ReviewTier::StagedToDevelop,
        _ => ReviewTier::DevelopToMain,
    })
}

// The git common directory of the tree holding `path`, found from the files alone by the layout resolver's
// [`common_dir`](l7r_base::layout::common_dir), so that a reader on a gate's or a hook's path spawns no git.
#[must_use]
pub fn common_of(path: &Path) -> Option<PathBuf> {
    l7r_base::layout::common_dir(path)
}

// The review tier of the tree holding `path`, as every command and guard that asks it reads it. No git directory reads the
// default, as a missing entry does; a record that does not read is [`ReviewTier::Builder`], the stricter reading, in which each
// builder is asked its review.
#[must_use]
pub fn review_tier_at(path: &Path) -> ReviewTier {
    match common_of(path) {
        Some(common) => review_tier(&common).unwrap_or(ReviewTier::Builder),
        None => ReviewTier::DevelopToMain,
    }
}

// A builder kept warm or fresh ([`BUILDER_REUSE`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reuse {
    // `fresh`, the default: a builder ends at its report, the next task a new agent.
    Fresh,
    // `warm`: the session may send the next task's brief to a builder that has reported, by `SendMessage`.
    Warm,
}

impl Reuse {
    // The knob's word for it, as the brief's line of the pool's log records it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Fresh => "fresh",
            Self::Warm => "warm",
        }
    }
}

// The builder reuse, read as [`hand_in_base`] is.
//
// # Errors
// [`value`]'s.
pub fn builder_reuse(common: &Path) -> Result<Reuse, String> {
    Ok(match value(&clone_of(common), BUILDER_REUSE)?.as_str() {
        "warm" => Reuse::Warm,
        _ => Reuse::Fresh,
    })
}

// The builder reuse of the clone holding `path`, any tree of it: no git directory, or a record that does not read, is
// [`Reuse::Fresh`], so that no failed reading keeps a builder warm.
#[must_use]
pub fn builder_reuse_at(path: &Path) -> Reuse {
    common_of(path)
        .and_then(|common| builder_reuse(&common).ok())
        .unwrap_or(Reuse::Fresh)
}

// Whether the build-slot waits are only reported ([`SLOT_WAIT_REPORT_ONLY`] `on`) in the clone whose git common directory is
// `common`; a record that does not read is `off`, the default.
#[must_use]
pub fn slot_wait_report_only(common: &Path) -> bool {
    value(&clone_of(common), SLOT_WAIT_REPORT_ONLY).is_ok_and(|v| v == "on")
}

// Whether the host's io is only reported ([`HOST_IO_REPORT_ONLY`] `on`) in the clone whose git common directory is `common`; a
// record that does not read is `off`, the default.
#[must_use]
pub fn host_io_report_only(common: &Path) -> bool {
    value(&clone_of(common), HOST_IO_REPORT_ONLY).is_ok_and(|v| v == "on")
}

// The most builders one step up adds ([`STEP_UP_BUILDERS`]) in the clone whose git common directory is `common`; a record that does
// not read is 0, the default: all the way.
#[must_use]
pub fn step_up_builders(common: &Path) -> usize {
    count(common, STEP_UP_BUILDERS, 0)
}

// A seconds knob's value; a value that is no whole number reads 0.
//
// # Errors
// [`value`]'s.
pub fn seconds(common: &Path, name: &str) -> Result<u64, String> {
    let state = value(&clone_of(common), name)?;
    Ok(state.parse().unwrap_or_default())
}

// A whole-number knob's value ([`RUN_FOLLOW_DEPTH`], [`RUN_FOLLOW_CAP`]), read as [`seconds`] reads.
//
// # Errors
// [`value`]'s.
pub fn whole(common: &Path, name: &str) -> Result<u64, String> {
    seconds(common, name)
}

// The builder count (`make builders-set N= REASON=`) recorded in the clone holding `at`, any tree of it: its value, the knob's
// default where the record has none. None where `at` is in no git tree or the record does not read, and each reader then keeps
// its own default (`builder_auto::BUILDERS`, `builder_pool::CAP`). Spawns no git, as [`common_of`] does not.
// PROCESS: MEASURED_MAX_BUILDERS.count_recorded
#[must_use]
pub fn builders_at(at: &Path) -> Option<usize> {
    let common = common_of(at)?;
    value(&clone_of(&common), BUILDER_COUNT).ok()?.parse().ok()
}

// The light builders at once ([`BUILDERS_LIGHT`]) in the clone whose git common directory is `common`; its default,
// `builder_pool::LIGHT`, where the record does not read. The sampler's stepped count does not lower it: a light builder compiles
// nothing, which is what the sampler steps the Rust count for.
// PROCESS: MEASURED_MAX_BUILDERS.light_counted_apart
#[must_use]
pub fn lights(common: &Path) -> usize {
    count(common, BUILDERS_LIGHT, l7r_base::builder_pool::LIGHT)
}

// [`lights`] in the clone holding `at`, any tree of it; the default where `at` is in no git tree.
#[must_use]
pub fn lights_at(at: &Path) -> usize {
    common_of(at).map_or(l7r_base::builder_pool::LIGHT, |common| lights(&common))
}

// The pool's spare trees ([`TREE_SPARE`]) recorded in the clone holding `at`, read as [`builders_at`] reads its count: None where
// `at` is in no git tree or the record does not read, the caller keeping `builder_pool::SPARE`.
#[must_use]
pub fn tree_spare_at(at: &Path) -> Option<usize> {
    let common = common_of(at)?;
    value(&clone_of(&common), TREE_SPARE).ok()?.parse().ok()
}

// The make targets of a checks knob ([`CHECK_TIER_CHECKS`]), in order.
//
// # Errors
// [`value`]'s.
pub fn targets(common: &Path, name: &str) -> Result<Vec<String>, String> {
    let state = value(&clone_of(common), name)?;
    Ok(state.split(' ').map(str::to_owned).collect())
}

// The refusal of a `HAND_IN_BASE` given in the environment, naming the command that sets the knob; `var` is the variable's value.
// A value on one command line reaches one process, and every other reader would keep the recorded base.
#[must_use]
pub fn env_refusal(var: Option<&str>) -> Option<String> {
    let given = var.filter(|v| !v.is_empty())?;
    Some(format!("HAND_IN_BASE={given} is no longer read from the environment (461 T130): the hand-in base is one recorded setting every tree of the clone reads - make tiers SET={HAND_IN_BASE}={given} REASON=\"<why>\" in the clone, then this again without HAND_IN_BASE="))
}

// What a set changed: the knob, the value it had and the value it has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub knob: String,
    pub from: String,
    pub to: String,
}

// Who sets a knob, why and when.
#[derive(Debug, Clone, Copy)]
pub struct By<'a> {
    pub why: &'a str,
    pub who: &'a str,
    pub utc: &'a str,
}

// The one pair of values refused together, `start-base` `develop` with `hand-in-base` `origin`, whichever of the two is set
// second (the default `hand-in-base` is `origin`, so `develop` is set after `staged`). A tree started at `develop` rests on work
// that `develop` holds and `origin/main` may lack, so its hand-in goes onto `staging`; with the hand-in on `origin/main`, every
// other tree's work would skip the tiers. Returns why `name` = `to` is refused beside the other knob, none where it is not.
fn clash(clone: &Path, name: &str, to: &str) -> Option<String> {
    let other = match (name, to) {
        (START_BASE, "develop") => HAND_IN_BASE,
        (HAND_IN_BASE, "origin") => START_BASE,
        _ => return None,
    };
    let stands = value(clone, other).ok()?;
    let refused = match other {
        HAND_IN_BASE => stands == "origin",
        _ => stands == "develop",
    };
    refused.then(|| format!("{START_BASE} develop with {HAND_IN_BASE} origin makes no sense, and {other} is {stands}: a tree started at develop's tip rests on work develop holds and origin/main may lack, so its hand-in must go onto staging, while the hand-in base origin lands every other hand-in on origin/main past the tiers - set {HAND_IN_BASE}=staged before {START_BASE}=develop, and {START_BASE}=origin before {HAND_IN_BASE}=origin"))
}

// `name` set to `to` in the clone's record, with its reason, who and when; every other entry of the file kept as it is.
//
// # Errors
// No reason; a name that is no knob; a value it does not take; the value it already has; a file that does not parse or cannot
// be written.
pub fn set(clone: &Path, name: &str, to: &str, by: By) -> Result<Change, String> {
    if by.why.trim().is_empty() {
        return Err("a reason is required (REASON=...) - a reason someone will READ is a decision you have to defend".to_owned());
    }
    let knob = knob(clone, name)?;
    knob.takes(to)?;
    if let Some(why) = clash(clone, name, to) {
        return Err(why);
    }
    let mut all = Arc::unwrap_or_clone(record(clone)?);
    let from = match all.get(name).and_then(|e| e["state"].as_str()) {
        Some(state) => state.to_owned(),
        None => knob.default,
    };
    if from == to {
        return Err(format!("{name} is {to} already: nothing written"));
    }
    all.insert(
        name.to_owned(),
        json!({"state": to, "why": by.why.trim(), "who": by.who, "utc": by.utc}),
    );
    let path = clone.join(FILE);
    let body = format!("{:#}\n", Value::Object(all));
    match std::fs::create_dir_all(clone.join("docs/settings"))
        .and_then(|()| std::fs::write(&path, body))
    {
        Ok(()) => Ok(Change {
            knob: knob.name,
            from,
            to: to.to_owned(),
        }),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

// The knob `name`'s entry in the clone `clone`'s record, where one was set: its `state`, `why`, `who` and `utc`, for a line that
// names a setting's reason and age. None where the record does not read or holds no entry.
#[must_use]
pub fn entry(clone: &Path, name: &str) -> Option<Value> {
    record(clone).ok()?.get(name).cloned()
}

// One knob's line of [`describe`]: its value, its reason where it was set, what it takes and what it sets.
fn described(clone: &Path, all: &Map<String, Value>, knobs: &Knobs, name: &str) -> String {
    let state = match value(clone, name) {
        Ok(state) => state,
        Err(why) => format!("UNREADABLE - {why}"),
    };
    let since = match all.get(name) {
        Some(e) => format!(
            "since {} by {}: {}",
            e["utc"].as_str().unwrap_or("?"),
            e["who"].as_str().unwrap_or("?"),
            e["why"].as_str().unwrap_or("?")
        ),
        None => "(default)".to_owned(),
    };
    let what = match knobs.knob(name) {
        Ok(k) if k.sets.is_empty() => format!("takes {}", k.values()),
        Ok(k) => format!("takes {}; sets {}", k.values(), k.sets),
        Err(_) => format!("mend its row of {}", knobs::LIST),
    };
    format!("  {name:<18} {state:<22} {since}\n  {:<18} {what}", "")
}

// The knobs of the clone's record as `make tiers` and `make switches` show them.
#[must_use]
pub fn describe(clone: &Path) -> String {
    let all = record(clone).unwrap_or_default();
    let mut out = vec![
        "tiers (the coordinator's tree's docs/settings/switches.json; make tiers SET=<knob>=<value> REASON=\"<why>\"):"
            .to_owned(),
    ];
    match Knobs::of(clone) {
        Ok(knobs) => out.extend(knobs.names().map(|n| described(clone, &all, &knobs, n))),
        Err(why) => out.push(format!("  UNREADABLE - {why}")),
    }
    out.join("\n")
}

#[cfg(test)]
mod tests;
