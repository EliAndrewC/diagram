// GUARD_EDIT_OK: feature 467 T23 - fixing a guard: the guard-file list in one place, read by the guard and by make builder-done
// THE GUARD-FILE LIST BY NAME (467 T23): which paths are guard files, wherever they stand. `guard_file_hooks` reads it (its `held`
// adds that a path in scratch is none) and so does the gate's `make builder-done`, whose commit is no tool call a hook could hold to
// its `GUARD_EDIT_OK:` line. WHY HERE: the gate's crates may not read the guard's binary crate (`check guard-deps`), so the gate held
// a copy of this rule, and the copy drifted - it freed a guard source under a `tests/` directory whose name holds a space, which the
// guard held (its test rule: `/tests/` then no space to the end).

use std::sync::LazyLock;

use fancy_regex::Regex;

fn re(pattern: &str) -> Regex {
    crate::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

fn hit(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

static HOOK_SCRIPT: LazyLock<Regex> = LazyLock::new(|| re(r"/scripts/.*-hooks\.sh$"));
static HELD_SUITE: LazyLock<Regex> = LazyLock::new(|| re(r"/tests/hooks/test-.*-hooks\.sh$"));
// The guards' own sources (T229, ask:449-guard-sources-held): every file under the `src/` of a crate of `rust/guard/` - the leaf, its seven families (494 T41, 501 T46, 501 T94), the shared pieces - (the `.rs` and the data files the guards read) but the test files, each crate's manifest, the dispatcher script and (451 T169) `scripts/hooks/l7r-hook`, the launcher every hook entry of the settings calls, which chooses the dispatcher the settings' commands chose before.
static GUARD_SOURCE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(/rust/guard/(?:[a-z_]+/){0,2}src/.+|/rust/guard/(?:[a-z_]+/){0,2}Cargo\.toml|/scripts/hooks/(?:l7r-guard\.sh|l7r-hook))$",
    )
});
static GUARD_TEST: LazyLock<Regex> = LazyLock::new(|| re(r"(/tests\.rs|/tests/[^ ]*)$"));

// A guard's source: a file under the `src/` of a crate of `rust/guard/` (not its `tests.rs` or a `tests/` directory), such a crate's `Cargo.toml`, `scripts/hooks/l7r-guard.sh`, `scripts/hooks/l7r-hook`.
#[must_use]
pub fn source(file: &str) -> bool {
    hit(&GUARD_SOURCE, file) && !hit(&GUARD_TEST, file)
}

// A guard file by its name alone, wherever it stands - the whole of `guard_file_hooks::held` before 451 T87. A path in a tree is
// asked with a leading `/` (`/Makefile`).
#[must_use]
pub fn named(file: &str) -> bool {
    let guarded = file.ends_with("/Makefile")
        || hit(&HOOK_SCRIPT, file)
        || file.ends_with("/.claude/settings.json")
        || file.ends_with("/tests/rolls.py")
        || file.ends_with("/docs/settings/switches.json")
        || file.ends_with("/docs/settings/work-budget.json");
    (guarded && !hit(&HELD_SUITE, file)) || source(file)
}

// WHERE A GUARD'S MODULE STANDS (494 T41, 501 T46, 501 T94): the family crates `l7r_guard` was split into, the shared crates that hold guards the gate
// reads (`event_log` since 497 T93, `set_down` since 499 T90; `queue` held both until then), and the guard crate's own directory, where
// every guard stood before: a change or a commit of then still names it. The one list the suite selection, the bench, the lane's attribution and the audit register read; each held a copy
// until the split.
pub const MODULE_DIRS: [&str; 12] = [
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
