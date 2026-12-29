// A quiet job's record (`make quiet-job`, `rust/gate/crates/lane/src/quiet_job.rs`): a script the session runs apart from itself, so
// that its end wakes nobody where it went well. While the job runs its record stands in `karo-lane/jobs` of the git common directory,
// one file a job, removed once the lane's log holds its end. The Stop rule on work said to be under way reads it here, and the
// watchdog finds a job that died without a word ([`fallen`]).

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::lane_wake::INFO;
use karo_base::state::field;
use karo_text::names::lane_dir;

// The argument that marks the process of a job, beside its id.
pub const FLAG: &str = "--quiet-job";

// The makes whose good end asks nothing of the session: the filings, the hand-in and the landings. A command of the session's that makes
// one, and nothing whose result it may need, is run as a quiet job by `foreground_hooks`.
// PROCESS: `COORDINATOR_KEPT_AWAKE.quiet_job`
pub const FILINGS: [&str; 9] = [
    "file-staged",
    "task-add",
    "task-withdraw",
    "task-tag",
    "tick",
    "prioritize",
    "builder-done",
    "land",
    "land-tooling",
];

// The makes that write a record and whose good end is as empty: beside a filing they leave its command a filing.
// PROCESS: `COORDINATOR_KEPT_AWAKE.quiet_job`
pub const RECORDS: [&str; 4] = ["owed-done", "gm-reviewed", "pool-hold", "designate"];

// How the name of a script opens that holds a filing the session sent as a command of its own: one in which no filing went well has failed.
pub const FILING: &str = "filing-";

// The jobs' directory: each job's record, `<id>.json`, and its output, `<id>.log`.
#[must_use]
pub fn dir(common: &Path) -> PathBuf {
    lane_dir(common).join("jobs")
}

// The output of the job `id`.
#[must_use]
pub fn output(common: &Path, id: &str) -> PathBuf {
    dir(common).join(format!("{id}.log"))
}

fn record(common: &Path, id: &str) -> PathBuf {
    dir(common).join(format!("{id}.json"))
}

// Writes the record of the job `id`, `what` it does, run by the process `pid`.
//
// # Errors
// The directory or the file cannot be written.
pub fn write(common: &Path, id: &str, what: &str, pid: u32) -> Result<(), String> {
    let text = json!({"id": id, "what": what, "pid": pid}).to_string();
    std::fs::create_dir_all(dir(common))
        .and_then(|()| std::fs::write(record(common, id), text))
        .map_err(|e| format!("the job's record could not be written: {e}"))
}

// How a job ended: with its exit code, none where it was killed; or well, by a script that went on past these makes of its own that
// failed ([`FILINGS`] and [`RECORDS`]), a line each; or well, by a filing ([`FILING`]) that made none, or one that did more than file, a
// line for each thing.
pub enum End<'a> {
    Code(Option<i32>),
    Unfiled(&'a str),
    Idle,
    Beside(&'a str),
}

// Says the end of the job `id` at `now` in the lane's log and removes its record. A job that went well owes nothing, so it wakes no one
// and is summed up ahead of the next line that asks; any other wakes.
// PROCESS: `COORDINATOR_KEPT_AWAKE.woken_only_to_act`
//
// # Errors
// The line cannot be written; the record then stays, so that the watchdog says the end.
pub fn ended(common: &Path, id: &str, what: &str, how: &End, now: &str) -> Result<(), String> {
    let end = match how {
        End::Code(Some(0)) => "done, nothing owed".to_owned(),
        End::Code(Some(c)) => format!("FAILED (exit {c})"),
        End::Code(None) => "ENDED WITH NO RESULT, killed perhaps".to_owned(),
        End::Idle => "FAILED (it stopped before any filing, though it exited 0)".to_owned(),
        End::Beside(what) => {
            let what: Vec<&str> = what.lines().collect();
            format!(
                "done, with more than filings in it ({}), so read what came of it",
                what.join(", ")
            )
        }
        End::Unfiled(makes) => {
            let makes: Vec<String> = makes.lines().map(|m| format!("`make {m}`")).collect();
            format!("FAILED ({}, though its script exited 0)", makes.join(", "))
        }
    };
    let at = output(common, id);
    let line = format!(
        "lane: quiet job {end}: {what} (its output {})",
        at.display()
    );
    let mut fields = json!({"line": line});
    if matches!(how, End::Code(Some(0))) {
        fields[INFO] = json!(true);
    }
    crate::lane_log::write::append(common, now, "owed", &fields)?;
    let _ = std::fs::remove_file(record(common, id));
    Ok(())
}

// The records that stand, each with whether its process lives by `proc` (`/proc`): one whose command line holds [`FLAG`] and the id,
// so that a process id given again to another reads as ended.
fn standing(common: &Path, proc: &Path) -> Vec<(Value, bool)> {
    let files = std::fs::read_dir(dir(common)).into_iter().flatten();
    files
        .filter_map(Result::ok)
        .filter(|f| f.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|f| {
            serde_json::from_str::<Value>(&std::fs::read_to_string(f.path()).ok()?).ok()
        })
        .map(|r| {
            let line = std::fs::read(proc.join(r["pid"].to_string()).join("cmdline"));
            let line = line.unwrap_or_default();
            let has = |w: &str| line.split(|b| *b == 0).any(|a| a == w.as_bytes());
            let lives = has(FLAG) && has(field(&r, "id"));
            (r, lives)
        })
        .collect()
}

// Whether any quiet job runs under `common`.
#[must_use]
pub fn running(common: &Path, proc: &Path) -> bool {
    standing(common, proc).iter().any(|(_, lives)| *lives)
}

// How long a job, or an agent of the session's, may keep the reminders it works on unsaid: a longer one hangs perhaps, so they are said.
// PROCESS: GUESS
pub const KEEPS: std::time::Duration = std::time::Duration::from_secs(3 * 3600);

// The scripts of the jobs that run under `common` and began within [`KEEPS`], each its text: the word after the id on the job's command
// line names the file.
#[must_use]
pub fn scripts(common: &Path, proc: &Path) -> Vec<String> {
    let script = |r: &Value| {
        let id = field(r, "id");
        let began = std::fs::metadata(record(common, id))
            .and_then(|m| m.modified())
            .ok()?;
        if began.elapsed().is_ok_and(|t| t > KEEPS) {
            return None;
        }
        let line = std::fs::read(proc.join(r["pid"].to_string()).join("cmdline")).ok()?;
        let line = String::from_utf8_lossy(&line).into_owned();
        let at = line.split('\0').skip_while(|a| *a != id).nth(1)?;
        std::fs::read_to_string(at).ok()
    };
    let live = standing(common, proc)
        .into_iter()
        .filter(|(_, lives)| *lives);
    live.filter_map(|(r, _)| script(&r)).collect()
}

// Says at `now` the end of each job whose process is gone with its end unsaid, which nothing else would tell.
//
// # Errors
// A line of the lane's log cannot be written.
pub fn fallen(common: &Path, proc: &Path, now: &str) -> Result<(), String> {
    // a job removes its record before its process ends, so one read just before that and gone now has said its end itself
    let unsaid = |r: &Value| record(common, field(r, "id")).exists();
    for (r, _) in standing(common, proc)
        .iter()
        .filter(|(r, lives)| !lives && unsaid(r))
    {
        ended(
            common,
            field(r, "id"),
            field(r, "what"),
            &End::Code(None),
            now,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
