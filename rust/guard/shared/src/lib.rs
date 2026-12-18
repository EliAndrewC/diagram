// What every guard reads, ported from `scripts/hooks/lib/` (feature 449 T003, plan D5-D6): the shell's shape (`hm_shape.py`'s
// heredoc and quote stripping), the escape rule (`hm_escape.py`), the session's facts read once a process, and the guard log
// (`guardlog.sh`), written in today's format.

pub mod attempts;
// GUARD_EDIT_OK: feature 470 T108 - adding an operation, the handout's base refusal recorded for the pool-idle Stop
pub mod base_refused;
pub mod blocked;
// GUARD_EDIT_OK: feature 461 T231 - adding an operation, the builder count the sampler steps
pub mod builder_auto;
// GUARD_EDIT_OK: feature 451 T334 - adding an operation, the builder brief's marker
pub mod builder_brief;
// GUARD_EDIT_OK: feature 451 T285 - adding an operation, the builder pool's registry
pub mod builder_pool;
// GUARD_EDIT_OK: feature 451 T313 - adding an operation, the builders' queue
pub mod builder_queue;
// GUARD_EDIT_OK: feature 477 T348 - adding an operation, the kind tag's reader moved down from the gate's core for the run list's follow limits
pub mod change_kind;
pub mod checks;
pub mod cited_url;
// GUARD_EDIT_OK: feature 477 T133 - adding an operation, the handout's refusal for the clone's own commits recorded for the pool-idle Stop
pub mod clone_refused;
pub mod consulted;
pub mod context;
// GUARD_EDIT_OK: feature 462 T626 - adding an operation, the coordinator's kept files the guard and file-staged share
pub mod coordinator;
pub mod difflib;
pub mod env;
pub mod escape;
// GUARD_EDIT_OK: feature 467 T23 - fixing a guard: the guard-file list in one place, read by the guard and by make builder-done
pub mod guard_files;
// GUARD_EDIT_OK: feature 470 T157 - adding an operation, the handout's refusal decided once for make builder-tree and the pool-idle Stop
pub mod handout;
// GUARD_EDIT_OK: feature 470 T59 - adding an operation, the coordinator handover record (its Stop rule and make coordinator-handover)
pub mod handover;
// GUARD_EDIT_OK: feature 462 T564 - adding an operation, one file reader held across the gate's crates in one call
pub mod held;
pub mod html_text;
pub mod iso;
// GUARD_EDIT_OK: feature 461 T152 - adding an operation, the lane's recorded hold (make lane-hold, make lane-release, the Stop rule)
pub mod lane_hold;
// GUARD_EDIT_OK: feature 477 T750 - adding an operation, a recorded hold or pause read as a deliberate stop
pub mod deliberate;
// GUARD_EDIT_OK: feature 461 T63 - the lane's computed states, one reading the lane crate and the Stop rule share
pub mod lane_log;
// GUARD_EDIT_OK: feature 461 T20 - adding an operation, the lane's read mark (make lane-wait and the prompt hook)
pub mod lane_wake;
// GUARD_EDIT_OK: feature 494 T39 - items of the queue, the lane and the checks moved to lower modules, no behavior changed
pub mod kept_file;
// GUARD_EDIT_OK: feature 463 T002 - adding an operation, the one layout resolver (plan D2)
pub mod layout;
pub mod ledger;
pub mod listed;
pub mod log;
pub mod make;
// GUARD_EDIT_OK: feature 477 T697 - adding an operation, the map-work switch's reader
pub mod map_work;
// GUARD_EDIT_OK: feature 489 T76 - adding an operation, the live memory limit the sampler writes and the build slots read
pub mod mem_limit;
pub mod memuse;
// GUARD_EDIT_OK: feature 494 T39 - items of the queue, the lane and the checks moved to lower modules, no behavior changed
pub mod names;
pub mod once;
// GUARD_EDIT_OK: feature 470 T114 - adding an operation, the owed list's due rule shared with make lane-wait
pub mod owed_due;
pub mod parked;
pub mod pids;
pub mod plan_text;
// GUARD_EDIT_OK: feature 477 T679 - adding an operation, the tests' shared poll-until wait
pub mod poll;
// GUARD_EDIT_OK: feature 485 T02 - adding an operation, the procedure tag's reader (plan D1, D2)
pub mod procedure;
// GUARD_EDIT_OK: feature 468 T130 - adding an operation, the pool's hold for the GM's go (make pool-hold, the policy's skip)
pub mod pool_hold;
pub mod protocol;
pub mod py_text;
pub mod pyjson;
pub mod records;
pub mod regex;
// GUARD_EDIT_OK: feature 470 T158 - adding an operation, a SCHED_OK's pass kept until its pick changes, outside pool-hold.json
pub mod sched_pass;
pub mod session;
// GUARD_EDIT_OK: feature 477 T174 - adding an operation, a settings record missing from a tree of this project said, not read as unset
pub mod settings;
// GUARD_EDIT_OK: feature 494 T39 - items of the queue, the lane and the checks moved to lower modules, no behavior changed
pub mod repair_type;
pub mod sha1;
pub mod sha256;
pub mod shape;
// GUARD_EDIT_OK: feature 468 T190 - adding an operation, the one signal guard every kill(2) site shares
pub mod signal;
// GUARD_EDIT_OK: feature 494 T39 - items of the queue, the lane and the checks moved to lower modules, no behavior changed
pub mod soft_cap;
pub mod spawn;
pub mod speckit;
pub mod spelled;
pub mod state;
pub mod switches;
// GUARD_EDIT_OK: feature 494 T39 - items of the queue, the lane and the checks moved to lower modules, no behavior changed
pub mod task_refs;
pub mod tempdir;
pub mod tiers;
pub mod tool;
pub mod transcript;
pub mod tree;
pub mod url_host;
pub mod usage;
// GUARD_EDIT_OK: feature 489 T08 - adding an operation, the validation switch's reader
pub mod validation;
pub mod wait;
// GUARD_EDIT_OK: feature 477 T397 - adding an operation, the conditional waiter's conditions (make wait-for, make owe's WHEN=)
pub mod wait_for;

// The guards whose code the gate's crates call (feature 451 T58): the event log and its readers (`measure`, `arbiter`, `land`, `rustc`,
// `bundle`, `reviews`), the house style's corrections, the feature approval's form, the set-down's performance tasks and the conflict
// markers. Each is a guard of the guard's fixed order still, which names it through its own `guards` module.
pub mod guards {
    pub mod conflict_marker_hooks;
    pub mod event_log_hooks;
    pub mod feature_approval_hooks;
    pub mod house_style_hooks;
    pub mod set_down_hooks;
}

// The suites' tooling the gate's `registry` tests read: what a Python file imports and quotes.
pub mod suite_tools {
    pub mod pylex;
}
