// WHAT THE SCHEDULING POLICY ASKS OF A FEATURE AND A TASK: a task's waits (`waits_on`, `Lands`), a feature's holds, whether a task
// is performance work, the open performance, bugfix and unqueued work of every active feature, the set-down since a start - and the
// policy's class pick that the Stop names and `make task-start` asks. The set-down Stop guard (`l7r_set_down`) reads these here and
// stands above this crate, so an edit of that guard rebuilds none of the queue's dependents.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use crate::builder_queue::common_of;
use crate::builder_queue::perf::performance;
use crate::builder_queue::policy::{self, Ranked, Ranking};
use l7r_base::state::field;
use l7r_records::features::lookup::{feature, is_feature_id, task, At};
use l7r_records::features::task_view;

fn re(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// An open box of tasks.md: its id and the rest of its line.
static OPEN: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^- \[ \] ([ST]\d+[a-z]?) (.*)$"));

// A log's rows, none where it is absent.
//
// # Errors
// A log that cannot be read.
pub fn rows(path: &Path) -> Result<Vec<Value>, String> {
    if !path.is_file() {
        return Ok(Vec::new());
    }
    // `read` names the file in its error, so a refusal over it says which
    let text = read(path)?;
    // a start that `make task-unstart` took back reads as no start; no log but the start log holds an `unstart` row
    Ok(l7r_records::features::marks::live_starts(&text)
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect())
}

// A task its line says it comes after (`after T86`).
static AFTER: LazyLock<Regex> = LazyLock::new(|| re(r"\bafter ([ST]\d+[a-z]?)\b"));
// An open task's line saying it lands before another (`lands before T22`): that other waits on its landing.
static BEFORE: LazyLock<Regex> = LazyLock::new(|| re(r"\blands before ([ST]\d+[a-z]?)\b"));
// A full day in microseconds.
const DAY_MICROS: i64 = 86_400 * 1_000_000;

// Each feature's landings, read once a Stop: the feature, then each task's latest landing in microseconds past the epoch.
pub type Lands = HashMap<String, HashMap<String, i64>>;

// An ISO time in microseconds past the epoch, UTC. A time without a zone is read as UTC.
#[must_use]
pub fn instant(text: &str) -> Option<i64> {
    l7r_os::iso::moment(text).map(|(at, zone)| at - zone.unwrap_or(0))
}

// Now, in microseconds past the epoch: `L7R_WAITS_NOW` (an ISO time, for the tests), else the clock.
#[must_use]
pub fn now() -> i64 {
    l7r_text::env::opt("L7R_WAITS_NOW")
        .and_then(|n| instant(&n))
        .unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| i64::try_from(d.as_micros()).unwrap_or(i64::MAX))
        })
}

// Each task's latest landing in a feature's event log: each land `end` line that landed (`landed` true), at its `t1`, for every
// task in its `tasks` (a batch lands several), else its `task`. A task the log holds no such line for has none, and reads as landed
// long ago.
pub fn landings(root: &Path, feature: &str) -> Result<HashMap<String, i64>, String> {
    let log = l7r_text::layout::log_path(root, feature);
    let mut out = HashMap::new();
    // a ranking that reads these is kept only while they read the same: said before a missing log returns, or the first landing it is
    // made for would move no print
    let text = crate::builder_queue::policy::kept::land_lines(&common_of(root), &log);
    if !log.is_file() {
        return Ok(out);
    }
    readable(&log)?;
    for row in text
        .lines()
        .filter(|l| l.contains(r#""step":"end""#))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|r| r.get("landed").and_then(Value::as_bool) == Some(true))
    {
        let Some(at) = instant(field(&row, "t1")) else {
            continue;
        };
        let tasks: Vec<&str> = row.get("tasks").and_then(Value::as_array).map_or_else(
            || vec![field(&row, "task")],
            |list| list.iter().filter_map(Value::as_str).collect(),
        );
        for task in tasks {
            let last = out.entry(task.to_owned()).or_insert(at);
            *last = (*last).max(at);
        }
    }
    Ok(out)
}

// What a task named by an open GM question waits on, where nothing else holds it ([`waits`]); the ready-for-the-GM list matches it.
const GM_ANSWER: &str = "the GM's answer to a question naming it";

// What a task cannot start for yet, as the passed-over reason says it; none where it can start. It waits where its `(waits: ...)`
// clause is unmet (`l7r_records::features::waits`), where it comes `after T<n>` an open task, where an open task's line says it
// `lands before` it, or where an open GM question names it. The scheduling policy, its class pick ([`policy_pick`]) and the Stop
// all ask this one reading, so none names a task that another would not start. `boxes` are the feature's open boxes; the event log
// is read only for a clause that names a day after a landing.
// PROCESS: SESSION_SET_DOWN_CHECKED.waiting_unnamed
pub(super) fn waits(
    root: &Path,
    feature: &str,
    boxes: &Boxes<'_>,
    (id, title): (&str, &str),
    lands: &mut Lands,
) -> Result<Option<String>, String> {
    // the plain word is looked for first, for speed: a line without it cannot match
    let after = title.contains("after ").then(|| AFTER.captures_iter(title));
    let mut on: Vec<&str> = after
        .into_iter()
        .flatten()
        .map_while(Result::ok)
        .filter_map(|c| c.get(1).map(|m| m.as_str()))
        .filter(|t| boxes.open(t, id))
        .collect();
    on.extend(boxes.before(id));
    let clause = landing(title);
    if let Some((_, named)) = &clause {
        on.extend(boxes.others(id).filter(|o| named(o)));
    }
    let outside: Vec<&str> = task_view::waits_outside(title)
        .into_iter()
        .filter(|word| {
            crate::builder_queue::memo::kept("stands open", &root.join(word), || {
                stands_open(root, word)
            })
        })
        .collect();
    on.extend(outside);
    if !on.is_empty() {
        let mut seen = HashSet::new();
        on.retain(|t| seen.insert(*t));
        return Ok(Some(on.join(", ")));
    }
    if let Some(at) = until_waits(title) {
        return Ok(Some(format!("the time its line gives, {at}")));
    }
    if asks_the_gm(root, feature, id) {
        return Ok(Some(GM_ANSWER.to_owned()));
    }
    match clause {
        Some((true, named)) if within_day(root, feature, &named, lands)? => {
            Ok(Some("the day its line gives after a landing".to_owned()))
        }
        _ => Ok(None),
    }
}

// Whether `word`, a task or a feature a task's line waits on, is still open in the tree `root`. One found nowhere is read as open:
// the wait stays and is said, where reading it as met would start the task early.
fn stands_open(root: &Path, word: &str) -> bool {
    let at = At::Tree(root);
    if is_feature_id(word) {
        return feature(at, word).map_or(true, |f| {
            l7r_records::features::state(&root.join(f.path)).map_or(true, |s| s != "closed")
        });
    }
    task(at, word).map_or(true, |t| t.open)
}

// [`waits`] for the builders' scheduling policy and queue: `feature` the feature's directory name, `boxes` its open boxes, `lands`
// read once a ranking.
//
// # Errors
// A GM-review log or an event log a wait reads that cannot be read.
pub fn waits_on(
    root: &Path,
    feature: &str,
    boxes: &[(String, String)],
    task: (&str, &str),
    lands: &mut Lands,
) -> Result<Option<String>, String> {
    waits(root, feature, &Boxes::of(boxes), task, lands)
}

// The feature's open boxes, the GM's review box left out.
pub fn open_boxes(text: &str) -> Vec<(String, String)> {
    OPEN.captures_iter(text)
        .map_while(Result::ok)
        .filter_map(|m| Some((m.get(1)?.as_str().to_owned(), m.get(2)?.as_str().to_owned())))
        .filter(|(_, title)| !title.starts_with("GM review"))
        .collect()
}

// Whether the spec's status line closes the feature. A spec that cannot be read closes nothing.
fn closed_by_status(spec_dir: &Path) -> bool {
    l7r_records::features::closed_by_status(spec_dir).unwrap_or(false)
}

// An open task of an active feature: its feature's directory name, its id and the rest of its line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenTask {
    // The feature's directory name under `specs/`.
    pub feature: String,
    // The task's id.
    pub id: String,
    // The rest of its line.
    pub title: String,
}

fn readable(path: &Path) -> Result<(), String> {
    std::fs::File::open(path).map_or_else(|e| Err(format!("{}: {e}", path.display())), |_| Ok(()))
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

// THE ACTIVE TEST: a feature's open boxes, or none where it is not active - no open box but the GM's, set down at or after `since`
// (its last task-start), or closed by its spec's status line, asked last. With `starting`, the feature whose task is being started:
// its set-downs count for nothing, since the start ends them.
pub fn active(
    root: &Path,
    downs: &[Value],
    feature: &str,
    since: &str,
    starting: bool,
) -> Result<Vec<(String, String)>, String> {
    let spec_dir = l7r_records::features::spec_dir::dir(root, feature);
    let tasks = spec_dir.join("tasks.md");
    if feature.is_empty() || !l7r_records::features::spec_dir::has_tasks(&spec_dir) {
        return Ok(Vec::new());
    }
    if tasks.is_file() {
        read(&tasks)?;
    }
    // the open boxes of the parts a long tasks file is split into count too
    let boxes = open_kept(&spec_dir)?;
    let set_down = !starting && set_down_since::down_since(downs, feature, since);
    if boxes.is_empty() || set_down || closed_by_status(&spec_dir) {
        return Ok(Vec::new());
    }
    Ok(boxes)
}

// The open boxes of the feature directory `spec_dir`, the parts a long tasks file is split into too. Kept for a ranking, whose class walks
// each ask every active feature.
fn open_kept(spec_dir: &Path) -> Result<Vec<(String, String)>, String> {
    crate::builder_queue::memo::kept("open boxes", spec_dir, || {
        let text = l7r_records::features::tasks::open_text(spec_dir)?;
        Ok(open_boxes(&text))
    })
}

// The clone's features by their last task-start, the latest first, as (feature, its last start). Kept for a ranking, which asks it
// several times.
fn started(git_dir: &Path) -> Result<Vec<(String, String)>, String> {
    crate::builder_queue::memo::kept("started", git_dir, || {
        let mut last: Vec<(String, String)> = Vec::new();
        for row in rows(&git_dir.join("task-starts.jsonl"))? {
            let (feature, utc) = (field(&row, "feature"), field(&row, "utc"));
            last.retain(|(f, _)| f != feature);
            last.push((feature.to_owned(), utc.to_owned()));
        }
        last.reverse();
        Ok(last)
    })
}

// PROCESS: BUILDER_SCHEDULING_POLICY.one_ranking
// THE SCHEDULING POLICY'S CLASS PICK: the first work of [`crate::builder_queue::policy::ranked`] that is of a CLASS - performance
// work or a process bugfix, say, of any feature. It is the one pick that both the Stop's "start the next" names ([`policy_pick`])
// and `make task-start`'s refusal asks ([`policy_departure`]), so the Stop never names a task the start refuses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pick {
    // The feature's directory name under `specs/`.
    pub feature: String,
    // The feature's key, the number its name opens with.
    pub key: String,
    // Its tasks: one, or a queue entry's bundle.
    pub tasks: Vec<String>,
    // Its first task's line after the id.
    pub title: String,
    // Why the policy ranks it first ([`crate::builder_queue::policy::Ranked::why`]).
    pub why: String,
}

// A feature directory's key: the number its name opens with.
fn key_of(name: &str) -> String {
    l7r_text::names::key_of(name)
}

// The clone's feature directory keyed `key` (the first by name) and its open boxes; an empty name where none is.
fn feature_of(clone: &Path, key: &str) -> (String, Vec<(String, String)>) {
    let Some(dir) = l7r_records::features::spec_dir::matching(clone, key)
        .into_iter()
        .next()
    else {
        return (String::new(), Vec::new());
    };
    // the open boxes of the parts a long tasks file is split into count too
    let boxes = l7r_records::features::tasks::open_text(&dir)
        .map(|t| open_boxes(&t))
        .unwrap_or_default();
    (l7r_records::features::spec_dir::name(&dir), boxes)
}

// The tree whose specs the policy ranks, for the git common directory `git_dir`: the coordinator's, as the layout resolver gives
// it. The common directory's parent would not do, since in the develop branch layout that is the main checkout, whose specs are
// main's.
fn clone_of(git_dir: &Path) -> PathBuf {
    l7r_text::layout::Layout::from_common(git_dir).coordinator()
}

// The ranking of the coordinator's tree ([`clone_of`]) of the git common directory `git_dir`, with `prefer` the feature directory
// whose key it prefers, and the place of its first class work. Every piece of it can start: a queue entry or a repair by its
// queue's state, an unlisted task by the policy's own walk, which skips one a ruling holds, a parked stage's or one that waits. The
// policy reads a file it cannot read as none, so the files its walk of the active features reads (the logs, tasks.md, plan.md) are
// read here first and an error is returned: a broken file must not turn the rule off without a word.
fn first_class(git_dir: &Path, prefer: &str) -> Result<(Ranking, Option<usize>), String> {
    let clone = clone_of(git_dir);
    open_performance(&clone, git_dir, prefer)?;
    let r = policy::ranked(&clone, &key_of(prefer));
    let at = r.work.iter().position(|w| w.class.is_some());
    Ok((r, at))
}

// `w` as a [`Pick`], its title read from its feature's boxes.
fn pick_of(git_dir: &Path, w: &Ranked) -> Pick {
    let (feature, boxes) = feature_of(&clone_of(git_dir), &w.work.key);
    let first = w.work.tasks.first().cloned().unwrap_or_default();
    let title = boxes
        .into_iter()
        .find(|(id, _)| *id == first)
        .map(|(_, t)| t)
        .unwrap_or_default();
    Pick {
        feature,
        key: w.work.key.clone(),
        tasks: w.work.tasks.clone(),
        title,
        why: w.why.clone(),
    }
}

// THE STOP'S START-THE-NEXT: the policy's class pick ([`Pick`]), `prefer` the feature the turn worked; none where no class work can
// start, and the Stop then names the first box of its feature that can.
//
// # Errors
// A start or set-down log, a tasks.md or a plan.md the walk of the active features reads that cannot be read.
pub fn policy_pick(git_dir: &Path, prefer: &str) -> Result<Option<Pick>, String> {
    let (r, at) = first_class(git_dir, prefer)?;
    Ok(at.map(|i| pick_of(git_dir, &r.work[i])))
}

// `MAKE TASK-START`'S DEPARTURE: the policy's class pick, where the work asked for - `tasks` of the feature `prefer` being started
// - ranks below it by its class or its feature's form. The test is the one a brief makes (`policy::departs_from`); the caller's
// feature, name order and queue order break ties and are never a departure. None where the pick shares a task with the work asked.
// A bundle is asked by each member, and any member below the pick departs, so no task passes the class rule by being bundled with a
// class task. Only a class pick departs here: a start is no handout, and its builder's brief was held to the form's test already.
//
// # Errors
// As [`policy_pick`].
pub fn policy_departure(
    git_dir: &Path,
    prefer: &str,
    tasks: &[String],
) -> Result<Option<Pick>, String> {
    let (r, at) = first_class(git_dir, prefer)?;
    let Some(pick) = at.map(|i| &r.work[i]) else {
        return Ok(None);
    };
    let clone = clone_of(git_dir);
    let gone = policy::departs_from(pick, &r, &clone, &key_of(prefer), tasks);
    Ok(gone.map(|(p, _)| pick_of(git_dir, p)))
}

// EVERY OPEN PERFORMANCE TASK OF EVERY ACTIVE FEATURE, each [`performance`] box: `prefer` first, then each active feature by its
// last task-start, a held feature (not `prefer`) and a parked stage's task skipped. A task that waits is not skipped: the builders'
// queue names one with no `queue.txt` line until its line is written, and a line with `waits=` is what quiets it. The plan is cut
// once to its checklist headings, the only lines [`performance`] reads of it, so that no open box searches a whole long plan.
//
// # Errors
// A start or set-down log, a tasks.md or a plan.md that cannot be read.
pub fn open_performance(
    root: &Path,
    git_dir: &Path,
    prefer: &str,
) -> Result<Vec<OpenTask>, String> {
    open_where(root, git_dir, prefer, true)
}

// EVERY OPEN BOX OF THE OTHER CLASSES OF EVERY ACTIVE FEATURE: [`open_performance`]'s walk, collecting each process bugfix
// ([`crate::builder_queue::policy::bugfix`]), each `[blocking]` box ([`crate::builder_queue::policy::blocking`]), each
// `[detection]` box and each measurement ([`crate::builder_queue::policy::measurement`]). These classes rank across every feature,
// so the policy must be able to name one no queue line lists.
//
// # Errors
// A start or set-down log, or a tasks.md, that cannot be read. No plan is read: only performance work is marked there.
pub fn open_bugfix(root: &Path, git_dir: &Path, prefer: &str) -> Result<Vec<OpenTask>, String> {
    open_where(root, git_dir, prefer, false)
}

// THE ACTIVE OPEN FEATURES NO QUEUE NAMES: [`crate::builder_queue::unqueued::features`] less any that a ruling holds or whose
// set-down no later start ends ([`active`], its `since` the feature's last start, else the start of time). The policy's form walk
// puts each one's open boxes forward.
//
// # Errors
// A start or set-down log, or a tasks.md, that cannot be read.
pub fn open_unqueued(root: &Path, git_dir: &Path) -> Result<Vec<String>, String> {
    let downs = rows(&git_dir.join("set-downs.jsonl"))?;
    let starts = started(git_dir)?;
    let mut out = Vec::new();
    for name in crate::builder_queue::unqueued::features(root) {
        let since = starts
            .iter()
            .find(|(f, _)| *f == name)
            .map_or("", |(_, u)| u.as_str());
        if holds::held(root, &name).is_none()
            && !active(root, &downs, &name, since, false)?.is_empty()
        {
            out.push(name);
        }
    }
    Ok(out)
}

// The walk of [`open_performance`] and [`open_bugfix`]: `perf` picks the performance boxes, else those of the other classes.
fn open_where(
    root: &Path,
    git_dir: &Path,
    prefer: &str,
    perf: bool,
) -> Result<Vec<OpenTask>, String> {
    let downs = rows(&git_dir.join("set-downs.jsonl"))?;
    let mut order = started(git_dir)?;
    // A feature holding a builders' queue is active with no live start, since builders run no `make task-start`; without this a
    // caller that prefers no feature (`make builder-next`, the pool-idle Stop) would be named none of its class work. Its `since`
    // is the start of time, so a set-down with no start after it stands. A queue.txt of another form (a page session's) walks no
    // feature in.
    for dir in crate::builder_queue::queues(root) {
        let name = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let builders = crate::builder_queue::staged_waits::read(&dir)
            .is_ok_and(|t| crate::builder_queue::parse(&t).is_ok());
        if builders && !order.iter().any(|(f, _)| *f == name) {
            order.push((name, String::new()));
        }
    }
    // an open feature whose spec is ruled FAITHFUL is walked too, though it has no queue and no start
    for name in crate::builder_queue::unqueued::features(root) {
        if !order.iter().any(|(f, _)| *f == name) {
            order.push((name, String::new()));
        }
    }
    if !prefer.is_empty() {
        order.retain(|(f, _)| f != prefer);
        order.insert(0, (prefer.to_owned(), String::new()));
    }
    let mut out = Vec::new();
    for (feature, since) in order {
        if feature != prefer && holds::held(root, &feature).is_some() {
            continue;
        }
        let boxes = active(root, &downs, &feature, &since, feature == prefer)?;
        let spec_dir = l7r_records::features::spec_dir::dir(root, &feature);
        let plan_path = spec_dir.join("plan.md");
        let plan = if !perf || boxes.is_empty() || !plan_path.is_file() {
            String::new()
        } else {
            // read first for its error, then whole, with the checklist headings of the parts a long plan is split into
            read(&plan_path)?;
            l7r_records::features::archive::plan_parts::full(&spec_dir)
        };
        let headings = crate::builder_queue::perf::headings(&plan);
        for (id, title) in boxes {
            let class = if perf {
                performance(&id, &title, &headings)
            } else {
                crate::builder_queue::policy::bugfix(&title)
                    || crate::builder_queue::policy::blocking(&title)
                    || crate::builder_queue::policy::detection(&title)
                    || crate::builder_queue::policy::measurement(&title)
            };
            // PROCESS: SESSION_SET_DOWN_CHECKED.parked_unnamed
            if class && l7r_tree_walk::parked::held_task(root, git_dir, &title).is_none() {
                out.push(OpenTask {
                    feature: feature.clone(),
                    id,
                    title,
                });
            }
        }
    }
    Ok(out)
}

// Whether a task waits on the GM's answer, so that it is not named as the next to start: an open question of his list names it
// ([`l7r_records::gm_questions::Question::asks`]). Once the question is closed, the task can start.
fn asks_the_gm(root: &Path, feature: &str, id: &str) -> bool {
    let open = crate::builder_queue::memo::kept("gm open", root, || {
        std::rc::Rc::new(l7r_records::gm_questions::open(root))
    });
    if open.is_empty() {
        return false;
    }
    let key = l7r_text::names::key_of(feature);
    let moves = l7r_records::features::moved::moves(root);
    let names = l7r_records::features::moved::ids(&moves, &key, id);
    open.iter().any(|q| names.iter().any(|(f, t)| q.asks(f, t)))
}

mod boxes;
pub(super) use boxes::Boxes;
#[cfg(test)]
pub(super) use boxes::READ as BOX_LINES_READ;
mod day;
use day::within_day;
pub use day::{day_after_waits, until_waits};
pub use l7r_records::features::waits::landing;
mod gm_ready;
pub use gm_ready::{ready_for_gm, Ready};
pub mod holds;
mod set_down_since;
pub use set_down_since::set_down_since_start;

#[cfg(test)]
mod tests;
