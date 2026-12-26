// What a finished process change owes of the rules its task names, asked at its hand-in: each rule cited in a file the work changes, an entry
// in its decision's history that names the task, and a `looks` trigger in the first one's `ident.json`, by which it is looked at afterwards.
// Without them the next attempt at the same trouble finds no earlier one, and nobody sees whether this one helped.
//
// A rule the work takes off its card owes the entry alone. Where the work changes no file but the decision's own and records, the card is what
// carries the rule, and no citation is owed. A build half is asked nothing, since its closing half finishes the change; the closing half's
// own files may cite nothing, so a citation anywhere in the tree answers for it.

use std::path::Path;

use l7r_gate_plan::plan::hand_fix::shapes_process;
use l7r_gate_plan::plan::rule::{self, Named, Said, Way};
use l7r_text::names::STANDALONE;

use super::{capture, history, looks, review, DIR};
use crate::checks::delta_files;

const CLOSING: &str = "closing-half";
const BUILD: &str = "build-half";

// Whether one of the files `changed` cites `rule`; true where none of them can carry it.
fn carried(root: &Path, rule: &Named, changed: &[String]) -> bool {
    let own = format!("{DIR}/{}/", rule.ident);
    let texts: Vec<String> = changed
        .iter()
        .filter(|f| shapes_process(f) && !f.starts_with(&own))
        .filter_map(|f| std::fs::read_to_string(root.join(f)).ok())
        .collect();
    let of = (rule.ident.clone(), rule.rule.clone());
    let cites = |t: &String| {
        let mut lines = t.lines().filter(|l| l.contains("PROCESS:"));
        lines.any(|l| rule::cited(l).contains(&of))
    };
    texts.is_empty() || texts.iter().any(cites)
}

// Whether `rule`'s decision has a citation of it written down anywhere.
fn cited_anywhere(root: &Path, rule: &Named) -> bool {
    let refs = std::fs::read_to_string(root.join(DIR).join(&rule.ident).join("refs.json"));
    let of = (rule.ident.clone(), rule.rule.clone());
    refs.is_ok_and(|t| {
        t.lines()
            .any(|l| l.contains("PROCESS:") && rule::cited(l).contains(&of))
    })
}

// Whether `ident`'s `ident.json` holds a `looks` trigger of the task `id`.
fn looked_at(root: &Path, ident: &str, id: &str) -> bool {
    let text = std::fs::read_to_string(root.join(DIR).join(ident).join("ident.json"));
    let file: serde_json::Value =
        serde_json::from_str(&text.unwrap_or_default()).unwrap_or_default();
    let all = file["triggers"].as_array();
    all.is_some_and(|all| {
        all.iter()
            .any(|t| t["kind"] == looks::KIND && t["task"] == id)
    })
}

// What `named`, the rules of one task, owe: `(feature, n)` is the task, `id` its name in a trigger, `kind` its builder's.
fn owing(
    root: &Path,
    named: &[Named],
    (feature, n, id): (&str, u32, &str),
    kind: &str,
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
        if !(carried(root, rule, &changed) || kind == CLOSING && cited_anywhere(root, rule)) {
            out.push(format!("a line `PROCESS: {cited}` above what carries the rule, in a file this work changes"));
        }
        if at == 0 && !looked_at(root, ident, id) {
            out.push(format!("a trigger {{\"kind\": \"{}\", \"task\": \"{id}\", \"rule\": \"{}\", \"figures\": {{\"works\", \"unbroken\", \"used\"}}}} in {DIR}/{ident}/ident.json, the three figures of question 4, a figure no command prints as `by_hand` (docs/process/DECISION_REMEASURED_AT_TRIGGER/ident.json holds two)", looks::KIND, rule.rule));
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
        let n: u32 = task.get(1..)?.parse().ok()?;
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
        let owes = owing(root, &named, (feature, n, &id), kind);
        (!owes.is_empty()).then(|| format!("{task} is a change to our process by its field `rule`, and its work lacks: {}. A rule it does not bear on: take it out of the field. Then run make builder-checks and make builder-done again", owes.join("; ")))
    };
    tasks.iter().filter_map(of).collect()
}
