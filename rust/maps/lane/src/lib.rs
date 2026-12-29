// What the map project runs beside the lane's builders: the research sessions, each in a pages tree of its own. The program
// `karo-maps-lane` answers the names that `.settings/project/lane.toml` lists, `lane <verb>`, told as JSON on its input the repository's
// common directory (`common`) and the process table (`proc`, `/proc`):
//
// - `sweep`: the ends of its sessions read and at most one started, at `now` and by `shell`, none started where that is null. It writes the
//   lane's log and prints the lines written, one JSON object a line.
// - `idle`: the places that stand empty with work waiting, for the watchdog: one JSON object a line, `name`, `line` and `evidence`.

pub mod idle;
pub mod places;

use std::io::Read;
use std::path::Path;

use karo_gate_core::Reply;
use karo_gate_task_base::reply;
use serde_json::Value;

// The program's name, its `[[bin]]`.
pub const NAME: &str = "karo-maps-lane";

// The command line `lane <verb>`; its usage for any other, by which the build that is kept is known to start.
#[must_use]
pub fn dispatch(args: &[String]) -> Option<Reply> {
    Some(answer(args, &mut std::io::stdin()))
}

// [`dispatch`] with `stdin` the process's.
fn answer(args: &[String], stdin: &mut dyn Read) -> Reply {
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let verb: fn(&Value) -> Option<Vec<Value>> = match words[..] {
        ["lane", "sweep"] => swept,
        ["lane", "idle"] => idling,
        _ => {
            return reply(
                String::new(),
                format!("usage: {NAME} lane sweep|idle, what it is asked as JSON on its input\n"),
                2,
            )
        }
    };
    let told = serde_json::from_reader(stdin).ok();
    match told.as_ref().and_then(verb) {
        Some(lines) => reply(lines.iter().map(|l| format!("{l}\n")).collect(), String::new(), 0),
        None => reply(
            String::new(),
            format!("{NAME}: its input is no JSON that names `common`, `proc` and, for a sweep, `now`\n"),
            1,
        ),
    }
}

// `sweep`.
fn swept(told: &Value) -> Option<Vec<Value>> {
    let word = |key: &str| told[key].as_str();
    let (common, proc) = (Path::new(word("common")?), Path::new(word("proc")?));
    let (shell, now) = (word("shell"), word("now")?);
    Some(places::start::sweep(common, shell, now, proc))
}

// `idle`.
fn idling(told: &Value) -> Option<Vec<Value>> {
    let word = |key: &str| told[key].as_str();
    let (common, proc) = (Path::new(word("common")?), Path::new(word("proc")?));
    let clone = karo_gate_lane_base::git::pool_tree(common);
    let found = places::look(common, proc);
    Some(found.iter().map(|l| idle::said(l, &clone)).collect())
}

#[cfg(test)]
mod tests;
// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
