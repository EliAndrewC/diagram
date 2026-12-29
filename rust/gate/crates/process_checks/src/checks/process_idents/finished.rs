// What a finished process change owes of the rules its task names, asked at its hand-in: each rule cited in a file the work changes, an entry
// in its decision's history that names the task, and a `looks` trigger in the first one's `ident.json`, by which it is looked at afterwards,
// marked where the task's own answers call a miss ongoing damage, and holding the share of past cases that they say it would have caught.
// Without them the next attempt at the same trouble finds no earlier one, and nobody sees whether this one helped.
//
// A rule the work takes off its card owes the entry alone. Where the work changes no file but the decision's own and records, the card is what
// carries the rule, and no citation is owed. A build half is asked nothing, since its closing half finishes the change; the closing half's
// own files may cite nothing, nor a repair's of work already handed in, so the files the task's earlier commits changed are read with them.

use std::collections::BTreeSet;
use std::path::Path;

use karo_gate_plan::plan::hand_fix::shapes_process;
use karo_gate_plan::plan::questions::damage_named;
use karo_gate_plan::plan::questions::past_cases::{self, Past};
use karo_gate_plan::plan::rule::{self, Named, Said, Way};
use karo_gate_plan::plan::task_section;
use karo_text::names::STANDALONE;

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

// Whether the commit whose subject is `subject` was made for the task `id` of `feature` ("" for a standalone one): its words before the colon
// name it, as in `529 T15 (build half): ...`, `S9, S12 repair r7: ...`. A subject that speaks of a task after the colon is another's work.
pub(super) fn made_for(subject: &str, feature: &str, id: &str) -> bool {
    let Some((head, _)) = subject.split_once(':') else {
        return false;
    };
    let mut under = "";
    for word in head.split(|c: char| !c.is_ascii_alphanumeric()) {
        let number = word.trim_start_matches('F');
        if number.len() > 2 && number.bytes().all(|b| b.is_ascii_digit()) {
            under = number;
        }
        if word == id && under == feature {
            return true;
        }
    }
    false
}

// The files that the earlier commits of the task `named` (`529 T05`, `S9`) changed: its build half's, or the work a repair mends.
fn earlier(root: &Path, named: &str) -> Vec<String> {
    let (feature, id) = named.rsplit_once(' ').unwrap_or(("", named));
    let feature = feature.split('-').next().unwrap_or_default();
    // git finds the few commits that name it anywhere, and `made_for` those that are its own
    let names = format!("--grep={feature}.*\\b{id}\\b");
    let args = ["log", "--format=%x01%s", "--name-only", "-E", &names];
    let said = git(root, &args).unwrap_or_default();
    let mut files = BTreeSet::new();
    for commit in said.split('\u{1}') {
        let mut lines = commit.lines();
        if made_for(lines.next().unwrap_or_default(), feature, id) {
            files.extend(lines.filter(|l| !l.is_empty()).map(str::to_owned));
        }
    }
    files.into_iter().collect()
}

// Whether the work on the task `named` cites `rule`: in a file that it changes, or in one that an earlier commit of the task changed, as the
// file now stands. True where no file it changes can carry a citation; a closing half's are its build half's too.
//
// The earlier commits are read whatever the builder's kind: a lane's repair is briefed as a fix, though the work it mends is a build half's or
// a landed task's and holds the citation, and the builder's own checks know no kind.
fn carried(root: &Path, rule: &Named, changed: &[String], (named, kind): (&str, &str)) -> bool {
    let of = (rule.ident.clone(), rule.rule.clone());
    let cites = |t: &String| {
        let mut lines = t.lines().filter(|l| l.contains("PROCESS:"));
        lines.any(|l| rule::cited(l).contains(&of))
    };
    let own = carriers(root, rule, changed);
    if own.iter().any(cites) || (own.is_empty() && kind != CLOSING) {
        return true;
    }
    let before = carriers(root, rule, &earlier(root, named));
    before.iter().any(cites) || (own.is_empty() && before.is_empty())
}

// The `looks` triggers of the task `id` in the `ident.json` of the decision at `dir`.
fn looks_of(dir: &Path, id: &str) -> Vec<serde_json::Value> {
    let text = std::fs::read_to_string(dir.join("ident.json")).unwrap_or_default();
    let file: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    let all = file["triggers"].as_array().into_iter().flatten();
    all.filter(|t| t["kind"] == looks::KIND && t["task"] == id)
        .cloned()
        .collect()
}

// Whether `look` marks a figure of its three as one whose miss is ongoing damage.
fn marked(look: &serde_json::Value) -> bool {
    let mut figures = look["figures"].as_object().into_iter().flatten();
    figures.any(|(_, f)| f["ongoing"] == true)
}

// Whether any trigger of the task `id` marks a figure, whichever decision holds it: a work that changes two rules marks the figure where that
// figure stands, and its field may name one of them alone.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded
fn marked_anywhere(root: &Path, id: &str) -> bool {
    let dirs = std::fs::read_dir(root.join(DIR)).into_iter().flatten();
    dirs.flatten()
        .any(|d| looks_of(&d.path(), id).iter().any(marked))
}

// What `read` finds in the answers of `task`: in its section of the feature at `dir`, or in that of another of `tasks`, in which it was built.
fn answered<T>(
    dir: &Path,
    task: &str,
    tasks: &[String],
    read: fn(&str, Option<&str>) -> Option<T>,
) -> Option<T> {
    let of = |at: &str, whose| read(&task_section(dir, at)?.1, whose);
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

// What a task's own answers ask of its trigger: the sentence that calls a miss ongoing damage, and the share of past cases it would have caught.
struct Answers {
    damage: Option<String>,
    past: Option<String>,
}

// What the first rule's `looks` trigger of the task `id` lacks in `ident`'s `ident.json`: itself; why no command prints a figure it leaves to a
// person; the mark of the figure that the task's own answer calls ongoing damage, where no other trigger of the task holds it; or the share of
// past cases. A miss of an unmarked one waits its turn like any other task.
fn look_owed(root: &Path, rule: &Named, id: &str, answers: &Answers) -> Vec<String> {
    let at = format!("{DIR}/{}/ident.json", rule.ident);
    // PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.past_cases_counted
    let share = |look: &serde_json::Value| {
        let past = answers.past.as_ref();
        let past = past.filter(|p| look[looks::PAST] != p.as_str())?;
        Some(format!(
            "`\"{}\": \"{past}\"` in its trigger in {at}, as question 7 answers",
            looks::PAST
        ))
    };
    let own = looks_of(&root.join(DIR).join(&rule.ident), id);
    let Some(look) = own.first() else {
        let trigger = format!("a trigger {{\"kind\": \"{}\", \"task\": \"{id}\", \"rule\": \"{}\", \"figures\": {{\"works\", \"unbroken\", \"used\"}}}} in {at}, the three figures of question 4, a figure no command prints as `by_hand`, with `no_command` saying why none does (docs/process/DECISION_REMEASURED_AT_TRIGGER/ident.json holds two)", looks::KIND, rule.rule);
        let share = share(&serde_json::Value::Null);
        return std::iter::once(trigger).chain(share).collect();
    };
    let mut out = Vec::new();
    let left = unexplained(look);
    if !left.is_empty() {
        out.push(format!("a command for `{}` in its trigger in {at}: `target`, `figure` and `above` or `below`; where none can print it, `\"no_command\": \"<why>\"` beside its `by_hand`, which an agent then reads", left.join("`, `")));
    }
    let damage = answers.damage.as_ref();
    let said = damage.filter(|_| !marked_anywhere(root, id));
    out.extend(said.map(|said| format!("`\"ongoing\": true` in its trigger in {at}, or in another `looks` trigger of the task, on the figure whose miss question 6 answers is damage that goes on (\"{said}\"); if none is, open that answer with `None`")));
    out.extend(share(look));
    out.extend(looks::clock::owed(look).map(|o| format!("in its trigger in {at}, {o}")));
    out
}

// What `named`, the rules of one task, owe of the files `changed`: `(feature, n)` is the task, `id` its name in a trigger, `kind` its
// builder's, `answers` what its own answers ask of its trigger.
fn owing(
    root: &Path,
    changed: &[String],
    named: &[Named],
    (feature, n, id): (&str, capture::Number, &str),
    kind: &str,
    answers: &Answers,
) -> Vec<String> {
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
        if !carried(root, rule, changed, (&said(feature, id), kind)) {
            out.push(format!("a line `PROCESS: {cited}` above what carries the rule, in a file this work changes"));
        }
        if at == 0 {
            out.extend(look_owed(root, rule, id, answers));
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
    owed_of(root, &delta_files(root), feature, tasks, kind)
}

// [`owed`], `changed` the files the work changes.
pub(super) fn owed_of(
    root: &Path,
    changed: &[String],
    feature: &str,
    tasks: &[String],
    kind: &str,
) -> Vec<String> {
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
        let dir = root.join(&home.1);
        let adds = named.iter().any(|r| r.way != Way::Serves);
        let past = adds.then(|| answered(&dir, task, tasks, past_cases::said_of));
        let (share, open) = match past.flatten() {
            Some(Past::Counted(share)) => (Some(share), None),
            Some(Past::Neither(why)) => (None, why),
            _ => (None, None),
        };
        let answers = Answers {
            damage: answered(&dir, task, tasks, damage_named),
            past: share,
        };
        let mut owes = owing(root, changed, &named, (feature, n, &id), kind, &answers);
        if let Some(why) = open {
            // the builder's own checks, which tell of it beforehand, know no kind and refuse nothing
            if !kind.is_empty() {
                past_cases::refused(root, &said(feature, &id));
            }
            owes.push(format!(
                "an answer to its questions on a process change: {why}"
            ));
        }
        (!owes.is_empty()).then(|| format!("{task} is a change to our process by its field `rule`, and its work lacks: {}. A rule it does not bear on: take it out of the field. Then run make builder-checks and make builder-done again", owes.join("; ")))
    };
    tasks.iter().filter_map(of).collect()
}
