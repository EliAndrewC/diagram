// THE PAGE OF THE DAY'S QUESTION: the changes looked at since the last one, each with its task, its rule as the card has it and the figures of
// its newest look, and before them the question and the form of the answer. It is all the agent is given, so what could not be read is said
// on it.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.unmeasured_asked_daily

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde_json::Value;

use super::super::reads::{GIT, MAKE};
use super::super::take::{ident_of, recorded, World, RECORDS};
use super::super::{line, words, FIGURES};
use crate::checks::process_idents::DIR;

// The looks recorded on `staging` after the time `through`, the newest of each change, its rule in full.
pub fn since(w: &World, through: &str) -> Vec<Value> {
    let staging = karo_os::work_base::handed_in(w.tree);
    let files = format!("{DIR}/*/{RECORDS}");
    let all = w.git(&["grep", "-F", "\"look\"", staging, "--", &files]);
    // each line opens with the revision and the path of its file
    let opens = format!("{staging}:");
    let all = all
        .lines()
        .filter_map(|l| l.strip_prefix(&opens)?.split_once(':'))
        .flat_map(|(path, row)| recorded(ident_of(path), row));
    let mut newest: BTreeMap<(String, String), Value> = BTreeMap::new();
    for r in all.filter(|r| words(r, "utc") > through) {
        let key = (words(&r, "task").to_owned(), words(&r, "rule").to_owned());
        let older = newest
            .get(&key)
            .is_some_and(|had| words(had, "utc") > words(&r, "utc"));
        if !older {
            newest.insert(key, r);
        }
    }
    newest.into_values().collect()
}

// The title of the task `id`; none where no file is of it, as of a change of a setting.
pub fn title(w: &World, id: &str) -> Option<String> {
    if !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '.') {
        return None;
    }
    let staging = karo_os::work_base::handed_in(w.tree);
    let own = format!("^id: {}$", id.replace('.', "\\."));
    let found = w.git(&["grep", "-l", "-E", &own, staging, "--", "specs"]);
    let (_, path) = found.lines().next()?.split_once(':')?;
    let text = w.at(staging, path);
    let title = text.lines().find_map(|l| l.strip_prefix("title: "))?;
    Some(format!("{title} ({path})"))
}

const ASKS: &str = "# What did nobody think to measure?

The changes below to how this project works have landed. Each named, before it was built, the figures it would be judged by, and a tool has
read them. A figure shows only what it counts. For each change ask:

- Could what it was made for still go on, in a form that none of its figures would show? A count can leave out the very case that fails.
- Could it have made something else worse that none of them counts: more work for someone, a wait moved elsewhere, a fault now silent?

Name at most ONE thing a change, the likeliest to be a real fault, or nothing. Most changes should get nothing: name a thing only where you can
say who is harmed by it. Do not judge the figures below again, nor how the change was built.

Take no measurement and run no command to see what it gives. You may read the repository (`staging`) to learn what a command prints. A tool
runs your command afterwards, and files a task only where the number is past your line, so choose the line that means a fault.

";

// The form of the answer, with the commands the tool will run.
fn form() -> String {
    format!(
        "## Your reply

One line of JSON for each change and nothing else, `task` and `rule` as they stand in its heading:

    {{\"task\": \"S1\", \"rule\": \"SOME_DECISION.some_rule\", \"nothing\": \"<why, in a sentence>\"}}
    {{\"task\": \"S2\", \"rule\": \"SOME_DECISION.some_rule\", \"asks\": \"<what may be wrong, and for whom>\", \"command\": [\"git\", \"rev-list\", \"--since={{start}}\", \"--grep=Revert\", \"staging\"], \"above\": 0}}
    {{\"task\": \"S3\", \"rule\": \"SOME_DECISION.some_rule\", \"asks\": \"<...>\", \"command\": [\"make\", \"screen-turns\", \"SINCE={{start}}\"], \"figure\": \"NUMBER ([0-9.]+)\", \"below\": 2}}

- `command` is a list of words, with no shell: `git` with {}; or `make` with one of {}, its arguments written `NAME=value`. No other
  command is run.
- `{{start}}` stands for the time the change reached `develop`, `{{now}}` for the time the command is run.
- `figure` is a pattern whose first group is the number. Without it the number is the count of the lines printed.
- `above` or `below`, one of them: the line whose far side is a fault.

",
        GIT.map(|v| format!("`{v}`")).join(", "),
        MAKE.map(|v| format!("`{v}`")).join(", ")
    )
}

// The page of the looks `all`.
pub fn text(w: &World, all: &[Value]) -> String {
    let mut out = format!("{ASKS}{}## The changes\n", form());
    for r in all {
        let (task, rule) = (words(r, "task"), words(r, "rule"));
        let is = title(w, task).unwrap_or_else(|| "no task's file is of it".to_owned());
        let card = (w.run)(&format!("process-rule RULES={rule}"));
        let card = card.unwrap_or_else(|| "NOT READ: its card gave nothing.".to_owned());
        let _ = write!(
            out,
            "\n### {task}, `{rule}`, look {}\n\nOn `develop` since {}; {} tasks landed after it.\n\nThe task: {is}\n\nThe rule:\n\n{}\n\n| figure | read by | past its line | before | now | stands |\n|---|---|---|---|---|---|\n",
            r["look"],
            words(r, "start"),
            r["tasks"],
            card.trim()
        );
        for name in FIGURES {
            let f = &r["figures"][name];
            let by_hand = words(f, "by_hand");
            let (by, line) = if by_hand.is_empty() {
                (format!("`make {}`", words(f, "ran")), line(f))
            } else {
                (format!("a person: {by_hand}"), String::new())
            };
            let shown = |v: &Value| {
                if v.is_null() {
                    String::new()
                } else {
                    v.to_string()
                }
            };
            let _ = writeln!(
                out,
                "| {name} | {by} | {line} | {} | {} | {} |",
                shown(&f["before"]),
                shown(&f["value"]),
                words(f, "stands")
            );
        }
    }
    out
}
