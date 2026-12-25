// THE COORDINATOR'S FILING ONTO `staging` AT ONCE. A box and plan stub that `make task-add` leaves uncommitted in the coordinator's tree
// wait for a later `make file-staged`, which commits a plan.md only where its sole change is the new boxes' sections (`land`'s
// `file_staged/sections.rs`). Beside any other plan.md change the box would reach `staging` and the stub stay behind; the box's
// builder, briefed off `staging`, would then write its section in a tree holding no stub, and the stub would land beside it later, to
// be merged by hand.
//
// So at `hand-in-base` `staged` a filing kept in the coordinator's tree or a paperwork dispatch's (`task_add::coordinator::at_staged`)
// commits what it wrote, and only that, on the tree's HEAD: its box and its stub, or a new task's own file, laid onto HEAD's text by the
// tier review carry's [`super::own::commit`], so another writer's uncommitted edit of the same files stays in the tree. It then files
// that HEAD onto `staging` by `land --file-staged` with `COMMITTED=1` (by ref, nothing else committed). The box and its stub reach
// `staging` together, before any builder is briefed on the box, and the builder's section takes the stub's place (`land`'s
// `hand_in/plan/stubs.rs`). Where the commit cannot be made, or the filing onto `staging` is refused, the reply names the command that
// does it.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use l7r_gate_core::program::{answering, LAND};
use l7r_gate_core::Reply;
use l7r_gate_reviews::reviews::clone_kept;
use l7r_gate_task_add::task_add::wrote::Wrote;

use super::own;

// `l7r-gate task-add <args>` (`make task-add`), its title `TASK_TITLE`: the task crate's filing, then at `staged` in the
// coordinator's tree its commit and filing ([`filed`]).
#[must_use]
pub fn task_add(args: &[String], cwd: &Path) -> Reply {
    let title = std::env::var("TASK_TITLE").unwrap_or_default();
    let (said, wrote) = l7r_gate_task_add::task_add::cli_kind_wrote(args, cwd, &title);
    let root = l7r_gate_task_base::place::repo_root(cwd);
    let staged = l7r_gate_task_add::task_add::coordinator::at_staged(&root);
    // The lane's program, which answers the task program's `lane-step` here, has no `land`, so the program that has it is asked.
    let gate = answering(&std::env::current_exe().unwrap_or_default(), LAND);
    filed(&root, (said, wrote), staged, &gate)
}

// A filing's reply and what it wrote, committed alone on `root`'s HEAD and filed onto `staging` through the gate binary `gate`
// where it was kept and `staged` (the coordinator's or a paperwork tree at `staged`); else the reply as it stands.
// PROCESS: COORDINATOR_ONLY_ORCHESTRATES.task_filed_at_once
#[must_use]
pub fn filed(root: &Path, (mut said, wrote): (Reply, Wrote), staged: bool, gate: &Path) -> Reply {
    if said.code != 0 || !staged {
        return said;
    }
    let mut own = own::Wrote::default();
    for (path, text) in wrote.inserted {
        own.add(root, &path, text);
    }
    for m in wrote.moved {
        own.moved(root, m);
    }
    // The id the filing names (`task-add: T05 filed in ...`, or `folded into T05 - ...` of a note), for its commit's subject.
    let id = said
        .stdout
        .lines()
        .filter_map(|l| l.strip_prefix("task-add: "))
        .find_map(|l| {
            let filed = l.split_once(" filed in ").map(|(id, _)| id.to_owned());
            let note = l
                .strip_prefix("folded into ")
                .and_then(|l| l.split_once(" - "));
            filed.or_else(|| note.map(|(id, _)| format!("a note in {id}")))
        })
        .unwrap_or_else(|| "a task".to_owned());
    let tree = match l7r_gate_task_base::paperwork_tree::of(root) {
        Some(_) => "a paperwork tree",
        None => "the coordinator's tree",
    };
    let message =
        format!("{id} filed from {tree} with its plan stub, onto staging at once (477 T542)");
    let kept = match own::commit(root, &own, &message) {
        Ok(Some(sha)) => {
            let _ = writeln!(said.stdout, "task-add: {id} committed alone on {tree}'s HEAD as {sha} (477 T542), another writer's edit left in the tree");
            clone_kept::keep(root, &sha)
        }
        Ok(None) => return said,
        Err(why) => {
            let _ = writeln!(said.stderr, "task-add: {id} is written but NOT committed ({why}) - file it with make file-staged MSG=\"{message}\" before its builder is briefed (477 T542)");
            said.code = 1;
            return said;
        }
    };
    onto_staging(said, kept, &format!("task-add: {id}"), root, gate)
}

// `root`'s HEAD filed onto `staging` through the gate binary `gate`, nothing else committed, and said after `said`: `kept` is the ref of
// the commit just made there, `what` opens the line of a filing that did not take it.
pub(super) fn onto_staging(
    said: Reply,
    kept: Option<String>,
    what: &str,
    root: &Path,
    gate: &Path,
) -> Reply {
    let mut land = Command::new(gate);
    land.args(["land", "--file-staged"])
        .env("COMMITTED", "1")
        .env_remove("MSG")
        .env_remove("FILES")
        .current_dir(root);
    let ran = l7r_gate_core::spawn::output(&mut land);
    // a filing that stopped on another commit of the tree files this one alone, and drops its ref
    let alone = kept.is_some_and(|k| !clone_kept::stands(root, &k));
    answered(said, ran, alone, (what, root, gate))
}

// The reply `said` with what the filing `ran` came to for `what`: filed where it succeeded, or `alone` where it stopped on the
// tree's other work and filed `what`'s own commit by itself; else the command that files it.
fn answered(
    mut said: Reply,
    ran: std::io::Result<std::process::Output>,
    alone: bool,
    (what, root, gate): (&str, &Path, &Path),
) -> Reply {
    match ran {
        Ok(o) if o.status.success() || alone => {
            said.stdout.push_str(&String::from_utf8_lossy(&o.stdout));
            // what stopped, or is still kept
            said.stderr.push_str(&String::from_utf8_lossy(&o.stderr));
        }
        ran => {
            let out = ran.map_or_else(
                |e| format!("{} could not run: {e}\n", gate.display()),
                |o| {
                    format!(
                        "{}{}",
                        String::from_utf8_lossy(&o.stdout),
                        String::from_utf8_lossy(&o.stderr)
                    )
                },
            );
            let _ = writeln!(said.stderr, "{out}{what} is committed but NOT filed onto staging - run in {}: make file-staged COMMITTED=1 (477 T542)", root.display());
            said.code = 1;
        }
    }
    said
}

#[cfg(test)]
mod tests;
