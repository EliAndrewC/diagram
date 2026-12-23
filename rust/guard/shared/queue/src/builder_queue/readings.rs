// THE SET-DOWN'S READINGS (499 T90, out of the set-down guard's `set_down_hooks.rs`, where 385 T70 and 449 T049 wrote them): what the
// scheduling policy asks of a feature and a task - its waits (`waits_on`, `Lands`), its holds, whether it is performance work, the
// open performance, bugfix and unqueued work of every active feature, the set-down since a start - and the policy's class pick the
// Stop names and `make task-start` asks. The Stop guard (`l7r_set_down`) reads them here, so it stands above the queue and a guard
// edit rebuilds none of the queue's dependents (499 T90; 497 T93's module graph, `graph-before.txt`).
// GUARD_EDIT_OK: 499 T90 - the readings moved down whole from the set-down guard; no rule or message changes

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

// the performance tag, moved down to its own module (499 T90) so the facts below the policy read it too
use crate::builder_queue::perf::performance;
use crate::builder_queue::policy::{self, Ranked, Ranking};
use l7r_base::state::field;
use l7r_records::features::lookup::{feature, is_feature_id, task, At};
use l7r_records::features::task_view;

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// An open box of tasks.md: its id and the rest of its line.
static OPEN: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^- \[ \] (T\d+[a-z]?) (.*)$"));

// A log's rows, none where it is absent.
//
// # Errors
// A log that cannot be read.
pub fn rows(path: &Path) -> Result<Vec<Value>, String> {
    if !path.is_file() {
        return Ok(Vec::new());
    }
    // the file named, as `read` names it, so a refusal over it says which (461 T104's plan review, round 1)
    let text = read(path)?;
    // the start log's rows, a start and its `make task-unstart` read as no start (451 T359); no other log holds an `unstart` row
    Ok(l7r_records::features::marks::live_starts(&text)
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect())
}

// A task its line says it comes after (`after T86`).
static AFTER: LazyLock<Regex> = LazyLock::new(|| re(r"\bafter (T\d+[a-z]?)\b"));
// An open task's line saying it lands before another (`lands before T22`): that other waits on its landing.
static BEFORE: LazyLock<Regex> = LazyLock::new(|| re(r"\blands before (T\d+[a-z]?)\b"));
// A full day in microseconds.
const DAY_MICROS: i64 = 86_400 * 1_000_000;

// Each feature's landings, read once a Stop (451 T102): the feature, then each task's latest landing in microseconds past the epoch.
pub type Lands = HashMap<String, HashMap<String, i64>>;

// An ISO time in microseconds past the epoch, UTC: a time without a zone read as UTC (a land line's `t1` carries its `Z`).
#[must_use]
pub fn instant(text: &str) -> Option<i64> {
    l7r_base::iso::moment(text).map(|(at, zone)| at - zone.unwrap_or(0))
}

// Now, in microseconds past the epoch: `L7R_WAITS_NOW` (an ISO time, the tests' seam, as `L7R_PERMIT_NOW` is the permit's), else the
// clock.
#[must_use]
pub fn now() -> i64 {
    l7r_base::env::opt("L7R_WAITS_NOW")
        .and_then(|n| instant(&n))
        .unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| i64::try_from(d.as_micros()).unwrap_or(i64::MAX))
        })
}

// Each task's latest landing in a feature's event log (451 T102): each land `end` line that landed (`landed` true, as T06 writes one),
// at its `t1`, for every task in its `tasks` (a batch lands several), else its `task`. A task ticked before the log carried these
// lines (451 T02-T05) has none, and reads as landed long ago.
pub fn landings(root: &Path, feature: &str) -> Result<HashMap<String, i64>, String> {
    // GUARD_EDIT_OK: 477 T335 - a ranking that reads an event log (it grows at every tool call) for a landing's day is never kept
    crate::builder_queue::policy::kept::unkept();
    let log = l7r_base::layout::log_path(root, feature);
    let mut out = HashMap::new();
    if !log.is_file() {
        return Ok(out);
    }
    let text = read(&log)?;
    for row in text
        .lines()
        .filter(|l| l.contains(r#""src":"land""#) && l.contains(r#""step":"end""#))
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

// What a task an open GM question names waits on, where nothing else holds it ([`waits`]; `gm_ready` reads it so, 501 T17).
// GUARD_EDIT_OK: feature 501 T17 - the GM's wait named once, read by the ready-for-the-GM list
const GM_ANSWER: &str = "the GM's answer to a question naming it";

// GUARD_EDIT_OK: feature 489 T31 - the reading says what is waited on; what waits is unchanged
// Can a task not start yet (451 T102)? Its `(waits: ...)` clause is unmet (`l7r_records::features::waits`), it comes
// `after T<n>` an open task (451 T88's rule), or an open task's line says it `lands before` it. The one reading the nothing-running refusal and the scheduling policy's
// class pick ([`policy_pick`], 461 T104) share - FR-013's "a performance task waiting on another task's
// landing", read rather than escaped. What it waits on is said, for the passed-over reason (489 T31); none
// where it can start. `boxes` are the feature's open boxes; the log is read only for a day after a landing.
fn waits(
    root: &Path,
    feature: &str,
    boxes: &[(String, String)],
    (id, title): (&str, &str),
    lands: &mut Lands,
) -> Result<Option<String>, String> {
    let open = |t: &str| boxes.iter().any(|(o, _)| o == t);
    let mut on: Vec<&str> = AFTER
        .captures_iter(title)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1).map(|m| m.as_str()))
        .filter(|t| open(t))
        .collect();
    // GUARD_EDIT_OK: feature 477 T640 - a slow ranking: the regex run only on a line holding its words
    // the words first (477 T640): the regex over every other open box, once a task, was 3.7 of a `make queue`'s 6.9 billion
    // instructions (callgrind 2026-12-17, 477's ~200 open boxes); a line without them cannot match it
    let before = boxes.iter().filter(|(o, t)| {
        o != id
            && t.contains("lands before ")
            && BEFORE
                .captures_iter(t)
                .map_while(Result::ok)
                .any(|c| &c[1] == id)
    });
    on.extend(before.map(|(o, _)| o.as_str()));
    let clause = landing(title);
    if let Some((_, named)) = &clause {
        on.extend(boxes.iter().map(|(o, _)| o.as_str()).filter(|o| named(o)));
    }
    let outside: Vec<&str> = task_view::waits_outside(title)
        .into_iter()
        .filter(|word| stands_open(root, word))
        .collect();
    on.extend(outside);
    if !on.is_empty() {
        let mut seen = HashSet::new();
        on.retain(|t| seen.insert(*t));
        return Ok(Some(on.join(", ")));
    }
    if asks_the_gm(root, feature, id)? {
        return Ok(Some(GM_ANSWER.to_owned()));
    }
    match clause {
        Some((true, named)) if within_day(root, feature, &named, lands)? => {
            Ok(Some("the day its line gives after a landing".to_owned()))
        }
        _ => Ok(None),
    }
}

// Whether `word`, a task or a feature a task's file waits on, is still open in the tree `root`. One found nowhere is: the wait stays, and
// is said, where a reading of it as met would start the task early.
fn stands_open(root: &Path, word: &str) -> bool {
    let at = At::Tree(root);
    if is_feature_id(word) {
        return feature(at, word).map_or(true, |f| {
            l7r_records::features::state(&root.join(f.path)).map_or(true, |s| s != "closed")
        });
    }
    task(at, word).map_or(true, |t| t.open)
}

// GUARD_EDIT_OK: feature 461 T94 - the wait reading shared with the scheduling policy's reader, so its pick is a task that can start
// [`waits`] for the builders' scheduling policy (461 T94): `feature` the feature's directory name, `boxes` its open boxes, `lands`
// read once a ranking. The one reading of a task's `(waits: ...)`, `after T<n>` and another's `lands before`, and of a GM question
// naming it, so the policy never names as its pick a task the set-down hook would not start.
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
    waits(root, feature, boxes, task, lands)
}

// The feature's open boxes, the GM's review box left out.
pub fn open_boxes(text: &str) -> Vec<(String, String)> {
    OPEN.captures_iter(text)
        .map_while(Result::ok)
        .filter_map(|m| Some((m.get(1)?.as_str().to_owned(), m.get(2)?.as_str().to_owned())))
        .filter(|(_, title)| !title.starts_with("GM review"))
        .collect()
}

// Whether the spec's status line closes it, asked last, only when the turn would be refused: the shared `features` reading in process
// since feature 449 T118 (`ask:449-T83-scope`), where T049 decision (b) ran the Python script by path; a spec that cannot be read is
// not closed, as the Python's failed run answered no `yes`.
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

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

// THE ACTIVE TEST (feature 385 T70; feature 451 FR-013 names it as its own): a feature's open boxes, or none where it is not active -
// no open box but the GM's, set down at or after `since` (its last task-start), or closed by its spec's status line, asked last. With
// `starting`, the feature whose task is being started: its set-downs count for nothing, since the start ends them.
pub fn active(
    root: &Path,
    downs: &[Value],
    feature: &str,
    since: &str,
    starting: bool,
) -> Result<Vec<(String, String)>, String> {
    let spec_dir = l7r_records::features::spec_dir::dir(root, feature);
    let tasks = spec_dir.join("tasks.md");
    if feature.is_empty() || !tasks.is_file() {
        return Ok(Vec::new());
    }
    read(&tasks)?;
    // GUARD_EDIT_OK: 477 T330 the open boxes read whole, a rolled-over tasks.md's parts too
    let boxes = open_boxes(&l7r_records::features::tasks::open_text(&spec_dir)?);
    let set_down = !starting && set_down_since::down_since(downs, feature, since);
    if boxes.is_empty() || set_down || closed_by_status(&spec_dir) {
        return Ok(Vec::new());
    }
    Ok(boxes)
}

// The clone's features by their last task-start, the latest first: (feature, its last start).
fn started(git_dir: &Path) -> Result<Vec<(String, String)>, String> {
    // GUARD_EDIT_OK: feature 470 T135 - read once a ranking (three walks asked it)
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
// THE SCHEDULING POLICY'S CLASS PICK (461 T104, US6, FR-011: the policy replaces "`set_down_hooks`' `next_performance`", none left
// as a second rule beside it): the first work of [`crate::builder_queue::policy::ranked`] in a CLASS - performance work or a process
// bugfix, of any feature - that can start. The one pick the Stop's "start the next" names ([`policy_pick`]) and `make task-start`'s
// refusal asks ([`policy_departure`]), so the hook never names a task the start refuses.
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
    name.chars().take_while(char::is_ascii_digit).collect()
}

// The clone's feature directory keyed `key` (the first by name) and its open boxes; an empty name where none is.
fn feature_of(clone: &Path, key: &str) -> (String, Vec<(String, String)>) {
    let Some(dir) = l7r_records::features::spec_dir::matching(clone, key)
        .into_iter()
        .next()
    else {
        return (String::new(), Vec::new());
    };
    // GUARD_EDIT_OK: 477 T330 the open boxes read whole, a rolled-over tasks.md's parts too
    let boxes = l7r_records::features::tasks::open_text(&dir)
        .map(|t| open_boxes(&t))
        .unwrap_or_default();
    (l7r_records::features::spec_dir::name(&dir), boxes)
}

// GUARD_EDIT_OK: feature 463 T007 - the clone read from the layout resolver, the coordinator's tree in the new layout
// The tree whose specs the policy ranks, for the git common directory `git_dir`: the layout resolver's coordinator tree (463 T007,
// D2) - today the common directory's parent, the clone, as before; in the develop branch layout the registry's coordinator tree,
// where the parent is the main checkout, whose specs are main's.
fn clone_of(git_dir: &Path) -> PathBuf {
    l7r_base::layout::Layout::from_common(git_dir).coordinator()
}

// GUARD_EDIT_OK: feature 461 T111 - the start-the-next's own skip dropped: the policy's unlisted walk (461 T94) makes it
// The ranking of the clone whose git common directory is `git_dir` - its coordinator's tree ([`clone_of`]), since a pool tree's top
// is not the clone - with
// `prefer` the feature directory whose key it prefers, and the place of its first class work. Every piece of it can start: a queue
// entry or a repair by its queue's state, an unlisted task by the policy's own walk, which skips one a ruling holds, a parked stage's
// or one that waits (461 T94; the hook's own skip of it, 461 T104's `startable`, dropped by 461 T111). The policy's reader reads a
// file it cannot read as none, so the logs, tasks.md and plan.md its walk of the active features reads are read here first and an
// error said (the plan review of 461 T104, round 1: the enforcement is not turned off where the state is broken).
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

// THE STOP'S START-THE-NEXT (461 T104): the policy's class pick ([`Pick`]), `prefer` the feature the turn worked; none where no class
// work can start, and the Stop names its feature's own first box that can.
//
// # Errors
// A start or set-down log, a tasks.md or a plan.md the walk of the active features reads that cannot be read.
pub fn policy_pick(git_dir: &Path, prefer: &str) -> Result<Option<Pick>, String> {
    let (r, at) = first_class(git_dir, prefer)?;
    Ok(at.map(|i| pick_of(git_dir, &r.work[i])))
}

// GUARD_EDIT_OK: feature 461 T111 - the start's departure asks the brief's one test, policy::asked and departs_from, member by member
// `MAKE TASK-START`'S DEPARTURE (461 T104): the policy's class pick where the work asked for - `tasks` of the feature `prefer` being
// started - ranks below it by its class or its feature's form: 461 T82's `policy::departs_from`, the test a brief makes, from the
// class pick (its steps 1 and 2; the caller's feature, name order and queue order are tie-breaks, never a departure); none where the
// pick shares a task with the work asked (the pick itself, a bundle holding it). A BUNDLE IS ASKED BY EACH MEMBER (451 T141's ask;
// the plan review of 461 T104, round 1): any member below the pick departs, so no task passes the class rule by being bundled with a
// class task. ONLY A CLASS PICK DEPARTS HERE: a start is no handout - its builder was briefed past the form's test already - so the
// one rule a start ever held, performance first, stays the class's.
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

// EVERY OPEN PERFORMANCE TASK OF EVERY ACTIVE FEATURE (451 T313's round-3 ruling, `ask:451-T313-plan-round3`; T421): the walk
// `next_performance` took until 461 T104 put the policy in its place - `prefer` first, then each active feature by its last task-start, a held feature (not `prefer`) and a parked
// stage's task skipped - collecting every [`performance`] box, and WITHOUT its wait skip: the builders' queue names one with no
// `queue.txt` line until its line is written, and a line with `waits=` is what quiets a task that waits. The plan is cut once to its
// checklist headings, the only lines [`performance`] reads of it, so an open box does not search the whole plan (451's: 140 open boxes, 679,113 bytes, measured 2026-11-27).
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

// EVERY OPEN PROCESS BUGFIX OF EVERY ACTIVE FEATURE (461 T81, FR-011): [`open_performance`]'s walk, collecting each box tagged
// `[bugfix]` ([`crate::builder_queue::policy::bugfix`]) - the class ranks across every feature, so the policy's reader names one no
// queue line lists, as T313 names performance work; and each tagged `[blocking]` (461 T228,
// [`crate::builder_queue::policy::blocking`]), which the policy ranks above every class; and each tagged `[detection]` (477 T626),
// first after an owed repair; and each measurement (477 T649, [`crate::builder_queue::policy::measurement`]), right after blocking
// where the record names the class.
//
// # Errors
// A start or set-down log, a tasks.md or a plan.md that cannot be read.
// GUARD_EDIT_OK: feature 461 T81 - the bugfix class named unlisted, by the walk performance uses
pub fn open_bugfix(root: &Path, git_dir: &Path, prefer: &str) -> Result<Vec<OpenTask>, String> {
    open_where(root, git_dir, prefer, false)
}

// GUARD_EDIT_OK: feature 470 T16 - the unqueued open features the policy's form walk puts forward, by the active test
// THE OPEN FEATURES NO QUEUE NAMES THAT ARE ACTIVE (470 T16): [`crate::builder_queue::unqueued::features`] less any a ruling holds or
// whose set-down no later start ends ([`active`], its since the feature's last start, else the start of time) - the policy's form
// walk puts each one's open boxes forward, as the class walk above walks it.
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

// The walk of [`open_performance`] and [`open_bugfix`]: `perf` picks the performance boxes, else the `[bugfix]` ones.
fn open_where(
    root: &Path,
    git_dir: &Path,
    prefer: &str,
    perf: bool,
) -> Result<Vec<OpenTask>, String> {
    let downs = rows(&git_dir.join("set-downs.jsonl"))?;
    let mut order = started(git_dir)?;
    // GUARD_EDIT_OK: feature 461 T178 - a feature holding a builders' queue is active with no live start: under FR-012's builder
    // tier nothing runs make task-start (461's one start was unstarted), and the walk named none of its class work to a caller
    // preferring no feature (make builder-next, the pool-idle Stop). Its since is the start of time: a set-down with no start
    // after it stands. A queue.txt of another form (a page session's) walks no feature in.
    for dir in crate::builder_queue::queues(root) {
        let name = dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let builders = std::fs::read_to_string(dir.join(l7r_base::names::QUEUE_FILE))
            .is_ok_and(|t| crate::builder_queue::parse(&t).is_ok());
        if builders && !order.iter().any(|(f, _)| *f == name) {
            order.push((name, String::new()));
        }
    }
    // GUARD_EDIT_OK: feature 470 T16 - an open FAITHFUL feature with no queue and no start is walked too (467-474, 2026-12-01)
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
        // GUARD_EDIT_OK: feature 461 T81 - the bugfix walk reads no plan
        let plan = if !perf || boxes.is_empty() || !plan_path.is_file() {
            String::new()
        } else {
            // read strictly, then whole: its rolled-over parts' checklist headings too (477 T329)
            read(&plan_path)?;
            l7r_records::features::archive::plan_parts::full(&spec_dir)
        };
        let headings: String = plan
            .lines()
            .filter(|l| l.starts_with("### ") && l.contains(" Performance checklist"))
            .flat_map(|l| [l, "\n"])
            .collect();
        for (id, title) in boxes {
            // GUARD_EDIT_OK: feature 461 T81 - one walk, its class picked
            // GUARD_EDIT_OK: feature 461 T228 - the class walk takes a [blocking] box too, so the policy names one unlisted
            let class = if perf {
                performance(&id, &title, &headings)
            } else {
                crate::builder_queue::policy::bugfix(&title)
                    || crate::builder_queue::policy::blocking(&title)
                    // GUARD_EDIT_OK: feature 477 T626 - and a [detection] box, ranked first after an owed repair
                    || crate::builder_queue::policy::detection(&title)
                    // 477 T649: and a measurement, ranked right after blocking where the record names the class
                    || crate::builder_queue::policy::measurement(&title)
            };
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

// Does a task wait on the GM's answer (449 T268, the session's note 2026-11-22: "a task whose line waits on the GM (T252, filed for his
// answer) shouldn't be named as the next to start")? An open question of the feature's GM-review queue (`gm-review.jsonl`, a
// `question` row `owed` or `kept`, `make gm-review`'s two open states, the GM not yet reviewing it: [`crate::builder_queue::gm::open`],
// the one reading) names it in its text - T252's kept question ends "(T252)". Its end is recorded: the GM's answer moves the row out
// of those states or gives it a `reviewed` date (477 T507: `make gm-reviewed` leaves it `kept`), and the task can start. The
// question's text alone is read, not its `source`, which names the task that asked it (T252's names T228).
// GUARD_EDIT_OK: feature 477 T507 - one open-question reading, a reviewed one holding nothing
fn asks_the_gm(root: &Path, feature: &str, id: &str) -> Result<bool, String> {
    let named = re(&format!(r"\b{}\b", fancy_regex::escape(id)));
    Ok(rows(&l7r_records::features::spec_dir::file(
        root,
        feature,
        "gm-review.jsonl",
    ))?
    .iter()
    .any(|r| {
        crate::builder_queue::gm::open(r) && named.is_match(field(r, "question")).unwrap_or(false)
    }))
}

// GUARD_EDIT_OK: feature 477 T526 - a landing clause's reading and its day form, shared with the builders' queue
mod day;
pub use day::day_after_waits;
// GUARD_EDIT_OK: feature 494 T60 - the clause's reading moved to l7r_records whole, no wait read otherwise
use day::within_day;
pub use l7r_records::features::waits::landing;
// GUARD_EDIT_OK: feature 501 T17 - the GM-held tasks whose waits have landed, for the session's Stop
mod gm_ready;
pub use gm_ready::{ready_for_gm, Ready};
pub mod holds;
mod set_down_since;
pub use set_down_since::set_down_since_start;

#[cfg(test)]
mod tests;
