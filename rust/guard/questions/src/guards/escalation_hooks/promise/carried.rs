// WORK THAT SOMETHING CARRIES. The deferral rule exists for work that would be forgotten, so before it holds a Stop it looks for itself at
// what the session has running, and asks nothing where something does:
//
// - a background job or agent of the session's in the Stop's own list, but a shell that only watches (`underway::watches`): its end
//   starts the turn that takes the next step;
// - a hand session it started: a headless `claude` whose environment carries this session's id.
//
// An item on the owed list and a task filed in the turn are looked for beside it, by the rule itself (`owed::unheld`,
// `super::promises`), since each answers one line and not every line. An escape written into each message instead said nothing: on
// 2026-12-24 all 620 final messages counted carried it, and 24 deferred anything.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::underway::watches;
use karo_base::make;
use karo_base::state::field;
use karo_hooks::protocol::Event;

// The variable a session's processes carry its id in.
const SESSION: &str = "CLAUDE_CODE_SESSION_ID";

// Where the processes are read: a test's own table, else `/proc`.
pub(super) fn proc() -> PathBuf {
    PathBuf::from(
        karo_text::env::opt(karo_os::session::PROC_ENV).unwrap_or_else(|| "/proc".to_owned()),
    )
}

// What of the session's runs will take its work up again, in a few words for the log; none where nothing does.
// PROCESS: GM_ESCALATIONS_FILTERED.one_off_owed
pub(super) fn by(event: &Event) -> Option<String> {
    let tasks = event
        .input
        .get("background_tasks")
        .and_then(Value::as_array);
    let job = tasks
        .into_iter()
        .flatten()
        .find(|t| !watches(field(t, "command")));
    if let Some(t) = job {
        return Some(format!("background task {}", field(t, "id")));
    }
    let sid = field(&event.input, "session_id");
    hand_session(&proc(), sid).map(|pid| format!("hand session, pid {pid}"))
}

// The files of each process under `proc`: its directory, and its command line's words.
fn commands(proc: &Path) -> impl Iterator<Item = (PathBuf, Vec<String>)> {
    std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let argv = std::fs::read(e.path().join("cmdline")).ok()?;
            let words = String::from_utf8_lossy(&argv);
            let words: Vec<String> = words.split('\0').map(str::to_owned).collect();
            Some((e.path(), words))
        })
}

fn program(words: &[String]) -> &str {
    let first = words.first().map_or("", String::as_str);
    first.rsplit('/').next().unwrap_or_default()
}

// A headless `claude` that the session `sid` started; none for a payload with no session.
fn hand_session(proc: &Path, sid: &str) -> Option<String> {
    let mark = format!("{SESSION}={sid}");
    let theirs = |at: &Path| {
        let env = std::fs::read(at.join("environ")).unwrap_or_default();
        env.split(|b| *b == 0).any(|v| v == mark.as_bytes())
    };
    commands(proc)
        .filter(|(_, w)| !sid.is_empty() && program(w) == "claude" && w.iter().any(|x| x == "-p"))
        .find(|(at, _)| theirs(at))
        .and_then(|(at, _)| Some(at.file_name()?.to_string_lossy().into_owned()))
}

// Whether a process under `proc` standing in `tree` runs one of `targets`: a make of it, as a filing started detached does, or the gate's own
// program, by which the lane's runner files.
pub(super) fn makes(proc: &Path, tree: &Path, targets: &[&str]) -> bool {
    commands(proc)
        .filter(|(_, w)| {
            // the program itself, or its launcher, a script
            let gate = |w: &String| {
                w.rsplit('/')
                    .next()
                    .is_some_and(|n| n.starts_with("karo-gate"))
            };
            (program(w) == "make" || w.iter().take(2).any(gate))
                && w.iter().any(|x| targets.contains(&x.as_str()))
        })
        .any(|(at, _)| std::fs::read_link(at.join("cwd")).is_ok_and(|d| d.starts_with(tree)))
}

// Whether the shell `command` runs a script whose text makes one of `targets`: a filing kept in a script names no target itself.
pub(super) fn scripted(command: &str, targets: &[&str]) -> bool {
    command
        .split(|c: char| c.is_whitespace() || ";&|()'\"".contains(c))
        .filter(|w| w.starts_with('/') && w.ends_with(".sh"))
        .filter_map(|w| std::fs::read_to_string(w).ok())
        .any(|text| {
            text.lines().any(|l| {
                let run = make::targets(l);
                targets.iter().any(|t| run.contains(*t))
            })
        })
}

#[cfg(test)]
mod tests;
