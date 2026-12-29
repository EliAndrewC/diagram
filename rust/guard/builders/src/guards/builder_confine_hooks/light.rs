// NOTHING COMPILES IN A LIGHT BUILDER'S TREE: a light tree (`karo_text::builder_pool::is_light`) has no build cache and is for documents and
// comments. A builder that holds one is refused cargo, rustc and each make target that builds ([`BUILDS`], held to the Makefile by a
// test), and the refusal says what to run instead. This is the first of three layers: the compiling steps of `karo-gate rust` refuse there
// too (`rust/gate/crates/rustc/src/rustc/light.rs`), and the tool wrappers run a kept build and make none (`scripts/gates/karo-gate.sh`), so
// a command this reading misses still compiles nothing. There is no escape: code is a Rust builder's, and the hand-in gives it the task
// with the work kept.

use std::path::Path;

use karo_base::light_builds::BUILDS;
use karo_base::make::{invoked, DIRS, POS};
use karo_text::regex::Lazy;
use karo_text::shape::{strip_heredocs, strip_quotes};

// Asked of every builder's command, so built only for one that names either.
static CARGO: Lazy = Lazy::new(
    |t| t.contains("cargo") || t.contains("rustc"),
    || {
        let pattern = format!(r"{POS}\\?{DIRS}(cargo|rustc)(?:\W|$)");
        karo_text::regex::build(&pattern).unwrap_or_else(|e| unreachable!("{pattern}: {e}"))
    },
);

// PROCESS: LIGHT_BUILDER_COMPILES_NOTHING.nothing_compiles_there
// What `cmd` runs that builds: `make <target>`, `cargo` or `rustc`; none for a mention.
pub(crate) fn builds(cmd: &str) -> Option<String> {
    let target = invoked(cmd)
        .into_iter()
        .find(|t| BUILDS.contains(&t.as_str()));
    target.map(|t| format!("make {t}")).or_else(|| {
        let clean = strip_quotes(&strip_heredocs(cmd));
        let found = CARGO.captures(&clean)?;
        Some(found.get(1)?.as_str().to_owned())
    })
}

// The refusal of `what` in the light tree `tree`.
pub(crate) fn refusal(what: &str, tree: &Path) -> String {
    format!(
        "BLOCKED (builder-confine): `{what}` compiles, and {} is a light tree, where nothing does. Check documents and comments with `make builder-checks CRATE=\"<crate>\"`. Where the task needs code, or a measurement needs a build, run `make builder-done` as it stands; with no work, or documents alone, run none and report `RUNNER: a Rust builder takes it`. Either keeps the work and gives the task to a Rust builder. A process-decision conversion instead files the code change with `make task-add` and leaves it out.",
        tree.display()
    )
}

#[cfg(test)]
mod tests {
    use super::{builds, CARGO};

    // A hook call is a process of its own, so a command that names neither cargo nor rustc builds no pattern here.
    // Asserts LIGHT_BUILDER_COMPILES_NOTHING.nothing_compiles_there.
    #[test]
    fn the_cargo_pattern_is_built_only_for_a_command_that_names_it() {
        for cmd in ["ls -la docs", "make format", "git status"] {
            assert!(CARGO.on(cmd).is_none() && builds(cmd).is_none(), "{cmd}");
        }
        assert_eq!(builds("cd a && \\cargo test").as_deref(), Some("cargo"));
        assert_eq!(builds("nice /x/rustc b.rs").as_deref(), Some("rustc"));
        assert_eq!(builds("ls cargo"), None);
        // a path bound to a name is no run, and a run after it still is
        assert_eq!(builds("CARGO=/x/cargo RUSTC=/x/rustc ls a"), None);
        assert_eq!(
            builds("RUSTC=/x/rustc /x/cargo b").as_deref(),
            Some("cargo")
        );
    }
}
