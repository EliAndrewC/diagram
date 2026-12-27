// Which paths are guard files, by name alone, wherever they stand. `guard_file_hooks` reads this list to hold an edit, and `make
// builder-done` reads it because its commit is no tool call that a hook could hold to a stated reason. It stands in this crate
// because the gate's crates may not depend on the guard's binary, and a second copy there would drift from this one.

use std::sync::LazyLock;

use fancy_regex::Regex;

fn re(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

fn hit(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

static HOOK_SCRIPT: LazyLock<Regex> = LazyLock::new(|| re(r"/scripts/.*-hooks\.sh$"));
static HELD_SUITE: LazyLock<Regex> = LazyLock::new(|| re(r"/tests/hooks/test-.*-hooks\.sh$"));
// The guards' own sources: every file under the `src/` of a crate of `rust/guard/`, data files included, but the test files; each
// crate's manifest; the two dispatcher scripts; and `l7r-hook`, the launcher that every hook entry of the settings calls.
static GUARD_SOURCE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(/rust/guard/(?:[a-z_]+/){0,2}src/.+|/rust/guard/(?:[a-z_]+/){0,2}Cargo\.toml|/scripts/hooks/(?:l7r-guard\.sh|l7r-kept\.sh|l7r-hook))$",
    )
});
static GUARD_TEST: LazyLock<Regex> = LazyLock::new(|| re(r"(/tests\.rs|/tests/[^ ]*)$"));

// PROCESS: GUARD_EDIT_STATES_REASON.files_held
// A guard's source: a file under the `src/` of a crate of `rust/guard/` (not its `tests.rs`, nor a file under a `tests/`
// directory, unless its path holds a space after `/tests/`), such a crate's `Cargo.toml`, `scripts/hooks/l7r-guard.sh`,
// `scripts/hooks/l7r-kept.sh`, `scripts/hooks/l7r-hook`.
#[must_use]
pub fn source(file: &str) -> bool {
    hit(&GUARD_SOURCE, file) && !hit(&GUARD_TEST, file)
}

// PROCESS: GUARD_EDIT_STATES_REASON.files_held
// A guard file by its name alone, wherever it stands; that a scratch path is none is `guard_file_hooks::held`'s to add. A path
// within a tree is asked with a leading `/` (`/Makefile`).
#[must_use]
pub fn named(file: &str) -> bool {
    let guarded = l7r_text::makefile::top_of(file).is_some()
        || hit(&HOOK_SCRIPT, file)
        || file.ends_with("/.claude/settings.json")
        || file.ends_with("/tests/rolls.py")
        || ["switches.toml", "work-budget.json"]
            .iter()
            .any(|name| l7r_text::settings_dir::is_file(file, name));
    (guarded && !hit(&HELD_SUITE, file)) || source(file)
}

// Where the guard files stand in a tree, for a look by git, which `named` then picks from. Each is a path git knows, none behind a link,
// since git reports nothing for a file behind one. A `Makefile` below the root is under none: no tree has one, and a look for it anywhere
// takes git three times as long.
pub const PLACES: &[&str] = &[
    "Makefile",
    "rust/guard",
    "scripts",
    ".claude/settings.json",
    "tests/rolls.py",
    l7r_text::settings_dir::NEW,
    l7r_text::settings_dir::WORK_BUDGET,
];

// Every directory a guard's module may stand in: the family crates, the shared crates that hold guards the gate reads, and two
// where guards stood before, the binary's own directory and `queue`, so that an older commit still names its guard. The suite
// selection, the bench, the lane's attribution and the audit register all read this one list.
pub const MODULE_DIRS: &[&str] = &[
    "rust/guard/run_state/src/guards/",
    "rust/guard/command_rules/src/guards/",
    "rust/guard/upkeep/src/guards/",
    "rust/guard/session/src/guards/",
    "rust/guard/builders/src/guards/",
    "rust/guard/questions/src/guards/",
    "rust/guard/tree_rules/src/guards/",
    "rust/guard/shared/hooks/src/guards/",
    "rust/guard/shared/event_log/src/guards/",
    "rust/guard/shared/queue/src/guards/",
    "rust/guard/shared/set_down/src/guards/",
    "rust/guard/src/guards/",
];

#[cfg(test)]
mod tests;
