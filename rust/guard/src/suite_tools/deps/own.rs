// `l7r-guard deps --own <changed-paths file> <guard>...` (feature 461 T182; the GM 2026-11-29: "if we do change a hook, then we
// should rerun the tests for that specific hook ... we certainly don't need to run all 72 every time"): the guards among those
// named whose OWN sources a delta changed, one a line - the correctness tier's suite selection (`make hooks-changed`).
//
// The freshness key (`deps --keys`) holds a suite to everything it reaches, the guard and gate binaries' whole sources among
// them, so nearly every task moved nearly every key: a promotion re-ran 34 to 136 suites (measured 2026-11-29 from the hook-suite
// Phase lines under make=check-tier). Here a suite is selected by its hook's own sources alone:
//
// - the hook itself: a file of `scripts/` or `tests/hooks/` with the guard's name (a ported guard's shim link among them);
// - its suite: `tests/hooks/test-<stem>.sh`, or a shard `test-<stem>.<k>.sh`;
// - its Rust module, under `rust/guard/src/guards/` or a shared crate's `rust/guard/shared/<piece>/src/guards/`: the entry whose name is the guard's
//   words (`pool-idle-hooks.sh`: `pool_idle`) followed by `_` or `.rs` - its `.rs`, its directory, a resource beside it. A
//   longer module sharing the words (`gate_write_hooks` for `gate-hooks.sh`) selects it too: an over-run, the safe side;
// - a helper or fixture under `scripts/` or `tests/hooks/` that is no roster hook and no suite: the guards whose hook or suite
//   files name it;
// - a module of a shared crate its Rust module's code reads directly (`crate::m`, `l7r_<piece>::m`; `own/readers.rs`, 467 T38:
//   467 T36's `l7r_records::tree::program` ran none of its four readers' suites);
// - the harness every suite runs under (`hookrun.sh`, `guard-shim.sh`): every guard;
// - a shell source the suite's key holds (`Tree::key_paths`, 464 T74): a helper reached only through another helper, and every
//   `scripts/` file and the Makefile for `sync-with-main.sh`, whose suite copies them into its fixtures - the tier writes the hooks
//   stamp only where no suite whose key moved went unrun, and these two moved on most shell edits.
//
// A roster hook that another suite names (`l7r-gate.sh`, the launcher nearly every suite calls) selects only its own suite (and
// `sync-with-main.sh`'s, as any `scripts/` file does): the Rust behind a launcher is the crates' tests' at this tier, and every suite runs at the develop-to-main promotion.
// GUARD_EDIT_OK: feature 461 T182 - the own-source selection of the correctness tier's hook suites

use std::fmt::Write as _;
use std::path::Path;

use super::Tree;
use crate::protocol::Reply;

// The harness every suite runs under: a change to it selects every suite.
const HARNESS: [&str; 2] = ["hookrun.sh", "guard-shim.sh"];
// Where a ported guard's Rust module lives.
const MODULES: [&str; 3] = [
    "rust/guard/src/guards/",
    "rust/guard/shared/hooks/src/guards/",
    "rust/guard/shared/queue/src/guards/",
];
// Where a hook, its suite and its helpers live.
const HOOK_DIRS: [&str; 2] = ["scripts/", "tests/hooks/"];

pub(super) fn stem(guard: &str) -> &str {
    guard
        .strip_suffix(".sh")
        .or_else(|| guard.strip_suffix(".py"))
        .unwrap_or(guard)
}

fn base(name: &str) -> &str {
    name.rsplit('/').next().unwrap_or(name)
}

// `name` is `test-<stem>.sh` or `test-<stem>.<digits>.sh`.
pub(super) fn suite_of(name: &str, stem: &str) -> bool {
    let Some(rest) = name
        .strip_prefix("test-")
        .and_then(|r| r.strip_prefix(stem))
        .and_then(|r| r.strip_suffix(".sh"))
    else {
        return false;
    };
    rest.is_empty()
        || rest
            .strip_prefix('.')
            .is_some_and(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()))
}

fn module_of(path: &str, guard: &str) -> bool {
    let snake = stem(guard).replace('-', "_");
    let words = snake.strip_suffix("_hooks").unwrap_or(&snake);
    MODULES.iter().any(|dir| {
        path.strip_prefix(dir)
            .and_then(|rest| rest.split('/').next())
            .is_some_and(|entry| {
                entry == format!("{words}.rs") || entry.starts_with(&format!("{words}_"))
            })
    })
}

// The entries of `guard`'s Rust module under `root` (its `.rs`, its directory, a longer module sharing its words), by repository path.
fn module_entries(root: &Path, guard: &str) -> Vec<String> {
    MODULES
        .iter()
        .flat_map(|dir| {
            std::fs::read_dir(root.join(dir))
                .map(|d| d.flatten().collect::<Vec<_>>())
                .unwrap_or_default()
                .into_iter()
                .map(move |e| format!("{dir}{}", e.file_name().to_string_lossy()))
        })
        .filter(|p| module_of(p, guard))
        .collect()
}

// The texts of `guard`'s hook files and suite files under `root`.
fn texts(root: &Path, guard: &str) -> String {
    let mut out = String::new();
    for dir in ["scripts", "scripts/hooks", "scripts/gates", "tests/hooks"] {
        out.push_str(&std::fs::read_to_string(root.join(dir).join(guard)).unwrap_or_default());
    }
    let entries = std::fs::read_dir(root.join("tests/hooks"))
        .map(|d| d.flatten().collect::<Vec<_>>())
        .unwrap_or_default();
    for e in entries {
        if suite_of(&e.file_name().to_string_lossy(), stem(guard)) {
            out.push_str(&std::fs::read_to_string(e.path()).unwrap_or_default());
        }
    }
    out
}

// The guards of `guards` (kept in their order) whose own sources (the module's doc) the repository-relative `changed` touch.
#[must_use]
pub(super) fn select(tree: &Tree, changed: &[String], guards: &[String]) -> Vec<String> {
    let root = tree.root.as_path();
    let in_hook_dirs = |p: &str| HOOK_DIRS.iter().any(|d| p.starts_with(d));
    let own = |p: &str, g: &str| {
        (in_hook_dirs(p) && base(p) == g)
            || (p.starts_with("tests/hooks/") && suite_of(base(p), stem(g)))
            || module_of(p, g)
    };
    let harness = changed
        .iter()
        .any(|p| p.starts_with("tests/hooks/") && HARNESS.contains(&base(p)));
    // a helper or fixture: under the hook directories, owned by no guard as its own, not a suite, not a roster hook
    let helpers: Vec<&str> = changed
        .iter()
        .map(String::as_str)
        .filter(|p| in_hook_dirs(p) && !base(p).is_empty() && !base(p).starts_with("test-"))
        .filter(|p| !guards.iter().any(|g| own(p, g)))
        .map(base)
        .collect();
    // 467 T38: a shared module its direct readers' own source
    let shared = readers::named(changed);
    guards
        .iter()
        .filter(|g| {
            harness
                || changed.iter().any(|p| own(p, g))
                || (!helpers.is_empty() && {
                    let t = texts(root, g);
                    helpers.iter().any(|h| t.contains(h))
                })
                || {
                    // 464 T74: a shell source its key holds - a helper reached through another, a scripts/ file the held suite copies -
                    // so a suite the tier leaves unrun moved its key by Rust alone
                    let held = tree.key_paths(g);
                    changed.iter().any(|p| held.contains(p))
                }
                || readers::read_by(root, &module_entries(root, g), &shared)
        })
        .cloned()
        .collect()
}

// `deps --own <list> <guard>...`: the paths read from `list`, one a line, and the selected guards printed one a line.
#[must_use]
pub(super) fn cli(tree: &Tree, list: &str, guards: &[String]) -> Reply {
    let Ok(text) = std::fs::read_to_string(list) else {
        return Reply {
            stdout: String::new(),
            stderr: format!("l7r-guard deps --own: cannot read the changed paths file {list}\n"),
            code: 2,
        };
    };
    let changed: Vec<String> = text
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect();
    let stdout = select(tree, &changed, guards)
        .iter()
        .fold(String::new(), |mut out, g| {
            let _ = writeln!(out, "{g}");
            out
        });
    Reply {
        stdout,
        stderr: String::new(),
        code: 0,
    }
}

mod readers;

#[cfg(test)]
mod tests;
