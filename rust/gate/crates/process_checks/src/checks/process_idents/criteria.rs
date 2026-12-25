// An ident's adversarial reviewer criteria: kept in the ident's own `criteria.md`, each a `## <criterion>` heading and the text
// under it, and fed to the shared reviewer agent that applies it in that agent's bundle. This way a few shared agents serve every
// decision; written into the agents' own briefs, the criteria would need an agent for each decision.
//
// An `enforcement` entry of kind `reviewer` names its criterion in `what` (the heading's text) and the existing agent that applies
// it in `agent` (a file `.claude/agents/<agent>.md`). The check ([`check`]) refuses one with no agent, an agent with no file, and a
// criterion `criteria.md` lacks. A bundle writer finds the idents a change cites ([`cited`]) and takes, of each, the criteria whose
// entries name its agent ([`for_agent`]). A `self_assessment` entry of kind `reviewer` is for the agent that assesses the decision
// (`process-assessor`), and is not read here.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::Value;

use super::DIR;
use crate::checks::process_coverage::ledger::ident_form;

// A criterion as a reviewer is fed it: its heading's text and the section whole, its heading included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Criterion {
    pub name: String,
    pub text: String,
}

// PROCESS: REVIEWER_CRITERIA_IN_BUNDLE.shared_agent_fed_criteria
// Every name of an ident's form that a unified `diff` cites on a line of its hunks (added, removed or context), in a file under
// `CITED` whose kind cites; GUESS and NONE are no ident. A file is named by its `+++ b/` line, or its `--- a/` line where it was
// deleted; a hunk's lines run from its `@@` to the next `diff --git`, so a removed line reading like a header is still the hunk's.
#[must_use]
pub fn cited(diff: &str) -> BTreeSet<String> {
    let mut files: Vec<(String, String)> = Vec::new();
    let mut old: Option<String> = None;
    let mut in_hunk = false;
    for line in diff.lines() {
        if line.starts_with("diff --git ") {
            in_hunk = false;
            old = None;
        } else if in_hunk {
            if let (Some(rest), Some((_, text))) = (line.get(1..), files.last_mut()) {
                if matches!(line.as_bytes().first(), Some(b'+' | b'-' | b' ')) {
                    text.push_str(rest);
                    text.push('\n');
                }
            }
        } else if line.starts_with("@@") {
            in_hunk = true;
        } else if let Some(path) = line.strip_prefix("--- a/") {
            old = Some(path.to_owned());
        } else if let Some(path) = line.strip_prefix("+++ ") {
            let path = path
                .strip_prefix("b/")
                .map(str::to_owned)
                .or_else(|| old.take());
            if let Some(path) = path {
                files.push((path, String::new()));
            }
        }
    }
    files
        .iter()
        .filter(|(path, _)| {
            super::cite::CITED
                .iter()
                .any(|root| path == root || path.starts_with(&format!("{root}/")))
        })
        .flat_map(|(path, text)| super::cite::of(path, text))
        .flat_map(|c| c.names)
        .filter(|n| ident_form(n))
        .collect()
}

// The `##` sections of a `criteria.md`, each its heading's text and the section whole.
fn sections(text: &str) -> Vec<Criterion> {
    let mut out: Vec<Criterion> = Vec::new();
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("## ") {
            out.push(Criterion {
                name: name.trim().to_owned(),
                text: String::new(),
            });
        } else if line.starts_with("# ") {
            continue;
        }
        if let Some(last) = out.last_mut() {
            last.text.push_str(line);
            last.text.push('\n');
        }
    }
    for c in &mut out {
        c.text = format!("{}\n", c.text.trim_end());
    }
    out
}

// The `reviewer` entries of `v`'s `enforcement`, each its criterion (`what`) and its 1-based place.
fn reviewers(v: &Value) -> Vec<(usize, &Value)> {
    v.get("enforcement")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
        .filter(|(_, e)| e.get("kind").and_then(Value::as_str) == Some("reviewer"))
        .map(|(n, e)| (n + 1, e))
        .collect()
}

fn text<'a>(v: &'a Value, key: &str) -> Option<&'a str> {
    v.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

// PROCESS: REVIEWER_CRITERIA_IN_BUNDLE.shared_agent_fed_criteria
// Of ident `ident`, the criteria its `enforcement`'s `reviewer` entries naming `agent` name, each as its `criteria.md` holds it;
// `read` gives a file's text by its path from the tree's root (a commit's or a checkout's). A named criterion `criteria.md`
// lacks feeds nothing: the check refuses it.
#[must_use]
pub fn for_agent(
    read: &dyn Fn(&str) -> Option<String>,
    ident: &str,
    agent: &str,
) -> Vec<Criterion> {
    let Some(v) = read(&format!("{DIR}/{ident}/ident.json"))
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
    else {
        return Vec::new();
    };
    let named: Vec<&str> = reviewers(&v)
        .into_iter()
        .filter(|(_, e)| text(e, "agent") == Some(agent))
        .filter_map(|(_, e)| text(e, "what"))
        .collect();
    if named.is_empty() {
        return Vec::new();
    }
    let held = sections(&read(&format!("{DIR}/{ident}/criteria.md")).unwrap_or_default());
    held.into_iter()
        .filter(|c| named.contains(&c.name.as_str()))
        .collect()
}

// PROCESS: REVIEWER_CRITERIA_IN_BUNDLE.criterion_kept_with_decision, REVIEWER_CRITERIA_IN_BUNDLE.no_agent_for_one_criterion
// The check of ident `name`'s `ident.json` `v` at `root`: each `enforcement` `reviewer` entry names an agent with a file and a
// criterion `criteria.md` holds (an entry with no `what` is the declaration's own refusal).
pub(super) fn check(root: &Path, name: &str, v: &Value, problems: &mut Vec<String>) {
    let file = format!("{DIR}/{name}/criteria.md");
    let held = sections(&std::fs::read_to_string(root.join(&file)).unwrap_or_default());
    for (n, entry) in reviewers(v) {
        let Some(criterion) = text(entry, "what") else {
            continue;
        };
        match text(entry, "agent") {
            None => problems.push(format!("{name}'s enforcement entry {n} is a reviewer's with no agent - \"agent\": the existing agent that applies the criterion, its file .claude/agents/<agent>.md (plan D17)")),
            Some(agent) if !root.join(".claude/agents").join(format!("{agent}.md")).is_file() => problems.push(format!("{name}'s enforcement entry {n} names the agent {agent}, which has no file .claude/agents/{agent}.md - name an existing agent (plan D17: no new reviewer is made for a criterion)")),
            Some(_) => {}
        }
        if !held.iter().any(|c| c.name == criterion) {
            problems.push(format!("{name}'s enforcement entry {n} names the criterion \"{criterion}\", which {file} lacks - write it there under the heading `## {criterion}` (plan D17)"));
        }
    }
}
