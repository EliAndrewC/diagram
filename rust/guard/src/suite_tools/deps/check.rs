// `karo-guard deps --check`: what the derivation must say of the real tree, a step of `make static`. The fixtures in `tests.rs` hold how a
// dependency is followed; this holds that, over the suites as they stand, it still reaches what it must and stops where it should. A
// derivation that stopped following the graph would leave a broken suite unrun, and nothing else would say so.

use std::collections::{BTreeMap, BTreeSet};

use super::Tree;

const HELD: &str = "sync-with-main.sh";

// What the suite held to the whole of `scripts/` must hold: the gate's launcher and the guards' log library, and what it copies from
// outside the index.
const HELD_READS: [&str; 5] = [
    "karo-gate.sh",
    "guardlog.sh",
    ".tooling/affects.json",
    "rust/gate/crates/checks/tool-registry.json",
    "Makefile",
];

// How many shards `test-karo-gate` is split into.
// PROCESS: HOOK_SUITES_RUN_BY_CHANGE.derivation_tested
const GATE_SHARDS: usize = 6;

// The widest reach any shared helper has, and `guardlog.sh`'s, as a share of the suites (a number of 100). Each floor stands between two
// reaches: the derivation's of 2026-12-26 (74 and 37 of 82 suites) and what is left once no helper
// is followed (3 and 2). A share and not a count, so that a suite added or retired alone does not turn it red.
// PROCESS: HOOK_SUITES_RUN_BY_CHANGE.derivation_tested
const WIDEST_FLOOR: usize = 75;
// PROCESS: HOOK_SUITES_RUN_BY_CHANGE.derivation_tested
const LOG_FLOOR: usize = 33;

const FOLLOW: &str = "the derivation (rust/guard/src/suite_tools/deps.rs) no longer follows what the suite reads, so a change there would leave the suite unrun: mend the derivation, or this rule where the suite truly reads it no more";

// Each `wanted` name that `guard`'s dependencies lack.
fn unheld(tree: &Tree, guard: &str, wanted: &[&str]) -> Vec<String> {
    let deps = tree.deps_for(guard);
    wanted
        .iter()
        .filter(|w| !deps.iter().any(|d| d == *w))
        .map(|w| format!("{guard}: its dependencies do not hold {w} - {FOLLOW}"))
        .collect()
}

// `guard`, where its dependencies are `most` or more though it reads a part of the tree alone.
fn overheld(tree: &Tree, guard: &str, most: usize) -> Option<String> {
    let n = tree.deps_for(guard).len();
    (n >= most).then(|| format!("{guard}: it is held to {n} of the {} files indexed, so every shell edit moves its key - a `scripts/*.sh` or `scripts/*.py` written in it, even in a check's label, reads as a glob of the whole tree: write it another way", tree.index.len()))
}

// How many of the suites reach each shared helper, a split suite by any of its shards.
fn reaches(tree: &Tree, suites: &BTreeSet<String>) -> BTreeMap<String, usize> {
    let mut out: BTreeMap<String, usize> = tree.shared.iter().map(|h| (h.clone(), 0)).collect();
    for guard in suites {
        for name in tree.key_names(guard) {
            if let Some(n) = out.get_mut(&name) {
                *n += 1;
            }
        }
    }
    out
}

// The widely shared helpers that reach fewer of the suites than their floor.
fn under_floor(tree: &Tree) -> Vec<String> {
    let suites = tree.suites();
    let reach = reaches(tree, &suites);
    let widest = reach.values().max().copied().unwrap_or(0);
    let log = reach.get("guardlog.sh").copied().unwrap_or(0);
    let floors = [
        ("the most widely shared helper", widest, WIDEST_FLOOR),
        ("guardlog.sh", log, LOG_FLOOR),
    ];
    floors
        .iter()
        .filter(|(_, n, floor)| suites.is_empty() || n * 100 < suites.len() * floor)
        .map(|(what, n, floor)| format!("{what}: {n} of the {} suites reach it, under the floor of {floor} in 100 - {FOLLOW}", suites.len()))
        .collect()
}

// PROCESS: HOOK_SUITES_RUN_BY_CHANGE.derivation_tested
pub(super) fn problems(tree: &Tree) -> Vec<String> {
    let mut out = unheld(tree, HELD, &HELD_READS);
    let held = tree.deps_for(HELD).len();
    if held <= 20 {
        out.push(format!(
            "{HELD}: it is held to {held} files, where its suite copies the whole of scripts/ - {FOLLOW}"
        ));
    }
    out.extend(unheld(tree, "claims-gate.sh", &["guardlog.sh"]));
    out.extend(overheld(tree, "claims-gate.sh", tree.index.len()));
    let own = ["record-edit-hooks.sh", "test-record-edit-hooks.sh"];
    out.extend(unheld(tree, own[0], &own));
    for shard in 1..=GATE_SHARDS {
        let name = format!("test-karo-gate.{shard}.sh");
        out.extend(overheld(tree, &name, tree.index.len() / 2));
    }
    // read from the disk and not from the index, so that a file the index lost is named too
    for path in super::every_file(&tree.scripts.join("hooks/lib")) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let helper = matches!(super::suffix(&name), "py" | "sh");
        if helper && !tree.shared.iter().any(|s| *s == name) {
            out.push(format!(
                "scripts/hooks/lib/{name}: no helper that a guard's suite is followed through - {FOLLOW}"
            ));
        }
    }
    out.extend(under_floor(tree));
    if tree.rust_inputs("karo-guard.sh").is_empty() {
        out.push(format!(
            "karo-guard.sh: its suite drives the guard and is keyed by none of its sources - {FOLLOW}"
        ));
    }
    out
}
