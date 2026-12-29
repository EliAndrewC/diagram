// What `make task-start`, `task-unstart` and `set-down` ask of the map project. Each is told the task on the input, `{"feature", "tasks":
// [{"id", "text"}]}`, and answers by its exit: 0, what it prints added to what the tool says; 2, refused, its errors the refusal.
//
// The parked stages wait for the GM (`F449/request.md`, "2026-11-21, stop before the parked hamlet stages (T244)"). A task whose line or
// block names a parked stage (`phase: homesteads`, [`karo_maps_shared::parked`]) that no row has resumed is refused, naming the ruling. This is
// asked before the scheduling policy's check, so that the session is told to stop and not to escape with `SCHED_OK`.
//
// The escape, `GM_RESUMED="<the GM's words resuming it>"` (the guard's `phase_source_hooks` holds the words to a message the GM wrote this
// session), is recorded in the guard log and in `parked-resumed.jsonl`, after which the stage is held no longer.

use std::io::Read;
use std::path::{Path, PathBuf};

use karo_base::escape::enough;
use karo_maps_shared::parked;
use karo_os::log::Entry;
use karo_text::py_text::strip;
use serde_json::{json, Value};

use crate::{
    common_text, input, now_secs, phase_sources, raised, reply, toplevel_or_dot, utc_text, word,
};
use crate::{Env, Reply};

// What a verb is told.
pub(crate) struct Told {
    pub(crate) root: PathBuf,
    common: PathBuf,
    feature: String,
    // each task's id and its line and block
    pub(crate) tasks: Vec<(String, String)>,
}

fn told(cwd: &Path, stdin: &mut dyn Read) -> Result<Told, String> {
    let v = input(stdin)?;
    let tasks = v["tasks"].as_array().ok_or("the input names no `tasks`")?;
    let tasks = tasks.iter().map(|t| Ok((word(t, "id")?, word(t, "text")?)));
    let root = toplevel_or_dot(cwd)?;
    Ok(Told {
        common: PathBuf::from(common_text(&root)?),
        root,
        feature: word(&v, "feature")?,
        tasks: tasks.collect::<Result<_, String>>()?,
    })
}

// `asks` of what the input tells, or what was raised.
pub(crate) fn answered(
    cwd: &Path,
    stdin: &mut dyn Read,
    asks: impl FnOnce(&Told) -> Result<Reply, String>,
) -> Reply {
    let done = told(cwd, stdin).and_then(|t| asks(&t));
    done.unwrap_or_else(|why| raised(crate::NAME, String::new(), "", &why))
}

// One guard-log entry of the parked stages; never fails.
fn record(event: &str, detail: &str, rule: &str) {
    let detail: String = detail.chars().take(400).collect();
    let _ = karo_os::log::write(&Entry {
        guard: "parked-stage",
        event,
        detail: &detail,
        rule,
        context: None,
        input: &Value::Null,
        session_name: "",
    });
}

// May the tasks start? One by itself unless a parked stage holds it; of a bundle, no phase task, a line for each.
pub(crate) fn may_start(cwd: &Path, stdin: &mut dyn Read, env: Env) -> Reply {
    answered(cwd, stdin, |told| {
        let why = match told.tasks.as_slice() {
            [(id, text)] => parked_stage(told, id, text, env)?,
            many => bundled(&told.feature, many),
        };
        let code = if why.is_empty() { 0 } else { 2 };
        Ok(reply(String::new(), why, code))
    })
}

fn bundled(feature: &str, tasks: &[(String, String)]) -> String {
    let number = feature.split('-').next().unwrap_or(feature);
    let why = tasks.iter().filter_map(|(t, text)| {
        let (phase, _) = phase_sources::phase_of(text);
        (!phase.is_empty()).then(|| format!("{t} is a phase task (phase: {phase}): its stage's old code is held for it alone - start it by itself, make task-start F={number} T={t}\n"))
    });
    why.collect()
}

fn parked_stage(told: &Told, task: &str, block: &str, env: Env) -> Result<String, String> {
    let (root, common, name) = (&told.root, &told.common, &told.feature);
    let Some(stage) = parked::held_task(root, common, block) else {
        return Ok(String::new());
    };
    let what = format!("make task-start of {name} {task} ({stage})");
    let given = env(parked::ESCAPE).unwrap_or_default();
    let words = strip(&given);
    if words.is_empty() {
        record("blocked", &what, "no-gm-resumed");
        return Ok(parked::refusal(&what));
    }
    if !enough(words) {
        record(
            "blocked",
            &format!("{what}: {words}"),
            "GM_RESUMED-no-words",
        );
        return Ok("task-start: GM_RESUMED needs the GM's words resuming the stage, verbatim from his message - two words or more; a bare value resumes nothing\n".to_owned());
    }
    record("escaped", &format!("{what}: {words}"), "gm-resumed");
    let row = json!({"stage": stage, "feature": name, "task": task, "words": words, "utc": utc_text(now_secs())});
    let resumed = common.join(parked::RESUMED);
    parked::record(common, &row).map_err(|e| format!("{}: {e}", resumed.display()))?;
    Ok(String::new())
}

// The tasks are started: a phase task's old code is held, since its stage is rebuilt from its derivation; any other start clears the hold,
// as a bundle's does, which holds no phase task.
pub(crate) fn started(cwd: &Path, stdin: &mut dyn Read) -> Reply {
    answered(cwd, stdin, |told| {
        let (task, text) = match told.tasks.as_slice() {
            [(task, text)] => (task.as_str(), text.as_str()),
            _ => ("", ""),
        };
        let line = phase_sources::record(&told.root, &told.feature, task, text)?;
        let said = if line.is_empty() { "" } else { "\n" };
        Ok(reply(format!("{line}{said}"), String::new(), 0))
    })
}

// The task is started no longer: its hold on its stage's old code goes with its start.
pub(crate) fn unstarted(cwd: &Path, stdin: &mut dyn Read) -> Reply {
    answered(cwd, stdin, |told| {
        let state = phase_sources::state_path(&told.root)?;
        let held = std::fs::read_to_string(&state).unwrap_or_default();
        let held: Value = serde_json::from_str(&held).unwrap_or(Value::Null);
        let its = |(id, _): &(String, String)| {
            held["feature"] == json!(told.feature) && held["task"] == json!(id)
        };
        if !told.tasks.iter().any(its) {
            return Ok(reply(String::new(), String::new(), 0));
        }
        std::fs::remove_file(&state).map_err(|e| format!("{}: {e}", state.display()))?;
        let said = "its hold on its stage's old code is lifted\n".to_owned();
        Ok(reply(said, String::new(), 0))
    })
}

// How the title of each task opens that waits for the GM, a tab, and why: the parked stages that no row has resumed, a line each.
pub(crate) fn parked_openings(cwd: &Path) -> Reply {
    let lines = |root: PathBuf| {
        let common = PathBuf::from(common_text(&root)?);
        let held = parked::stages(&root).into_iter();
        let held = held.filter(|stage| !parked::resumed(&common, stage));
        let line =
            |s: String| format!("phase: {s}\tits stage {s} is parked, which waits for the GM\n");
        Ok(reply(held.map(line).collect(), String::new(), 0))
    };
    let done = toplevel_or_dot(cwd).and_then(lines);
    done.unwrap_or_else(|why: String| raised(crate::NAME, String::new(), "", &why))
}

// Does every open task wait for the GM, each of a parked stage that no row has resumed? That is a stop he asked for, so no arbiter ruling or
// usage cap holds the set-down back. It answers with the ruling, a line for the set-down's record and then what the session is told; nothing
// where any task is other work.
pub(crate) fn all_wait(cwd: &Path, stdin: &mut dyn Read) -> Reply {
    answered(cwd, stdin, |told| {
        let held = |(_, text): &(String, String)| {
            parked::held_task(&told.root, &told.common, text).is_some()
        };
        let all = !told.tasks.is_empty() && told.tasks.iter().all(held);
        let said = format!(
            "the GM, F449/request.md, \"2026-11-21, stop before the parked hamlet stages (T244)\"\nevery open task is a parked hamlet stage, the stop the GM asked for (feature 449 T244) - talk with him before any starts.\n{}\n",
            parked::RULING
        );
        Ok(reply(
            if all { said } else { String::new() },
            String::new(),
            0,
        ))
    })
}

#[cfg(test)]
mod tests;
