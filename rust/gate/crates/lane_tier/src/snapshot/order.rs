// The order a promotion's checks run in: the quick ones first, then the ones that can compile, each kind by what it takes, the shortest
// first. Nobody lists it. A check's time is read in the lane's own log ([`median`]), and whether it can compile from what its command
// calls ([`compiles`]), so a check added to `check-tier-checks` finds its place by itself.
//
// A check that can compile, or that runs crates' tests, is never a quick one however short its runs were: `rust-changed` has had a median
// under a minute and then a run of 14. The log of past runs would say nothing of a new check, so the command is read instead: `make -n`
// prints what the check would run. A script of ours that it names is read too, with the scripts that one names. What cannot be read counts
// as able to compile: a wrong guess then makes a check late, and never puts a compile before the quick ones.
//
// A check with no run yet goes first of its kind, and takes its place from the next run on.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

use super::{command, Tier};
use crate::tier::lines;

// PROCESS: GATE_PREFLIGHT_FIRST.promotion_cheap_first - GUESS
// How many of its last runs a check's median is taken over.
const LAST: usize = 20;

// The words that a command which compiles, or runs crates' tests, holds one of: cargo itself, and the `karo-gate` commands that start it.
const COMPILING: [&str; 4] = ["cargo", "rust", "building-maps", "hamlet"];

// The tool's launcher. Its text names cargo, but the tier's tree compiles no tool: it runs `develop`'s kept ones.
const LAUNCHER: &str = "karo-gate.sh";

// A run's checks in their order.
pub(super) struct Order {
    pub quick: Vec<String>,
    pub slow: Vec<String>,
}

// The order of `checks` on a snapshot whose tree is `tree`.
// PROCESS: GATE_PREFLIGHT_FIRST.promotion_cheap_first
pub(super) fn of(t: &Tier, tree: &Path, checks: &[String]) -> Order {
    let own = lines(t.common);
    let mut placed: Vec<(f64, &String)> = checks.iter().map(|c| (median(&own, c), c)).collect();
    // a stable sort: checks alike stay as the setting names them
    placed.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (slow, quick) = placed
        .into_iter()
        .map(|(_, c)| c.clone())
        .partition(|c| compiles(tree, c));
    Order { quick, slow }
}

// The check a target asks, its first word: `rust-changed RUST_OWN=<sha>` is a run of `rust-changed`.
fn name(target: &str) -> &str {
    target.split_whitespace().next().unwrap_or_default()
}

// The median minutes of the check `target` over its [`LAST`] runs in the tier's lines `own`; below every time where it has none.
fn median(own: &[Value], target: &str) -> f64 {
    let mut took: Vec<f64> = own
        .iter()
        .rev()
        .filter(|l| l["event"] == "run")
        .flat_map(|l| l["checks"].as_array().into_iter().flatten())
        .filter(|c| c["target"].as_str().map(name) == Some(name(target)))
        .filter_map(|c| c["minutes"].as_f64())
        .take(LAST)
        .collect();
    took.sort_by(f64::total_cmp);
    match took.len() {
        0 => -1.0,
        n => f64::midpoint(took[(n - 1) / 2], took[n / 2]),
    }
}

// Whether the check `target` can compile, or run crates' tests, in `tree`.
fn compiles(tree: &Path, target: &str) -> bool {
    let printed = karo_gate_core::spawn::output(command(tree, target).arg("-n"));
    let Some(out) = printed.ok().filter(|o| o.status.success()) else {
        return true;
    };
    calls(
        tree,
        &String::from_utf8_lossy(&out.stdout),
        &mut BTreeSet::new(),
    )
}

// Whether the shell text `text` holds a word of [`COMPILING`], or names a script of `tree` that does or that cannot be read. Its
// comment lines are left out. `seen`: the scripts read already.
fn calls(tree: &Path, text: &str, seen: &mut BTreeSet<String>) -> bool {
    let lines = text.lines().filter(|l| !l.trim_start().starts_with('#'));
    let words: Vec<&str> = lines
        .flat_map(|l| l.split(|c: char| !(c.is_alphanumeric() || "-_./".contains(c))))
        .collect();
    if words
        .iter()
        .any(|w| COMPILING.contains(&w.rsplit('/').next().unwrap_or_default()))
    {
        return true;
    }
    words
        .iter()
        .filter(|w| w.ends_with(".sh") && !w.ends_with(LAUNCHER))
        .any(|w| {
            // `$root/scripts/x.sh` leaves `root/scripts/x.sh`: the path from the tree's own directory on
            let from = ["scripts/", "tests/"]
                .iter()
                .filter_map(|d| w.find(d))
                .min();
            let path = &w[from.unwrap_or(0)..];
            seen.insert(path.to_owned())
                && std::fs::read_to_string(tree.join(path.trim_start_matches('/')))
                    .map_or(true, |script| calls(tree, &script, seen))
        })
}
