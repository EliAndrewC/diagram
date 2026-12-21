// `l7r-gate measure event-log refile` - `make events-refile` (feature 451 T26): the one-time re-filing of the event-log lines written
// before T26's writer landed, each moved to the log of the feature of the task it carries. WHY: the writer filed every line under the
// clone's `.tooling/feature.json`, which `make task-start` rewrites to the feature started last, so with 449 and 451 worked in one clone
// a 451 builder's `T26` sat in 449's log as 449's T26 (observed 2026-11-20, method: `make events-refile DRY=1` on this clone's logs).
//
// Two rules, in order, the writer's own chain run backwards (`event_log_hooks/filed.rs`):
// - BY BRIEF: a subagent's line (`by`; a SubagentStart/Stop's `aid`; an Agent call's own dispatch by `aid` or its tool-use id) whose
//   dispatch's brief - its meta file's `description`, under `<projects>/*/<sid>/subagents/` - names a feature other than its log's (the writer's `brief_feature`)
//   moves there, unless the line carries its own `T=` of its log's feature. Its task becomes the brief's `T<n>`; else stays where it is
//   one of the new feature's; else that feature's task-start in force at the line's time; else none.
// - BY TASK ID: a line whose `task` is no task of its log's feature (`tasks.md` and `tasks-done.md`) moves to the feature whose
//   task-start of that id was in force at the line's time (else the latest that started it), when that feature has the id. The ids
//   collide across features (`T03` is a task of 16 features), so the clone's own starts say which one this line meant. The rule is the
//   writer's own `started`, called with the starts made by the line's time (451 T56: one reader, not a copy), so a start more than
//   72 h before the line names none (451 T53's `STALE_START_S`).
// - BOUNDED (471 T16): the task-id and fallback rules take only a line written before 451 T56's writer landed ([`WRITER_SINCE`]); a
//   later line was filed by the writer's own chain, is left where it is and counted apart.
//   The brief rule likewise (471 T24): its 161 moves of 2026-12-02 were all of lines written after it, 147 of them a 451 T420 builder's
//   lines sent to 452, which has no T420, by a brief naming `(T420, T425, 452)`.
// - BY THE FALLBACK (451 T56): where no start names the task, the writer's next link - feature.json at the line's time, which
//   `make task-start` rewrites to the feature it starts, so the feature of the clone's last start by then - when that feature has the
//   id, the line marked `"fallback": true` as the writer marks it. WHY: 451 T47's three spec-fidelity rounds, briefed `T47 plan review`,
//   sat in 385's log by 385's T47 start of 2026-10-18, 23 lines that the stale rule alone leaves where they are (observed 2026-11-21,
//   method: `make events-refile DRY=1`, its lines left joined to their meta files and `task-starts.jsonl`). A line nothing places is
//   left and counted.
//
// `--by-builder` (471 T01, `refile/by_builder.rs`; `make events-refile BY_BUILDER=1`): the within-log rule ALONE, no line moved between
// logs - an agent's line booked to its log's mark whose own description names no task re-booked in place to the task its builder's
// reading names, as 451 T161's writer books it now. WHY alone: on 2026-12-01 the rules above, run DRY over this clone's 49 logs, would
// move 7,018 lines, 5,977 of them by the fallback (467 -> 461 alone 2,577) - lines the writer since 451 T161 and T529 filed by their
// own words, which feature.json's guess would misfile (filed as 471 T16) - while the within-log rule re-books 3,412 lines of 449's.
//
// Idempotent: a moved line is filed where both rules leave it, and a line already in its target is not appended twice. The target is
// appended to (`O_APPEND`, as the hooks write - both readers sort by `t`, and `reversal` reads a log as a set); the source is rewritten
// through a temporary file, any line a live hook appended meanwhile carried over before the rename.
//
// - BY THE TOOLS' OWNER (470 T81, `refile/by_tools.rs`), before all: the develop tools refresh's `l7r-tools` build and its wait, filed
//   by no task in the mirror clone's fallback feature, go to 464 T62, whenever written.
// - BY THE POOL'S HOLD (471 T13, `refile/by_hold.rs`), first: a pool tree's `Phase` line goes to the feature its tree's holder was
//   held for at the line's start, its task the holder's (648 of diagram-backlog-b1's lines in `_unassigned.jsonl`, 2026-11-27).
// - BY THE LANE'S REPAIR (471 T23, `refile/by_repair.rs`), next, whenever written: a line booked to a repair id `r<n>`, or of a
//   dispatch whose brief names `Repair r<n>`, goes to the feature that entry of `l7r-lane/repairs.jsonl` names, its task the entry's.
// - BY A BARE ID (471 T23, `refile/by_bare.rs`), last, whenever written: a line whose task its log's feature lacks, of a dispatch
//   whose brief names that task bare, goes to the one other feature that has it.
// - 471 T25: a later line whose task its log's feature lacks and its brief's feature has moves by brief; an agent's own dispatch of
//   another whose brief names no feature goes by its own agent's brief ([`dispatcher`]); the taking of main's repairs go to 464 T03
//   and a fix-up's brief names its repair (`refile/by_repair.rs`); a bare id several features have goes to the one its prompt names
//   with its feature (`refile/by_bare.rs`). DRY on the mirror's logs, 2026-12-03: 506 lines left -> 86, 1,087 moved -> 1,712.
// - 471 T26: a brief's bare number counts for a feature that has the line's task its log's lacks, not only for one a task-start
//   worked ([`briefed`]: the staged tiers start no task); a bare id is placed by its dispatch's prompt whether or not the brief names
//   it - with its feature, else bare where one feature has it - the scratch files the prompt names read with it (`refile/by_bare.rs`).
//   DRY on the mirror's logs, 2026-12-04: 86 lines left -> 25, each of the 61 to the feature its brief, prompt or scratch file names.
//
// `--from <events dir>` (451 T76): the logs re-filed are read from that directory and their kept lines written back there, the moved
// lines appended to `--dir`'s logs. WHY: the mirror's `.git/l7r-events/_unassigned.jsonl`, written from /diagram before 451 T74 filed a
// call under its session's clone, held 13 lines these rules file to 405, 430 and 449 and 2 that T74's merge had put in 451's log
// (observed 2026-11-21, method: this run without `--from` on a scratch copy of that file). Only a line the rules send to a feature
// other than its source log's name moves; a line they leave stays in the source, so a mirror's log of the clone's own feature is not
// merged by it (T74 merged its 451 log with a one-off script). The source directory gains no log: every target is `--dir`'s.

use l7r_base::env::Reader;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use fancy_regex::Regex;
use serde_json::{Map, Value};

use l7r_event_log::guards::event_log_hooks::{self as writer, brief_feature, Start};

use super::reply;
use crate::measure::events::ts;
use crate::measure::task_time::held::{self, Hold};
use crate::Reply;

const USAGE: &str = "usage: l7r-gate measure event-log refile --root <tree> [--dir <events dir>] [--from <events dir>] [--projects <dir>] [--retask <session id>]... [--by-builder] [--dry-run]\n";
// The commands whose `T=` a line carries as its own (`event_log_hooks::tool_fields`).
const CARRYING: [&str; 4] = ["tick", "task-start", "decide", "land"];
// A task start's own lines come before its row (the `PreToolUse`) or within its call: a start this soon after the line still counts.
// GUESS knob: 60 s. 322 of 335 `task-start` calls took 60 s or less, p90 9.4 s, measured 2026-11-20 (the `ms` of every log's
// `task-start` `PostToolUse` line); a longer call's `PreToolUse` finds no start of its own and is left, counted.
const START_SLACK: f64 = 60.0;
// The writer of 451 T56 (61edde981d, landed 2026-11-21T03:32:51-05:00) runs the task-id and fallback rules itself as it files a line,
// and since 451 T161 and T529 files a line by its own words first, so those two rules re-file only a line written before it (471 T16),
// and the brief rule too (471 T24: T26's writer already filed by brief).
// WHY: on 2026-12-01, run DRY over the clone's 49 logs without this bound, they would have moved 7,018 lines, 5,977 by the fallback
// (467 -> 461 2,577, 468 -> 461 1,556, 462 -> 451 617), lines feature.json's guess would misfile. CONVENTION: the commit's time, the
// clones' hooks rebuilt from main within minutes of it; the 451 T47 lines that motivated T56 (2026-11-20T23:56Z) fall before it.
const WRITER_SINCE: &str = "2026-11-21T08:32:51Z";
// The branch whose tasks a feature's are read from beside the tree's (471 T23, [`Facts::has`]): the tools' own, where hand-ins and
// filings land first (`land/branches.rs`'s `STAGING`, which this crate does not build on).
const STAGING: &str = "refs/heads/staging";

fn re(p: &str) -> Regex {
    l7r_base::regex::build(p).unwrap_or_else(|e| unreachable!("a fixed pattern: {e}"))
}

// What the run is given.
struct Given {
    root: PathBuf,
    dir: PathBuf,
    // where the logs re-filed are read and written back, `dir` unless `--from` names another (451 T76)
    from: PathBuf,
    projects: PathBuf,
    dry: bool,
    // page-session ids whose lines are re-booked to their brief's task (451 T168)
    retask: Vec<String>,
    // the within-log rule alone, no line moved between logs (471 T01, [`by_builder`])
    by_builder: bool,
}

fn given(args: &[String], env: &Reader) -> Option<Given> {
    let mut root = None;
    let mut dir = None;
    let mut from = None;
    let mut projects = None;
    let mut dry = false;
    let mut retask = Vec::new();
    let mut by_builder = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--root" => root = Some(PathBuf::from(it.next()?)),
            "--dir" => dir = Some(PathBuf::from(it.next()?)),
            "--from" => from = Some(PathBuf::from(it.next()?)),
            "--projects" => projects = Some(PathBuf::from(it.next()?)),
            "--retask" => retask.push(it.next()?.clone()),
            "--dry-run" => dry = true,
            "--by-builder" => by_builder = true,
            _ => return None,
        }
    }
    let root = root?;
    let dir = dir.unwrap_or_else(|| {
        l7r_base::layout::log_path_in(&root, "x", env)
            .parent()
            .map_or_else(PathBuf::new, Path::to_path_buf)
    });
    let from = from.unwrap_or_else(|| dir.clone());
    let projects = projects
        .unwrap_or_else(|| PathBuf::from(env("HOME").unwrap_or_default()).join(".claude/projects"));
    Some(Given {
        root,
        dir,
        from,
        projects,
        dry,
        retask,
        by_builder,
    })
}

// What the rules read, each read once.
struct Facts {
    root: PathBuf,
    projects: PathBuf,
    specs: Vec<String>,
    ids: HashMap<String, Vec<String>>,
    // the writer's reading of `task-starts.jsonl` (`event_log_hooks::starts`)
    starts: Vec<Start>,
    // a session's briefs and their agents: by agent id and by the dispatch's tool-use id
    briefs: HashMap<String, HashMap<String, (String, String)>>,
    // a session's `subagents` directory, where any (471 T01's within-log rule, [`by_builder`])
    subagents: HashMap<String, Option<PathBuf>>,
    // the pool's holds of its trees (471 T13, [`by_hold`])
    holds: Vec<Hold>,
    // the lane's repair entries by id (471 T23, [`by_repair`])
    repairs: HashMap<String, by_repair::Entry>,
    // the one feature each bare task id names, as asked so far (471 T23, [`by_bare`])
    bare: by_bare::Known,
    repair_id: Regex,
    repair_named: Regex,
    // [`WRITER_SINCE`] in UTC seconds: a line at or after it is not moved by task id or the fallback (471 T16)
    since: f64,
    task_box: Regex,
    task_named: Regex,
}

impl Facts {
    fn new(root: &Path, projects: &Path) -> Self {
        // every feature's name, in either layout (498 T04)
        let specs = l7r_records::features::feature_dirs(&root.join("specs"))
            .iter()
            .map(|d| l7r_records::features::py_name(d))
            .collect();
        Self {
            root: root.to_path_buf(),
            projects: projects.to_path_buf(),
            specs,
            ids: HashMap::new(),
            starts: writer::every_start(root),
            briefs: HashMap::new(),
            subagents: HashMap::new(),
            holds: held::holds(&[root.to_path_buf()]),
            repairs: by_repair::entries(root),
            bare: by_bare::Known::new(),
            repair_id: by_repair::id_pattern(),
            repair_named: by_repair::brief_pattern(),
            since: ts(WRITER_SINCE).unwrap_or_else(|e| unreachable!("a fixed time: {e:?}")),
            task_box: re(r"^- \[[ xX]\] (T\d+[a-z]?)\b"),
            task_named: re(r"\b(T\d+[a-z]?)\b"),
        }
    }

    // The one feature directory a brief's number names, the single `specs/<n>-*` (the writer's `Specs::named`; a brief's word is a
    // number, never a whole directory name).
    fn named(&self, word: &str) -> Option<String> {
        let prefix = format!("{word}-");
        let mut hits = self.specs.iter().filter(|n| n.starts_with(&prefix));
        match (hits.next(), hits.next()) {
            (Some(one), None) => Some(one.clone()),
            _ => None,
        }
    }

    // Does `feature` have task `task`, open or archived, in this tree or on `staging`? A `<number>:T<n>` of its own number is its
    // `T<n>` (471 T22, `held::plain`, which `make task-time` reads it by). WHY `staging` too (471 T23): a tree's tasks.md lags the
    // branch every hand-in and filing lands on, and a task filed there since read as no task of its feature - on 2026-12-02 the
    // fallback rule moved 127 lines of 471's own T22 to 461, which has a T22 (observed by `make events-refile DRY=1` in a pool tree
    // whose 471 tasks.md predated T22's filing). A feature's ids only grow, so the union is safe; no `staging` here reads as none.
    fn has(&mut self, feature: &str, task: &str) -> bool {
        let task = held::plain(task, feature);
        if !self.ids.contains_key(feature) {
            let d = l7r_records::features::lookup::dir_named(&self.root, feature).unwrap_or_else(
                || {
                    self.root
                        .join(l7r_records::features::lookup::old_path(feature, ""))
                },
            );
            let mut all = l7r_records::features::tasks::all_text(&d).unwrap_or_default();
            let number = feature.split('-').next().unwrap_or(feature);
            all.push('\n');
            all.push_str(&l7r_records::features::tasks::all_text_at(
                &self.root, STAGING, number,
            ));
            let ids = all
                .lines()
                .filter_map(|l| first(&self.task_box, l))
                .collect();
            self.ids.insert(feature.to_owned(), ids);
        }
        self.ids[feature].iter().any(|t| t == task)
    }

    // The starts at or before `at` (with the slack), in file order: what the writer had read at the line's time. A start whose time
    // does not parse has no place in time, so none.
    fn before(&self, at: f64) -> Vec<Start> {
        self.starts
            .iter()
            .filter(|(_, _, s)| s.is_some_and(|s| s <= at + START_SLACK))
            .cloned()
            .collect()
    }

    // The task in force for `feature` at `at` (the writer's `in_force`).
    fn in_force(&self, feature: &str, at: f64) -> Option<String> {
        writer::in_force(&self.before(at), feature)
    }

    // The feature whose start of `task` was in force at `at`, else the latest that started it by then, a start more than 72 h
    // before `at` naming none (the writer's `started`, 451 T56).
    fn started(&self, task: &str, at: f64) -> Option<String> {
        writer::started(&self.before(at), task, Some(at))
    }

    // The writer's fallback at `at`: feature.json then, which `make task-start` rewrites to the feature it starts, so the feature of
    // the clone's last start by then (451 T56). CONVENTION, a reading, not a record: feature.json keeps no history, and a feature
    // created between two starts (`make claim`) is not seen; the move it makes is held to a feature that has the line's task.
    fn fallback(&self, at: f64) -> Option<String> {
        self.before(at).pop().map(|(f, _, _)| f)
    }

    // The brief of the dispatch a line belongs to, "" where none is on disk.
    fn brief(&mut self, e: &Map<String, Value>) -> String {
        self.dispatch(e).0
    }

    // The (brief, agent id) of the dispatch a line belongs to, both "" where none is on disk.
    fn dispatch(&mut self, e: &Map<String, Value>) -> (String, String) {
        let sid = text_m(e, "sid");
        if sid.is_empty() {
            return (String::new(), String::new());
        }
        if !self.briefs.contains_key(&sid) {
            let found = session_briefs(&self.projects, &sid);
            self.briefs.insert(sid.clone(), found);
        }
        let of = &self.briefs[&sid];
        let ev = text_m(e, "ev");
        let mut keys = Vec::new();
        if text_m(e, "tool") == "Agent" {
            keys.push(text_m(e, "aid"));
            keys.push(text_m(e, "id"));
        }
        if ev == "SubagentStart" || ev == "SubagentStop" {
            keys.push(text_m(e, "aid"));
        }
        keys.push(text_m(e, "by"));
        keys.iter()
            .filter(|k| !k.is_empty())
            .find_map(|k| of.get(k).cloned())
            .unwrap_or_default()
    }
}

// A session's subagent briefs with their agent ids, by agent id and by the dispatching call's tool-use id.
fn session_briefs(projects: &Path, sid: &str) -> HashMap<String, (String, String)> {
    let mut out = HashMap::new();
    for p in super::super::events::names(projects) {
        let dir = projects.join(p).join(sid).join("subagents");
        for n in super::super::events::names(&dir) {
            let Some(aid) = n
                .strip_prefix("agent-")
                .and_then(|r| r.strip_suffix(".meta.json"))
            else {
                continue;
            };
            let Some(meta) = std::fs::read_to_string(dir.join(&n))
                .ok()
                .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            else {
                continue;
            };
            let d = text(&meta, "description");
            let tu = text(&meta, "toolUseId");
            if !tu.is_empty() {
                out.insert(tu, (d.clone(), aid.to_owned()));
            }
            out.insert(aid.to_owned(), (d, aid.to_owned()));
        }
    }
    out
}

fn first(p: &Regex, s: &str) -> Option<String> {
    p.captures(s)
        .ok()
        .flatten()
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_owned())
}

fn text(v: &Value, k: &str) -> String {
    v.get(k)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn text_m(e: &Map<String, Value>, k: &str) -> String {
    e.get(k)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

// Why a line moves.
#[derive(Clone, Copy)]
enum Rule {
    Brief,
    TaskId,
    Fallback,
    Held,
    Tools,
    Repair,
    Bare,
}

// Where one line of `feature`'s log belongs: None to stay, else the feature, the rule and the line as written there.
fn verdict(
    facts: &mut Facts,
    builds: &by_tools::Builds,
    feature: &str,
    raw: &str,
    briefed_newer: &mut usize,
) -> Option<(String, Rule, String)> {
    let Ok(Value::Object(mut e)) = serde_json::from_str::<Value>(raw) else {
        return None;
    };
    if let Some(to) = by_tools::place(facts, builds, &e) {
        e.insert("task".into(), Value::from(by_tools::OWNER.1));
        e.remove("fallback");
        return Some((to, Rule::Tools, Value::Object(e).to_string()));
    }
    let at = ts(&text_m(&e, "t")).ok()?;
    let task = text_m(&e, "task");
    let carried = CARRYING.contains(&text_m(&e, "make").as_str())
        && !task.is_empty()
        && facts.has(feature, &task);
    if !carried {
        match by_hold::place(facts, feature, &e) {
            by_hold::Placed::Home => return None,
            by_hold::Placed::To(to, t) => {
                e.insert("task".into(), Value::from(t));
                e.remove("fallback");
                return Some((to, Rule::Held, Value::Object(e).to_string()));
            }
            by_hold::Placed::None => {}
        }
        if let Some((to, t)) = by_repair::place(facts, feature, &e) {
            e.insert("task".into(), Value::from(t));
            e.remove("fallback");
            return Some((to, Rule::Repair, Value::Object(e).to_string()));
        }
    }
    let brief = facts.brief(&e);
    let briefed = briefed(facts, &brief, feature, &task);
    if let Some(to) = briefed.filter(|g| g != feature && !carried) {
        // 471 T24: the writer filed a later line by this brief already, or by a word it puts first (a `T=`, a correction) - but
        // (471 T25) a later line whose task its log's feature lacks and the brief's has moves there, its task kept
        let newer = at >= facts.since;
        if newer && !(!task.is_empty() && !facts.has(feature, &task) && facts.has(&to, &task)) {
            *briefed_newer += 1;
            return None;
        }
        // a `T=` the line carries is its own task, kept where the new feature has it; then the brief's
        let own = newer
            || CARRYING.contains(&text_m(&e, "make").as_str())
                && !task.is_empty()
                && facts.has(&to, &task);
        let new_task = Some(task.clone())
            .filter(|_| own)
            .or_else(|| first(&facts.task_named, &brief))
            .or_else(|| Some(task.clone()).filter(|t| !t.is_empty() && facts.has(&to, t)))
            .or_else(|| facts.in_force(&to, at));
        match new_task {
            Some(t) => e.insert("task".into(), Value::from(t)),
            None => e.remove("task"),
        };
        return Some((to, Rule::Brief, Value::Object(e).to_string()));
    }
    if task.is_empty() || facts.has(feature, &task) {
        return None;
    }
    let placed = (at < facts.since)
        .then(|| match facts.started(&task, at) {
            Some(to) => Some((to, Rule::TaskId)),
            None => facts.fallback(at).map(|to| (to, Rule::Fallback)),
        })
        .flatten()
        .filter(|(to, _)| to != feature && facts.has(to, &task));
    let Some((to, rule)) = placed else {
        // 471 T25: an agent's own dispatch of another (a builder's Agent call), whose dispatched brief names no feature, by its own
        if let Some(to) = (!carried)
            .then(|| dispatcher(facts, &e, feature, &task))
            .flatten()
        {
            e.remove("fallback");
            return Some((to, Rule::Brief, Value::Object(e).to_string()));
        }
        // 471 T23: a bare id its brief names, which one other feature has
        let to = by_bare::place(facts, &task, &e)?;
        e.remove("fallback");
        return Some((to, Rule::Bare, Value::Object(e).to_string()));
    };
    if let Rule::Fallback = rule {
        e.insert("fallback".into(), Value::Bool(true));
        return Some((to, rule, Value::Object(e).to_string()));
    }
    Some((to, rule, raw.to_owned()))
}

// The feature the brief of line `e`'s own agent (its `by`) names, where that feature has `task` (471 T25). WHY: a builder's Agent
// call is read by the brief of the agent it dispatches (`Read agent files batch 1`), which names no feature, so its lines stayed
// where feature.json's fallback filed them: 475's log held `Build 474 T24`'s 10 and `Build 463 T100`'s 6 (DRY, 2026-12-03).
fn dispatcher(
    facts: &mut Facts,
    e: &Map<String, Value>,
    feature: &str,
    task: &str,
) -> Option<String> {
    let by = text_m(e, "by");
    if by.is_empty() {
        return None;
    }
    let mut own = Map::new();
    own.insert("sid".into(), Value::from(text_m(e, "sid")));
    own.insert("by".into(), Value::from(by));
    let brief = facts.brief(&own);
    briefed(facts, &brief, feature, task).filter(|to| facts.has(to, task))
}

// The feature `brief` names (the writer's `brief_feature`): a bare number counts for a feature some task-start worked, or - for a
// line whose `task` its log's `feature` lacks - for one that has that task (471 T26). WHY: the staged tiers start no task, so no
// feature from 463 on has a start, and `463 plan amendment (#105)`, `spec-cycle: 463 SC for withdrawn FR-003` and
// `spec-fidelity: 358 plan review` named nothing: 475's log kept 8 of 463's T79 lines, 474's 14 of 463's T026 and 2 of its T001,
// 465's 2 of 358's T00 (DRY on the mirror's logs, 2026-12-03, each left line's agent joined to its meta). The task held by the
// feature is the guard the start gave: a stray number names no feature that lacks the line's task.
fn briefed(facts: &mut Facts, brief: &str, feature: &str, task: &str) -> Option<String> {
    let stray = !task.is_empty() && !facts.has(feature, task);
    let named: Vec<String> = brief
        .split(|c: char| !c.is_ascii_digit())
        .filter(|w| stray && !w.is_empty())
        .filter_map(|n| facts.named(n))
        .collect();
    let having: Vec<String> = named.into_iter().filter(|f| facts.has(f, task)).collect();
    brief_feature(brief, &|n| facts.named(n), &|f| {
        having.iter().any(|h| h == f) || facts.starts.iter().any(|(s, _, _)| s == f)
    })
}

// Counts of one run.
#[derive(Default)]
struct Tally {
    read: usize,
    // by source and target: the lines moved by brief, by task id, by the fallback, by the pool's hold, by the tools' owner, by the
    // lane's repair, by a bare id
    moved: BTreeMap<(String, String), [usize; 7]>,
    // by log: the owner's own lines re-tasked in place to its task (470 T81, [`by_tools`])
    owned: BTreeMap<String, usize>,
    // by log: the lines re-booked within it to their builder's task (471 T01, [`by_builder`])
    retasked: BTreeMap<String, usize>,
    // by log, then task id: the lines no rule places (471 T22: named, so their source is seen, not only their sum)
    left: BTreeMap<String, BTreeMap<String, usize>>,
    // of the left lines, those written at or after [`WRITER_SINCE`], which the task-id and fallback rules leave (471 T16)
    newer: usize,
    // the lines written at or after [`WRITER_SINCE`] whose dispatch's brief names another feature, which the brief rule leaves (471 T24)
    briefed_newer: usize,
}

// One source log (in `from`) re-filed: its moves appended to their targets (in `dir`), its kept lines written back.
fn refile_log(
    facts: &mut Facts,
    g: &Given,
    feature: &str,
    tally: &mut Tally,
) -> Result<(), String> {
    let path = g.from.join(format!("{feature}.jsonl"));
    let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let body = String::from_utf8_lossy(&bytes);
    let mut kept = String::new();
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let builds = by_tools::Builds::of(&body);
    for raw in body.split_inclusive('\n') {
        let line = raw.trim_end_matches('\n');
        tally.read += 1;
        let placed = if g.by_builder {
            None
        } else {
            verdict(facts, &builds, feature, line, &mut tally.briefed_newer)
        };
        if let Some((_, _, written)) = placed.as_ref().filter(|(to, _, _)| to == feature) {
            *tally.owned.entry(feature.to_owned()).or_default() += 1;
            kept.push_str(written);
            kept.push('\n');
        } else if let Some((to, rule, written)) = placed {
            let c = tally
                .moved
                .entry((feature.to_owned(), to.clone()))
                .or_default();
            c[rule as usize] += 1;
            out.entry(to).or_default().push(written);
        } else if let Some(written) = g
            .by_builder
            .then(|| by_builder::retask(facts, feature, line))
            .flatten()
        {
            *tally.retasked.entry(feature.to_owned()).or_default() += 1;
            kept.push_str(&written);
            kept.push('\n');
        } else {
            let e = serde_json::from_str::<Value>(line).unwrap_or_default();
            let task = text(&e, "task");
            if !task.is_empty()
                && !facts.has(feature, &task)
                && !by_repair::home(facts, feature, &task)
            {
                if ts(&text(&e, "t")).is_ok_and(|at| at >= facts.since) {
                    tally.newer += 1;
                }
                *tally
                    .left
                    .entry(feature.to_owned())
                    .or_default()
                    .entry(task)
                    .or_default() += 1;
            }
            kept.push_str(raw);
        }
    }
    if g.dry
        || (out.is_empty()
            && !tally.retasked.contains_key(feature)
            && !tally.owned.contains_key(feature))
    {
        return Ok(());
    }
    for (to, lines) in &out {
        let target = g.dir.join(format!("{to}.jsonl"));
        let there = std::fs::read_to_string(&target).unwrap_or_default();
        let have: std::collections::HashSet<&str> = there.lines().collect();
        let mut add = String::new();
        for l in lines.iter().filter(|l| !have.contains(l.as_str())) {
            add.push_str(l);
            add.push('\n');
        }
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&target)
            .and_then(|mut f| f.write_all(add.as_bytes()))
            .map_err(|e| format!("{}: {e}", target.display()))?;
    }
    write_back(&path, kept.into_bytes(), bytes.len())
}

// The kept lines written over `path` through a temporary file, any bytes appended since `read` carried over first.
fn write_back(path: &Path, mut kept: Vec<u8>, mut read: usize) -> Result<(), String> {
    let tmp = path.with_extension("jsonl.refile");
    let fail = |e: std::io::Error| format!("{}: {e}", path.display());
    loop {
        std::fs::write(&tmp, &kept).map_err(fail)?;
        let now = std::fs::read(path).map_err(fail)?;
        if now.len() <= read {
            break;
        }
        kept.extend_from_slice(&now[read..]);
        read = now.len();
    }
    std::fs::rename(&tmp, path).map_err(fail)
}

// The command: every log in the directory re-filed (or, `--dry-run`, only counted), the counts printed.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    cli_in(args, &l7r_base::env::opt)
}

// [`cli`] reading the environment `env` (feature 451 T38: a test's own, never a session's exports).
#[must_use]
pub fn cli_in(args: &[String], env: &Reader) -> Reply {
    let Some(g) = given(args, env) else {
        return reply(String::new(), USAGE.to_owned(), 2);
    };
    if !g.retask.is_empty() {
        return retask::cli(&g.root, &g.from, &g.retask, g.dry);
    }
    let mut facts = Facts::new(&g.root, &g.projects);
    let mut tally = Tally::default();
    let logs: Vec<String> = super::super::events::names(&g.from)
        .into_iter()
        .filter_map(|n| n.strip_suffix(".jsonl").map(str::to_owned))
        .collect();
    for feature in &logs {
        if let Err(why) = refile_log(&mut facts, &g, feature, &mut tally) {
            return reply(String::new(), format!("refile: {why}\n"), 1);
        }
    }
    let mut out = String::new();
    let _ = writeln!(
        out,
        "refile: {} lines read in {} logs under {}",
        tally.read,
        logs.len(),
        g.from.display()
    );
    let all = moved_lines(&mut out, &tally.moved);
    for (log, n) in &tally.owned {
        let _ = writeln!(
            out,
            "refile: {log}: {n} lines re-tasked within the log to the tools refresh's owner, {} (470 T81)",
            by_tools::OWNER.1
        );
    }
    for (log, n) in &tally.retasked {
        let _ = writeln!(
            out,
            "refile: {log}: {n} lines re-tasked within the log to their builder's task (471 T01)"
        );
    }
    let _ = writeln!(
        out,
        "refile: {all} lines moved{}",
        if g.dry {
            " (dry run: nothing written)"
        } else {
            ""
        }
    );
    let _ = writeln!(
        out,
        "refile: {} lines left whose task is no task of their log's feature and no rule places",
        tally
            .left
            .values()
            .flat_map(BTreeMap::values)
            .sum::<usize>()
    );
    if tally.newer > 0 {
        let _ = writeln!(
            out,
            "refile: {} of them written since 451 T56's writer ({WRITER_SINCE}), which the task-id and fallback rules leave where the writer filed them (471 T16)",
            tally.newer
        );
    }
    if tally.briefed_newer > 0 {
        let _ = writeln!(
            out,
            "refile: {} lines written since 451 T56's writer ({WRITER_SINCE}) whose dispatch's brief names another feature, which the brief rule leaves where the writer filed them (471 T24)",
            tally.briefed_newer
        );
    }
    for (log, tasks) in &tally.left {
        let _ = writeln!(out, "{}", left_line(log, tasks));
    }
    reply(out, String::new(), 0)
}

// One line a moved pair of logs onto `out` (each rule's count named only where it moved a line), and how many lines moved in all.
fn moved_lines(out: &mut String, moved: &BTreeMap<(String, String), [usize; 7]>) -> usize {
    let mut all = 0;
    for ((from, to), [brief, id, fallback, hold, tools, repair, bare]) in moved {
        let sum = brief + id + fallback + hold + tools + repair + bare;
        all += sum;
        // the fallback's count only where it moved a line, so a run with none reads as it did before 451 T56
        let fell = if *fallback > 0 {
            format!(", {fallback} by the fallback")
        } else {
            String::new()
        };
        // the hold's likewise (471 T13)
        let pooled = if *hold > 0 {
            format!(", {hold} by the pool's hold")
        } else {
            String::new()
        };
        // the tools' owner's likewise (470 T81)
        let owner = if *tools > 0 {
            format!(", {tools} by the tools' owner")
        } else {
            String::new()
        };
        // the lane's repair's likewise (471 T23)
        let repaired = if *repair > 0 {
            format!(", {repair} by the lane's repair")
        } else {
            String::new()
        };
        let bared = if *bare > 0 {
            format!(", {bare} by a bare id")
        } else {
            String::new()
        };
        let _ = writeln!(
            out,
            "refile: {from} -> {to}: {sum} lines ({brief} by brief, {id} by task id{fell}{pooled}{owner}{repaired}{bared})"
        );
    }
    all
}

// How many task ids a log's left line names before it sums the rest. CONVENTION: 8, a line a terminal shows whole.
const LEFT_NAMED: usize = 8;

// One log's left lines by task id (471 T22), the most first (ties by id), the ids past [`LEFT_NAMED`] summed.
fn left_line(log: &str, tasks: &BTreeMap<String, usize>) -> String {
    let mut by: Vec<(&String, &usize)> = tasks.iter().collect();
    by.sort_by(|a, b| b.1.cmp(a.1).then_with(|| a.0.cmp(b.0)));
    let all: usize = tasks.values().sum();
    let named: Vec<String> = by
        .iter()
        .take(LEFT_NAMED)
        .map(|(t, n)| format!("{t} {n}"))
        .collect();
    let rest: usize = by.iter().skip(LEFT_NAMED).map(|(_, n)| **n).sum();
    let more = if by.len() > LEFT_NAMED {
        format!(", {} more tasks {rest}", by.len() - LEFT_NAMED)
    } else {
        String::new()
    };
    format!(
        "refile: left in {log}: {all} lines by task - {}{more}",
        named.join(", ")
    )
}

#[cfg(test)]
mod bare_tests;
mod by_bare;
mod by_builder;
mod by_hold;
mod by_repair;
mod by_tools;
#[cfg(test)]
mod hold_tests;
#[cfg(test)]
mod left_tests;
#[cfg(test)]
mod prompt_tests;
#[cfg(test)]
mod repair_tests;
mod retask;
#[cfg(test)]
mod staging_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tools_tests;
