// What the map project asks of its own tasks: a parked stage's start refused, the old code of a stage being rebuilt held from its builder,
// and the research a task does, as it is filed, briefed and ticked. The program `karo-maps-tasks` answers the verbs that `.settings/project/tasks.toml` lists; it is
// asked as `karo-gate` is, `tasks <verb>`, what it judges as JSON on its input.

mod boxes;
mod briefed;
mod filed;
pub mod phase_sources;
pub mod start;

use std::io::Read;
use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_task_base::{
    common_text, now_secs, raised, re, read_strict, reply, toplevel_or_dot, utc_text, write_file,
};
use serde_json::Value;

// The program's name, its `[[bin]]`.
pub const NAME: &str = "karo-maps-tasks";

// The reading of an environment variable, a test's own in its tests.
pub type Env<'a> = &'a dyn Fn(&str) -> Option<String>;

// The command line `tasks <verb> <word>...`; its usage for any other, by which the build that is kept is known to start.
#[must_use]
pub fn dispatch(args: &[String]) -> Option<Reply> {
    let env = |k: &str| std::env::var(k).ok();
    Some(answer(args, Path::new("."), &mut std::io::stdin(), &env))
}

// [`dispatch`] from `cwd`, with `stdin` and `env` the process's.
fn answer(args: &[String], cwd: &Path, stdin: &mut dyn Read, env: Env) -> Reply {
    let verb = match args {
        [area, verb, ..] if area == "tasks" => verb.as_str(),
        _ => "",
    };
    match verb {
        "phase-read" => phase_sources::cli(&args[2..], cwd),
        "may-start" => start::may_start(cwd, stdin, env),
        "started" => start::started(cwd, stdin),
        "unstarted" => start::unstarted(cwd, stdin),
        "parked" => start::parked_openings(cwd),
        "all-wait" => start::all_wait(cwd, stdin),
        "boxes" => boxes::boxes(cwd, stdin),
        "filed" => filed::filed(stdin),
        "briefed" => briefed::briefed(cwd, stdin),
        _ => reply(
            String::new(),
            format!("usage: {NAME} tasks phase-read|may-start|started|unstarted|parked|all-wait|boxes|filed|briefed ...\n"),
            2,
        ),
    }
}

// What a verb is told on its input, as JSON.
fn input(stdin: &mut dyn Read) -> Result<Value, String> {
    let mut text = String::new();
    stdin
        .read_to_string(&mut text)
        .map_err(|e| format!("the input cannot be read: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("the input is no JSON: {e}"))
}

// The text under `key` of `v`.
fn word(v: &Value, key: &str) -> Result<String, String> {
    let word = v[key].as_str().map(str::to_owned);
    word.ok_or_else(|| format!("the input names no `{key}`"))
}

#[cfg(test)]
use karo_gate_task_base::testkit as tests;
#[cfg(test)]
mod dispatch_tests;
#[cfg(test)]
mod e2e;
#[cfg(test)]
mod own_lists;
// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
