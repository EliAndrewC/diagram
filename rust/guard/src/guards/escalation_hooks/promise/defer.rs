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
//!
//! BUILT IS NOT DEFERRED (461 T241): a task whose hand-in commit (its last, the pool log's `done` line, as
//! [`on_main`] reads it), done ref or task branch (463 T150) is on origin/main or staging is built and waits only on its tick or its landing, and passes as a
//! briefed one does. Found 2026-11-30 ~09:20Z: after repair r70 the final message named 464 T124/T72/T78 and 461 T237/T92 as owed
//! their ticks, and each was held as a deferred open defect. Read once a Stop, and only where a deferring line names an open task.
// GUARD_EDIT_OK: feature 461 T229 - the deferred-defect Stop rule beside the promise rule
// GUARD_EDIT_OK: feature 463 T150 - a task branch read where a done ref is (step 9, unit B2c)

use std::cell::OnceCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{blank, gate, matches_any, re, short, Gate, Hit, Turn, FENCE, QUOTED};
use crate::protocol::Event;
use crate::shared::builder_queue::policy::{self, on_main};
use crate::shared::builder_queue::task_refs;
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

// GUARD_EDIT_OK: 477 T330 the open boxes read whole, a rolled-over tasks.md's parts too
/// The open tasks of the feature whose tasks.md is `path`, its rolled-over parts read in their place (477 T330); "" where none.
fn open_of(path: &Path) -> String {
    path.parent()
        .and_then(|d| crate::shared::speckit::tasks::open_text(d).ok())
        .unwrap_or_default()
}

/// One task a line defers: `<feature> T<n>` and its tasks.md, shown from the clone.
struct Owed {
    named: String,
    file: String,
}

/// The open task ids of `feature`'s `tasks.md` in the clone, in its order.
fn open_ids(clone: &Path, feature: &str) -> Vec<String> {
    // a feature with no tasks.md reads as an empty one: no open ids
    tasks_of(clone, feature)
        .map(|path| open_of(&path))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("- [ ] "))
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_owned)
        .collect()
}

/// Does `rev` exist and hold `commit`?
fn holds(clone: &Path, rev: &str, commit: &str) -> bool {
    std::process::Command::new("git")
        .arg("-C")
        .arg(clone)
        .args(["merge-base", "--is-ancestor", commit, rev])
        .output()
        .is_ok_and(|o| o.status.success())
}

/// THE TASKS OF [`FEATURES`] ALREADY BUILT (461 T241), as `<feature> T<n>`: each whose last hand-in [`on_main::read`] places on
/// origin/main, staging or develop, and each whose done ref (`refs/l7r/done/<feature>-T<n>`) or task branch
/// (`refs/heads/task/<feature>-T<n>[+...]`, 463 T150) origin/main or staging holds.
fn built(clone: &Path) -> BTreeSet<String> {
    // the pool's log in the git common directory the resolver reads, in either layout (463 T017); none outside a repository
    let common = crate::shared::layout::common_dir(clone);
    let open_of = |k: &str| {
        FEATURES
            .contains(&k)
            .then(|| open_ids(clone, k))
            .unwrap_or_default()
    };
    let mut out: BTreeSet<String> = common
        .iter()
        .flat_map(|c| on_main::read(clone, c, &open_of))
        .map(|o| o.name())
        .collect();
    // each hand-in ref, a done ref or a task branch (463 T150, by `task_refs::read`), as its tasks' features, ids and commit; a
    // ref unread is none, as before
    let refs = task_refs::read(clone).unwrap_or_default();
    let done = refs
        .iter()
        .filter_map(|r| Some((r.name.split_once('-')?, r.commit.as_str())));
    for ((key, id), commit) in done {
        if FEATURES.contains(&key)
            && [on_main::MAIN, on_main::STAGING]
                .iter()
                .any(|rev| holds(clone, rev, commit))
        {
            out.insert(format!("{key} {id}"));
        }
    }
    out
}

/// The open, unranked, unbriefed, unbuilt tasks `line` names; `done` the built ones ([`built`]), read at the first open task named.
fn owed(clone: &Path, line: &str, done: &OnceCell<BTreeSet<String>>) -> Vec<Owed> {
    // the registry in the git common directory the resolver reads, in either layout (463 T017)
    let trees = crate::shared::layout::common_dir(clone)
        .map(|c| crate::shared::builder_pool::read(&c))
        .unwrap_or_default();
    let mut out = Vec::new();
    for c in TASK.captures_iter(line).map_while(Result::ok) {
        let id = format!("T{}", c.get(2).map_or("", |m| m.as_str()));
        let given = c.get(1).map(|m| m.as_str());
        for f in FEATURES.iter().filter(|f| given.is_none_or(|g| g == **f)) {
            // a feature with no tasks.md reads as an empty one (an empty path reads as nothing): no open box, passed over below
            let path = tasks_of(clone, f).unwrap_or_default();
            let text = open_of(&path);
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
            if policy::blocking(rest)
                || briefed
                || out.iter().any(|o: &Owed| o.named == named)
                || done.get_or_init(|| built(clone)).contains(&named)
            {
                continue;
            }
            // the file its box stands in: a rolled-over part where one holds it (477 T330)
            let path = path.parent().map_or(path.clone(), |d| {
                crate::shared::speckit::archive::tasks_parts::holding(d, &id)
            });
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
    let done = OnceCell::new();
    for raw in body.lines() {
        let s = blank(&QUOTED, raw.trim());
        if s.starts_with('>') || !deferred(&s) {
            continue;
        }
        let these = owed(clone, &s, &done);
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
            said: short(&s),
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
            // GUARD_EDIT_OK: feature 461 T236 - the rank named as make task-tag, never a hand edit of the box
            format!("  {}: rank it - make task-tag F={f} T={id} TAG=blocking (its box in {}) - or brief it: make builder-brief T={id} F={f} KIND=fix", o.named, o.file)
        })
        .collect();
    Some(format!("A KNOWN DEFECT, DEFERRED: the final message puts off an open defect of the lane or the tools:\n{}\nA crucial one is escalated, not left to the queue (the GM 2026-11-30: \"you should be able to escalate those fixes to bypass the normal processes when necessary\"):\n{}\n[blocking] ranks it above every class and lands its hand-in by the direct route. Not blocking? A line of the final message starting `DEFER_OK: <why it is not blocking>`.", lines.join("\n"), each.join("\n")))
}

#[cfg(test)]
mod tests;
