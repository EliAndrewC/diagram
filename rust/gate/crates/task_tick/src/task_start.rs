// `l7r-gate task-start <feature> <task>` - `make task-start`. It writes the task's own mark in this tree
// (`task-marks/<feature>/<task>/<tree key>.json`, beside `task-starts.jsonl`, in the git common directory), names its feature in
// `.tooling/feature.json` and logs its start, unless its feature is held ([`plan_hold`]). A phase task's old code is held from reading
// ([`phase_sources`]).
//
// [`plan_hold`]: crate::plan_hold
// [`phase_sources`]: crate::phase_sources

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::escape::enough;
use l7r_os::log::Entry;
use l7r_os::plan_text::task_sections;
use l7r_queue::builder_queue::readings::policy_departure;
use l7r_queue::sched_escape;
use l7r_records::features::py_path;
use l7r_text::py_text::strip;
use serde_json::{json, Value};

use crate::re;
use crate::tick::Raise;
use crate::{common_text, now_secs, raised, read_strict, reply, utc_text, Reply};

// The usage text keeps the name of the script this command replaced; tests hold it word for word.
const USAGE: &str = "usage: task_start.py <feature> <task>";

// A start's escapes: `HOLD_OK`, the scheduling policy's escape (its name and value: `SCHED_OK` or `PERF_LATER_OK`) and `GM_RESUMED`.
type Holds<'a> = (&'a str, (&'a str, &'a str), &'a str);

// The task's block in tasks.md: its line and what follows, up to the next box.
fn task_block(tasks: &str, task: &str) -> String {
    let pattern = re(&format!(
        r"(?ms)^- \[[ x]\] {}\b.*?(?=^- \[|\z)",
        fancy_regex::escape(task)
    ));
    pattern
        .find(tasks)
        .ok()
        .flatten()
        .map_or(String::new(), |m| m.as_str().to_owned())
}

// The words of task `task`'s own file in the feature directory `d`, which say its `phase:` and `old-code:` as a list's lines under its
// box do; none where it is a line.
fn own_text(d: &Path, task: &str) -> String {
    l7r_records::features::task_view::file_of(d, task)
        .and_then(|(at, _)| std::fs::read_to_string(at).ok())
        .unwrap_or_default()
}

// One guard-log entry of the scheduling policy's refusal, written as the guards write theirs (`make guard-log GUARD=perf-first`, `make
// audit`); never fails.
fn record(event: &str, detail: &str, rule: &str) {
    record_as("perf-first", event, detail, rule);
}

// One guard-log entry under `guard` (`perf-first` or `parked-stage`); never fails.
fn record_as(guard: &str, event: &str, detail: &str, rule: &str) {
    let detail: String = detail.chars().take(400).collect();
    let _ = l7r_os::log::write(&Entry {
        guard,
        event,
        detail: &detail,
        rule,
        context: None,
        input: &Value::Null,
        session_name: "",
    });
}

// Is the pool tree `root` held for every one of `tasks` of feature `number`, its own hold or another feature's naming it `<number>:<task>`?
// Then its brief ranked the work when it handed the tree out, and the start is not ranked again: by then the policy's pick may be another
// task.
fn held_here(common: &Path, root: &Path, number: &str, tasks: &[String]) -> bool {
    let pool = l7r_text::builder_pool::read(common);
    pool.iter().filter(|t| t.tree == root).any(|t| {
        tasks.iter().all(|x| {
            (t.feature == number && t.tasks.contains(x))
                || t.tasks.contains(&format!("{number}:{x}"))
        })
    })
}

// PROCESS: BUILDER_SCHEDULING_POLICY.departure_refused
// The scheduling policy's class pick first. A start whose work (one task, or a bundle's every member, its classes read from their boxes)
// ranks below the policy's class pick, performance work or a process bugfix of any feature, is refused, naming the pick and its start. It
// is the pick the set-down guard's Stop names ([`policy_departure`]). The escape, `SCHED_OK` or its older name `PERF_LATER_OK`,
// is for a pick that cannot be worked yet for a reason the tool cannot see: it names this start and that pick
// (`l7r_queue::sched_escape`), and is recorded whether it passes or not. A start of what its
// own tree `root` is held for ([`held_here`]) is no departure.
fn perf_first(
    (common, root): (&Path, &Path),
    name: &str,
    tasks: &[String],
    escape: (&str, &str),
) -> Option<String> {
    let (var, why) = (escape.0, strip(escape.1));
    let list = tasks.join(",");
    let number = name.split('-').next().unwrap_or(name);
    let started = format!("{number} {list}");
    // whether the escape passes this start before `pick`, recorded either way; none given is no try at one
    let passes = |pick: Option<&str>| {
        let ok = sched_escape::check(why, &started, pick);
        if ok {
            record("escaped", &format!("{name} {list}: {why}"), "sched-ok");
        } else if !why.is_empty() {
            record("blocked", why, &format!("{var}-no-reason"));
        }
        ok
    };
    if held_here(common, root, number, tasks) {
        return None;
    }
    // a pick that cannot be read refuses the start, the file named, the escape still open
    let pick = match policy_departure(common, name, tasks) {
        Ok(Some(pick)) => pick,
        Ok(None) => return None,
        Err(_) if passes(None) => return None,
        Err(e) => {
            record("blocked", &format!("{name} {list}: {e}"), "policy-unread");
            return Some(format!("task-start: refused - the scheduling policy's pick cannot be read ({e}): mend the file and start again - or, where the start cannot wait, {} make task-start F={number} T={list}\n", sched_escape::form(&started, "<its pick>")));
        }
    };
    let picked = pick.tasks.join(",");
    let ahead = format!("{} {picked}", pick.key);
    if passes(Some(&ahead)) {
        return None;
    }
    let short: String = pick.title.chars().take(80).collect();
    record(
        "blocked",
        &format!("{name} {list} before {} {picked}", pick.feature),
        "not-policy-first",
    );
    Some(format!(
        "task-start: refused - {name} {list} ranks below the scheduling policy's pick, {} {picked} ({picked} {short}): {} (FR-011, docs/settings/builder-policy.txt). Start it first: make task-start F={} T={picked} - or, where the pick cannot be worked yet for a reason the tool cannot see, {} make task-start F={number} T={list}. To put {started} first of all: make prioritize T={list} F={number}\n",
        pick.key,
        pick.why,
        pick.key,
        sched_escape::form(&started, &ahead)
    ))
}

// The parked stages wait for the GM (`F449/request.md`, "2026-11-21, stop before the parked hamlet stages (T244)"). A task whose line
// or block names a parked stage (`phase: homesteads`, [`l7r_tree_walk::parked`]) that no row has resumed is refused, naming the
// ruling. This is asked before the scheduling policy's check, so that the session is told to stop and not to escape with `SCHED_OK`.
//
// The escape, `GM_RESUMED="<the GM's words resuming it>"` (the guard's `phase_source_hooks` holds the words to a message the GM wrote this
// session), is recorded in the guard log and in `parked-resumed.jsonl`, after which the stage is held no longer.
fn parked_stage(
    root: &Path,
    common: &Path,
    name: &str,
    task: &str,
    block: &str,
    gm_resumed: &str,
) -> Raise<Option<String>> {
    let Some(stage) = l7r_tree_walk::parked::held_task(root, common, block) else {
        return Ok(None);
    };
    let what = format!("make task-start of {name} {task} ({stage})");
    let words = strip(gm_resumed);
    if words.is_empty() {
        record_as("parked-stage", "blocked", &what, "no-gm-resumed");
        return Ok(Some(l7r_tree_walk::parked::refusal(&what)));
    }
    if !enough(words) {
        record_as(
            "parked-stage",
            "blocked",
            &format!("{what}: {words}"),
            "GM_RESUMED-no-words",
        );
        return Ok(Some("task-start: GM_RESUMED needs the GM's words resuming the stage, verbatim from his message - two words or more; a bare value resumes nothing\n".to_owned()));
    }
    record_as(
        "parked-stage",
        "escaped",
        &format!("{what}: {words}"),
        "gm-resumed",
    );
    let row = json!({"stage": stage, "feature": name, "task": task, "words": words, "utc": utc_text(now_secs())});
    let resumed = common.join(l7r_tree_walk::parked::RESUMED);
    l7r_tree_walk::parked::record(common, &row)
        .map_err(|e| format!("{}: {e}", resumed.display()))?;
    Ok(None)
}

// The task started, its stdout so far kept when a later step raises.
fn start(
    cwd: &Path,
    tree: &Path,
    feature: &str,
    task: &str,
    holds: Holds,
    out: &mut String,
) -> Raise<Option<String>> {
    let (hold_ok, perf_later, gm_resumed) = holds;
    let root = crate::toplevel_or_dot(cwd)?;
    let Some(d) = l7r_gate_plan::plan::resolve_feature(feature, &root) else {
        return Ok(Some(format!("task-start: no single feature {feature}\n")));
    };
    let d = py_path(&d.to_string_lossy());
    // a held feature's task is refused here, where a task becomes active
    let plan = d.join("plan.md");
    // the whole plan, its rolled-over parts too, and the text of each task that is a file of its own
    let section = if l7r_records::features::spec_dir::has_plan(&d) {
        if plan.is_file() {
            read_strict(&plan)?;
        }
        task_sections(&l7r_records::features::archive::plan_parts::full(&d)).remove(task)
    } else {
        None
    };
    let why = crate::plan_hold::refusal(tree, &d, task, section.as_deref(), hold_ok)?;
    if !why.is_empty() {
        return Ok(Some(format!("{why}\n")));
    }
    let name = d
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let common = PathBuf::from(common_text(cwd)?);
    // the whole open tasks, a rolled-over part's too, and the standalone ones, which have no list
    let text = if l7r_records::features::spec_dir::has_tasks(&d) {
        crate::open_tasks::whole(&d)?
    } else {
        String::new()
    };
    let block = format!("{}{}", task_block(&text, task), own_text(&d, task));
    if let Some(why) = parked_stage(&root, &common, &name, task, &block, gm_resumed)? {
        return Ok(Some(why));
    }
    // the specs read where `resolve_feature` found this one, never the gate's own tree: a fixture clone holds its own
    if let Some(why) = perf_first((&common, &root), &name, &[task.to_owned()], perf_later) {
        return Ok(Some(why));
    }
    let top = bundle::mark(&common, &d, &name, &[task])?;
    let _ = writeln!(out, "task-start: {name} {task} is the active task - its checks need its decisions ruled first (make decide)");
    // a phase task's old code is held, since its stage is rebuilt from its derivation; any other task clears the hold
    let line = crate::phase_sources::record(&top, &name, task, &block)?;
    if !line.is_empty() {
        let _ = writeln!(out, "{line}");
    }
    Ok(None)
}

// `l7r-gate task-start <feature> <task>` from `cwd`, the process's environment read. It records no run in the usage log.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    cli_with(args, cwd, &|k| std::env::var(k).ok())
}

pub fn cli_with(args: &[String], cwd: &Path, env: crate::tick::Env) -> Reply {
    if args.len() != 2 {
        return reply(String::new(), format!("{USAGE}\n"), 2);
    }
    // the engine's modules are read in the gate's own tree
    let tree = match env("L7R_GATE_TREE")
        .map_or_else(|| crate::toplevel_or_dot(cwd), |t| Ok(PathBuf::from(t)))
    {
        Ok(tree) => tree,
        Err(why) => return raised("task-start", String::new(), "", &why),
    };
    let hold_ok = env("HOLD_OK").unwrap_or_default();
    // the scheduling policy's escape, SCHED_OK, else its older name
    let sched = env("SCHED_OK").filter(|v| !v.trim().is_empty());
    let (var, perf_later) = sched.map_or_else(
        || ("PERF_LATER_OK", env("PERF_LATER_OK").unwrap_or_default()),
        |v| ("SCHED_OK", v),
    );
    let gm_resumed = env(l7r_tree_walk::parked::ESCAPE).unwrap_or_default();
    let mut out = String::new();
    let holds = (
        hold_ok.as_str(),
        (var, perf_later.as_str()),
        gm_resumed.as_str(),
    );
    // a bundle, `T=a,b,c`, has a start of its own
    let tasks = bundle::members(&args[1]);
    let started = if tasks.len() > 1 {
        bundle::start(cwd, &tree, &args[0], &tasks, holds, &mut out)
    } else {
        start(cwd, &tree, &args[0], &args[1], holds, &mut out)
    };
    match started {
        Ok(None) => reply(out, String::new(), 0),
        Ok(Some(refused)) => reply(out, refused, 2),
        Err(why) => raised("task-start", out, "", &why),
    }
}

mod bundle;

// The tasks a `T=` names ([`bundle::members`]), for the commands beside this one.
#[must_use]
pub fn members(words: &str) -> Vec<String> {
    bundle::members(words)
}

#[cfg(test)]
mod tests;
