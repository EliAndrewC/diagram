// NOTHING COMPILES IN A LIGHT BUILDER'S TREE: a light tree (`l7r_base::builder_pool::is_light`) has no build cache and is for documents and
// comments. A builder that holds one is refused cargo, rustc and each make target that builds ([`BUILDS`], held to the Makefile by a
// test), and the refusal says what to run instead. This is the first of three layers: the compiling steps of `l7r-gate rust` refuse there
// too (`rust/gate/crates/rustc/src/rustc/light.rs`), and the tool wrappers run a kept build and make none (`scripts/gates/l7r-gate.sh`), so
// a command this reading misses still compiles nothing. There is no escape: code is a Rust builder's, and the hand-in gives it the task
// with the work kept.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use l7r_base::make::{invoked, POS};
use l7r_base::shape::{strip_heredocs, strip_quotes};

// The make targets that build: a recipe that runs a compiling step of `l7r-gate rust`, an engine, the hook suites or cargo itself, or a
// target that runs one of those. `builder-checks` and `format` are not among them: the first compiles nothing over comments and documents.
// Nor is `comment-form-fix`, whose `rust base` prints a commit.
pub(crate) const BUILDS: [&str; 32] = [
    "building-programs",
    "closing-checks",
    "cohort",
    "compound",
    "counters-inert",
    "crate-checks",
    "done",
    "guard-messages",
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

static CARGO: LazyLock<Option<Regex>> =
    LazyLock::new(|| l7r_base::regex::build(&format!(r"{POS}\\?(?:\S*/)?(cargo|rustc)\b")).ok());

// What `cmd` runs that builds: `make <target>`, `cargo` or `rustc`; none for a mention.
pub(crate) fn builds(cmd: &str) -> Option<String> {
    let target = invoked(cmd)
        .into_iter()
        .find(|t| BUILDS.contains(&t.as_str()));
    target.map(|t| format!("make {t}")).or_else(|| {
        let clean = strip_quotes(&strip_heredocs(cmd));
        let found = CARGO.as_ref()?.captures(&clean).ok()??;
        Some(found.get(1)?.as_str().to_owned())
    })
}

// The refusal of `what` in the light tree `tree`.
pub(crate) fn refusal(what: &str, tree: &Path) -> String {
    format!(
        "BLOCKED (builder-confine): `{what}` compiles, and {} is a light tree, where nothing does. Check documents and comments with `make builder-checks CRATE=\"<crate>\"`. Where the task needs code, or a measurement needs a build, run `make builder-done` as it stands: it keeps the work and gives the task to a Rust builder. A process-decision conversion instead files the code change with `make task-add` and leaves it out.",
        tree.display()
    )
}
