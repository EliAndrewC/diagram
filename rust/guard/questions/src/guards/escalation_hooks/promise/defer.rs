// PROCESS: CRUCIAL_DEFECT_NOT_DEFERRED.deferral_held
//
// A KNOWN DEFECT, DEFERRED: the promise rule's neighbor on the coordinating session's Stop. A defect of the lane or the tools costs
// every session until it is mended, so a crucial one is escalated and not left to wait its turn in the queue. A final message that
// puts off a known open one - `should be fixed soon`, `until <task> lands`, `is still open`, `left to the queue` - on a line naming an
// open one ([`is_ours`]) is held until that task is ranked `[blocking]` (above every other, its hand-in landed by the direct
// route), is briefed (a pool tree holds it), or a line of the final message STARTS `DEFER_OK: <why it is not blocking>`, two words or
// more, recorded.
//
// Read from the FINAL MESSAGE alone, its fences, quotations and `>` lines blanked - a defect put off is put off where the turn
// ends. WHICH TASKS COUNT is said by the task's own line, wherever it was filed: a bugfix whose kind is of the tooling domain, a
// standalone `S<n>` or a task of any open feature. A bare `T<n>` is looked up in every open feature: each one open, unranked and
// unbriefed holds the Stop. The tasks are the clone's own, where `make task-add` files and where a `[blocking]` tag is written first.
//
// BUILT IS NOT DEFERRED: a task whose hand-in commit (its last, the pool log's `done` line, as [`on_main`] reads it) is on origin/main,
// staging or develop, or whose done ref or task branch is on origin/main or staging, is built and waits only on its tick or its
// landing, and passes as a briefed one does. Read once a Stop, and only where a deferring line names an open task.

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::{blank, gate, matches_any, re, said, short, words, Gate, Hit, Turn, FENCE, QUOTED};
use karo_base::state::field;
use karo_hooks::protocol::Event;
use karo_lane::class_tags;
use karo_lane::task_refs::TaskRef;
use karo_os::change_kind;
use karo_os::log;
use karo_os::session::Session;
use karo_queue::builder_queue::policy::{self, on_main};
use karo_records::features::lookup::{self, At, Folder, Which};
use karo_records::features::tasks::{self, id_key};
use karo_records::features::{spec_dir, task_view};
use karo_text::names::{key_of, STAGING, STANDALONE};
use karo_text::regex::Lazy;

// Is the open task whose line, after its id, is `title` a defect of the lane or the tools every session runs? Its line says so: the tag
// `[bugfix]`, and a `[kind: <kind>/tooling]`. A bugfix of the map engine holds up the maps alone; a line with no kind says neither.
// PROCESS: CRUCIAL_DEFECT_NOT_DEFERRED.lane_and_tools_only
fn is_ours(title: &str) -> bool {
    class_tags::bugfix(title)
        && matches!(change_kind::of(title), Some(Ok(tag)) if tag.domain == TOOLING)
}

// The tools' domain, as [`change_kind::DOMAINS`] writes it.
const TOOLING: &str = "tooling";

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
        r"(?i)\b(?:(?:should|will|ought to)\s+(?:be\s+)?(?:fixed|mended|land(?:ed)?|resolved)\s+(?:soon|shortly|later)|until\s+(?:F?\d{3}(?:\s+|[.:]))?[ST]\d+[a-z]?(?:'s\s+\w+)?\s+(?:lands|is\s+(?:fixed|landed|mended))|(?:is|are)\s+still\s+open|(?:remains?|stays?)\s+open\b|(?:left|leave|leaves|leaving)\s+(?:\S+\s+){0,4}?(?:to|for)\s+the\s+queue|waits?\s+(?:for|on)\s+the\s+queue)",
    )
});
// A task named: `464 T58`, `F464.T58`, a bare `T58`, or a standalone `S58`.
static TASK: Lazy = Lazy::new(words::task, || {
    re(r"\b(?:F?(\d{3})(?:\s+|[.:]))?([ST]\d+[a-z]?)\b")
});

// Does `text` hold words that put a defect off?
pub(crate) fn deferred(text: &str) -> bool {
    matches_any(&DEFERS, text)
}

// One task a line defers: its feature's key (`464`, or `standalone`), its id, and the file its line stands in, shown from the clone.
struct Owed {
    key: String,
    id: String,
    file: String,
}

// A home of open tasks: its key and its directory.
struct Home {
    key: String,
    dir: PathBuf,
}

// What one Stop reads of the clone, each thing once and only when a deferring line names a task.
struct Ground<'a> {
    clone: &'a Path,
    // Every feature not in `closed/`, and the standalone tasks' home.
    homes: OnceCell<Vec<Home>>,
    // The open lines of a home's directory.
    texts: RefCell<BTreeMap<PathBuf, Rc<str>>>,
    // The tasks whose last hand-in stands on a branch, as `<key> <id>`.
    landed: OnceCell<BTreeSet<String>>,
    refs: OnceCell<Vec<TaskRef>>,
}

impl<'a> Ground<'a> {
    fn new(clone: &'a Path) -> Self {
        Ground {
            clone,
            homes: OnceCell::new(),
            texts: RefCell::default(),
            landed: OnceCell::new(),
            refs: OnceCell::new(),
        }
    }

    fn homes(&self) -> &[Home] {
        self.homes.get_or_init(|| {
            let mut out: Vec<Home> = lookup::features(At::Tree(self.clone), Which::All)
                .unwrap_or_default()
                .into_iter()
                .filter(|f| f.folder != Folder::Closed)
                .map(|f| Home {
                    key: key_of(&f.name),
                    dir: self.clone.join(f.path),
                })
                .collect();
            out.push(Home {
                key: STANDALONE.to_owned(),
                dir: spec_dir::dir(self.clone, STANDALONE),
            });
            out
        })
    }

    // The open tasks of `home` as lines, those that are files of their own too ([`tasks::open_text`]); "" where it has none.
    fn open_of(&self, home: &Home) -> Rc<str> {
        let mut texts = self.texts.borrow_mut();
        let read = || tasks::open_text(&home.dir).unwrap_or_default().into();
        Rc::clone(texts.entry(home.dir.clone()).or_insert_with(read))
    }

    // The open task ids of the home `key`, in its order; none where there is no such home.
    fn open_ids(&self, key: &str) -> Vec<String> {
        let its = self.homes().iter().filter(|h| h.key == key);
        its.flat_map(|h| {
            let text = self.open_of(h);
            open_lines(&text)
                .map(|(id, _)| id.to_owned())
                .collect::<Vec<_>>()
        })
        .collect()
    }

    // IS THE TASK ALREADY BUILT: its done ref (`refs/karo/done/<key>-<id>`) or task branch (`refs/heads/task/<key>-<id>[+...]`) stands on
    // origin/main or staging, or its last hand-in, by the pool's log, on origin/main, staging or develop ([`on_main::read`])? The refs
    // first: the log's reading takes seconds on a busy machine.
    fn built(&self, key: &str, id: &str) -> bool {
        // refs that cannot be read count as none
        let refs = self
            .refs
            .get_or_init(|| karo_lane::task_refs::read(self.clone).unwrap_or_default());
        let name = format!("{key}-{id}");
        let kept = refs.iter().filter(|r| r.name == name).any(|r| {
            [on_main::MAIN, STAGING]
                .iter()
                .any(|rev| holds(self.clone, rev, &r.commit))
        });
        let landed = || {
            // the pool's log in the git common directory the resolver reads, in either layout; none outside a repository
            karo_text::layout::common_dir(self.clone)
                .iter()
                .flat_map(|c| on_main::read(self.clone, c, &|k| self.open_ids(k)))
                .map(|o| o.name())
                .collect()
        };
        kept || self
            .landed
            .get_or_init(landed)
            .contains(&format!("{key} {id}"))
    }

    // The file of the task `id` in `home`, from the clone; the home's directory where the clone does not hold it yet.
    fn file(&self, home: &Home, id: &str) -> String {
        let path =
            task_view::file_of(&home.dir, id).map_or_else(|| home.dir.clone(), |(own, _)| own);
        let shown = path.strip_prefix(self.clone).unwrap_or(&path);
        shown.display().to_string()
    }
}

// Each open task line of `text`: its id, and the line after it.
fn open_lines(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.lines()
        .filter_map(|l| l.strip_prefix("- [ ] ")?.split_once(' '))
}

// Does `rev` exist and hold `commit`?
fn holds(clone: &Path, rev: &str, commit: &str) -> bool {
    let asked = ["merge-base", "--is-ancestor", commit, rev];
    karo_os::tool::ask(clone, "git", &asked, "").ok()
}

// The tasks `line` names that are ours ([`is_ours`]) and open, unranked, unbriefed and unbuilt.
fn owed(ground: &Ground<'_>, line: &str) -> Vec<Owed> {
    // the registry in the git common directory the resolver reads, in either layout
    let trees = karo_text::layout::common_dir(ground.clone)
        .map(|c| karo_text::builder_pool::read(&c))
        .unwrap_or_default();
    let mut out: Vec<Owed> = Vec::new();
    for c in TASK.captures_iter(line).map_while(Result::ok) {
        let named = id_key(c.get(2).map_or("", |m| m.as_str()));
        // a standalone task is of no feature, whatever number stands before it
        let given = if named.starts_with('S') {
            Some(STANDALONE)
        } else {
            c.get(1).map(|m| m.as_str())
        };
        let homes = ground.homes().iter();
        for home in homes.filter(|h| given.is_none_or(|g| g == h.key)) {
            let text = ground.open_of(home);
            let Some((id, title)) = open_lines(&text).find(|(id, _)| id_key(id) == named) else {
                continue;
            };
            let briefed = trees
                .iter()
                .any(|t| key_of(&t.feature) == home.key && t.tasks.iter().any(|x| x == id));
            // PROCESS: CRUCIAL_DEFECT_NOT_DEFERRED.in_hand_passes
            if !is_ours(title)
                || policy::blocking(title)
                || briefed
                || out.iter().any(|o| o.key == home.key && o.id == id)
                || ground.built(&home.key, id)
            {
                continue;
            }
            out.push(Owed {
                key: home.key.clone(),
                id: id.to_owned(),
                file: ground.file(home, id),
            });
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
    let ground = Ground::new(clone);
    for raw in body.lines() {
        let s = blank(&QUOTED, raw.trim());
        if s.starts_with('>') || !deferred(&s) {
            continue;
        }
        let these = owed(&ground, &s);
        if these.is_empty() {
            continue;
        }
        for o in these {
            if !tasks.iter().any(|t| t.key == o.key && t.id == o.id) {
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
    // ESCAPE RECORDED ELSEWHERE: DEFER_OK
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
            let Owed { key, id, file } = o;
            // the rank is named as make task-tag, never as a hand edit of the box
            format!("  {key} {id}: rank it - make task-tag F={key} T={id} TAG=blocking (its box in {file}) - or brief it: make builder-brief T={id} F={key} KIND=fix")
        })
        .collect();
    Some(format!("A KNOWN DEFECT, DEFERRED: the final message puts off an open defect of the lane or the tools:\n{}\nA crucial one is escalated, not left to the queue (the GM 2026-11-30: \"you should be able to escalate those fixes to bypass the normal processes when necessary\"):\n{}\n[blocking] ranks it above every class and lands its hand-in by the direct route. Not blocking? A line of the final message starting `DEFER_OK: <why it is not blocking: 2+ words, 8+ characters>`.", lines.join("\n"), each.join("\n")))
}

#[cfg(test)]
mod tests;
