// A shared module as a guard's own source (feature 467 T38): 467 T36 changed `l7r_tree_walk::tree::program`, which the make-only, readme,
// gate-write and event-log guards read, and `make hooks-changed` ran none of their suites (147, 87, 47 and 25 cases, green by
// hand 2026-12-01) - their keys moved, their hooks did not. A changed file of a shared module (`rust/guard/shared/<piece>/src/<m>.rs` or
// under `<m>/`, its tests left out) names `m`, and a guard is selected where its own module's code reads `m` - read at the top
// module (`tree`, not `tree::program`), comments and tests left out: a doubt runs the suite, the safe side.
//
// DIRECT READERS ONLY, measured 2026-12-01 over the tree at 879921e9b1: the closure through the shared modules that read `m` in
// turn reaches `log` and `session` from every module tried (`tree`, `spelled`, `tiers`, `make`, `shape`) and selects 55 of the 60
// guard modules, the full run this tier exists to avoid; the direct readers are 14 to 16 for `tree`, `spelled`, `make` and
// `shape`, 4 for `tiers`. A reader reached only through another shared module is the crates' tests' at this tier, as the Rust
// behind a launcher is, and every suite runs at the develop-to-main promotion.
//
// KEPT, measured 2026-12-02 (467 T49): no promotion's full run of 115 since 461 T182 (9 since T38) was red in a guard module's
// suite, so none slipped through an indirect reader; don't widen to the closure without one (`docs/process/process-decisions.md`, "make
// hooks-changed keeps a shared module's direct readers").

use std::path::Path;

// The shared crates' directory, each crate a piece of it (494 T40).
const SHARED: &str = "rust/guard/shared/";

// A module's tests: a `tests` directory or a `tests.rs` below its top.
fn is_test(parts: &[&str]) -> bool {
    parts.iter().any(|p| *p == "tests" || *p == "tests.rs")
}

// The top module a changed path of a shared crate belongs to: none for the crate root, its guards (`module_of` selects those by
// name), a module's tests, or a file that is no Rust.
fn module(path: &str) -> Option<&str> {
    let (_, inside) = path.strip_prefix(SHARED)?.split_once('/')?;
    let rest = inside.strip_prefix("src/")?;
    let parts: Vec<&str> = rest.split('/').collect();
    let top = parts[0].strip_suffix(".rs").unwrap_or(parts[0]);
    let kept = std::path::Path::new(rest)
        .extension()
        .is_some_and(|e| e == "rs")
        && !is_test(&parts[1..])
        && !top.is_empty()
        && top != "lib"
        && top != "guards";
    kept.then_some(top)
}

// The Rust code under `at` (a file, or a directory walked whole, its tests left out), its line comments left out.
fn code(at: &Path, out: &mut String) {
    let name = at.file_name().map(|n| n.to_string_lossy().into_owned());
    if is_test(&[name.as_deref().unwrap_or_default()]) {
        return;
    }
    if at.is_dir() {
        let mut entries: Vec<_> = std::fs::read_dir(at)
            .map(|d| d.flatten().map(|e| e.path()).collect())
            .unwrap_or_default();
        entries.sort();
        for e in entries {
            code(&e, out);
        }
    } else if at.extension().is_some_and(|e| e == "rs") {
        let text = std::fs::read_to_string(at).unwrap_or_default();
        for line in text.lines().filter(|l| !l.trim_start().starts_with("//")) {
            out.push_str(line);
            out.push('\n');
        }
    }
}

// The shared modules the `changed` paths name, sorted and once each.
#[must_use]
pub(super) fn named(changed: &[String]) -> Vec<String> {
    let mut names: Vec<String> = changed
        .iter()
        .filter_map(|p| module(p))
        .map(str::to_owned)
        .collect();
    names.sort();
    names.dedup();
    names
}

// The guard's own module `entries` (repository paths, files or directories) read one of the `names` modules by a path through the
// shared crates: `crate::m` (a guard of a shared crate), `l7r_<piece>::m`, or a `{...}` group naming it. Every shared crate is named
// (499 T97): the walk and the checks' rounds left `l7r_records` as `l7r_tree_walk` and `l7r_check_rounds`, the event log and the set-down guard
// `l7r_queue` as `l7r_event_log` (497 T93) and `l7r_set_down` (499 T90), and a reader through a crate left out selected none of its suites.
#[must_use]
pub(super) fn read_by(root: &Path, entries: &[String], names: &[String]) -> bool {
    if names.is_empty() {
        return false;
    }
    let mut text = String::new();
    for e in entries {
        code(&root.join(e), &mut text);
    }
    let alt: Vec<String> = names
        .iter()
        .map(|n| fancy_regex::escape(n).into_owned())
        .collect();
    let alt = alt.join("|");
    let pattern = format!(
        r"\b(?:crate|l7r_(?:base|records|tree_walk|check_rounds|hooks|lane|queue|event_log|set_down))::(?:\{{[^}}]*\b(?:{alt})\b|(?:{alt})\b)"
    );
    l7r_base::regex::build(&pattern).is_ok_and(|re| re.is_match(&text).unwrap_or(false))
}
