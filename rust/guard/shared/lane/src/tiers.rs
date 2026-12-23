// THE KNOBS OF THE THREE BRANCHES, ONE RECORD READ IN ONE PLACE (feature 461 T130, plan D19; FR-012, US7: "each of the knobs is
// one recorded setting with its reason, changed in one place"). Each knob is an axis of `docs/settings/switches.json` - `{"state", "why",
// "who", "utc"}`, as the research switch's is - set by `make tiers SET=<knob>=<value> REASON="<why>"` and read HERE, from the
// CLONE'S file: the main worktree's, the parent of the git common directory every tree of the clone shares. Never a tree's own
// checkout (a builder's tree stands at an older commit than the coordinator's) and never the environment (a variable on one
// `make` line reaches one process: before T130 `HAND_IN_BASE=clone` on `make builder-done` moved the hand-in and left the Stop
// rule, `make lane-wait` and the handout on `origin`). In the guard's library because the Stop rule reads it and the guard
// reaches no gate crate; it spawns no git, the Stop hook paying for it every turn.
//
// A MISSING FILE OR ENTRY READS THE KNOB'S DEFAULT - today's behavior, so nothing moves for a running session until a knob is
// set. A file missing from a tree of this project is no unset record (477 T176: a layout moved it past the build reading it,
// `l7r_base::settings`), and is refused. A file or an entry that does not parse,
// and a value the knob does not take, are REFUSED with the knob's values: each
// caller says what it does with a refusal (the hand-in stops; the handout and the Stop rule keep their stricter reading).
//
// Every value is built and no reader refuses one by name: `staged` (461 T131 to T141, the develop-to-main tier's part feature
// 464's) and `develop` (T134), which the set refuses beside a hand-in base of `origin` ([`set`]). Each knob's audit entry is under
// `docs/process/audits/` (464 T24).
// GUARD_EDIT_OK: feature 461 T130 - a new operation, the one reading of the tiers' knobs, which the gate and the guard share
// GUARD_EDIT_OK: feature 477 T176 - the header's account of a missing file brought in line with the fix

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
    // A whole number, at least one (461 T161): of builders, searches or research queues.
    Count,
    // A whole number, 0 or more (477 T344).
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

// Where a hand-in applies the work (plan D3, D17): `l7r_base::builder_pool::Base`.
pub const HAND_IN_BASE: &str = "hand-in-base";
// Where a builder's tree starts (plan D18): [`Start`].
pub const START_BASE: &str = "start-base";
// The correctness tier's checks (plan D20).
pub const CHECK_TIER_CHECKS: &str = "check-tier-checks";
// The seconds the correctness tier waits before a snapshot (plan D20).
pub const CHECK_TIER_WAIT_S: &str = "check-tier-wait-s";
// The landing tier's checks (plan D22; FR-008 keeps them whole).
pub const LAND_TIER_CHECKS: &str = "land-tier-checks";
// The seconds the lane waits before a batch forms (plan D5's `LANE_WAIT_S`).
pub const LAND_TIER_WAIT_S: &str = "land-tier-wait-s";
// Where a task's review is asked (FR-012 as amended 2026-11-28, late evening; 461 T171): [`ReviewTier`].
//
// PROCESS: BUILDER_PRE_REVIEW.set_to_builder
pub const REVIEW_TIER: &str = "review-tier";

// The builders at once (461 T161): the count the queue, the pool-idle guard and the cache sweep read, and with [`TREE_SPARE`]
// beside it the pool's cap.
pub const BUILDER_COUNT: &str = "builders";

// GUARD_EDIT_OK: feature 499 T89 - adding an operation, the pool's spare trees past the builder count
// The trees the pool holds past the builder count (499 T89): its cap is [`BUILDER_COUNT`] plus this, read by [`tree_spare_at`].
pub const TREE_SPARE: &str = "tree-spare";

// Whether the session keeps a builder warm across tasks or dispatches a fresh one a task (462 T588): [`Reuse`].
pub const BUILDER_REUSE: &str = "builder-reuse";

// Who dispatches a batch's owed tier review or fix-up check (468 T78): [`runner_dispatches`].
pub const LANE_DISPATCH: &str = "lane-dispatch";

// Whether the build-slot waits only report, stepping no builder down and holding none up (470 T106): [`slot_wait_report_only`].
pub const SLOT_WAIT_REPORT_ONLY: &str = "slot-wait-report-only";

// Whether the host's io full only reports, stepping no builder down and holding none up (470 T119): [`host_io_report_only`].
pub const HOST_IO_REPORT_ONLY: &str = "host-io-report-only";

// Where a hand-in's commit is kept: under a done ref a task, or on its handout's task branch (463 T158, D5): [`hand_in_branch`].
pub const HAND_IN_REF: &str = "hand-in-ref";

// GUARD_EDIT_OK: feature 477 T344 - the run list's two follow-up knobs (make pool-run FOLLOW=1)
// GUARD_EDIT_OK: feature 477 T360 - the two knobs cite the policy that limits them to a task with no kind
// How many levels of a listed task's follow-ups join a run list under `make pool-run FOLLOW=1` (477 T344) for a task with no kind
// of change - a tagged task takes its kind's (477 T348, T360) - a task's own `:<n>` in the list over either: the GM's default of 2
// (2026-12-10), unmeasured, a GUESS.
//
// PROCESS: BUILDER_SCHEDULING_POLICY.follow_by_kind
pub const RUN_FOLLOW_DEPTH: &str = "run-follow-depth";
// How many follow-ups of the tasks with no kind of change may join a run list before the next is held (477 T344; a tagged task's
// follow-ups count against its kind's cap, 477 T348, T360): the GM's 10, unmeasured, a GUESS.
//
// PROCESS: BUILDER_SCHEDULING_POLICY.follow_by_kind
pub const RUN_FOLLOW_CAP: &str = "run-follow-cap";

// GUARD_EDIT_OK: feature 477 T416 - the run list's dispatch knob, the lane's runner taking its next task as a tree frees
// Who dispatches the run list's next task (`make pool-run`) as a pool tree frees (477 T416, RN-191): [`run_dispatches`].
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
pub const RUN_DISPATCH: &str = "run-dispatch";

// GUARD_EDIT_OK: feature 486 T12 - adding an operation, the dead runner's restart knobs (plan D9, US4 scenarios 2 and 4)
// The seconds within which a dead lane or tier runner is started again by its supervisor (486 T12, US4 scenario 2): five minutes,
// unmeasured, a GUESS. The supervisor's own wait is `LANE_DEAD_GRACE_S` (30 s) plus the start's `START_WAIT_S` (5 s), under it.
//
// PROCESS: GUESS
pub const RESTART_S: &str = "restart-s";
// How many restarts of one runner within [`RESTART_WINDOW_S`] its supervisor makes before it gives up and wakes the session once
// (486 T12, US4 scenario 4: a runner that dies on start every time would otherwise restart forever): three, unmeasured, a GUESS.
//
// PROCESS: GUESS
pub const RESTART_MAX: &str = "restart-max";
// The window [`RESTART_MAX`] counts restarts in (486 T12, US4 scenario 4): an hour, unmeasured, a GUESS.
//
// PROCESS: GUESS
pub const RESTART_WINDOW_S: &str = "restart-window-s";

// GUARD_EDIT_OK: feature 477 T697 - adding an operation, the map-work switch
// Whether the process checks build, test and run the map code, `rust/mode_a` and `rust/phases` (477 T697, the GM 2026-12-16:
// "the map code switched off while the process work runs"): [`crate::map_work`].
pub const MAP_WORK: &str = "map-work";

// GUARD_EDIT_OK: feature 489 T08 - adding an operation, the validation switch
// Whether the landing tier validates - forms batches, runs gate attempts, dispatches fix-ups, tier reviews and repairs (489 T08,
// the GM 2026-12-17: "builders can be started from the run list while promotion is turned on, even if validation is turned off"):
// [`crate::validation`].
pub const VALIDATION: &str = "validation";

// GUARD_EDIT_OK: feature 494 T91 - adding an operation, the coordinator's restart switch
// Whether the lane's runner restarts the coordinating session onto a Claude Code update at a quiet moment (494 T91, the GM
// 2026-12-19): [`crate::respawn`].
// PROCESS: `COORDINATOR_KEPT_AWAKE.restart_on_update`
pub const SESSION_RESTART: &str = "session-restart";

// GUARD_EDIT_OK: feature 499 T20 - adding an operation, the bar over which a pool builder's whole read of a file is refused
// The bytes of files one call of a pool builder may read, all its reads together (499 T20's bar, 501 T84's sum):
// [`read_bar`].
pub const BUILDER_READ_BAR: &str = "builder-read-bar";

// GUARD_EDIT_OK: feature 499 T26 - adding an operation, the builders' account knob
// The account the lane's runner starts a builder on (499 T26, the GM 2026-12-20): [`builder_account`].
pub const BUILDER_ACCOUNT: &str = "builder-account";

// GUARD_EDIT_OK: feature 501 T97 - adding an operation, the archive search's and the research trees' counts
// How many archive searches hold the embedder's model at once, machine-wide (501 T97): [`embed_places_at`]. The GM's 1 (2026-12-22:
// "only one of them can be doing an archive search at any given time").
pub const EMBED_PLACES: &str = "embed-places";
// GUARD_EDIT_OK: feature 511 T04 - adding an operation, the record's heavy commands' count
// How many of the record's heavy commands run at once, machine-wide (511 T04): [`record_places_at`]. Three, where the coordinating
// session's stopgap stood when this replaced it.
//
// PROCESS: GUESS
pub const RECORD_PLACES: &str = "record-places";
// How many research queues run at once, each in a pages tree of its own (501 T97): [`research_trees`]. Three, the GM's "several",
// unmeasured, a GUESS.
//
// PROCESS: GUESS
pub const RESEARCH_TREES: &str = "research-trees";
// The account a builder runs on where the record names none: the logged-in one.
pub const INHERIT: &str = "inherit";

// The record's knobs, plan D19's table: each a recorded setting or a GUESS, its label there.
pub const KNOBS: [Knob; 28] = [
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
        // 464 T101: lint-changed, the delta's own crates' clippy; its red REPORTED, never ejected (464 T153, lane's snapshot::REPORTED)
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
        // 468 T203, the GM 2026-12-05 ("Validation re-runs only what the fix-up touched"): `fixup-partial` is his words moving it;
        // the default the rule before the value, the session's to set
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
    // FR-012 as amended 2026-11-28 (late evening); the GM: "I agree that develop to main is the correct place to put this"
    Knob {
        name: REVIEW_TIER,
        // 483 T51 refused `staged-to-develop` while no tier asked its review; 483 T55 wired it at the correctness tier (the lane's
        // `snapshot/review.rs`), so each value asks one.
        takes: Takes::Words(&["builder", "staged-to-develop", "develop-to-main"]),
        default: "develop-to-main",
        sets: "where a task's review is asked: by each builder (plan section, make decide, plan review), or batched over the commits' Decisions lists at the correctness tier's snapshot (staged-to-develop, 483 T55) or the landing tier's run (develop-to-main)",
    },
    // 461 T161: a running session cannot raise an environment knob for its hooks, so the count is recorded; its default is the
    // settled count, `builder_queue::BUILDERS` (and `builder_pool::CAP`), both 4 - a test pins the three equal
    Knob {
        name: BUILDER_COUNT,
        takes: Takes::Count,
        default: "4",
        sets: "the builders at once: the count make builder-next and the pool-idle guard keep filled and, with tree-spare added, the trees the pool holds (its cap) and the cache sweep keeps warm; L7R_BUILDERS still over the count and L7R_BUILDER_POOL over the cap (make builders-set N=)",
    },
    // 499 T89, the GM 2026-12-21 ~06:05Z: "the tree limit should effectively be the builder limit plus three ... two repairs and
    // one fix-up running while all builders were active"; at a cap of the builder count alone a repair's or fix-up's tree was the
    // seventh, dropped with its build cache at its first release (b4, four times on 2026-12-21). The disk floor stays the guard.
    Knob {
        name: TREE_SPARE,
        takes: Takes::Whole,
        default: "3",
        sets: "the trees the pool holds past the builder count, for the repairs and fix-ups that run while every builder is at work: the pool's cap is builders plus this, and a free clean tree past it is dropped with its build cache at a release or the disk floor (L7R_BUILDER_POOL over the cap)",
    },
    // 462 T588, the GM 2026-11-28 (late evening, 461 request.md): "the fact that warm builders can make use of cached context maybe
    // does imply that it would be better to use them sometimes, but again, that's the kind of thing that a process reviewer should
    // be able to affect with a tunable knob and review" - its default the rule before the knob (scripts/container/builder-brief.md:
    // a builder ENDS at its report), its two values counted by `make task-time`'s builder-reuse table, its audit
    // docs/process/audits/builder-reuse.md
    Knob {
        name: BUILDER_REUSE,
        takes: Takes::Words(&["fresh", "warm"]),
        default: "fresh",
        sets: "whether a builder ends at its report and the next task gets a fresh one (fresh), or the session sends the next task's brief to a builder that has reported, its cached context kept (warm); each brief's pool-log line records it and make task-time counts builder minutes, tokens and cache reads under each",
    },
    // 468 T78: its default the rule before the knob - the owed line wakes the session, which dispatches - because a runner-started
    // `claude -p` is a new kind of session no live run has yet measured (its hooks, its ledger row); `runner` moves the dispatch
    Knob {
        name: LANE_DISPATCH,
        takes: Takes::Words(&["session", "runner"]),
        default: "session",
        sets: "who dispatches a batch's owed tier review, fix-up check or fix-up builder: the coordinating session, woken by the lane's owed line (session), or the lane's runner, which starts a headless claude -p --agent tier-cycle, or a headless builder in the pool tree make builder-brief takes, and wakes the session only where that agent ends without its reply recorded or its fix-up handed in (runner)",
    },
    // 470 T106: the GM's 5-builder trial is judged on task throughput alone, "slot waits and step-downs are reported, not deciding"
    // (docs/process/process-decisions.md, "The 5-builder trial"); its default the rule before the knob, the slot waits a step-down reason
    Knob {
        name: SLOT_WAIT_REPORT_ONLY,
        takes: Takes::Words(&["off", "on"]),
        default: "off",
        sets: "whether the sampler's build-slot wait reading steps the builder count (off), or is only reported - on each sample's row and in make sampler-report - stepping nothing down and holding nothing up, while memory, the process slots, the host's io and a busy container still step it (on)",
    },
    // 470 T119: 470 T118 measured that the host's io line predicts no slower builder and that a step-down does not lower it - the
    // io is this container's own lane gate and tier (docs/records/measurements/2026-12-04/470-t118-host-io-line/); the default the rule before
    Knob {
        name: HOST_IO_REPORT_ONLY,
        takes: Takes::Words(&["off", "on"]),
        default: "off",
        sets: "whether the sampler's host io full avg300 reading steps the builder count (off), or is only reported - on each sample's row and in the step-up's words - stepping nothing down and holding nothing up, while memory, the process slots and a busy container still step it (on)",
    },
    // 463 T158 (step 9, unit B1): its default the rule before the knob; the session sets `branch` once B1, B2 and B3 have landed
    // (463 T159), so the guard's rule (B3) and the branches it guards come into force from the one switch
    Knob {
        name: HAND_IN_REF,
        takes: Takes::Words(&["done-ref", "branch"]),
        default: "done-ref",
        sets: "where a hand-in's commit is kept: under refs/l7r/done/<feature>-<task>, one ref a task (done-ref), or on the task branch task/<feature>-<tasks> its handout made and checked its tree out on, the tree detached at its release (branch)",
    },
    // 477 T344, the GM 2026-12-10: "a system-wide default ... default 2", each listed task's own `:<n>` over it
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
    // GUARD_EDIT_OK: feature 477 T416 - adding an operation, the run list's dispatch knob
    // 477 T416, the GM 2026-12-12 (RN-191: "is it just better to not have that stuff report to you unless you are specifically
    // waiting"): its default the rule before the knob - the session briefs each run-list task - because a runner-started run-list
    // builder is a new kind of dispatch no live run has measured; the session switches it on for a measured trial
    Knob {
        name: RUN_DISPATCH,
        takes: Takes::Words(&["session", "runner"]),
        default: "session",
        sets: "who briefs and starts the run list's next task (make pool-run) as a pool tree frees: the coordinating session (session), or the lane's runner, which runs make builder-next's pick's make builder-brief with its tree, memory and count checks and starts a headless builder in that tree, waking the session only where the builder's report owes it something (a FOR THE SESSION item, no hand-in, no report), its brief is refused, and once when the whole run list is ticked on develop and once on origin/main (runner)",
    },
    // GUARD_EDIT_OK: feature 486 T12 - adding an operation, the dead runner's restart knobs, US4's GUESSes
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
    // 477 T697: its default the rule before the knob, every check whole; the GM's words of 2026-12-16 set it `off`
    Knob {
        name: MAP_WORK,
        takes: Takes::Words(&["on", "off"]),
        default: "on",
        sets: "whether the process checks build, test and run the map code (on), or leave out rust/mode_a and rust/phases - the Rust checks' crates, builder-checks' built-on compile, a tree's pre-warm, the lane's tiers - and skip make quick's mode-a building-programs --check, the work-budget review and render-sync's maps, each skip naming map-work (off)",
    },
    // 489 T08: its default the rule before the knob, the landing tier validating; the GM's words of 2026-12-17 set it `off`
    Knob {
        name: VALIDATION,
        takes: Takes::Words(&["on", "off"]),
        default: "on",
        sets: "whether the landing tier validates (on), or forms no batch, runs no gate attempt and dispatches no fix-up, tier review or repair - an open batch parked as it stands, resumed once it is on again - while the lane's runner still starts the run list's builders and the correctness tier still promotes staging to develop (off)",
    },
    // GUARD_EDIT_OK: feature 494 T91 - adding an operation, the coordinator's restart switch
    // 494 T91: its default the rule before the knob, no restart but by hand; the GM asked to watch the first one go right
    Knob {
        name: SESSION_RESTART,
        takes: Takes::Words(&["off", "on"]),
        default: "off",
        sets: "whether the lane's runner restarts the coordinating session (claude respawn) onto an installed Claude Code update, one try an update, once its turn is over, no agent or workflow or make run of its own runs and the GM has written nothing for 10 minutes; a terminal attached to it closes, claude attach <id> opens it again (on), or never (off)",
    },
    // 499 T20: 8,000 bytes is 499 T16's row (docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-20/499-t16-context-cut/results.md): 67
    // of 97 capped sessions kept under the cap and 6.5% of all tokens spent saved, with half the cut read back; re-measured once live
    Knob {
        name: BUILDER_READ_BAR,
        takes: Takes::Whole,
        default: "8000",
        sets: "the bytes of files one call of a pool builder may read, all its reads together (what its cat, nl, sed, head and tail print, or a Read, whole or by its offset and limit): over them the call is refused before it runs, naming each file's bytes and the ranged read that replaces it; a file its brief orders read whole (its Read first and REPORT lines) counts nothing; 0 refuses none",
    },
    // GUARD_EDIT_OK: feature 499 T26 - adding an operation, the builders' account knob
    // 499 T26, the GM 2026-12-20 ("when we launch builders we can specify whether they should inherit the currently logged in
    // account or use an API key passed to them via environment variable"): its default the rule before the knob, the login
    Knob {
        name: BUILDER_ACCOUNT,
        takes: Takes::Words(&[INHERIT, "julie", "eli"]),
        default: INHERIT,
        sets: "the account the lane's runner starts a builder on: the logged-in account (inherit), or that person's API key and workspace from the git directory's l7r-secrets/builder-keys.env, passed over for the other key once its month-to-date spend reaches its budget less the margin, and no builder started once every key's has (julie, eli)",
    },
    // GUARD_EDIT_OK: feature 501 T97 - adding an operation, the archive search's and the research trees' counts
    // 501 T97, measured 2026-12-22: a loaded model holds 1.13 GB for a question, 1.34 GB for a batch of 8 passages, on 4 threads
    Knob {
        name: EMBED_PLACES,
        takes: Takes::Count,
        default: "1",
        sets: "the archive searches (make research-search, semantic-find, semantic-index) that hold the search model in memory at once on this machine, about 1.3 GB each; one past the count waits, naming who holds the place",
    },
    // GUARD_EDIT_OK: feature 511 T04 - adding an operation, the record's heavy commands' count
    Knob {
        name: RECORD_PLACES,
        takes: Takes::Count,
        default: "3",
        sets: "the record's heavy commands (make check-bundle, record-owed, apply-edits, modal-bundle) that run at once on this machine; one past the count waits before it reads anything, naming who holds the places (a landing's record gate 15 minutes at most)",
    },
    Knob {
        name: RESEARCH_TREES,
        takes: Takes::Count,
        default: "3",
        sets: "the research queues (make page-session) that run at once, each in a pages tree of its own (pages, pages2, pages3), made as it is first taken; one past the count is refused",
    },
];

// GUARD_EDIT_OK: feature 499 T20 - adding an operation, the whole-read bar's read
// The bytes of files one call of a pool builder may read ([`BUILDER_READ_BAR`]) in the clone whose git common directory is
// `common`, None for no bar (0); a record that does not read is the default.
#[must_use]
pub fn read_bar(common: &Path) -> Option<u64> {
    let state = value(&clone_of(common), BUILDER_READ_BAR).unwrap_or_else(|_| "8000".to_owned());
    state.parse::<u64>().ok().filter(|n| *n > 0)
}

// GUARD_EDIT_OK: feature 499 T26 - adding an operation, the builders' account knob read
// The account the lane's runner starts a builder on ([`BUILDER_ACCOUNT`]) in the clone whose git common directory is `common`; a
// record that does not read is [`INHERIT`], the rule before the knob.
#[must_use]
pub fn builder_account(common: &Path) -> String {
    value(&clone_of(common), BUILDER_ACCOUNT).unwrap_or_else(|_| INHERIT.to_owned())
}

// GUARD_EDIT_OK: feature 501 T97 - adding an operation, the two research counts read
// The archive searches at once ([`EMBED_PLACES`]) in the repository holding `at`; its default where `at` is in no git tree or the
// record does not read.
#[must_use]
pub fn embed_places_at(at: &Path) -> usize {
    common_of(at).map_or(1, |common| count(&common, EMBED_PLACES, 1))
}

// GUARD_EDIT_OK: feature 511 T04 - adding an operation, the record's heavy commands' count read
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

// Whether a hand-in's commit is kept on its handout's task branch ([`HAND_IN_REF`] `branch`, 463 T158) in the clone whose git
// common directory is `common`; a record that does not read is the done refs, the rule before the knob.
#[must_use]
pub fn hand_in_branch(common: &Path) -> bool {
    value(&clone_of(common), HAND_IN_REF).is_ok_and(|v| v == "branch")
}

// Whether the lane's runner dispatches a batch's tier-cycle agent itself ([`LANE_DISPATCH`] `runner`); a record that does not
// read is the session's dispatch, the rule before the knob.
#[must_use]
pub fn runner_dispatches(common: &Path) -> bool {
    value(&clone_of(common), LANE_DISPATCH).is_ok_and(|v| v == "runner")
}

// GUARD_EDIT_OK: feature 477 T416 - adding an operation, the run list's dispatch knob read
// Whether the lane's runner briefs and starts the run list's next task itself ([`RUN_DISPATCH`] `runner`, 477 T416); a record
// that does not read is the session's dispatch, the rule before the knob.
#[must_use]
pub fn run_dispatches(common: &Path) -> bool {
    value(&clone_of(common), RUN_DISPATCH).is_ok_and(|v| v == "runner")
}

// GUARD_EDIT_OK: feature 494 T91 - adding an operation, the coordinator's restart switch read
// Whether the lane's runner restarts the coordinating session onto an update ([`SESSION_RESTART`] `on`); a record that does not
// read is off, the rule before the knob.
#[must_use]
pub fn session_restarts(common: &Path) -> bool {
    value(&clone_of(common), SESSION_RESTART).is_ok_and(|v| v == "on")
}

// Whether a batch's attempt after its fix-up re-runs only what the fix-up's commit reaches ([`LAND_TIER_CHECKS`] `fixup-partial`,
// 468 T203); a record that does not read is the whole gate, the rule before the value.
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

// The tree whose `docs/settings/switches.json` is the record every tree of the repository whose git common directory is `common` reads: the
// layout resolver's switch home (463 T003, D2) - the common directory's parent today (the clone), the coordinator's tree once the
// registry names it, never the main checkout `/diagram` (FR-006).
#[must_use]
pub fn clone_of(common: &Path) -> PathBuf {
    l7r_base::layout::Layout::from_common(common).switch_home()
}

// The record's file parsed: an empty object where there is none - but refused where `clone` is a tree of this project, which
// tracks the record (477 T176, [`l7r_base::settings::missing`]).
fn record(clone: &Path) -> Result<Map<String, Value>, String> {
    // GUARD_EDIT_OK: feature 477 T176 - fixing a reading that took a moved record for an unset one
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

// THE HAND-IN'S BASE, read for every tree of the clone whose git common directory is `common`: the one reading the hand-in, its
// runner start, the handout, `make lane-wait` and the Stop rule share (plan D17's table).
//
// # Errors
// [`value`]'s.
pub fn hand_in_base(common: &Path) -> Result<Base, String> {
    let state = value(&clone_of(common), HAND_IN_BASE)?;
    l7r_base::builder_pool::hand_in_base(Some(&state))
}

// Where a builder's tree starts ([`START_BASE`], plan D18).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    // `origin`: the clone's HEAD, which the handout holds equal to `origin/main` (plan D13) - today's.
    Origin,
    // `develop`: `develop`'s tip, with main taken into the tree's own base (built by 461 T134).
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

// WHERE A TASK'S REVIEW IS ASKED ([`REVIEW_TIER`]; FR-012 as amended 2026-11-28, late evening; 461 T171, T173).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewTier {
    // `builder`: each builder writes its plan section, runs `make decide` and has its plan review CLEAR before it hands in - the
    // process before the amendment.
    Builder,
    // `staged-to-develop` (483 T55): nothing of the review is a builder's; the correctness tier asks it of each snapshot before it
    // moves `develop` (the lane's `snapshot/review.rs`).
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

// The git common directory of the tree holding `path`, found from the files alone - the layout resolver's
// [`common_dir`](l7r_base::layout::common_dir) (463 T003), so a reader on a gate's or a hook's path spawns no git.
#[must_use]
pub fn common_of(path: &Path) -> Option<PathBuf> {
    l7r_base::layout::common_dir(path)
}

// THE REVIEW TIER OF THE TREE HOLDING `path`, as every reader of 461 T173 asks it (the plan gate, `make decide`, the tick's plan
// ask, the hand-in, the brief). No git directory reads the default, as a missing record does; a record that does not read is
// [`ReviewTier::Builder`] - the stricter reading, the review asked as before the amendment.
#[must_use]
pub fn review_tier_at(path: &Path) -> ReviewTier {
    match common_of(path) {
        Some(common) => review_tier(&common).unwrap_or(ReviewTier::Builder),
        None => ReviewTier::DevelopToMain,
    }
}

// A BUILDER KEPT WARM OR FRESH ([`BUILDER_REUSE`], 462 T588).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reuse {
    // `fresh`, the default: a builder ends at its report, the next task a new agent - the rule before the knob.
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

// THE BUILDER REUSE OF THE CLONE HOLDING `path`, any tree of it: no git directory, or a record that does not read, is
// [`Reuse::Fresh`] - the rule before the knob, which no reading keeps a builder warm past.
#[must_use]
pub fn builder_reuse_at(path: &Path) -> Reuse {
    common_of(path)
        .and_then(|common| builder_reuse(&common).ok())
        .unwrap_or(Reuse::Fresh)
}

// THE BUILD-SLOT WAITS ONLY REPORTED ([`SLOT_WAIT_REPORT_ONLY`] `on`, 470 T106) in the clone whose git common directory is
// `common`; a record that does not read is `off`, the rule before the knob.
#[must_use]
pub fn slot_wait_report_only(common: &Path) -> bool {
    value(&clone_of(common), SLOT_WAIT_REPORT_ONLY).is_ok_and(|v| v == "on")
}

// THE HOST'S IO ONLY REPORTED ([`HOST_IO_REPORT_ONLY`] `on`, 470 T119) in the clone whose git common directory is `common`; a
// record that does not read is `off`, the rule before the knob.
#[must_use]
pub fn host_io_report_only(common: &Path) -> bool {
    value(&clone_of(common), HOST_IO_REPORT_ONLY).is_ok_and(|v| v == "on")
}

// A seconds knob's value ([`CHECK_TIER_WAIT_S`], [`LAND_TIER_WAIT_S`]); a knob that is none of seconds reads 0.
//
// # Errors
// [`value`]'s.
pub fn seconds(common: &Path, name: &str) -> Result<u64, String> {
    let state = value(&clone_of(common), name)?;
    Ok(state.parse().unwrap_or_default())
}

// GUARD_EDIT_OK: feature 477 T344 - the whole-number knobs' reader (run-follow-depth, run-follow-cap)
// A whole-number knob's value ([`RUN_FOLLOW_DEPTH`], [`RUN_FOLLOW_CAP`]), read as [`seconds`] reads.
//
// # Errors
// [`value`]'s.
pub fn whole(common: &Path, name: &str) -> Result<u64, String> {
    seconds(common, name)
}

// THE BUILDER COUNT RECORDED IN THE CLONE HOLDING `at` (461 T161; `make builders-set N= REASON=`), any tree of it: its value, the
// knob's default where the record has none. None where `at` is in no git tree or the record does not read - each reader then keeps
// its own default (`builder_queue::BUILDERS`, `builder_pool::CAP`). Spawns no git, as [`common_of`] does not.
#[must_use]
pub fn builders_at(at: &Path) -> Option<usize> {
    let common = common_of(at)?;
    value(&clone_of(&common), BUILDER_COUNT).ok()?.parse().ok()
}

// THE POOL'S SPARE TREES RECORDED IN THE CLONE HOLDING `at` (499 T89, [`TREE_SPARE`]), read as [`builders_at`] reads its count:
// None where `at` is in no git tree or the record does not read, the caller keeping `builder_pool::SPARE`.
#[must_use]
pub fn tree_spare_at(at: &Path) -> Option<usize> {
    let common = common_of(at)?;
    value(&clone_of(&common), TREE_SPARE).ok()?.parse().ok()
}

// A checks knob's make targets, in order ([`CHECK_TIER_CHECKS`], [`LAND_TIER_CHECKS`]).
//
// # Errors
// [`value`]'s.
pub fn targets(common: &Path, name: &str) -> Result<Vec<String>, String> {
    let state = value(&clone_of(common), name)?;
    Ok(state.split(' ').map(str::to_owned).collect())
}

// `HAND_IN_BASE` GIVEN IN THE ENVIRONMENT IS REFUSED (plan D19), naming the command that sets the knob: `var` is the variable's
// value where a command still got one. Before T130 it was the knob itself, and a value on one command line reached one process.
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

// THE ONE PAIR OF VALUES REFUSED TOGETHER (461 T134, plan D18): `start-base` = `develop` with `hand-in-base` = `origin`, refused
// whichever of the two is set second (the default `hand-in-base` is `origin`, so `develop` is set after `staged`). A tree started
// at `develop` rests on work `develop` holds and `origin/main` may lack, so its hand-in goes onto `staging`; with the hand-in on
// `origin/main` every other tree's work would skip the tiers. Why `name` = `to` is refused beside the other knob, none where it is not.
// GUARD_EDIT_OK: feature 461 T134 - a new operation, the set-time refusal of start-base develop with hand-in-base origin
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

// GUARD_EDIT_OK: feature 489 T08 - adding an operation, a knob's setting read whole
// The knob `name`'s entry in the clone `clone`'s record, where one was set: its `state`, `why`, `who` and `utc` (489 T08: the
// validation switch's lines name its reason and age). None where the record does not read or holds no entry.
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
