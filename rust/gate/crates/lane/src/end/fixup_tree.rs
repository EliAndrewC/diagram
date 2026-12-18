// AN ENDED BATCH'S FIX-UP TREE FREED (477 T636). A batch awaiting its fix-up has a pool tree held for that fix-up's builder, under
// every task of the batch (the fix-up's repair entry's `tasks`, `make builder-brief KIND=fixup`'s take). `make lane-end` ended the
// batch and left that hold standing: lane-551 was ended at 2026-12-16 15:18Z on `ask:lane-551-dead-attempt` while fix-up r573's tree
// `/diagram/.worktrees/b1` stayed held under the batch's 21-task name until the session released it by hand at ~16:0xZ - about 40
// minutes of a tree no builder used, while the builder count stood at 2 and repairs waited. Now the verb frees it.
//
// The trees freed are those the batch's last `fixup` line's repair holds: every task the entry names and no other (a tree one of the
// batch's tasks holds alone is that task's builder's, never the fix-up's; while one stands the fix-up's is left held and said, the
// pool's release freeing by task). Uncommitted work in it is KEPT FIRST, committed whole on its HEAD through a scratch index (as the pool's `pin.rs` keeps a parked task's work: `git stash create` takes no new file) at
// `refs/l7r/fixup-ended/<id>` ([`super::carry::KEPT`], where an arrived fix-up not carried is kept); a ref that already stands
// there is never moved, and the tree is then left held, said with why. The release is the pool's own hand release from the
// coordinator's tree (`watchdog::release`, as `make builder-tree-release` frees one), which refuses while its builder reads as at
// work there - a live fix-up builder keeps its tree, its refusal named in the `owed` line.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_shared::builder_pool::{self, Tree};
use serde_json::Value;

use crate::fixup_carry::KEPT;
use crate::log;

// The words the `owed` line adds for the trees batch `id`'s fix-up holds, its `lines` the batch's: each freed, its work kept, or why
// it is left held; "" where no fix-up was asked or no tree holds it. `release` frees one tree as the pool's hand release does.
pub(crate) fn freed(
    common: &Path,
    lines: &[Value],
    id: &str,
    release: &dyn Fn(&Path, &Tree) -> Reply,
) -> String {
    let own = |l: &&Value| l["event"] == "fixup" && l["batch"] == id;
    let Some(repair) = lines
        .iter()
        .rev()
        .find(own)
        .and_then(|l| l["repair"].as_str())
    else {
        return String::new();
    };
    let mut tasks = tasks_of(common, repair);
    tasks.sort();
    let mut said = String::new();
    let (held, others): (Vec<Tree>, Vec<Tree>) = builder_pool::read(common)
        .into_iter()
        .filter(|t| t.tasks.iter().any(|x| tasks.contains(x)))
        .partition(|t| {
            let mut theirs = t.tasks.clone();
            theirs.sort();
            theirs == tasks
        });
    // the pool's release frees every tree holding any of the tasks named: one another builder holds keeps the fix-up's held
    let others: Vec<String> = others
        .iter()
        .map(|t| t.tree.display().to_string())
        .collect();
    for t in held {
        let shown = t.tree.display();
        if !others.is_empty() {
            let _ = write!(said, "; its fix-up {repair}'s tree {shown} left held: {} also hold(s) some of its tasks, which its release would free - make builder-tree-release once that builder is done", others.join(", "));
            continue;
        }
        let kept = match keep(common, &t.tree, id) {
            Ok(kept) => kept,
            Err(why) => {
                let _ = write!(said, "; its fix-up {repair}'s tree {shown} left held: its uncommitted work could not be kept ({why}) - save it, then make builder-tree-release");
                continue;
            }
        };
        let r = release(common, &t);
        if r.code == 0 {
            let _ = write!(said, "; its fix-up {repair}'s tree {shown} freed{kept}");
        } else {
            let why = format!("{}{}", r.stderr, r.stdout);
            let why = why.lines().next().unwrap_or_default();
            let _ = write!(
                said,
                "; its fix-up {repair}'s tree {shown} left held{kept}: {why}"
            );
        }
    }
    said
}

// The tasks of the repair entry `repair` of the lane's `repairs.jsonl`, the last entry so named.
fn tasks_of(common: &Path, repair: &str) -> Vec<String> {
    let entries = log::lines_of(&common.join(log::DIR).join(crate::repairs::FILE));
    entries
        .iter()
        .rev()
        .find(|e| e["repair"] == repair)
        .and_then(|e| e["tasks"].as_array())
        .map(|a| {
            a.iter()
                .filter_map(|t| t.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

// `tree`'s uncommitted work kept at `refs/l7r/fixup-ended/<id>`, committed whole on its HEAD: the words saying where, "" where it
// holds none (or is gone from disk), or why it could not be kept.
fn keep(common: &Path, tree: &Path, id: &str) -> Result<String, String> {
    if !tree.is_dir() || crate::watchdog::heal::clean(tree) {
        return Ok(String::new());
    }
    let name = format!("{KEPT}{id}");
    let index = common
        .join(log::DIR)
        .join(format!("fixup-ended-{id}.index"));
    let message =
        format!("batch {id}'s fix-up's uncommitted work, kept by make lane-end (477 T636)");
    let run = |args: &[&str]| scratch(tree, &index, args);
    let commit = run(&["read-tree", "HEAD"])
        .and_then(|_| run(&["add", "-A"]))
        .and_then(|_| run(&["write-tree"]))
        .and_then(|t| run(&["commit-tree", &t, "-p", "HEAD", "-m", &message]));
    let _ = std::fs::remove_file(&index);
    let commit = commit?;
    // created only: a fix-up commit kept there by the carry is never moved
    run(&["update-ref", &name, &commit, ""])?;
    Ok(format!(
        " (its uncommitted work kept at {name}, {})",
        commit.get(..10).unwrap_or(&commit)
    ))
}

// `git <args>` in `tree` on the scratch index `index`: its stdout trimmed, or what failed.
fn scratch(tree: &Path, index: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = std::process::Command::new("git");
    cmd.arg("-C")
        .arg(tree)
        .env("GIT_INDEX_FILE", index)
        .args(args);
    // a git that could not start is the eager default: no closure no test can reach (477 T652's coverage repair)
    let (ok, out, err) = l7r_gate_core::spawn::output(&mut cmd).map_or(
        (false, String::new(), "could not be started".to_owned()),
        |o| {
            let err = String::from_utf8_lossy(&o.stderr);
            (
                o.status.success(),
                String::from_utf8_lossy(&o.stdout).trim().to_owned(),
                format!("exited {}: {}", o.status, err.trim()),
            )
        },
    );
    ok.then_some(out)
        .ok_or_else(|| format!("git {} {err}", args[0]))
}

#[cfg(test)]
mod tests;
