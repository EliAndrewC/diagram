// `karo-gate task-start <feature> <task>` - `make task-start`. It writes the task's own mark in this tree
// (`task-marks/<feature>/<task>/<tree key>.json`, beside `task-starts.jsonl`, in the git common directory), names its feature in
// `.tooling/feature.json` and logs its start, unless its feature is held ([`plan_hold`]) or the project whose task it is refuses it
// ([`project`]).
//
// [`plan_hold`]: crate::plan_hold
// [`project`]: crate::project

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_os::log::Entry;
use karo_os::plan_text::task_sections;
use karo_queue::builder_queue::readings::policy_departure;
use karo_queue::sched_escape;
use karo_records::features::py_path;
use karo_text::py_text::strip;
use serde_json::Value;

use crate::tick::Raise;
use crate::{common_text, raised, read_strict, reply, Reply};
use crate::{project, re};

// The usage text keeps the name of the script this command replaced; tests hold it word for word.
const USAGE: &str = "usage: task_start.py <feature> <task>";

// A start's escapes: `HOLD_OK` and the scheduling policy's escape (its name and value: `SCHED_OK` or `PERF_LATER_OK`).
type Holds<'a> = (&'a str, (&'a str, &'a str));

// The task's block in the open tasks' text: its line and what follows, up to the next box.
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

// One guard-log entry of the scheduling policy's refusal, written as the guards write theirs (`make guard-log GUARD=perf-first`, `make
// audit`); never fails.
fn record(event: &str, detail: &str, rule: &str) {
    let detail: String = detail.chars().take(400).collect();
    let _ = karo_os::log::write(&Entry {
        guard: "perf-first",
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
    let pool = karo_text::builder_pool::read(common);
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
// (`karo_queue::sched_escape`), and is recorded whether it passes or not. A start of what its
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
            // ESCAPE RECORDED HERE: PERF_LATER_OK, SCHED_OK as start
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
        "task-start: refused - {name} {list} ranks below the scheduling policy's pick, {} {picked} ({picked} {short}): {} (FR-011, .settings/builder-policy.toml). Start it first: make task-start F={} T={picked} - or, where the pick cannot be worked yet for a reason the tool cannot see, {} make task-start F={number} T={list}. To put {started} first of all: make prioritize T={list} F={number}\n",
        pick.key,
        pick.why,
        pick.key,
        sched_escape::form(&started, &ahead)
    ))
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
    let (hold_ok, perf_later) = holds;
    let root = crate::toplevel_or_dot(cwd)?;
    let Some(d) = karo_gate_plan::plan::resolve_feature(feature, &root) else {
        return Ok(Some(format!("task-start: no single feature {feature}\n")));
    };
    let d = py_path(&d.to_string_lossy());
    // a held feature's task is refused here, where a task becomes active
    let plan = d.join("plan.md");
    // the whole plan, its rolled-over parts too, and the text of each task that is a file of its own
    let section = if karo_records::features::spec_dir::has_plan(&d) {
        if plan.is_file() {
            read_strict(&plan)?;
        }
        task_sections(&karo_records::features::archive::plan_parts::full(&d)).remove(task)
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
    // the whole open tasks, and the standalone ones, which have no list
    let text = if karo_records::features::spec_dir::has_tasks(&d) {
        crate::open_tasks::whole(&d)?
    } else {
        String::new()
    };
    let block = format!(
        "{}{}",
        task_block(&text, task),
        karo_records::features::task_view::own_text(&d, task)
    );
    // asked before the scheduling policy, so that a stop of the project's is told first
    let asked = [(task.to_owned(), block)];
    if let Err(why) = project::ask(&root, "may-start", &name, &asked)? {
        return Ok(Some(why));
    }
    // the specs read where `resolve_feature` found this one, never the gate's own tree: a fixture clone holds its own
    if let Some(why) = perf_first((&common, &root), &name, &[task.to_owned()], perf_later) {
        return Ok(Some(why));
    }
    let top = bundle::mark(&common, &d, &name, &[task])?;
    let _ = writeln!(out, "task-start: {name} {task} is the active task - its checks need its decisions ruled first (make decide)");
    Ok(told(project::ask(&top, "started", &name, &asked)?, out))
}

// What the project says of a start that is made: its text printed, a refusal the start's.
fn told(said: Result<String, String>, out: &mut String) -> Option<String> {
    said.map(|text| out.push_str(&text)).err()
}

// `karo-gate task-start <feature> <task>` from `cwd`, the process's environment read. It records no run in the usage log.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    cli_with(args, cwd, &|k| std::env::var(k).ok())
}

pub fn cli_with(args: &[String], cwd: &Path, env: crate::tick::Env) -> Reply {
    if args.len() != 2 {
        return reply(String::new(), format!("{USAGE}\n"), 2);
    }
    // the engine's modules are read in the gate's own tree
    let tree = match env("KARO_GATE_TREE")
        .map_or_else(|| crate::toplevel_or_dot(cwd), |t| Ok(PathBuf::from(t)))
    {
        Ok(tree) => tree,
        Err(why) => return raised("task-start", String::new(), "", &why),
    };
    // ESCAPE RECORDED ELSEWHERE: HOLD_OK
    let hold_ok = env("HOLD_OK").unwrap_or_default();
    // the scheduling policy's escape, SCHED_OK, else its older name
    let sched = env("SCHED_OK").filter(|v| !v.trim().is_empty());
    let (var, perf_later) = sched.map_or_else(
        || ("PERF_LATER_OK", env("PERF_LATER_OK").unwrap_or_default()),
        |v| ("SCHED_OK", v),
    );
    let mut out = String::new();
    let holds = (hold_ok.as_str(), (var, perf_later.as_str()));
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
