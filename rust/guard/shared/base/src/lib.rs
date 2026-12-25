// What the guards' hooks and the gate's crates both read, at the bottom of the shared crates: text, JSON, regexes, dates, hashes,
// processes, the environment, the shell's shape, the escape rule, the session, the guard log and the builder pool's registry. It
// builds on none of the other shared crates.

pub mod arena;
pub mod blocked;
pub mod builder_pool;
pub mod change_kind;
pub mod cited_url;
pub mod diff;
pub mod difflib;
pub mod env;
pub mod escape;
pub mod held;

pub mod harness;
pub mod html_text;
pub mod iso;
pub mod kept_file;
pub mod kept_text;
pub mod kept_tree;
pub mod layout;
pub mod light_builds;
pub mod listed;
pub mod log;
pub mod make;
pub mod names;
pub mod number_ranges;
pub mod once;
pub mod os_lock;
pub mod pids;
pub mod plan_text;
pub mod poll;
pub mod py_text;
pub mod pyjson;
pub mod regex;
pub mod session;
pub mod settings;
pub mod sha1;
pub mod sha256;
pub mod shape;
pub mod signal;
pub mod soft_cap;
pub mod spawn;
pub mod spelled;
pub mod state;
pub mod tempdir;
#[cfg(any(test, feature = "testkit"))]
pub mod testkit;
pub mod tool;
pub mod tooling_home;
pub mod transcript;
pub mod typed_cost;
pub mod untracked;
pub mod url_host;
pub mod usage;
pub mod wait;
pub mod work_base;

// The suites' tooling the gate's `registry` tests read: what a Python file imports and quotes.
pub mod suite_tools {
    pub mod pylex;
}
