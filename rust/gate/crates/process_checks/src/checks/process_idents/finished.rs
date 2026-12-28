// What a finished process change owes of the rules its task names, asked at its hand-in: each rule cited in a file the work changes, an entry
// in its decision's history that names the task, and a `looks` trigger in the first one's `ident.json`, by which it is looked at afterwards,
// marked where the task's own answers call a miss ongoing damage.
// Without them the next attempt at the same trouble finds no earlier one, and nobody sees whether this one helped.
//
// A rule the work takes off its card owes the entry alone. Where the work changes no file but the decision's own and records, the card is what
// carries the rule, and no citation is owed. A build half is asked nothing, since its closing half finishes the change; the closing half's
// own files may cite nothing, so the files its build half changed are read with them.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_gate_plan::plan::hand_fix::shapes_process;
use l7r_gate_plan::plan::questions::damage_named;
use l7r_gate_plan::plan::rule::{self, Named, Said, Way};
use l7r_gate_plan::plan::task_section;
use l7r_text::names::STANDALONE;

use super::replaced::git;
use super::{capture, history, looks, review, DIR};
use crate::checks::delta_files;

const CLOSING: &str = "closing-half";
const BUILD: &str = "build-half";

// The texts of those of `files` that can carry a citation of `rule`: not its decision's own pages, nor a record.
fn carriers(root: &Path, rule: &Named, files: &[String]) -> Vec<String> {
    let own = format!("{DIR}/{}/", rule.ident);
    let can = files
        .iter()
        .filter(|f| shapes_process(f) && !f.starts_with(&own));
    can.filter_map(|f| std::fs::read_to_string(root.join(f)).ok())
        .collect()
}

// The files that the build halves of the task `named` (`529 T05`, `S9`) changed: those of each commit whose message names the task and
// leaves it open.
fn build_half(root: &Path, named: &str) -> Vec<String> {
    let (feature, id) = named.rsplit_once(' ').unwrap_or(("", named));
    let subject = format!("--grep=^{feature}.*\\b{id}\\b");
    let open = format!("--grep=^Leaves open:.*\\b{id}\\b");
    let args = [
        "log",
        "--format=",
        "--name-only",
        "-E",
        "--all-match",
        &subject,
        &open,
    ];
    let said = git(root, &args).unwrap_or_default();
    let files: BTreeSet<&str> = said.lines().filter(|l| !l.is_empty()).collect();
    files.into_iter().map(str::to_owned).collect()
}

// Whether the work on the task `named` cites `rule` in a file that it, or for a closing half its build half too, changes; true where no such
// file can carry it.
fn carried(root: &Path, rule: &Named, changed: &[String], (named, kind): (&str, &str)) -> bool {
    let of = (rule.ident.clone(), rule.rule.clone());
    let cites = |t: &String| {
        let mut lines = t.lines().filter(|l| l.contains("PROCESS:"));
        lines.any(|l| rule::cited(l).contains(&of))
    };
    let mut texts = carriers(root, rule, changed);
    if texts.iter().any(cites) {
        return true;
    }
    if kind == CLOSING {
        texts.extend(carriers(root, rule, &build_half(root, named)));
    }
    texts.is_empty() || texts.iter().any(cites)
}

// The `looks` trigger of the task `id` in `ident`'s `ident.json`.
fn look_of(root: &Path, ident: &str, id: &str) -> Option<serde_json::Value> {
    let text = std::fs::read_to_string(root.join(DIR).join(ident).join("ident.json"));
    let file: serde_json::Value = serde_json::from_str(&text.ok()?).ok()?;
    let mut all = file["triggers"].as_array()?.iter();
    all.find(|t| t["kind"] == looks::KIND && t["task"] == id)
        .cloned()
}

// Whether `look` marks a figure of its three as one whose miss is ongoing damage.
fn marked(look: &serde_json::Value) -> bool {
    let mut figures = look["figures"].as_object().into_iter().flatten();
    figures.any(|(_, f)| f["ongoing"] == true)
}

// What the answer of `task` to question 6 calls ongoing damage: in its section of the feature at `dir`, or in that of another of `tasks`, in
// which it was built.
fn damage(dir: &Path, task: &str, tasks: &[String]) -> Option<String> {
    let of = |at: &str, whose| damage_named(&task_section(dir, at)?.1, whose);
    let mut hosts = tasks.iter().filter(|t| *t != task);
    of(task, None).or_else(|| hosts.find_map(|host| of(host, Some(task))))
}

// The figures of `look` that are left to a person with no word on why no command prints them: a command's figure is read by a tool, at no cost.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded
fn unexplained(look: &serde_json::Value) -> Vec<&str> {
    let said =
        |f: &serde_json::Value, key: &str| f[key].as_str().is_some_and(|s| !s.trim().is_empty());
    let figures = look["figures"].as_object().into_iter().flatten();
    figures
        .filter(|(_, f)| said(f, "by_hand") && !said(f, "no_command"))
        .map(|(name, _)| name.as_str())
        .collect()
}

// What the first rule's `looks` trigger of the task `id` lacks in `ident`'s `ident.json`: itself; why no command prints a figure it leaves to a
// person; or the mark of the figure that `damage`, the task's own answer, calls ongoing damage. A miss of an unmarked one waits its turn like
// any other task.
fn look_owed(root: &Path, rule: &Named, id: &str, damage: Option<&str>) -> Vec<String> {
    let at = format!("{DIR}/{}/ident.json", rule.ident);
    let Some(look) = look_of(root, &rule.ident, id) else {
        return vec![format!("a trigger {{\"kind\": \"{}\", \"task\": \"{id}\", \"rule\": \"{}\", \"figures\": {{\"works\", \"unbroken\", \"used\"}}}} in {at}, the three figures of question 4, a figure no command prints as `by_hand`, with `no_command` saying why none does (docs/process/DECISION_REMEASURED_AT_TRIGGER/ident.json holds two)", looks::KIND, rule.rule)];
    };
    let mut out = Vec::new();
    let left = unexplained(&look);
    if !left.is_empty() {
        out.push(format!("a command for `{}` in its trigger in {at}: `target`, `figure` and `above` or `below`; where none can print it, `\"no_command\": \"<why>\"` beside its `by_hand`, which an agent then reads", left.join("`, `")));
    }
    let said = damage.filter(|_| !marked(&look));
    out.extend(said.map(|said| format!("`\"ongoing\": true` in its trigger in {at}, on the figure whose miss question 6 answers is damage that goes on (\"{said}\"); if none is, open that answer with `None`")));
    out
}

// What `named`, the rules of one task, owe: `(feature, n)` is the task, `id` its name in a trigger, `kind` its builder's, `damage` its answer
// to question 6 where that names a figure.
fn owing(
    root: &Path,
    named: &[Named],
    (feature, n, id): (&str, capture::Number, &str),
    kind: &str,
    damage: Option<&str>,
) -> Vec<String> {
    let changed = delta_files(root);
    let mut out = Vec::new();
    for (at, rule) in named.iter().enumerate() {
        let (ident, cited) = (&rule.ident, rule.cited());
        let card = std::fs::read_to_string(root.join(rule::card_path(ident))).unwrap_or_default();
        let stands = rule::card(&card).iter().any(|(name, _)| *name == rule.rule);
        if !stands && rule.way == Way::Adds {
            out.push(format!(
                "`{cited}` written on its card, {}",
                rule::card_path(ident)
            ));
            continue;
        }
        // a decision in the old layout has no such files
        if !review::new_layout(root, ident) {
            continue;
        }
        let entries = capture::ids(&history::text(&root.join(DIR).join(ident)));
        if !entries.iter().any(|(f, t, _)| f == feature && *t == n) {
            out.push(format!(
                "an entry in {DIR}/{ident}/history.md naming {}",
                said(feature, id)
            ));
        }
        if !stands {
            continue;
        }
        if !carried(root, rule, &changed, (&said(feature, id), kind)) {
            out.push(format!("a line `PROCESS: {cited}` above what carries the rule, in a file this work changes"));
        }
        if at == 0 {
            out.extend(look_owed(root, rule, id, damage));
        }
    }
    out
}

// The task `id` of `feature` as a history entry names it.
pub(super) fn said(feature: &str, id: &str) -> String {
    if feature == STANDALONE {
        id.to_owned()
    } else {
        format!("{feature} {}", id.rsplit('.').next().unwrap_or_default())
    }
}

// The hand-in's refusal for each of `tasks` of `feature` that names a process rule and whose work in `root` lacks what it owes; `kind` is the
// one its builder was briefed as.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded
#[must_use]
pub fn owed(root: &Path, feature: &str, tasks: &[String], kind: &str) -> Vec<String> {
    if kind == BUILD {
        return Vec::new();
    }
    let dirs = capture::features(root);
    let of = |task: &String| {
        let n = capture::number(task)?;
        let feature = if task.starts_with('S') {
            STANDALONE
        } else {
            feature
        };
        let (_, line) = capture::task_line(root, &dirs, feature, n)?;
        let Ok(Said::Rules(named)) = rule::read(rule::of_line(&line)?) else {
            return None;
        };
        let id = if feature == STANDALONE {
            task.clone()
        } else {
            format!("F{feature}.{task}")
        };
        let home = dirs.iter().find(|(f, _)| f == feature)?;
        let damage = damage(&root.join(&home.1), task, tasks);
        let owes = owing(root, &named, (feature, n, &id), kind, damage.as_deref());
        (!owes.is_empty()).then(|| format!("{task} is a change to our process by its field `rule`, and its work lacks: {}. A rule it does not bear on: take it out of the field. Then run make builder-checks and make builder-done again", owes.join("; ")))
    };
    tasks.iter().filter_map(of).collect()
}
