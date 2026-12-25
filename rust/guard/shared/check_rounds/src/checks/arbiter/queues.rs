// The running page queues, whose own rounds on research pages the prompt's owed line and a batch made outside them leave to them (516 T67).
//
// A running queue is read as `l7r_gate_core::page_queue` reads it: `page-queue.running` in the pages tree's git directory, one line, the
// runner's pid and its run log, true only while that pid's command line holds the log. It is read again here because a guard builds on
// no gate crate. The run log names the sessions started, and `page-sessions/index.txt` the brief of each, whose path gives the feature.

use std::path::Path;

use l7r_base::state::field;
use l7r_records::features::spec_dir::feature_in;
use serde_json::Value;

use super::{common_dir, queue_of, record_round, Env};

// The running queues of a clone, each with its pages tree's name and one feature it works.
pub struct Queues(Vec<(String, String)>);

impl Queues {
    // Those of the clone `root` stands in, its processes read from the `/proc` that `env` names.
    #[must_use]
    pub fn of(root: &Path, env: Env) -> Self {
        let proc = env(l7r_lane_facts::agent::PROC_ENV);
        Self::read(
            &common_dir(root),
            Path::new(proc.as_deref().unwrap_or("/proc")),
        )
    }

    // Read from the common git directory `common` and `proc` (`/proc`).
    fn read(common: &Path, proc: &Path) -> Self {
        let index =
            std::fs::read_to_string(common.join("page-sessions/index.txt")).unwrap_or_default();
        let mut out = Vec::new();
        for at in std::fs::read_dir(common.join("worktrees"))
            .into_iter()
            .flatten()
            .flatten()
        {
            let Some(log) = running(&at.path(), proc) else {
                continue;
            };
            let queue = queue_of(&at.path());
            let said = std::fs::read_to_string(log).unwrap_or_default();
            let started = said.lines().filter_map(|l| {
                let sid = l.strip_prefix("started ")?.split(' ').next()?;
                let brief = index.lines().find_map(|l| l.strip_prefix(sid))?;
                // a continuation's brief stands in no feature: the session it goes on from gives it
                Some(feature_in(brief.trim())?.0.to_owned())
            });
            out.extend(started.map(|f| (queue.clone(), f)));
        }
        Self(out)
    }

    // Whether the owed `row` is a record round that a running queue rules: the queue its row names, or, for a row naming none (written
    // before rows did, or by a session in no pages tree), any running queue of its feature. Once that queue ends, the round is the session's.
    #[must_use]
    pub fn hold(&self, row: &Value) -> bool {
        let named = field(row, "queue");
        record_round(row)
            && self
                .0
                .iter()
                .any(|(q, f)| f == field(row, "feature") && (named.is_empty() || named == q))
    }
}

// The run log of the queue running in the tree whose git directory is `git`; None where none runs.
fn running(git: &Path, proc: &Path) -> Option<String> {
    let mark = std::fs::read_to_string(git.join("page-queue.running")).ok()?;
    let (pid, log) = mark.trim_end().split_once(' ')?;
    let argv = std::fs::read(proc.join(pid).join("cmdline")).ok()?;
    argv.split(|b| *b == 0)
        .any(|a| a == log.as_bytes())
        .then(|| log.to_owned())
}

#[cfg(test)]
mod tests;
