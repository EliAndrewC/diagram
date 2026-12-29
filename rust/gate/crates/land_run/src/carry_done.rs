// The landing carries its tasks' done commits before its first pass and its gate. A builder's work is one commit that `make
// builder-done` keeps under a ref; were carrying it a step by hand before `make land`, each task of a batch would cost a round
// trip, and a forgotten one would land its task without its code.
//
// What is carried is each done commit of the landing's tasks that HEAD does not hold (`karo_gate_task_tree::dones::to_carry`:
// known by the author's time and subject, which a cherry-pick keeps), once each, oldest first, through `make carry COMMIT=`'s own
// code ([`super::carry::cli`]: its conflict rules and its verified end, which deletes the done ref where it runs in the clone). A
// carry that does not end verified stops the landing, naming the commit and the command to run by hand; the carries before it
// stay in HEAD, verified, and are named. A task with no done ref carries nothing and writes no `carry` phase line.
//
// The place of the call ([`super::Land::land_groups`]) matters. It comes after the refusal of a cherry-pick still standing, which
// must be finished by hand first. It comes before the first pass, so that pass's refusals read the carried HEAD, and before the
// gate, since a write to the clone while its gate runs voids the gate ("tree moved").
//
// A lane batch carries only what its batch line named. The lane carries the batch's commits itself before `make land`, but the
// done refs are read live here, and a later hand-in may have moved a task's ref since the batch formed: carried too, it would
// land inside a batch that never named it. So under `KARO_LANE_BATCH` a commit is carried only where the batch's `batch` line in
// `karo-lane/lane.jsonl` (in the git common directory) names its sha, in full or shortened; the others keep their refs for a later
// batch, and are said. The line is read here, not through the lane crate, which builds on this one's neighbor `task`. A batch
// that no line names, or one a `landed` line ended (the variable exported by hand, or no log), is no lane batch, and everything
// waiting is carried.

use std::path::Path;

use super::{name_of, Land};

impl Land {
    // Each done commit of `tasks` the landing tree's HEAD lacks, carried oldest first; 0 where all carried (or none waits), else 2
    // with the stop said.
    pub(super) fn carry_done(&self, d: &Path, tasks: &[String]) -> Result<i32, String> {
        let mut waiting = karo_gate_task_tree::dones::to_carry(&self.root, &name_of(d), tasks)
            .map_err(|why| format!("land: {why}"))?;
        let batch = self.root.var("KARO_LANE_BATCH");
        if let Some(named) = batch_named(&self.root, &batch) {
            let (kept, left): (Vec<_>, Vec<_>) = waiting.into_iter().partition(|(sha, _)| {
                named
                    .iter()
                    .any(|n| !n.is_empty() && sha.starts_with(n.as_str()))
            });
            if !left.is_empty() {
                let shorts: Vec<String> = left
                    .iter()
                    .map(|(sha, _)| sha.chars().take(10).collect())
                    .collect();
                self.say(&format!(
                    "land: lane batch {batch}: left {} done commit(s) its batch line does not name, for a later batch (461 T52, D14): {}",
                    left.len(),
                    shorts.join(", ")
                ));
            }
            waiting = kept;
        }
        if waiting.is_empty() {
            return Ok(0);
        }
        self.phase("carry", || {
            self.say(&format!(
                "land: carrying {} done commit(s) of {} that HEAD does not hold, oldest first (451 T397)",
                waiting.len(),
                tasks.join(" ")
            ));
            let mut carried: Vec<String> = Vec::new();
            for (sha, refs) in &waiting {
                let said = super::carry::cli(&[String::new(), sha.clone()], &self.root);
                self.pass_through(&said);
                let short: String = sha.chars().take(10).collect();
                if said.code != 0 {
                    let before = Some(carried.join(", "))
                        .filter(|c| !c.is_empty())
                        .map_or_else(String::new, |c| format!("; carried before it, in HEAD and verified: {c}"));
                    self.warn(&format!(
                        "land: refused before anything ran - nothing landed, nothing ticked: the done commit {short} ({}) did not carry (the carry's lines above){before}. Finish it by hand - what the carry names above, then `make carry COMMIT={sha}`, which verifies it and ends its wait - then make land again",
                        refs.join(", ")
                    ));
                    return Ok(2);
                }
                carried.push(short);
            }
            Ok(0)
        })
    }
}

// The changes the last `batch` line of `batch` in `karo-lane/lane.jsonl` names. None where `batch` is empty, where no line names
// it, or where a `landed` line of it follows: a batch that landed is over, and a by-hand run naming it carries everything. A
// `stop` ends no batch, which the lane resumes. A line that does not parse is skipped, as the lane skips it.
fn batch_named(root: &Path, batch: &str) -> Option<Vec<String>> {
    batch_line(root, batch).map(|l| {
        l["changes"]
            .as_array()
            .map(|c| {
                c.iter()
                    .filter_map(|s| s.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    })
}

// The last `batch` line of `batch` in `karo-lane/lane.jsonl`, on the terms of [`batch_named`]: it holds the batch's `changes` and,
// for a snapshot batch, its `snapshot` (read by `snapshot_box`).
pub(super) fn batch_line(root: &Path, batch: &str) -> Option<serde_json::Value> {
    if batch.is_empty() {
        return None;
    }
    let common = karo_check_rounds::checks::common_dir(root);
    let text = std::fs::read_to_string(common.join("karo-lane/lane.jsonl")).unwrap_or_default();
    let mut line = None;
    for l in text
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|l| l["batch"] == batch)
    {
        match l["event"].as_str().unwrap_or_default() {
            "batch" => line = Some(l),
            "landed" => line = None,
            _ => {}
        }
    }
    line
}

#[cfg(test)]
pub mod tests;
