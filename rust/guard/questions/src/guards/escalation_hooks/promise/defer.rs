// PROCESS: CRUCIAL_DEFECT_NOT_DEFERRED.deferral_held
//
// A KNOWN DEFECT, DEFERRED: the promise rule's neighbor on the coordinating session's Stop. A defect of the lane or the tools costs
// every session until it is mended, so a crucial one is escalated and not left to wait its turn in the queue. A final message that
// puts off a known open one - `should be fixed soon`, `until <task> lands`, `is still open`, `left to the queue` - on a line naming an
// open task of [`FEATURES`] is held until that task is ranked `[blocking]` (above every other, its hand-in landed by the direct
// route), is briefed (a pool tree holds it), or a line of the final message STARTS `DEFER_OK: <why it is not blocking>`, two words or
// more, recorded.
//
// Read from the FINAL MESSAGE alone, its fences, quotations and `>` lines blanked - a defect put off is put off where the turn
// ends. A bare `T<n>` is looked up in each feature of [`FEATURES`]: either one open, unranked and unbriefed holds the Stop. The
// boxes are the clone's own `tasks.md`, where `make task-add` files and where a `[blocking]` tag is written first.
//
// BUILT IS NOT DEFERRED: a task whose hand-in commit (its last, the pool log's `done` line, as [`on_main`] reads it) is on origin/main,
// staging or develop, or whose done ref or task branch is on origin/main or staging, is built and waits only on its tick or its
// landing, and passes as a briefed one does. Read once a Stop, and only where a deferring line names an open task.

use std::cell::OnceCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::{blank, gate, matches_any, re, said, short, words, Gate, Hit, Turn, FENCE, QUOTED};
use l7r_base::log;
use l7r_base::regex::Lazy;
use l7r_base::session::Session;
use l7r_base::state::field;
use l7r_hooks::protocol::Event;
use l7r_queue::builder_queue::policy::{self, on_main};

// CONVENTION: the features whose open tasks are defects of the lane or the tools every session runs: 461 is the landing lane, 464 the
// checks a change passes on its way through `staging`, `develop` and `main`.
// PROCESS: CRUCIAL_DEFECT_NOT_DEFERRED.lane_and_tools_only
pub(crate) const FEATURES: [&str; 2] = ["461", "464"];

// Whether `text` could match [`DEFERS`]: the words of one of its forms.
fn could_defer(text: &str) -> bool {
    let both = |a: &[&str], b: &[&str]| said(text, a) && said(text, b);
    both(
        &["soon", "shortly", "later"],
        &["fixed", "mended", "land", "resolved"],
    ) || both(&["until"], &["lands", "landed", "fixed", "mended"])
        || both(&["open"], &["still", "remain", "stay"])
        || said(text, &["queue"])
}

// What puts a defect off. `is open` alone is left out (a task is open while it is built), as is `until the gate finishes` (a wait on
// work in hand, which the lane-wait rules hold).
static DEFERS: Lazy = Lazy::new(could_defer, || {
    re(
        r"(?i)\b(?:(?:should|will|ought to)\s+(?:be\s+)?(?:fixed|mended|land(?:ed)?|resolved)\s+(?:soon|shortly|later)|until\s+(?:\d{3}\s+)?[ST]\d+(?:'s\s+\w+)?\s+(?:lands|is\s+(?:fixed|landed|mended))|(?:is|are)\s+still\s+open|(?:remains?|stays?)\s+open\b|(?:left|leave|leaves|leaving)\s+(?:\S+\s+){0,4}?(?:to|for)\s+the\s+queue|waits?\s+(?:for|on)\s+the\s+queue)",
    )
});
// A task named: `464 T58` or a bare `T58`.
static TASK: Lazy = Lazy::new(words::task, || re(r"\b(?:(\d{3})\s+)?([ST]\d+)\b"));

// Does `text` hold words that put a defect off?
pub(crate) fn deferred(text: &str) -> bool {
    matches_any(&DEFERS, text)
}

// The `tasks.md` of feature `feature` in the clone, in either layout.
fn tasks_of(clone: &Path, feature: &str) -> Option<PathBuf> {
    l7r_records::features::spec_dir::matching(clone, feature)
        .iter()
        .map(|d| d.join("tasks.md"))
        .find(|p| p.is_file())
}

// The open tasks of the feature whose tasks.md is `path`, its rolled-over parts read in their place; "" where none.
fn open_of(path: &Path) -> String {
    path.parent()
        .and_then(|d| l7r_records::features::tasks::open_text(d).ok())
        .unwrap_or_default()
}

// One task a line defers: `<feature> T<n>` and its tasks.md, shown from the clone.
struct Owed {
    named: String,
    file: String,
}

// The open task ids of `feature`'s `tasks.md` in the clone, in its order.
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

// Does `rev` exist and hold `commit`?
fn holds(clone: &Path, rev: &str, commit: &str) -> bool {
    let asked = ["merge-base", "--is-ancestor", commit, rev];
    l7r_base::tool::ask(clone, "git", &asked, "").ok()
}

// THE TASKS OF [`FEATURES`] ALREADY BUILT, as `<feature> T<n>`: each whose last hand-in [`on_main::read`] places on origin/main,
// staging or develop, and each whose done ref (`refs/l7r/done/<feature>-T<n>`) or task branch (`refs/heads/task/<feature>-T<n>[+...]`)
// origin/main or staging holds.
fn built(clone: &Path) -> BTreeSet<String> {
    // the pool's log in the git common directory the resolver reads, in either layout; none outside a repository
    let common = l7r_base::layout::common_dir(clone);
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
    // each hand-in ref, a done ref or a task branch (by `task_refs::read`), as its tasks' features, ids and commit; refs that cannot be
    // read count as none
    let refs = l7r_lane::task_refs::read(clone).unwrap_or_default();
    let done = refs
        .iter()
        .filter_map(|r| Some((r.name.split_once('-')?, r.commit.as_str())));
    for ((key, id), commit) in done {
        if FEATURES.contains(&key)
            && [on_main::MAIN, l7r_base::names::STAGING]
                .iter()
                .any(|rev| holds(clone, rev, commit))
        {
            out.insert(format!("{key} {id}"));
        }
    }
    out
}

// The open, unranked, unbriefed, unbuilt tasks `line` names; `done` the built ones ([`built`]), read at the first open task named.
fn owed(clone: &Path, line: &str, done: &OnceCell<BTreeSet<String>>) -> Vec<Owed> {
    // the registry in the git common directory the resolver reads, in either layout
    let trees = l7r_base::layout::common_dir(clone)
        .map(|c| l7r_base::builder_pool::read(&c))
        .unwrap_or_default();
    let mut out = Vec::new();
    for c in TASK.captures_iter(line).map_while(Result::ok) {
        let id = c.get(2).map_or("", |m| m.as_str());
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
                .any(|t| t.feature.starts_with(*f) && t.tasks.iter().any(|x| x == id));
            let named = format!("{f} {id}");
            // PROCESS: CRUCIAL_DEFECT_NOT_DEFERRED.in_hand_passes
            if policy::blocking(rest)
                || briefed
                || out.iter().any(|o: &Owed| o.named == named)
                || done.get_or_init(|| built(clone)).contains(&named)
            {
                continue;
            }
            // the file its box stands in: a rolled-over part where one holds it
            let path = path.parent().map_or(path.clone(), |d| {
                l7r_records::features::archive::tasks_parts::holding(d, &id)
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

// The rule, on one Stop of the coordinating session (`promise::stop` asks it beside the owed and promise rules).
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
            // the rank is named as make task-tag, never as a hand edit of the box
            format!("  {}: rank it - make task-tag F={f} T={id} TAG=blocking (its box in {}) - or brief it: make builder-brief T={id} F={f} KIND=fix", o.named, o.file)
        })
        .collect();
    Some(format!("A KNOWN DEFECT, DEFERRED: the final message puts off an open defect of the lane or the tools:\n{}\nA crucial one is escalated, not left to the queue (the GM 2026-11-30: \"you should be able to escalate those fixes to bypass the normal processes when necessary\"):\n{}\n[blocking] ranks it above every class and lands its hand-in by the direct route. Not blocking? A line of the final message starting `DEFER_OK: <why it is not blocking>`.", lines.join("\n"), each.join("\n")))
}

#[cfg(test)]
mod tests;
