// The make targets a light builder's tree refuses, where nothing compiles ([`l7r_text::builder_pool::is_light`]). The guard on a builder's
// commands refuses them (`rust/guard/builders/src/guards/builder_confine_hooks/light.rs`, whose test holds the list to the Makefile),
// and the brief's tests hold what a light tree's brief and checklists name against it
// (`rust/gate/crates/task_brief/src/builder_brief/tests/light.rs`). Both read this one list, or a builder could be sent to a command
// that is then refused.

// The make targets that build: a recipe that runs a compiling step of `l7r-gate rust`, an engine, the hook suites or cargo itself, or a
// target that runs one of those. `builder-checks` and `format` are not among them: the first compiles nothing over comments and documents.
// Nor is `comment-form-fix`, whose `rust base` prints a commit, or `guard-messages`, whose suite runs there on develop's kept guard
// (`tests/hooks/guard-shim.sh`).
// PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.nothing_compiles_there
pub const BUILDS: [&str; 31] = [
    "building-programs",
    "closing-checks",
    "cohort",
    "compound",
    "counters-inert",
    "crate-checks",
    "done",
    "hamlet",
    "hooks-changed",
    "hooks-test",
    "idle-tests",
    "lint-changed",
    "lint-fix",
    "map",
    "maps",
    "notes-census",
    "pack-audit",
    "page-lit",
    "picture-diff",
    "quick",
    "render-sync",
    "rust-changed",
    "rust-compiles",
    "rust-recheck",
    "rust-test",
    "seeds",
    "sheet-render",
    "size-table",
    "static",
    "test-times",
    "under-load",
];
