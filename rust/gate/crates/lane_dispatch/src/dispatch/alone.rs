// ONE TREE, ONE LAUNCHED BUILDER (477 T556): the runner launches a builder into a pool tree by two paths - a batch's fix-up or the
// correctness tier's repair (`super::builder::send_as`) and the run list's sweep (`super::run`, its resume too) - each running `make
// builder-brief`, which hands back the tree a task already holds. Neither asked whether a builder already worked there, so a repair
// both paths briefed ran twice: on 2026-12-15 lane-486's fix-up r530 ran as two `claude -p` on b6 at once, the batch step's
// (pid 4127475, started 05:27:30Z) and the run list's (pid 4177026, briefed from 05:26:53Z, started 05:27:44Z), both working one
// tree; r531 again at ~06:30Z, and r526 was briefed again with a builder on it. Each launch now takes the pool's turn
// (`l7r_gate_task_tree::builder_tree::lock`) and, holding it, reads the launches recorded in [`FILE`]: where one into the same tree
// still lives ([`agent::lives`]: its pid, its marker in its environment) it is refused, saying which; else the builder is started
// and recorded before the turn is given back, so the second of two launches always reads the first.
//
// LABELS: the record is the runner's own file, not the lane's log (a DECISION, unmeasured): the log's dispatch line is written
// after the start, outside the turn, and a fix-up's after its `owed` line - read there, the race stays open. A builder the
// session dispatched as a subagent has no process of its own to read, and is `make builder-brief`'s to refuse (477 T484), not
// this record's.

use std::io::Write as _;
use std::path::Path;

use l7r_lane::lane_wake::launched;
use serde_json::json;

use super::Sent;

// The runner's record of the builders it launched into pool trees, one JSON line a launch, in the agents' directory (its reader
// `l7r_lane::lane_wake::launched`, which `make builder-brief` and the builder dispatch guard ask too, 477 T611).
pub const FILE: &str = launched::FILE;

// GUESS knob: the tenths of a second a launch waits for the pool's turn before it says it waits (it waits on, `turn::lock`).
// PROCESS: GUESS
pub const TRIES: u32 = 50;

// Why a launch started no builder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unstarted {
    // A live builder the runner launched already works the tree: which, in words, and when it was launched (its record's `utc`,
    // 489 T60: `super::run::launch` reads whose hold the tree's is by it).
    Worked(String, String),
    // The start itself failed (`super::start_said`'s words).
    Failed(String),
}

// THE LAUNCH (the module's doc): `cmd` started in the pool tree `tree` with marker `marker` under the pool's turn, its prompt
// `prompt` its input (`super::start_fed`, 477 T586) and `account` its account (499 T26: a key account's name recorded on its line,
// which its spend is counted by, `super::account::spend`), unless a builder the runner launched there still lives.
//
// # Errors
//
// [`Unstarted::Worked`] where one does; [`Unstarted::Failed`] where the start failed.
pub fn start(
    common: &Path,
    tree: &Path,
    marker: &str,
    cmd: &[String],
    (prompt, account): (&str, &super::account::Chosen),
) -> Result<Sent, Unstarted> {
    let _turn = l7r_gate_task_tree::builder_tree::lock(common, TRIES);
    let file = launched::path(common);
    if let Some((w, at)) = working(&file, Path::new("/proc"), tree) {
        return Err(Unstarted::Worked(w, at));
    }
    let sent = super::start_fed(common, tree, marker, cmd, (prompt, account))
        .map_err(Unstarted::Failed)?;
    let now = l7r_gate_core::record::repo::utc_now();
    let mut line = json!({"utc": now, "tree": tree.to_string_lossy(), "pid": sent.pid, "marker": marker, "agent_log": sent.log.to_string_lossy()});
    if account.keyed() {
        line["account"] = json!(account.name);
    }
    // the start made the agents' directory; a record that cannot be written leaves this launch unguarded, never unstarted
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
        .and_then(|mut f| f.write_all(format!("{line}\n").as_bytes()));
    Ok(sent)
}

// The words naming the last launch [`FILE`] at `file` records into `tree` whose builder still lives under `proc`, and its `utc`;
// none where none does.
#[must_use]
pub fn working(file: &Path, proc: &Path, tree: &Path) -> Option<(String, String)> {
    let l = launched::working(file, proc, tree)?;
    let said = format!(
        "a builder already works {}: pid {} ({}, launched {}, its output {}) - a second there is the double launch of 477 T556",
        tree.display(),
        l.pid,
        l.marker,
        l.utc,
        l.agent_log
    );
    Some((said, l.utc))
}
