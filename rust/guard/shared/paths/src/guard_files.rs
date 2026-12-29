// Which paths are guard files, by name alone, wherever they stand. `guard_file_hooks` reads this list to hold an edit, and `make
// builder-done` reads it because its commit is no tool call that a hook could hold to a stated reason. It stands in this crate
// because the gate's crates may not depend on the guard's binary, and a second copy there would drift from this one.

use fancy_regex::Regex;
use karo_project::Kept;
use karo_text::regex::Lazy;

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// Every edit and read asks these of its path, so each is built only for a path that could match.
static HOOK_SCRIPT: Lazy = Lazy::new(
    |f| f.ends_with("-hooks.sh"),
    || re(r"/scripts/.*-hooks\.sh$"),
);
static HELD_SUITE: Lazy = Lazy::new(
    |f| f.ends_with("-hooks.sh"),
    || re(r"/tests/hooks/test-.*-hooks\.sh$"),
);
// The guards' own sources: every file under the `src/` of a crate of `rust/guard/`, data files included, but the test files; each
// crate's manifest; the two dispatcher scripts; and `karo-hook`, the launcher that every hook entry of the settings calls.
static GUARD_SOURCE: Lazy = Lazy::new(
    |f| f.contains("/rust/guard/") || f.contains("/scripts/hooks/karo-"),
    || {
        re(
            r"(/rust/guard/(?:[a-z_]+/){0,2}src/.+|/rust/guard/(?:[a-z_]+/){0,2}Cargo\.toml|/scripts/hooks/(?:karo-guard\.sh|karo-kept\.sh|karo-hook))$",
        )
    },
);
static GUARD_TEST: Lazy = Lazy::new(
    |f| f.contains("/tests"),
    || re(r"(/tests\.rs|/tests/[^ ]*)$"),
);

// PROCESS: GUARD_EDIT_STATES_REASON.files_held
// A guard's source: a file under the `src/` of a crate of `rust/guard/` (not its `tests.rs`, nor a file under a `tests/`
// directory, unless its path holds a space after `/tests/`), such a crate's `Cargo.toml`, `scripts/hooks/karo-guard.sh`,
// `scripts/hooks/karo-kept.sh`, `scripts/hooks/karo-hook`.
#[must_use]
pub fn source(file: &str) -> bool {
    (GUARD_SOURCE.is_match(file) || projects_own(file)) && !GUARD_TEST.is_match(file)
}

// The folder of the project's own guards, which its names give.
#[must_use]
pub fn own_folder() -> Option<&'static str> {
    karo_project::here().folder("guards")
}

// The folders whose sources are held as guards: the project's own guards, and the libraries they judge by, which its names list. A rule
// that a guard refuses by could else be loosened there with no reason stated.
pub fn own_folders() -> impl Iterator<Item = &'static str> {
    let libraries = karo_project::here().list("guard-libraries");
    own_folder().into_iter().chain(libraries)
}

// Whether `file` is a source or the manifest of one of [`own_folders`], as [`GUARD_SOURCE`] has it of the tools'.
fn projects_own(file: &str) -> bool {
    own_folders().any(|own| {
        file.split_once(own).is_some_and(|(above, rest)| {
            above.ends_with('/') && (rest.starts_with("/src/") || rest == "/Cargo.toml")
        })
    })
}

// Whether `file` is the project's table of time budgets, by any path it has had.
#[must_use]
pub fn budgets(file: &str) -> bool {
    budgets_name().is_some_and(|name| karo_text::settings_dir::is_file(file, name))
}

// The file name of that table; none for a project that names no table.
#[must_use]
pub fn budgets_name() -> Option<&'static str> {
    karo_project::here()
        .file("budget-table")?
        .rsplit('/')
        .next()
}

// PROCESS: GUARD_EDIT_STATES_REASON.files_held
// A guard file by its name alone, wherever it stands; that a scratch path is none is `guard_file_hooks::held`'s to add. A path
// within a tree is asked with a leading `/` (`/Makefile`).
#[must_use]
pub fn named(file: &str) -> bool {
    let guarded = karo_text::makefile::top_of(file).is_some()
        || HOOK_SCRIPT.is_match(file)
        || file.ends_with("/.claude/settings.json")
        || file.ends_with("/tests/rolls.py")
        // the list of the guards a project hands over: a line taken out turns one off
        || file.ends_with("/.settings/project/guards.toml")
        || ["switches.toml", "work-budget.json"]
            .iter()
            .any(|name| karo_text::settings_dir::is_file(file, name))
        || budgets(file);
    (guarded && !HELD_SUITE.is_match(file)) || source(file)
}

// Where the guard files stand in a tree, for a look by git, which `named` then picks from. Each is a path git knows, none behind a link,
// since git reports nothing for a file behind one. A `Makefile` below the root is under none: no tree has one, and a look for it anywhere
// takes git three times as long.
const PLACES: &[&str] = &[
    "Makefile",
    "rust/guard",
    "scripts",
    ".claude/settings.json",
    "tests/rolls.py",
    karo_text::settings_dir::NEW,
];

// [`PLACES`], and last the project's own guards, their libraries and its table of time budgets, which its settings name.
#[must_use]
pub fn places() -> &'static [&'static str] {
    static ALL: Kept<Vec<&str>> = Kept::new(|| {
        let budgets = karo_project::here().file("budget-table");
        let own = own_folders().chain(budgets);
        PLACES.iter().copied().chain(own).collect()
    });
    &ALL
}

// Every directory of the tools a guard's module may stand in: the family crates, the shared crates that hold guards the gate reads, and
// two where guards stood before, the binary's own directory and `queue`, so that an older commit still names its guard.
const MODULE_DIRS: &[&str] = &[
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

// [`MODULE_DIRS`], and last that of the project's own guards. The suite selection, the bench, the lane's attribution and the audit register
// all read this one list.
#[must_use]
pub fn module_dirs() -> &'static [String] {
    static ALL: Kept<Vec<String>> = Kept::new(|| {
        let own = own_folder().map(|own| format!("{own}/src/guards/"));
        let tools = MODULE_DIRS.iter().map(|dir| (*dir).to_owned());
        tools.chain(own).collect()
    });
    &ALL
}

#[cfg(test)]
mod tests;
