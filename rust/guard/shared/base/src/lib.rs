// The base of what the guard's hooks and the gate's crates both read (one of the nine shared crates; 494 T40 split it from `l7r_shared`): text,
// JSON, regexes, dates, hashes, processes, the environment, the shell's shape, the escape rule, the session, the guard log and the
// builder pool's registry. It builds on none of the other eight.

// GUARD_EDIT_OK: feature 502 T26 - adding an operation, the waiting tools' freed memory given back
pub mod arena;
pub mod blocked;
// GUARD_EDIT_OK: feature 451 T285 - adding an operation, the builder pool's registry
pub mod builder_pool;
// GUARD_EDIT_OK: feature 477 T348 - adding an operation, the kind tag's reader moved down from the gate's core for the run list's follow limits
pub mod change_kind;
pub mod cited_url;
pub mod difflib;
pub mod env;
pub mod escape;
// GUARD_EDIT_OK: feature 467 T23 - fixing a guard: the guard-file list in one place, read by the guard and by make builder-done
pub mod guard_files;
// GUARD_EDIT_OK: feature 462 T564 - adding an operation, one file reader held across the gate's crates in one call
pub mod held;
// GUARD_EDIT_OK: feature 495 T51 - adding an operation, the one reading of the workflow harness's frame on an agent's prompt
pub mod harness;
pub mod html_text;
pub mod iso;
// GUARD_EDIT_OK: feature 494 T39 - items of the queue, the lane and the checks moved to lower modules, no behavior changed
pub mod kept_file;
// GUARD_EDIT_OK: feature 463 T002 - adding an operation, the one layout resolver (plan D2)
pub mod layout;
pub mod listed;
pub mod log;
pub mod make;
// GUARD_EDIT_OK: feature 489 T76 - adding an operation, the live memory limit the sampler writes and the build slots read
pub mod mem_limit;
pub mod memuse;
// GUARD_EDIT_OK: feature 494 T39 - items of the queue, the lane and the checks moved to lower modules, no behavior changed
pub mod names;
pub mod once;
pub mod pids;
pub mod plan_text;
// GUARD_EDIT_OK: feature 477 T679 - adding an operation, the tests' shared poll-until wait
pub mod poll;
pub mod py_text;
pub mod pyjson;
pub mod regex;
pub mod session;
// GUARD_EDIT_OK: feature 477 T174 - adding an operation, a settings record missing from a tree of this project said, not read as unset
pub mod settings;
pub mod sha1;
pub mod sha256;
pub mod shape;
// GUARD_EDIT_OK: feature 468 T190 - adding an operation, the one signal guard every kill(2) site shares
pub mod signal;
// GUARD_EDIT_OK: feature 494 T39 - items of the queue, the lane and the checks moved to lower modules, no behavior changed
pub mod soft_cap;
pub mod spawn;
pub mod spelled;
pub mod state;
pub mod tempdir;
#[cfg(any(test, feature = "test-env"))]
pub mod testkit;
pub mod tool;
// GUARD_EDIT_OK: feature 496 T17 - adding an operation, the one path function of the tooling home and its move
pub mod tooling_home;
pub mod transcript;
// GUARD_EDIT_OK: feature 502 T21 - adding an operation, the one reader of the files git does not track
pub mod untracked;
pub mod url_host;
pub mod usage;
pub mod wait;

// The suites' tooling the gate's `registry` tests read: what a Python file imports and quotes.
pub mod suite_tools {
    pub mod pylex;
}
