// THE VERDICTS ON A MOVED TASK'S PROCESS RULE, carried with it: the first read's, the second's and the log of its rounds.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.rule_judged_apart
//
// WHY: a verdict stands for one digest of the task's `rule` field and its answers, and the move rewrites both where they name a task, so a
// verdict left behind, or carried under its old digest, had the same answers judged again. One that did not stand for the answers as they were
// at the move keeps its digest, and so stays stale.
//
// Each row says every name its task had before, oldest first ([`MOVED_FROM`]): the first is the one by whose number a second read is drawn,
// and by all of them `make process-changes` counts a round once, though the log it was copied from keeps it.

use std::collections::BTreeMap;
use std::path::Path;

use karo_gate_plan::plan::{held_reads, rule_answers};
use karo_records::features::review_record::{MOVED_FROM, RULES, RULE_ROUNDS, SECONDS};
use serde_json::{json, Value};

use super::rewrite::{qualify, said, section, Moved};

// The rounds of `task` in `record`.
fn rounds<'v>(record: &'v Value, task: &'v str) -> impl Iterator<Item = &'v Value> {
    let all = record[RULE_ROUNDS].as_array().into_iter().flatten();
    all.filter(move |r| r["task"] == task)
}

// The digest of the rule and answers of each of `tasks` that `record` holds a verdict on, as they stand in `dir` now; one built inside another
// task has none, its answers being that task's.
pub(super) fn answers<'t>(
    dir: &Path,
    record: &Value,
    tasks: impl Iterator<Item = (&'t str, &'t str)>,
) -> BTreeMap<String, String> {
    let judged = |t: &str| !record[RULES][t].is_null() || rounds(record, t).next().is_some();
    held_reads(|| {
        let own = tasks.filter(|(was, _)| judged(was));
        own.filter_map(|(was, now)| Some((was.to_owned(), rule_answers(dir, now)?)))
            .collect()
    })
}

// How a task's rows are rewritten: its old id and its new one, the digest of its answers before the move and after it, and as
// [`super::rewrite::section`] takes them the origin of its bare references, the number of the feature it goes to and that of the one it left.
pub(super) struct Way<'a> {
    pub ids: (&'a str, &'a str),
    pub answers: Option<(&'a String, &'a String)>,
    pub how: (&'a str, &'a str, &'a str),
    pub moved: &'a Moved,
}

impl Way<'_> {
    fn row(&self, row: &Value) -> Value {
        let ((o, n), (from, to, closing)) = (self.ids, self.how);
        let mut out = row.clone();
        if let Some((_, now)) = self
            .answers
            .filter(|(was, _)| row["answers_sha256"] == **was)
        {
            out["answers_sha256"] = json!(now);
        }
        if let Some(rule) = row["rule"].as_str() {
            out["rule"] = json!(qualify(rule, from, to, closing, self.moved));
        }
        // what a later round is compared with, so its words are those the task's file now has
        if let Some(text) = row["section"].as_str() {
            out["section"] = json!(section(text, o, (to, n), from, closing, self.moved));
        }
        if row["task"] == o {
            out["task"] = json!(n);
        }
        let found = out["process_rule"].as_array_mut().into_iter().flatten();
        for one in found.filter(|f| f["task"] == o) {
            one["task"] = json!(n);
        }
        let mut names = row[MOVED_FROM].as_array().cloned().unwrap_or_default();
        names.push(json!(said(closing, o)));
        out[MOVED_FROM] = Value::Array(names);
        out
    }

    // The verdicts of the task in `old` put into `rec`.
    pub(super) fn carry(&self, old: &Value, rec: &mut Value) {
        let (o, n) = self.ids;
        for map in [RULES, SECONDS] {
            if let Some(row) = old[map].get(o) {
                rec[map][n] = self.row(row);
            }
        }
        let mut log = rec[RULE_ROUNDS].as_array().cloned().unwrap_or_default();
        let before = log.len();
        log.extend(rounds(old, o).map(|r| self.row(r)));
        if log.len() > before {
            rec[RULE_ROUNDS] = Value::Array(log);
        }
    }
}
