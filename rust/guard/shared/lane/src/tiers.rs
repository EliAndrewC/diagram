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
// Two values are refused together: `start-base` `develop` with `hand-in-base` `origin` ([`set`]). Knobs have audit entries under
// `docs/process/audits/`.

use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use crate::switches::FILE;
use l7r_base::builder_pool::Base;

// What a knob takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Takes {
    // One of these words.
    Words(&'static [&'static str]),
    // A whole number of seconds.
    Seconds,
    // Make targets, in order, a space between.
    Targets,
    // A whole number, at least one.
    Count,
    // A whole number, 0 or more.
    Whole,
}

// One knob of the record: its name (the file's key), what it takes, where it starts and what it sets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Knob {
    pub name: &'static str,
    pub takes: Takes,
    pub default: &'static str,
    pub sets: &'static str,
}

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

// The seconds a foreground Bash call of the coordinating session holds its turn before Claude Code moves it to the background:
// [`foreground_s`].
pub const COORDINATOR_FOREGROUND_S: &str = "coordinator-foreground-s";
// The cap where the record names none, or does not read: the GM's "like, five seconds probably" (2026-12-21), a GUESS to tune by
// guess and check.
//
// PROCESS: GUESS
pub const FOREGROUND_S: u64 = 5;

// The record's knobs.
pub const KNOBS: [Knob; 31] = [
    Knob {
        name: HAND_IN_BASE,
        takes: Takes::Words(&["clone", "origin", "staged"]),
        default: "origin",
        sets: "where make builder-done applies a builder's work: the clone's HEAD, origin/main after a fetch, or staging's tip",
    },
    Knob {
        name: START_BASE,
        takes: Takes::Words(&["origin", "develop"]),
        default: "origin",
        sets: "where make builder-tree starts a builder's tree: the clone's HEAD (held equal to origin/main), or develop's tip",
    },
    Knob {
        name: CHECK_TIER_CHECKS,
        takes: Takes::Targets,
        // lint-changed is clippy over the delta's own crates; its red is reported and ejects no change (`REPORTED` in
        // `rust/gate/crates/lane_tier/src/snapshot.rs`)
        default: "rust-changed lint-changed hooks-changed",
        sets: "the make targets the correctness tier runs over staging before develop moves, in order",
    },
    Knob {
        name: CHECK_TIER_WAIT_S,
        takes: Takes::Seconds,
        default: "0",
        sets: "the seconds the correctness tier waits, once staging has moved, before it takes its snapshot",
    },
    Knob {
        name: LAND_TIER_CHECKS,
        // the default is the stricter of the two: the whole gate on every attempt
        takes: Takes::Words(&["full", "fixup-partial"]),
        default: "full",
        sets: "the landing tier's checks: the gate and the push checks whole on every attempt (full), or whole on the first and, on the attempt after a batch's fix-up over the same main, only what the fix-up's commit reaches - its crates and those built on them, the guard suites its paths select - every other check standing on the red attempt's green (fixup-partial)",
    },
    Knob {
        name: LAND_TIER_WAIT_S,
        takes: Takes::Seconds,
        default: "0",
        sets: "the seconds the lane waits, idle with a hand-in waiting, before it forms a batch (LANE_WAIT_S)",
    },
    Knob {
        name: REVIEW_TIER,
        takes: Takes::Words(&["builder", "staged-to-develop", "develop-to-main"]),
        default: "develop-to-main",
        sets: "where a task's review is asked: by each builder (plan section, make decide, plan review), or batched over the commits' Decisions lists at the correctness tier's snapshot (staged-to-develop, 483 T55) or the landing tier's run (develop-to-main)",
    },
    // The count is recorded because a running session cannot raise an environment variable for its own hooks. The default is
    // `builder_queue::BUILDERS` and `builder_pool::CAP`, which tests hold equal to it.
    Knob {
        name: BUILDER_COUNT,
        takes: Takes::Count,
        default: "4",
        sets: "the builders at once: the count make builder-next and the pool-idle guard keep filled and, with tree-spare added, the trees the pool holds (its cap) and the cache sweep keeps warm (make builders-set N=)",
    },
    // Three is two repairs and one fix-up running while every builder is at work. At a cap of the builder count alone their trees
    // would stand over it, each dropped with its build cache at its first release and built cold again. The disk floor still
    // frees trees.
    Knob {
        name: TREE_SPARE,
        takes: Takes::Whole,
        default: "3",
        sets: "the trees the pool holds past the builder count, for the repairs and fix-ups that run while every builder is at work: the pool's cap is builders plus this, and a free clean tree past it is dropped with its build cache at a release or the disk floor",
    },
    // GUARD_EDIT_OK: feature 511 T23 - adding an operation, the light builders' count on the record
    // 511 T23: an environment variable before it, which a runner and a session each read differently. Its default is
    // `builder_pool::LIGHT`, 2 - a test pins the two equal.
    // PROCESS: GUESS
    Knob {
        name: BUILDERS_LIGHT,
        takes: Takes::Whole,
        default: "2",
        sets: "the light builders at once, those of documents and measurements alone, each in a light tree that compiles nothing: counted beside the builders, never in their count; 0 gives no task a light tree",
    },
    // `fresh` is the rule of `scripts/container/builder-brief.md`, a builder ends at its report. A warm builder's cached context
    // may make it the cheaper one, which `make task-time`'s builder-reuse table counts for each value
    // (`docs/process/audits/builder-reuse.md`).
    Knob {
        name: BUILDER_REUSE,
        takes: Takes::Words(&["fresh", "warm"]),
        default: "fresh",
        sets: "whether a builder ends at its report and the next task gets a fresh one (fresh), or the session sends the next task's brief to a builder that has reported, its cached context kept (warm); each brief's pool-log line records it and make task-time counts builder minutes, tokens and cache reads under each",
    },
    // The default starts no headless agent: one started by the runner was a kind of dispatch no live run had measured when it was
    // set.
    Knob {
        name: LANE_DISPATCH,
        takes: Takes::Words(&["session", "runner"]),
        default: "session",
        sets: "who dispatches a batch's owed tier review, fix-up check or fix-up builder: the coordinating session, woken by the lane's owed line (session), or the lane's runner, which starts a headless claude -p --agent tier-cycle, or a headless builder in the pool tree make builder-brief takes, and wakes the session only where that agent ends without its reply recorded or its fix-up handed in (runner)",
    },
    // `on` is for a trial of the builder count judged by task throughput alone, in which slot waits are reported and decide
    // nothing.
    Knob {
        name: SLOT_WAIT_REPORT_ONLY,
        takes: Takes::Words(&["off", "on"]),
        default: "off",
        sets: "whether the sampler's build-slot wait reading steps the builder count (off), or is only reported - on each sample's row and in make sampler-report - stepping nothing down and holding nothing up, while memory, the process slots, the host's io and a busy container still step it (on)",
    },
    // `on` exists because the host's io line was measured to predict no slower builder, and a step-down not to lower it: the io
    // is this container's own lane gate and tier.
    Knob {
        name: HOST_IO_REPORT_ONLY,
        takes: Takes::Words(&["off", "on"]),
        default: "off",
        sets: "whether the sampler's host io full avg300 reading steps the builder count (off), or is only reported - on each sample's row and in the step-up's words - stepping nothing down and holding nothing up, while memory, the process slots and a busy container still step it (on)",
    },
    // 0, since a climb of one builder a gap left places empty for most of an hour after the cause had gone.
    // PROCESS: GUESS
    Knob {
        name: STEP_UP_BUILDERS,
        takes: Takes::Whole,
        default: "0",
        sets: "the most builders one step up of the sampler adds once what stepped the count down has cleared: 0 goes at once to the recorded count less the steps whose cause still stands, any other number adds at most that many a step, with the gap between steps; a step down is always one",
    },
    Knob {
        name: HAND_IN_REF,
        takes: Takes::Words(&["done-ref", "branch"]),
        default: "done-ref",
        sets: "where a hand-in's commit is kept: under refs/l7r/done/<feature>-<task>, one ref a task (done-ref), or on the task branch task/<feature>-<tasks> its handout made and checked its tree out on, the tree detached at its release (branch)",
    },
    Knob {
        name: RUN_FOLLOW_DEPTH,
        takes: Takes::Whole,
        default: "2",
        sets: "how many levels of a listed task's follow-ups join a make pool-run FOLLOW=1 list where the task has no kind tag (a tagged one takes its kind's): a follow-up joins while its parent's depth is above 0 and takes that depth less 1 (a task's own :<n> in the list over it)",
    },
    Knob {
        name: RUN_FOLLOW_CAP,
        takes: Takes::Whole,
        default: "10",
        sets: "how many follow-ups of the listed tasks with no kind tag may join a make pool-run FOLLOW=1 list before the next one is held (a tagged task's count against its kind's cap)",
    },
    // The default is the one that starts no headless agent.
    Knob {
        name: RUN_DISPATCH,
        takes: Takes::Words(&["session", "runner"]),
        default: "session",
        sets: "who briefs and starts the run list's next task (make pool-run) as a pool tree frees: the coordinating session (session), or the lane's runner, which runs make builder-next's pick's make builder-brief with its tree, memory and count checks and starts a headless builder in that tree, waking the session only where the builder's report owes it something (a FOR THE SESSION item, no hand-in, no report), its brief is refused, and once when the whole run list is ticked on develop and once on origin/main (runner)",
    },
    Knob {
        name: RESTART_S,
        takes: Takes::Seconds,
        default: "300",
        sets: "the seconds within which a dead lane or correctness-tier runner (its lock free, work waiting, its last line no stop by design) is started again by its supervisor; the supervisor's wait after a death is the lesser of LANE_DEAD_GRACE_S and this",
    },
    Knob {
        name: RESTART_MAX,
        takes: Takes::Whole,
        default: "3",
        sets: "how many restarts of one runner within restart-window-s its supervisor makes before it writes one gave-up line, which wakes the session once, and restarts it no more",
    },
    Knob {
        name: RESTART_WINDOW_S,
        takes: Takes::Seconds,
        default: "3600",
        sets: "the seconds over which restart-max counts a runner's restarts (its restart lines on the lane's log)",
    },
    Knob {
        name: MAP_WORK,
        takes: Takes::Words(&["on", "off"]),
        default: "on",
        sets: "whether the process checks build, test and run the map code (on), or leave out rust/mode_a and rust/phases - the Rust checks' crates, builder-checks' built-on compile, a tree's pre-warm, the lane's tiers - and skip make quick's mode-a building-programs --check, the work-budget review and render-sync's maps, each skip naming map-work (off)",
    },
    Knob {
        name: VALIDATION,
        takes: Takes::Words(&["on", "off"]),
        default: "on",
        sets: "whether the landing tier validates (on), or forms no batch, runs no gate attempt and dispatches no fix-up, tier review or repair - an open batch parked as it stands, resumed once it is on again - while the lane's runner still starts the run list's builders and the correctness tier still promotes staging to develop (off)",
    },
    // Off by default, so that a session is restarted only where someone chose it.
    Knob {
        name: SESSION_RESTART,
        takes: Takes::Words(&["off", "on"]),
        default: "off",
        sets: "whether the lane's runner restarts the coordinating session (claude respawn) onto an installed Claude Code update, one try an update, once its turn is over, no agent or workflow or make run of its own runs and the GM has written nothing for 10 minutes; a terminal attached to it closes, claude attach <id> opens it again (on), or never (off)",
    },
    // 8,000 bytes rests on an estimate for single whole reads: it would keep two in three of the sessions that reach the context
    // cap under it, with half the cut read back, and a higher bar fewer. Held to a call's reads together it saves less
    // (`docs/process/audits/builder-read-bar.md`).
    Knob {
        name: BUILDER_READ_BAR,
        takes: Takes::Whole,
        default: "8000",
        sets: "the bytes of files one call of a pool builder may read, all its reads together (what its cat, nl, sed, head and tail print, or a Read, whole or by its offset and limit): over them the call is refused before it runs, naming each file's bytes and the ranged read that replaces it; a file its brief orders read whole (its Read first and REPORT lines) counts nothing; 0 refuses none",
    },
    Knob {
        name: BUILDER_ACCOUNT,
        takes: Takes::Words(&[INHERIT, "julie", "eli"]),
        default: INHERIT,
        sets: "the account the lane's runner starts a builder on: the logged-in account (inherit), or that person's API key and workspace from the git directory's l7r-secrets/builder-keys.env, passed over for the other key once its month-to-date spend reaches its budget less the margin, and no builder started once every key's has (julie, eli)",
    },
    // A loaded model holds 1.13 GB for a question and 1.34 GB for a batch of 8 passages, on 4 threads.
    Knob {
        name: EMBED_PLACES,
        takes: Takes::Count,
        default: "1",
        sets: "the archive searches (make research-search, semantic-find, semantic-index) that hold the search model in memory at once on this machine, about 1.3 GB each; one past the count waits, naming who holds the place",
    },
    Knob {
        name: RECORD_PLACES,
        takes: Takes::Count,
        default: "3",
        sets: "the record's heavy commands (make record, check-bundle, record-owed, apply-edits, modal-bundle, arbiter-bundle and the others measured past about 150 MB) that run at once on this machine; one past the count waits before it reads anything, naming who holds the places (a landing 15 minutes at most)",
    },
    Knob {
        name: RESEARCH_TREES,
        takes: Takes::Count,
        default: "3",
        sets: "the research queues (make page-session) that run at once, each in a pages tree of its own (pages, pages2, pages3), made as it is first taken; one past the count is refused",
    },
    Knob {
        name: COORDINATOR_FOREGROUND_S,
        takes: Takes::Seconds,
        default: "5",
        sets: "the seconds a foreground Bash call of the coordinating session (never a builder's) may hold its turn before Claude Code moves it, still running, to the background and wakes the session at its end; 0 caps none (the known-slow make targets still start in the background)",
    },
];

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

impl Knob {
    // The knob's values in words: its list, or what kind of value it takes.
    #[must_use]
    pub fn values(&self) -> String {
        match self.takes {
            Takes::Words(words) => words.join(", "),
            Takes::Seconds => "a whole number of seconds".to_owned(),
            Takes::Targets => "make targets, a space between (rust-test hooks-test)".to_owned(),
            Takes::Count => "a whole number, at least 1".to_owned(),
            Takes::Whole => "a whole number, 0 or more".to_owned(),
        }
    }

    // `value` as the knob takes it, else the refusal naming its values.
    //
    // # Errors
    // A value the knob does not take, in words that list what it takes.
    pub fn takes(&self, value: &str) -> Result<(), String> {
        let fits = match self.takes {
            Takes::Words(words) => words.contains(&value),
            Takes::Seconds | Takes::Whole => value.parse::<u64>().is_ok(),
            Takes::Targets => !value.is_empty() && value.split(' ').all(target),
            Takes::Count => value.parse::<usize>().is_ok_and(|n| n >= 1),
        };
        if fits {
            return Ok(());
        }
        Err(format!(
            "{} takes {}, not {value:?}",
            self.name,
            self.values()
        ))
    }
}

// Is `word` a make target's name: letters, digits and hyphens, at least one.
fn target(word: &str) -> bool {
    !word.is_empty() && word.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

// The knob `name`, else the refusal listing every knob.
//
// # Errors
// A name the record does not hold, in words that list the ones it does.
pub fn knob(name: &str) -> Result<&'static Knob, String> {
    match KNOBS.iter().find(|k| k.name == name) {
        Some(knob) => Ok(knob),
        None => Err(format!(
            "no knob {name:?}: the knobs are {}",
            KNOBS.map(|k| k.name).join(", ")
        )),
    }
}

// The tree whose `docs/settings/switches.json` is the record that every tree of the repository whose git common directory is
// `common` reads: the layout resolver's switch home. It is the coordinator's tree as the registry names it, and the common
// directory's parent only where it names none.
#[must_use]
pub fn clone_of(common: &Path) -> PathBuf {
    l7r_base::layout::Layout::from_common(common).switch_home()
}

// The record's file parsed: an empty object where there is none, but refused where `clone` is a tree of this project, which
// tracks the record ([`l7r_base::settings::missing`]): a record that was moved would otherwise be read as one never set.
fn record(clone: &Path) -> Result<Map<String, Value>, String> {
    if let Some(why) = l7r_base::settings::missing(clone, FILE) {
        return Err(why);
    }
    let path = clone.join(FILE);
    let Ok(body) = std::fs::read_to_string(&path) else {
        return Ok(Map::new());
    };
    match serde_json::from_str::<Value>(&body) {
        Ok(Value::Object(map)) => Ok(map),
        _ => Err(format!(
            "{} is MALFORMED (no JSON object): mend it, or set a switch again (make switches)",
            path.display()
        )),
    }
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
    let knob = knob(name)?;
    let Some(entry) = record(clone)?.remove(name) else {
        return Ok(knob.default.to_owned());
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
// its own default (`builder_queue::BUILDERS`, `builder_pool::CAP`). Spawns no git, as [`common_of`] does not.
#[must_use]
pub fn builders_at(at: &Path) -> Option<usize> {
    let common = common_of(at)?;
    value(&clone_of(&common), BUILDER_COUNT).ok()?.parse().ok()
}

// The light builders at once ([`BUILDERS_LIGHT`]) in the clone whose git common directory is `common`; its default,
// `builder_pool::LIGHT`, where the record does not read. The sampler's stepped count does not lower it: a light builder compiles
// nothing, which is what the sampler steps the Rust count for.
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
    pub knob: &'static str,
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
    let knob = knob(name)?;
    knob.takes(to)?;
    if let Some(why) = clash(clone, name, to) {
        return Err(why);
    }
    let mut all = record(clone)?;
    let from = match all.get(name).and_then(|e| e["state"].as_str()) {
        Some(state) => state.to_owned(),
        None => knob.default.to_owned(),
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
    record(clone).ok()?.remove(name)
}

// One knob's line of [`describe`]: its value, its reason where it was set, what it takes and what it sets.
fn described(clone: &Path, all: &Map<String, Value>, k: &Knob) -> String {
    let state = match value(clone, k.name) {
        Ok(state) => state,
        Err(why) => format!("UNREADABLE - {why}"),
    };
    let since = match all.get(k.name) {
        Some(e) => format!(
            "since {} by {}: {}",
            e["utc"].as_str().unwrap_or("?"),
            e["who"].as_str().unwrap_or("?"),
            e["why"].as_str().unwrap_or("?")
        ),
        None => "(default)".to_owned(),
    };
    format!(
        "  {:<18} {state:<22} {since}\n  {:<18} takes {}; sets {}",
        k.name,
        "",
        k.values(),
        k.sets
    )
}

// The knobs of the clone's record as `make tiers` and `make switches` show them.
#[must_use]
pub fn describe(clone: &Path) -> String {
    let all = record(clone).unwrap_or_default();
    let mut out = vec![
        "tiers (the coordinator's tree's docs/settings/switches.json; make tiers SET=<knob>=<value> REASON=\"<why>\"):"
            .to_owned(),
    ];
    out.extend(KNOBS.iter().map(|k| described(clone, &all, k)));
    out.join("\n")
}

#[cfg(test)]
mod tests;
