// `l7r-gate task-start <feature> <task>` - `make task-start` (feature 375; `scripts/task_start.py`, ported by feature 449 T131 with what
// it read, `ask:449-T066-scope`'s phase-3 placement): the task's own mark in this tree (`task-marks/<feature>/<task>/<tree key>.json`, 451 T254, T369, beside
// `task-starts.jsonl`, in the git common directory), its feature named in `.specify/feature.json`, its start logged - unless its feature is held (feature 417, [`plan_hold`]) -
// and a phase task's old code held from reading (feature 444, [`phase_sources`]). The usage text names `task_start.py` byte for byte.
//
// [`plan_hold`]: crate::plan_hold
// [`phase_sources`]: crate::phase_sources

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::escape::enough;
use l7r_base::log::Entry;
use l7r_base::plan_text::task_sections;
use l7r_base::py_text::strip;
use l7r_queue::guards::set_down_hooks::policy_departure;
use l7r_records::features::py_path;
use serde_json::{json, Value};

use crate::tick::text::re;
use crate::tick::Raise;
use crate::{common_text, now_secs, raised, read_strict, reply, utc_text, Reply};

const USAGE: &str = "usage: task_start.py <feature> <task>";

// A start's escapes: `HOLD_OK`, the policy's escape (its name and value: `SCHED_OK` or `PERF_LATER_OK`, 461 T104) and `GM_RESUMED`.
type Holds<'a> = (&'a str, (&'a str, &'a str), &'a str);

fn write(path: &Path, text: &str) -> Raise<()> {
    crate::write_file(path, text.as_bytes())
}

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

// One guard-log entry of the performance-first refusal, as `$(LOGESCAPE)` and the guards write theirs (`make guard-log
// GUARD=perf-first`, `make audit`); never fails.
fn record(event: &str, detail: &str, rule: &str) {
    record_as("perf-first", event, detail, rule);
}

// One guard-log entry under `guard` (`perf-first`, or `parked-stage`, 449 T244); never fails.
fn record_as(guard: &str, event: &str, detail: &str, rule: &str) {
    let detail: String = detail.chars().take(400).collect();
    let _ = l7r_base::log::write(&Entry {
        guard,
        event,
        detail: &detail,
        rule,
        context: None,
        input: &Value::Null,
        session_name: "",
    });
}

// Is the pool tree `root` held for every one of `tasks` of feature `number` - its own, or another feature's hold naming it
// `<number>:<task>`? Its brief ranked the work when it handed the tree out (494 T46). WHY: on 2026-12-19 496 T01, dispatched by the
// lane's runner to the tree it held, was refused its start for 490 T66, the policy's pick by then, and passed only by `SCHED_OK`.
fn held_here(common: &Path, root: &Path, number: &str, tasks: &[String]) -> bool {
    let pool = l7r_base::builder_pool::read(common);
    pool.iter().filter(|t| t.tree == root).any(|t| {
        tasks.iter().all(|x| {
            (t.feature == number && t.tasks.contains(x))
                || t.tasks.contains(&format!("{number}:{x}"))
        })
    })
}

// PROCESS: BUILDER_SCHEDULING_POLICY.departure_refused
// THE SCHEDULING POLICY'S CLASS PICK FIRST (461 T104, US6, FR-011; the class rule 451 FR-013 began, the GM 2026-11-20: "can we in
// general priotitize performance improvements going forward?"): a start whose work - one task, or a bundle's every member, its
// classes read from their boxes - ranks below the policy's class pick (performance work or a process bugfix, of any feature) is
// refused naming it and its start, the pick the set-down guard's Stop names ([`policy_departure`]). The escape, `SCHED_OK="<reason>"`
// (FR-011's: the pick cannot be worked yet for a reason the tool cannot see), or its older name `PERF_LATER_OK`, is read first and
// recorded either way. A start of what its own tree `root` is held for ([`held_here`]) is no departure (494 T46).
fn perf_first(
    (common, root): (&Path, &Path),
    name: &str,
    tasks: &[String],
    escape: (&str, &str),
) -> Option<String> {
    let (var, why) = (escape.0, strip(escape.1));
    if !why.is_empty() {
        if !enough(why) {
            record("blocked", why, &format!("{var}-no-reason"));
            return Some(format!("task-start: {var} needs a REASON, not just a value - two words and eight characters; say why the scheduling policy's pick cannot be worked yet\n"));
        }
        record(
            "escaped",
            &format!("{name} {}: {why}", tasks.join(",")),
            "sched-ok",
        );
        return None;
    }
    let list = tasks.join(",");
    let number = name.split('-').next().unwrap_or(name);
    if held_here(common, root, number, tasks) {
        return None;
    }
    // a pick that cannot be read refuses the start, the file named, the escape still open (the plan review of 461 T104, round 1)
    let pick = match policy_departure(common, name, tasks) {
        Ok(Some(pick)) => pick,
        Ok(None) => return None,
        Err(e) => {
            record("blocked", &format!("{name} {list}: {e}"), "policy-unread");
            return Some(format!("task-start: refused - the scheduling policy's pick cannot be read ({e}): mend the file and start again - or, where the start cannot wait, SCHED_OK=\"<why, two words or more>\" make task-start F={number} T={list}\n"));
        }
    };
    let picked = pick.tasks.join(",");
    let short: String = pick.title.chars().take(80).collect();
    record(
        "blocked",
        &format!("{name} {list} before {} {picked}", pick.feature),
        "not-policy-first",
    );
    Some(format!(
        "task-start: refused - {name} {list} ranks below the scheduling policy's pick, {} {picked} ({picked} {short}): {} (FR-011, docs/settings/builder-policy.txt). Start it first: make task-start F={} T={picked} - or, where the pick cannot be worked yet for a reason the tool cannot see, SCHED_OK=\"<why, two words or more>\" make task-start F={} T={list}\n",
        pick.key,
        pick.why,
        pick.key,
        number
    ))
}

// THE PARKED STAGES WAIT FOR THE GM (feature 449 T244; the GM 2026-11-21, `docs/gm-rulings.md`, "Stop before homesteads, and talk
// first"): a task whose line or block names a parked stage (`phase: homesteads`, [`l7r_records::parked`]) that no row has resumed is
// refused, naming the ruling, before the performance-first check, so the session is told to stop rather than to escape `PERF_LATER_OK`.
// The escape, `GM_RESUMED="<the GM's words resuming it>"` (the guard's `phase_source_hooks` holds the words to a message the GM wrote
// this session), is recorded in the guard log and in `parked-resumed.jsonl`, after which the stage is held no longer.
fn parked_stage(
    root: &Path,
    common: &Path,
    name: &str,
    task: &str,
    block: &str,
    gm_resumed: &str,
) -> Raise<Option<String>> {
    let Some(stage) = l7r_records::parked::held_task(root, common, block) else {
        return Ok(None);
    };
    let what = format!("make task-start of {name} {task} ({stage})");
    let words = strip(gm_resumed);
    if words.is_empty() {
        record_as("parked-stage", "blocked", &what, "no-gm-resumed");
        return Ok(Some(l7r_records::parked::refusal(&what)));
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
    let resumed = common.join(l7r_records::parked::RESUMED);
    l7r_records::parked::record(common, &row).map_err(|e| format!("{}: {e}", resumed.display()))?;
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
        return Ok(Some(format!(
            "task-start: no single specs/{feature}* directory\n"
        )));
    };
    let d = py_path(&d.to_string_lossy());
    // ...NOT A HELD FEATURE'S TASK (feature 417 T02, plan D4/D9): the hold is asked where a task becomes active
    let plan = d.join("plan.md");
    // the whole plan, its rolled-over parts too (477 T329)
    let section = if plan.is_file() {
        read_strict(&plan)?;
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
    let tasks = d.join("tasks.md");
    // the whole open tasks, a rolled-over part's too (477 T330)
    let text = if tasks.is_file() {
        crate::open_tasks::read(&d)?
    } else {
        String::new()
    };
    let block = task_block(&text, task);
    if let Some(why) = parked_stage(&root, &common, &name, task, &block, gm_resumed)? {
        return Ok(Some(why));
    }
    // the specs read where `resolve_feature` found this one, never the gate's own tree: a fixture clone holds its own
    if let Some(why) = perf_first((&common, &root), &name, &[task.to_owned()], perf_later) {
        return Ok(Some(why));
    }
    let top = bundle::mark(&common, &d, &name, &[task])?;
    let _ = writeln!(out, "task-start: {name} {task} is the active task - its checks need its decisions ruled first (make decide)");
    // ...AND A PHASE TASK'S OLD CODE HELD (feature 444, the GM 2026-10-30): its stage is rebuilt from its derivation, never read from
    // today's Python; any other task clears the hold
    let line = crate::phase_sources::record(&top, &name, task, &block)?;
    if !line.is_empty() {
        let _ = writeln!(out, "{line}");
    }
    Ok(None)
}

// `l7r-gate task-start <feature> <task>` from `cwd`; `HOLD_OK` from the environment. Records no run, as the Python recorded none.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    cli_with(args, cwd, &|k| std::env::var(k).ok())
}

pub(crate) fn cli_with(args: &[String], cwd: &Path, env: crate::tick::Env) -> Reply {
    if args.len() != 2 {
        return reply(String::new(), format!("{USAGE}\n"), 2);
    }
    // the engine's modules are read in the gate's own tree, where `plan_hold.py` stood
    let tree = match env("L7R_GATE_TREE")
        .map_or_else(|| crate::toplevel_or_dot(cwd), |t| Ok(PathBuf::from(t)))
    {
        Ok(tree) => tree,
        Err(why) => return raised("task-start", String::new(), "", &why),
    };
    let hold_ok = env("HOLD_OK").unwrap_or_default();
    // FR-011's escape, SCHED_OK, else its older name (461 T104)
    let sched = env("SCHED_OK").filter(|v| !v.trim().is_empty());
    let (var, perf_later) = sched.map_or_else(
        || ("PERF_LATER_OK", env("PERF_LATER_OK").unwrap_or_default()),
        |v| ("SCHED_OK", v),
    );
    let gm_resumed = env(l7r_records::parked::ESCAPE).unwrap_or_default();
    let mut out = String::new();
    let holds = (
        hold_ok.as_str(),
        (var, perf_later.as_str()),
        gm_resumed.as_str(),
    );
    // a bundle, `T=a,b,c` (451 T141): its own start; one task's start as it always was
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
pub(crate) fn members(words: &str) -> Vec<String> {
    bundle::members(words)
}

#[cfg(test)]
mod tests;
