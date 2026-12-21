// A READY TASK LANDS BESIDE THE MARK'S (feature 451 T101). WHY: with builders rolling (T88) the clone's one active-task mark names
// whichever task started last, and the hold (`l7r_records::features::holding`, 405 D4) refused any landing that did not tick it - T81, T88
// and T93, each CLEAR and closing-checked, were refused "held by T97" at 18:32:27Z on 2026-11-21 (the 451 event log's `end` line, code
// 2), T97 started 61 s before; the session moved the mark to T88 by hand (a task-start at 18:32:49Z), landed them at 18:40:27Z and
// started T97 again at 18:41:08Z (the clone's `task-starts.jsonl`).
//
// WHAT THE MARK STILL HOLDS: the hold stopped a landing from pushing the worked task's half-done commits. So a landing is held by the
// mark's task unless EACH task it lands is ready beside it: started in this clone (`task-starts.jsonl`, the record the event log files
// by, never the mark), its plan section carrying a current CLEAR verdict (`l7r-gate plan decided <root> <feature> <task>`, the
// builder-stop guard's question), and its files its own - no file of the delta (`origin/main...HEAD`) holds an edit another open task's
// line names, made after the file last landed and before the delta's last commit of it. The feature's plan.md, tasks.md and
// plan-review.json are judged by section instead (`scoped.rs` commits only the landing's own), and the review ledger by nobody: every
// task writes them. A landing ruled ready names its tasks in `L7R_LAND_READY` to the push, where `sync-with-main.sh` and the CI merge
// ask the same hold again; the ruling reads the delta and the tasks, never which task the mark names, so a task started while the gate
// runs moves nothing.
// PROCESS: LANDING_TAKES_FINISHED_WORK.ready_beside

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use l7r_base::py_text::strip;
use serde_json::Value;

use super::{head, name_of, rel_of, Group, Land};

use l7r_records::features::touch::{self, last_changes, LANDED_SINCE};

impl Land {
    // What holds the landing of `tasks`: the mark's open task (`holding`), unless each of them is ready beside it.
    // In a landing of several features (461 T101) each group is asked and ruled by itself, and every group ruled ready lands in
    // the one push ([`Land::export_ready`]).
    pub fn hold(&self, g: &Group) -> Result<String, String> {
        let (d, tasks) = (g.d.as_path(), g.tasks.as_slice());
        let held = self
            .inproc
            .holding(&d.to_string_lossy(), &tasks.join(" "), &self.root);
        let held = strip(&(held.stdout + &held.stderr)).to_owned();
        if held.is_empty() {
            return Ok(held);
        }
        let named = g.named().join(" ");
        let why = self.not_ready(d, tasks)?;
        if why.is_empty() {
            self.ready.borrow_mut().push(g.d.clone());
            self.say(&format!(
                "land: {named} ready beside the active task - each started, its plan section CLEAR, its files its own (451 T101); it holds: {}",
                head(&held, 200)
            ));
            return Ok(String::new());
        }
        Ok(format!(
            "{held} - and {named} cannot land beside it (451 T101): {}",
            why.join("; ")
        ))
    }

    // The push's export of the ruling: `L7R_LAND_READY` naming the tasks, where the mark holds them now (a task started while the
    // gate ran) and they are ready beside it - asked again here only where the first pass did not rule. EVERY GROUP'S RULING IS
    // TOLD (461 T101): the group the push names (`groups[primary]`, `SPECIFY_FEATURE`) by its plain ids, as a landing of one
    // feature always was, and each other group by `<its spec directory's name>:<task>`, which `l7r_records::features::holding_for`
    // reads for that feature - so every group ruled ready lands in the one push, none left for a later landing.
    pub(super) fn export_ready(&self, groups: &[Group], primary: usize) -> Result<(), String> {
        let mut named: Vec<String> = Vec::new();
        for (i, g) in groups.iter().enumerate() {
            if !self.ready.borrow().contains(&g.d) {
                let held =
                    self.inproc
                        .holding(&g.d.to_string_lossy(), &g.tasks.join(" "), &self.root);
                if strip(&held.stdout).is_empty() || !self.not_ready(&g.d, &g.tasks)?.is_empty() {
                    continue;
                }
            }
            let feature = name_of(&g.d);
            named.extend(g.tasks.iter().map(|t| {
                if i == primary {
                    t.clone()
                } else {
                    format!("{feature}:{t}")
                }
            }));
        }
        if !named.is_empty() {
            self.export("L7R_LAND_READY", &named.join(" "));
        }
        Ok(())
    }

    // Why `tasks` cannot land beside another started task: each reason, none where they can.
    pub(super) fn not_ready(&self, d: &Path, tasks: &[String]) -> Result<Vec<String>, String> {
        let name = name_of(d);
        let number = name
            .split('-')
            .next()
            .unwrap_or_default()
            .trim_start_matches('0');
        let common = self.common_dir()?;
        let started = started_tasks(&common.join("task-starts.jsonl"), &name);
        let mut why = Vec::new();
        for t in tasks {
            if !started.contains(t.as_str()) {
                why.push(format!(
                    "{t} was never started in this clone (make task-start F={number} T={t})"
                ));
            }
        }
        let root = self.root.to_string_lossy().into_owned();
        for t in tasks {
            let (rc, out) = self.run(&[&self.gate(), "plan", "decided", &root, &name, t], &[])?;
            if rc != 0 {
                why.push(strip(&out).to_owned());
            }
        }
        let others = self.others_in_delta(d, tasks, &common)?;
        // the landing's held files on the event log (468 T42)
        super::carry::overlap::held(&self.root, (&name, tasks), &others);
        for (file, (task, at)) in others {
            why.push(format!(
                "{file} in the delta holds {task}'s edit of {at}, not theirs - land them together (make land F={number} T=\"{} {task}\")",
                tasks.join(" ")
            ));
        }
        Ok(why)
    }

    // The clone's git common directory: the landing worktree shares the clone's (`<clone>/.git`).
    fn common_dir(&self) -> Result<PathBuf, String> {
        let (_, out) = self.run(
            &[
                "git",
                "rev-parse",
                "--path-format=absolute",
                "--git-common-dir",
            ],
            &[],
        )?;
        Ok(PathBuf::from(strip(&out)))
    }

    // Each delta file, but the sectioned ones and the ledger, that holds another open task's edit: `{file: (task, its time)}`.
    fn others_in_delta(
        &self,
        d: &Path,
        tasks: &[String],
        common: &Path,
    ) -> Result<BTreeMap<String, (String, String)>, String> {
        let rel = rel_of(&self.root, d);
        let judged = touch::judged(self.delta_names()?, &rel);
        if judged.is_empty() {
            return Ok(BTreeMap::new());
        }
        let open = open_tasks(&super::tasks_read(d)?);
        let base = strip(
            &self
                .run(&["git", "merge-base", "origin/main", "HEAD"], &[])?
                .1,
        )
        .to_owned();
        let landed = last_changes(
            &self
                .run(
                    &[
                        "git",
                        "log",
                        "--format=@%ct",
                        "--name-only",
                        LANDED_SINCE,
                        &base,
                    ],
                    &[],
                )?
                .1,
        );
        let committed = last_changes(
            &self
                .run(
                    &[
                        "git",
                        "log",
                        "--format=@%ct",
                        "--name-only",
                        &format!("{base}..HEAD"),
                    ],
                    &[],
                )?
                .1,
        );
        // the edit lines name each tree's own paths - the clone's, a worktree builder's (451 T254) - so each tree is read
        let starts: Vec<Value> = l7r_records::features::marks::starts_text(common)
            .lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .chain(l7r_records::features::marks::all(common))
            .collect();
        let prefixes = touch::prefixes(&self.root, common, &starts);
        let events = self
            .root
            .opt("L7R_EVENTS_DIR")
            .map_or_else(|| common.join("l7r-events"), PathBuf::from);
        // each judged file's diff on the delta by its full lines: an edit naming its own lines holds a file only where these carry
        // one of them (468 T02)
        let mut diff = vec!["git"];
        diff.extend(touch::diff_args(&base, &judged));
        let lines = touch::diff_lines(&self.run(&diff, &[])?.1);
        let delta = touch::Delta {
            judged,
            landed,
            committed,
            lines,
        };
        let wanted = |t: &str| !tasks.iter().any(|x| x == t) && open.contains(t);
        let name = name_of(d);
        let mut found = touch::touched(&events, &name, &prefixes, &delta, &wanted);
        // A TASK IN FLIGHT ACROSS A MOVE KEEPS ITS CLAIMS (489 T27, plan D10): its edits logged under its old feature's slug and id
        // read as the moved task's - each closed feature the map moved a task of this one's from, by its old ids
        let number: String = name.chars().take_while(char::is_ascii_digit).collect();
        let moves = l7r_records::features::moved::moves(&self.root);
        for (from, logged) in old_logs(&events, &moves, &number) {
            let id_now = |t: &str| {
                l7r_records::features::moved::follow(&moves, &(from.clone(), t.to_owned()))
                    .filter(|(f, _)| *f == number)
                    .map(|(_, id)| id)
            };
            let old_wanted = |t: &str| id_now(t).is_some_and(|id| wanted(&id));
            for (file, (t, at)) in touch::touched(&events, &logged, &prefixes, &delta, &old_wanted)
            {
                found.entry(file).or_insert((id_now(&t).unwrap_or(t), at));
            }
        }
        Ok(found)
    }
}

// Each feature the map `moves` moved a task of feature `number` from, with the slug its event log under `events` is kept by
// (`<from>-<slug>.jsonl`, its directory perhaps removed once closed): the old logs a moved task's edits stand in (489 T27).
fn old_logs(
    events: &Path,
    moves: &[l7r_records::features::moved::Move],
    number: &str,
) -> Vec<(String, String)> {
    let from: BTreeSet<&String> = moves
        .iter()
        .filter(|m| m.to.0 == number)
        .map(|m| &m.from.0)
        .collect();
    let mut logs: Vec<(String, String)> = std::fs::read_dir(events)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|e| {
            let slug = e
                .file_name()
                .to_string_lossy()
                .strip_suffix(".jsonl")?
                .to_owned();
            let f = from.iter().find(|f| slug.starts_with(&format!("{f}-")))?;
            Some(((*f).clone(), slug))
        })
        .collect();
    logs.sort();
    logs
}

// The tasks `task-starts.jsonl` records started for `feature`.
fn started_tasks(path: &Path, feature: &str) -> BTreeSet<String> {
    // a start and its `make task-unstart` read as no start (451 T359)
    l7r_records::features::marks::live_starts(&std::fs::read_to_string(path).unwrap_or_default())
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["feature"].as_str() == Some(feature))
        .filter_map(|v| v["task"].as_str().map(str::to_owned))
        .collect()
}

// The tasks open in a tasks.md: each `- [ ] T<n>` line's id.
fn open_tasks(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|l| l.trim_start().strip_prefix("- [ ] "))
        .filter_map(|rest| rest.split_whitespace().next())
        .filter(|id| id.starts_with('T') && id[1..].starts_with(|c: char| c.is_ascii_digit()))
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
pub mod tests;
