// The tiers' knobs past the few a guard below this crate reads: each one's name and reading, the set, and the list `make tiers`
// shows. The reading itself, of any knob, is [`l7r_lane_facts::knobs`]: the coordinator's tree's record, never a tree's own checkout
// and never the environment.
//
// A new knob is a row of `docs/settings/knobs.json`, and its name stands where it is read, as the text handed to
// [`l7r_lane_facts::knobs::value`], [`whole`] or [`seconds`]: a constant here would compile every crate built on this one.
//
// Two values are refused together: `start-base` `develop` with `hand-in-base` `origin` ([`set`]). Knobs have audit entries under
// `docs/process/audits/`.

use std::path::Path;
use std::sync::Arc;

use serde_json::{json, Map, Value};

use l7r_lane_facts::knobs::list;
use l7r_lane_facts::knobs::{
    clone_of, common_of, count, knob, record, value, Knob, Knobs, HAND_IN_BASE,
};
use l7r_lane_facts::switches::FILE;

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

// The builders at once: the count the queue, the pool-idle guard and the cache sweep read, and with [`TREE_SPARE`] beside it the
// pool's cap.
pub const BUILDER_COUNT: &str = "builders";

// The trees the pool holds past the builder count: its cap is [`BUILDER_COUNT`] plus this, read by [`tree_spare_at`].
pub const TREE_SPARE: &str = "tree-spare";
// GUARD_EDIT_OK: feature 511 T23 - adding an operation, the light builders' count on the record
// The light builders at once, the documents' and measurements' (497 T07, 511 T23): counted beside [`BUILDER_COUNT`], never in it.
pub const BUILDERS_LIGHT: &str = "builders-light";

// Who dispatches a batch's owed tier review or fix-up check, and its fix-up and repair builders: [`runner_dispatches`].
pub const LANE_DISPATCH: &str = "lane-dispatch";

// Whether the build-slot waits only report, stepping no builder down and holding none up: [`slot_wait_report_only`].
pub const SLOT_WAIT_REPORT_ONLY: &str = "slot-wait-report-only";

// Whether the host's io full only reports, stepping no builder down and holding none up: [`host_io_report_only`].
pub const HOST_IO_REPORT_ONLY: &str = "host-io-report-only";

// GUARD_EDIT_OK: feature 501 T67 - adding an operation, the size of the sampler's step up on the record
// The most builders one step up of the sampler adds, 0 for all the way: [`step_up_builders`].
//
// PROCESS: MEASURED_MAX_BUILDERS.stepped_by_sampler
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
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.restarted_with_work_waiting
pub const RESTART_S: &str = "restart-s";
// How many restarts of one runner within [`RESTART_WINDOW_S`] its supervisor makes before it gives up and wakes the session once,
// since a runner that dies on every start would otherwise restart forever. Three is unmeasured, a GUESS.
//
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.restarts_capped
pub const RESTART_MAX: &str = "restart-max";
// The window [`RESTART_MAX`] counts restarts in. An hour is unmeasured, a GUESS.
//
// PROCESS: DEAD_RUNNER_RESTARTS_ITSELF.restarts_capped
pub const RESTART_WINDOW_S: &str = "restart-window-s";

// Whether the process checks build, test and run the map code, `rust/mode_a` and `rust/phases`, which can be switched off while
// only process work runs: [`crate::map_work`].
//
// PROCESS: MAP_CHECKS_WAIT_ON_SWITCH.map_crates_left_out
pub const MAP_WORK: &str = "map-work";

// Whether the landing tier validates: forms batches, runs gate attempts, dispatches fix-ups, tier reviews and repairs
// ([`crate::validation`]).
//
// PROCESS: VALIDATION_STOPS_APART.landing_tier_stopped
pub const VALIDATION: &str = "validation";

// Whether the lane's runner restarts the coordinating session onto a Claude Code update at a quiet moment: [`crate::respawn`].
// PROCESS: `COORDINATOR_KEPT_AWAKE.restart_on_update`
pub const SESSION_RESTART: &str = "session-restart";

// PROCESS: BUILDER_CONTEXT_CAP.call_reads_barred
// The bytes of files one call of a pool builder may read, all its reads together: [`read_bar`].
pub const BUILDER_READ_BAR: &str = "builder-read-bar";

// PROCESS: `BUILDER_ACCOUNT_BY_KNOB.account_by_knob`
// The account the lane's runner starts a builder on: [`builder_account`].
pub const BUILDER_ACCOUNT: &str = "builder-account";

// How many of the record's heavy commands run at once, machine-wide ([`record_places_at`]). Three is unmeasured, a GUESS.
//
// PROCESS: MEMORY_BOUGHT_WITH_TIME.record_takes_turns
pub const RECORD_PLACES: &str = "record-places";
// How many research queues run at once, each in a pages tree of its own ([`research_trees`]). Three is unmeasured, a GUESS.
//
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
pub const RESEARCH_TREES: &str = "research-trees";
// The account a builder runs on where the record names none: the logged-in one.
pub const INHERIT: &str = "inherit";
// The memory a builder's start asks free under the container's limit, MiB ([`start_room`]).
pub const START_ROOM_MIB: &str = "start-room-mib";
// The percent of the last minute stalled on memory past which no builder is started ([`start_room`]).
pub const START_STALL_PCT: &str = "start-stall-pct";
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
// The room a builder's start asks under the container's own limit, MiB. A start was seen to grow by up to 0.9 GiB, and past 7.25
// GiB of 10 in use the disk stood stalled a fifth of the time, the programs' own code being read back in. The default of
// the setting [`START_ROOM_MIB`].
pub const START_ROOM_MIB_UNREAD: u64 = 2560;
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
// The share of the last minute, in percent, for which every task of the container stood waiting on memory, past which no builder
// is started. At 26% with 8.5 GB in use the machine did almost no work. The default of the setting [`START_STALL_PCT`].
pub const START_STALL_PCT_UNREAD: u32 = 10;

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

// Where a builder's tree starts ([`START_BASE`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    // `origin`: the clone's HEAD, which the handout holds equal to `origin/main`.
    Origin,
    // `develop`: `develop`'s tip, and nothing asked of main.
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
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.read_from_the_record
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

// PROCESS: WORK_COMPARED_WITH_DEVELOP.starts_at_develop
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
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.set_without_a_task
pub fn set(clone: &Path, name: &str, to: &str, by: By) -> Result<Change, String> {
    if by.why.trim().is_empty() {
        return Err("a reason is required (REASON=...) - a reason someone will READ is a decision you have to defend".to_owned());
    }
    let knob = knob(clone, name)?;
    if let Some(command) = &knob.set_by {
        return Err(format!(
            "{name} is a switch with a command of its own: {command}"
        ));
    }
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
    let gap = " ".repeat(21);
    let what = match knobs.knob(name) {
        // a built-in row says no more than what it takes
        Ok(k) if k.sets.is_empty() => format!("takes {}", k.values()),
        Ok(k) => format!("takes {}; sets {}\n{gap}{}", k.values(), k.sets, k.placed()),
        Err(_) => format!("mend its row of {}", list::LIST),
    };
    format!("  {name:<18} {state:<22} {since}\n{gap}{what}")
}

// Every setting of the clone's record as `make tiers` shows it, each with its place.
#[must_use]
pub fn describe(clone: &Path) -> String {
    described_where(clone, |_| true)
}

// [`describe`] without the switches that have a command of their own, which `make switches` shows above it.
#[must_use]
pub fn describe_knobs(clone: &Path) -> String {
    described_where(clone, |knob| knob.set_by.is_none())
}

// The settings `shown` takes; a row that does not read is always shown, with its mend.
fn described_where(clone: &Path, shown: impl Fn(&Knob) -> bool) -> String {
    let all = record(clone).unwrap_or_default();
    let mut out = vec![
        "tiers (the coordinator's tree's docs/settings/switches.json; make tiers SET=<knob>=<value> REASON=\"<why>\"):"
            .to_owned(),
    ];
    match Knobs::of(clone) {
        Ok(knobs) => out.extend(
            knobs
                .names()
                .filter(|n| knobs.knob(n).map_or(true, |k| shown(&k)))
                .map(|n| described(clone, &all, &knobs, n)),
        ),
        Err(why) => out.push(format!("  UNREADABLE - {why}")),
    }
    out.join("\n")
}

#[cfg(test)]
mod tests;
