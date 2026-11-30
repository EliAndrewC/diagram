//! A KNOWN DEFECT, DEFERRED (feature 461 T229): the promise rule's neighbor on the coordinating session's Stop. A final message that
//! puts off a known open defect of the lane or the tools - `should be fixed soon`, `until <task> lands`, `is still open`, `left to
//! the queue` - on a line naming an open task of [`FEATURES`] is held until that task is ranked `[blocking]` (461 T228's class,
//! above every other, its hand-in landed by the direct route), is briefed (a pool tree holds it), or a line of the final message
//! STARTS `DEFER_OK: <why it is not blocking>`, two words or more, recorded. WHY (the GM 2026-11-30: "why did you need me to remind
//! you about the escalation/bypass as an option for things you know are crucial and causing issues and need to land on an emergency
//! basis? Does that reflect a needed hook or subagent check or something which is currently missing?"): that day the session wrote
//! of 464 T58 (`make lane-stop` stopping the wrong runner) `T58 should be fixed soon` and waited for the queue.
//!
//! Read from the FINAL MESSAGE alone, its fences, quotations and `>` lines blanked - a defect put off is put off where the turn
//! ends. A bare `T<n>` is looked up in each feature of [`FEATURES`]: either one open, unranked and unbriefed holds the Stop. The
//! boxes are the clone's own `tasks.md`, where `make task-add` files and where a `[blocking]` tag is written first.
// GUARD_EDIT_OK: feature 461 T229 - the deferred-defect Stop rule beside the promise rule

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{blank, gate, matches_any, re, short, Gate, Hit, Turn, FENCE, QUOTED};
use crate::protocol::Event;
use crate::shared::builder_queue::policy;
use crate::shared::log;
use crate::shared::session::Session;
use crate::shared::state::field;

/// CONVENTION: the features whose open tasks are defects of the lane or the tools every session runs (461 the landing lane, 464
/// the three branches' tiers), as the task line names them.
pub(crate) const FEATURES: [&str; 2] = ["461", "464"];

/// What puts a defect off. Fitted to the words of 2026-11-30 and the task line's own; `is open` alone is left out (a task is open
/// while it is built), as is `until the gate finishes` (a wait on work in hand, which the lane-wait rules hold).
static DEFERS: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"(?i)\b(?:(?:should|will|ought to)\s+(?:be\s+)?(?:fixed|mended|land(?:ed)?|resolved)\s+(?:soon|shortly|later)|until\s+(?:\d{3}\s+)?T\d+(?:'s\s+\w+)?\s+(?:lands|is\s+(?:fixed|landed|mended))|(?:is|are)\s+still\s+open|(?:remains?|stays?)\s+open\b|(?:left|leave|leaves|leaving)\s+(?:\S+\s+){0,4}?(?:to|for)\s+the\s+queue|waits?\s+(?:for|on)\s+the\s+queue)",
    )
});
/// A task named: `464 T58` or a bare `T58`.
static TASK: LazyLock<Regex> = LazyLock::new(|| re(r"\b(?:(\d{3})\s+)?T(\d+)\b"));

/// Does `text` hold words that put a defect off?
pub(crate) fn deferred(text: &str) -> bool {
    matches_any(&DEFERS, text)
}

/// The one `specs/<feature>-*/tasks.md` of the clone.
fn tasks_of(clone: &Path, feature: &str) -> Option<PathBuf> {
    let prefix = format!("{feature}-");
    let mut found: Vec<PathBuf> = std::fs::read_dir(clone.join("specs"))
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with(&prefix))
        })
        .filter(|p| p.join("tasks.md").is_file())
        .collect();
    found.sort();
    found.first().map(|d| d.join("tasks.md"))
}

/// One task a line defers: `<feature> T<n>` and its tasks.md, shown from the clone.
struct Owed {
    named: String,
    file: String,
}

/// The open, unranked, unbriefed tasks `line` names.
fn owed(clone: &Path, line: &str) -> Vec<Owed> {
    let trees =
        crate::shared::builder_pool::read(&crate::guards::event_log_hooks::common_git_dir(clone));
    let mut out = Vec::new();
    for c in TASK.captures_iter(line).map_while(Result::ok) {
        let id = format!("T{}", c.get(2).map_or("", |m| m.as_str()));
        let given = c.get(1).map(|m| m.as_str());
        for f in FEATURES.iter().filter(|f| given.is_none_or(|g| g == **f)) {
            let Some(path) = tasks_of(clone, f) else {
                continue;
            };
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            let open = format!("- [ ] {id} ");
            let Some(rest) = text
                .lines()
                .find_map(|l| l.trim_start().strip_prefix(&open))
            else {
                continue;
            };
            let briefed = trees
                .iter()
                .any(|t| t.feature.starts_with(*f) && t.tasks.contains(&id));
            let named = format!("{f} {id}");
            if policy::blocking(rest) || briefed || out.iter().any(|o: &Owed| o.named == named) {
                continue;
            }
            let file = path
                .strip_prefix(clone)
                .unwrap_or(&path)
                .display()
                .to_string();
            out.push(Owed { named, file });
        }
    }
    out
}

/// The rule, on one Stop of the coordinating session (`promise::stop` asks it beside the owed and promise rules).
pub(crate) fn rule(
    _: &[Hit],
    _: &Turn,
    event: &Event,
    session: &Session,
    clone: &Path,
) -> Option<String> {
    let message = field(&event.input, "last_assistant_message");
    let body = blank(&FENCE, message).replace('\u{2019}', "'");
    let mut hits: Vec<Hit> = Vec::new();
    let mut tasks: Vec<Owed> = Vec::new();
    for raw in body.lines() {
        let s = blank(&QUOTED, raw.trim());
        if s.starts_with('>') || !deferred(&s) {
            continue;
        }
        let these = owed(clone, &s);
        if these.is_empty() {
            continue;
        }
        for o in these {
            if !tasks.iter().any(|t| t.named == o.named) {
                tasks.push(o);
            }
        }
        hits.push(Hit {
            rule: "deferred-defect",
            phrase: String::new(),
            line: short(&s),
        });
    }
    let mine: Vec<&Hit> = hits.iter().collect();
    match gate("defer", "DEFER_OK", &mine, event, session, clone) {
        Gate::Pass => return None,
        Gate::Refuse(text) => return Some(text),
        Gate::Check => {}
    }
    let lines: Vec<String> = hits.iter().map(|h| format!("  {}", h.line)).collect();
    log::fire(
        "defer",
        "blocked",
        &lines.join("; "),
        "deferred-defect",
        &event.input,
        session,
    );
    let each: Vec<String> = tasks
        .iter()
        .map(|o| {
            let (f, id) = o.named.split_once(' ').unwrap_or_default();
            format!("  {}: rank it - `[blocking]` after its id in {} - or brief it: make builder-brief T={id} F={f} KIND=fix", o.named, o.file)
        })
        .collect();
    Some(format!("A KNOWN DEFECT, DEFERRED: the final message puts off an open defect of the lane or the tools:\n{}\nA crucial one is escalated, not left to the queue (the GM 2026-11-30: \"you should be able to escalate those fixes to bypass the normal processes when necessary\"):\n{}\n[blocking] ranks it above every class and lands its hand-in by the direct route. Not blocking? A line of the final message starting `DEFER_OK: <why it is not blocking>`.", lines.join("\n"), each.join("\n")))
}

#[cfg(test)]
mod tests;
