// `karo-gate measure event-log refile` (`make events-refile`): moves each line of the event log that stands under the wrong feature to the
// log of the feature whose task it carries, so that `make where-time` and `make task-time` book its time rightly.
//
// WHY a line stands wrong. The hook that writes the log (`event_log_hooks`, "the writer" below) files a line by its own words where it
// has any, else by the clone's task starts and the builder pool, and else by the clone's `.tooling/feature.json`, which `make task-start`
// rewrites to the feature started last. Where two features are worked in one clone, that last guess is often wrong, and the oldest lines
// were filed by it alone.
//
// The rules, in the order they are tried; the first that places a line, or keeps it, wins:
// - BY THE TOOLS' OWNER (`refile/by_tools.rs`): the develop tools refresh's own build and its wait go to the one task that owns the
//   refresh.
// - BY THE POOL'S HOLD (`refile/by_hold.rs`): a pool tree's `Phase` line goes to the feature its tree was held for at the line's start.
// - BY THE LANE'S REPAIR (`refile/by_repair.rs`): a line of a lane repair's work goes to the feature the repair's entry names.
// - BY BRIEF: a subagent's line, or an Agent call's, goes to the feature its dispatch's brief names. The brief is the `description` of
//   the agent's meta file, under `<projects>/*/<sid>/subagents/`; the feature is read by the writer's `brief_feature`. A bare number
//   counts only for a feature some task-start worked, or for one that has the line's task where its log's does not ([`briefed`]). A line
//   written since [`WRITER_SINCE`], or one whose own `T=` names a task of the new feature, keeps its task. Any other takes the brief's;
//   else its own where the new feature has it; else the task that feature had in force then; else none.
// - The rules from here on take only a line whose task its log's feature lacks, and move it only to a feature that has that task.
// - BY TASK ID: the line goes to the feature that had started that task at the line's time. Task ids repeat across features, so the
//   clone's own record of starts says which one was meant, read by the writer's own `started`: a start more than 72 hours before the line
//   names none.
// - BY THE FALLBACK: where no start names the task, the feature that feature.json held at the line's time. The line is marked
//   `"fallback": true`, as the writer marks it.
// - BY THE DISPATCHER'S BRIEF ([`dispatcher`]): an agent's own dispatch of another whose brief names no feature goes by its own agent's
//   brief.
// - BY A BARE ID (`refile/by_bare.rs`): a line whose dispatch's brief or prompt names its task goes to the one feature that has it, or,
//   where several do, to the one the prompt names with it.
//
// What bounds them:
// - A line that carries its own `T=` of its log's feature stays, whatever the hold, the repair or the brief says.
// - A line written since [`WRITER_SINCE`] was filed by the writer's own reading of briefs and starts, so the task-id and fallback rules
//   leave it, and the brief rule moves it only where its log's feature lacks its task and the brief's feature has it.
// - A line that no rule places stays. It is counted where its task is no task of its log's feature.
//
// `--by-builder` (`refile/by_builder.rs`) runs another rule alone, which moves no line between logs: it re-books a line within its log to
// the task its agent's builder names. It is apart so that a log's tasks can be put right without the moves above.
//
// `--from <events dir>` reads the logs to re-file from that directory and writes their kept lines back there, while the moved lines go to
// `--dir`'s logs. It is for the logs of a second clone, such as the mirror's. A line the rules leave stays in the source, so a log of the
// same feature in both directories is not merged, and the source directory gains no log.
//
// It can be run again: a moved line stands where the rules leave it, and a line already in its target is not appended twice. The target
// is appended to (`O_APPEND`, as the hooks write), since its readers sort by `t` or read a log as a set. The source is rewritten through
// a temporary file, any line a live hook appended meanwhile carried over before the rename.

use karo_text::env::Reader;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use fancy_regex::Regex;
use serde_json::{Map, Value};

use karo_event_log::guards::event_log_hooks::{self as writer, brief_feature, Start};
use karo_text::names::STANDALONE;

use karo_records::features::spec_dir;

use super::reply;
use crate::measure::events::ts;
use crate::measure::shared::held::{self, Hold};
use crate::Reply;

const USAGE: &str = "usage: karo-gate measure event-log refile --root <tree> [--dir <events dir>] [--from <events dir>] [--projects <dir>] [--retask <session id>]... [--by-builder] [--dry-run]\n";
// The commands whose `T=` a line carries as its own (`event_log_hooks::tool_fields`).
const CARRYING: [&str; 4] = ["tick", "task-start", "decide", "land"];
// A task start's own lines come before its row (the `PreToolUse`) or within its call, so a start this soon after the line still counts.
// 60 seconds is a guess that nearly every `task-start` call measured kept within; the `PreToolUse` of a longer one finds no start of its
// own and is left, counted.
const START_SLACK: f64 = 60.0;
// From when the writer has run the task-id and fallback rules itself as it files a line, after the line's own words. Moving a line
// written since by those rules would put feature.json's guess in place of the line's own words, and thousands of lines would be misfiled.
// The time is when that writer was committed; the clones' hooks were rebuilt within minutes of it.
const WRITER_SINCE: &str = "2026-11-21T08:32:51Z";
// The branch whose tasks are read beside the tree's own ([`Facts::has`]): hand-ins and filings land there first. The name is the
// landing's own `STAGING`, repeated because this crate does not build on that one.
const STAGING: &str = "refs/heads/staging";

fn re(p: &str) -> Regex {
    karo_text::regex::build(p).unwrap_or_else(|e| unreachable!("a fixed pattern: {e}"))
}

// What the run is given.
struct Given {
    root: PathBuf,
    dir: PathBuf,
    // where the logs re-filed are read and written back, `dir` unless `--from` names another
    from: PathBuf,
    projects: PathBuf,
    dry: bool,
    // page-session ids whose lines are re-booked to their brief's task ([`retask`])
    retask: Vec<String>,
    // the within-log rule alone, no line moved between logs ([`by_builder`])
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
        karo_text::layout::log_path_in(&root, "x", env)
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
    // a session's `subagents` directory, where any ([`by_builder`], [`by_bare`])
    subagents: HashMap<String, Option<PathBuf>>,
    // the pool's holds of its trees ([`by_hold`])
    holds: Vec<Hold>,
    // the lane's repair entries by id ([`by_repair`])
    repairs: HashMap<String, by_repair::Entry>,
    // the one feature each bare task id names, as asked so far ([`by_bare`])
    bare: by_bare::Known,
    repair_id: Regex,
    repair_named: Regex,
    // [`WRITER_SINCE`] in UTC seconds
    since: f64,
    task_box: Regex,
    task_named: Regex,
}

impl Facts {
    fn new(root: &Path, projects: &Path) -> Self {
        // every feature's name, open or closed
        let specs = karo_records::features::feature_dirs(&root.join("specs"))
            .iter()
            .map(|d| karo_records::features::py_name(d))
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
            task_box: re(r"^- \[[ xX]\] ([ST]\d+[a-z]?)\b"),
            // a standalone task's `S2` only after the word that says so: a brief uses the form for other things
            task_named: re(r"\b(T\d+[a-z]?|(?<=standalone )S\d+[a-z]?|(?<=task )S\d+[a-z]?)\b"),
        }
    }

    // The one feature directory a brief's number names, the single `specs/open/features/<n>-*` (the writer's `Specs::named`; a brief's word is a
    // number, never a whole directory name), or the standalone tasks' home by their word.
    fn named(&self, word: &str) -> Option<String> {
        if word == STANDALONE {
            return Some(spec_dir::name(&spec_dir::dir(&self.root, word)));
        }
        let prefix = format!("{word}-");
        let mut hits = self.specs.iter().filter(|n| n.starts_with(&prefix));
        match (hits.next(), hits.next()) {
            (Some(one), None) => Some(one.clone()),
            _ => None,
        }
    }

    // Does `feature` have task `task`, open or archived, in this tree or on `staging`? A `<number>:T<n>` of its own number is its `T<n>`
    // (`held::plain`, by which `make task-time` reads it). `staging` is read too because a tree's tasks.md lags the branch every hand-in
    // and filing lands on: a task filed there since would read as no task of its feature, and its lines would be moved away. A feature's
    // ids only grow, so the two together are safe; a clone with no `staging` reads as none there.
    fn has(&mut self, feature: &str, task: &str) -> bool {
        let task = held::plain(task, feature);
        if !self.ids.contains_key(feature) {
            let d = karo_records::features::spec_dir::dir(&self.root, feature);
            let mut all = karo_records::features::tasks::all_text(&d).unwrap_or_default();
            let number = feature.split('-').next().unwrap_or(feature);
            all.push('\n');
            all.push_str(&karo_records::features::tasks::all_text_at(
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

    // The feature whose start of `task` was in force at `at`, else the latest that started it by then, a start more than 72 hours before
    // `at` naming none (the writer's `started`).
    fn started(&self, task: &str, at: f64) -> Option<String> {
        writer::started(&self.before(at), task, Some(at))
    }

    // The writer's fallback at `at`: what feature.json held then. The file keeps no history, so this reads it as the feature of the
    // clone's last start by then, which `make task-start` writes there. A feature created between two starts (`make claim`) is not seen;
    // the move is held to a feature that has the line's task.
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
        // the writer filed a newer line by this brief already, or by a word it puts first (a `T=`, a correction); it moves only where its
        // log's feature lacks its task and the brief's has it, its task kept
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
        // an agent's own dispatch of another (a builder's Agent call), whose dispatched brief names no feature, by its own brief
        if let Some(to) = (!carried)
            .then(|| dispatcher(facts, &e, feature, &task))
            .flatten()
        {
            e.remove("fallback");
            return Some((to, Rule::Brief, Value::Object(e).to_string()));
        }
        // a bare id its brief or prompt names, which one other feature has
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

// The feature the brief of line `e`'s own agent (its `by`) names, where that feature has `task`. A builder's Agent call is read by the
// brief of the agent it dispatches (`Read agent files batch 1`), which often names no feature; without this its lines would stay where
// the fallback filed them.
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

// The feature `brief` names (the writer's `brief_feature`). The writer counts a bare number only for a feature some task-start worked,
// since most numbers in a brief are counts. But work on a spec or a plan starts no task, so a brief such as `spec-fidelity: 358 plan
// review` would name nothing. For a line whose `task` its log's `feature` lacks, a number therefore also counts for a feature that has
// that task: a stray number seldom names a feature that has it.
fn briefed(facts: &mut Facts, brief: &str, feature: &str, task: &str) -> Option<String> {
    let stray = !task.is_empty() && !facts.has(feature, task);
    let named: Vec<String> = brief
        .split(|c: char| !c.is_ascii_digit())
        .chain(brief.contains(STANDALONE).then_some(STANDALONE))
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
    // by log: the owner's own lines re-tasked in place to its task ([`by_tools`])
    owned: BTreeMap<String, usize>,
    // by log: the lines re-booked within it to their builder's task ([`by_builder`])
    retasked: BTreeMap<String, usize>,
    // by log, then task id: the lines no rule places, named so that their source is seen and not only their sum
    left: BTreeMap<String, BTreeMap<String, usize>>,
    // of the left lines, those written at or after [`WRITER_SINCE`], which the task-id and fallback rules leave
    newer: usize,
    // the lines written at or after [`WRITER_SINCE`] whose dispatch's brief names another feature, which the brief rule leaves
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
    cli_in(args, &karo_text::env::opt)
}

// [`cli`] reading the environment `env`: a test passes its own, never a session's exports.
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
        // each rule's count from here on only where it moved a line, so that a run without one stays short
        let fell = if *fallback > 0 {
            format!(", {fallback} by the fallback")
        } else {
            String::new()
        };
        let pooled = if *hold > 0 {
            format!(", {hold} by the pool's hold")
        } else {
            String::new()
        };
        let owner = if *tools > 0 {
            format!(", {tools} by the tools' owner")
        } else {
            String::new()
        };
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

// How many task ids a log's left line names before it sums the rest: 8 keep it a line a terminal shows whole.
const LEFT_NAMED: usize = 8;

// One log's left lines by task id, the most first (ties by id), the ids past [`LEFT_NAMED`] summed.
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
