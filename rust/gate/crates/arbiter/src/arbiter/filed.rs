// A RULING FILED BY ITS OWN COMMAND (499 T82): a ruling's row written into the coordinator's tree at `hand-in-base` `staged` is
// committed and filed onto `staging` at once by `make file-staged`'s door (`land --file-staged`, its `MSG` the ruling's and its `FILES`
// the feature's `arbiter.jsonl`), as `make task-add` files its box (477 T542); a filing that fails is said with the command that
// does it. A plan review's row, written in the builder's tree that holds its task (494 T63), goes in with that builder's hand-in. WHY:
// on 2026-12-21 the ruling on `ask:491-t19-dropped-e2e` stood uncommitted in specs/491-fast-tests/arbiter.jsonl beside a filing that
// replayed the tree's commits, kept the tree behind `staging` and held the coordinator's Stop three times from ~04:50Z to ~05:05Z.

use std::path::Path;
use std::process::Command;

use l7r_base::builder_pool::Base;
use l7r_base::layout::Layout;

// Whether `tree` is the coordinator's tree of its layout, filings going to `staging`.
fn at_staged(tree: &Path) -> bool {
    let canon = |p: &Path| std::fs::canonicalize(p).ok();
    Layout::of(tree).is_some_and(|l| {
        canon(&l.coordinator()).is_some_and(|c| canon(tree) == Some(c))
            && l7r_lane::tiers::hand_in_base(l.common()) == Ok(Base::Staged)
    })
}

// The line said of the ruling on `trigger` recorded in the feature directory `d`: its row filed through the gate's launcher
// under its tree, or none where `d`'s tree is no coordinator's at `staged` or the row stands committed.
pub(super) fn row_filed(d: &Path, trigger: &str) -> String {
    let tree = d.ancestors().nth(2).unwrap_or(d);
    filed_by(d, tree, trigger, &tree.join("scripts/gates/l7r-gate.sh"))
}

// [`row_filed`] with the gate's launcher `gate`.
pub(super) fn filed_by(d: &Path, tree: &Path, trigger: &str, gate: &Path) -> String {
    let name = d.file_name().map(|n| n.to_string_lossy().into_owned());
    let rel = format!("specs/{}/arbiter.jsonl", name.unwrap_or_default());
    let changed =
        l7r_check_rounds::checks::git_stdout(tree, &["status", "--porcelain", "--", &rel]);
    if changed.is_empty() || !at_staged(tree) {
        return String::new();
    }
    let msg = format!("arbiter: the ruling on {trigger} recorded (499 T82)");
    let ran = Command::new(gate)
        .args(["land", "--file-staged"])
        .env("MSG", &msg)
        .env("FILES", &rel)
        .env_remove("COMMITTED")
        .current_dir(tree)
        .output();
    match ran {
        Ok(o) if o.status.success() => {
            let out = String::from_utf8_lossy(&o.stdout);
            let first = out.lines().next().unwrap_or_default();
            format!("arbiter-ruled: its row filed onto staging (499 T82) - {first}\n")
        }
        ran => {
            let why = ran.map_or_else(
                |e| format!("{} could not run: {e}", gate.display()),
                |o| String::from_utf8_lossy(&o.stderr).trim().to_owned(),
            );
            format!(
                "arbiter-ruled: its row is written but NOT filed onto staging ({why}) - run in {}: make file-staged MSG=\"{msg}\" FILES=\"{rel}\"\n",
                tree.display()
            )
        }
    }
}

#[cfg(test)]
mod tests;
