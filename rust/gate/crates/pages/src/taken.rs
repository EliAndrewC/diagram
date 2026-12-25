// PROCESS: `POOL_TREES_KEPT_BUSY.research_claimed`
// THE RESEARCH TASKS TAKEN: a line each in [`TAKEN`], `<feature> <task> <pages tree> <UTC time>`, which the lane's runner reads before it
// gives a free research place a task (`lane_dispatch`'s `research`). `l7r-gate page-session --take --tasks <what>` writes a session's here
// as it is given its tree, whoever starts it. Before that only the runner's own starts were written, and on 2026-12-24 it gave 521 T03 and
// T04 to pages2 and pages3 while pages8, started by hand, had both under way.
//
// - Every start says what it works on: its tasks (`521 T03 T04, 518 T09`), or `none: <reason>`. A resumed session alone may leave it out,
//   and stands by what its tree has claimed.
// - A task claimed for another tree that is LIVE, one at work or holding work `staging` lacks, is refused. A claim on an idle, filed tree
//   counts for nothing, so a session that ended with its task open frees it.
// - A tree given further work has its old claims dropped, unless it still holds unfiled work: that work is theirs.

use std::path::{Path, PathBuf};

use l7r_base::layout::Layout;
use l7r_base::names::{is_key, lane_dir, STANDALONE};
use l7r_base::py_text::{is_standalone, is_task};

// The record, in the lane's directory.
pub const TAKEN: &str = "research-taken.txt";
// Its lock, which the general brief has a session take too.
const LOCK: &str = "research-taken.lock";
// The seconds the lock is waited for: it is held for one start's reading and writing.
// PROCESS: GUESS
const LOCK_S: f64 = 10.0;

// The form a start gives, for the refusals.
const FORM: &str =
    "TASKS=\"<feature> T<n> [T<n> ...], ...\", or TASKS=\"none: <reason, two words or more>\"";

// What a start says it works on.
#[derive(Debug, PartialEq, Eq)]
pub enum Work {
    // These tasks, each `521 T03`; empty for a start on none.
    Tasks(Vec<String>),
    // What its tree has claimed: a resumed session.
    Resumed,
}

// The task and the tree of a line of the record; none for a line that is no claim.
#[must_use]
pub fn claimed(line: &str) -> Option<(String, &str)> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let [feature, task, tree, ..] = words[..] else {
        return None;
    };
    Some((format!("{feature} {task}"), tree))
}

// The record of the clone of `common`; empty where there is none.
#[must_use]
pub fn read(common: &Path) -> String {
    std::fs::read_to_string(lane_dir(common).join(TAKEN)).unwrap_or_default()
}

// What `tasks`, the start's TASKS, and its `briefs` say it works on, or the refusal.
pub fn work(tasks: &str, briefs: &[String]) -> Result<Work, String> {
    let tasks = tasks.trim();
    if tasks.is_empty() {
        return match briefs {
            [_, ..] if briefs.iter().all(|b| b.starts_with("resume:")) => Ok(Work::Resumed),
            _ => Err(format!(
                "say which tasks it works on, so that no other session is given them: {FORM}"
            )),
        };
    }
    if let Some(why) = tasks.strip_prefix("none") {
        let why = why.trim_start_matches([':', ',', ' ']);
        return if l7r_base::escape::enough(why) {
            Ok(Work::Tasks(Vec::new()))
        } else {
            Err(format!(
                "TASKS=none needs its reason, two words and eight characters or more: {FORM}"
            ))
        };
    }
    named(tasks)
        .map(Work::Tasks)
        .ok_or_else(|| format!("TASKS=\"{tasks}\" names no tasks as they are read: {FORM}"))
}

// The tasks of `text`: each `T<n>` of the feature named last before it, `521 T03`, `521:T03` or `F521.T03`, and a standalone `S118`.
fn named(text: &str) -> Option<Vec<String>> {
    let (mut feature, mut out) = ("", Vec::new());
    for word in text.split([' ', ',', ':', '.']).filter(|w| !w.is_empty()) {
        let key = word.strip_prefix('F').unwrap_or(word);
        if is_key(key) {
            feature = key;
        } else if is_standalone(word) {
            out.push(format!("{STANDALONE} {word}"));
        } else if is_task(word) && !feature.is_empty() {
            out.push(format!("{feature} {word}"));
        } else {
            return None;
        }
    }
    (!out.is_empty()).then_some(out)
}

// The tree `take` gives, `work` claimed for it at `now`; or the refusal, nothing claimed: `take`'s own, or that another tree of `live`
// has one of the tasks. The record is locked from before the choice to after the writing.
pub fn claim(
    layout: &Layout,
    work: &Work,
    now: &str,
    live: &dyn Fn() -> Vec<PathBuf>,
    take: &dyn Fn() -> Result<(PathBuf, String), String>,
) -> Result<(PathBuf, String), String> {
    let lane = lane_dir(layout.common());
    let said = |e: std::io::Error| format!("{}: {e}", lane.join(TAKEN).display());
    std::fs::create_dir_all(&lane).map_err(said)?;
    // a lock not had in time is passed: starts are held apart by page-session.sh's own, so only a session's own line could be lost
    let _turn = l7r_base::tool::flock_within(&lane.join(LOCK), LOCK_S);
    let (tree, note) = take()?;
    let name = |t: &Path| {
        t.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    };
    let own = name(&tree);
    let text = read(layout.common());
    let claims = || text.lines().filter_map(claimed);
    let tasks = match work {
        Work::Tasks(tasks) => tasks.clone(),
        Work::Resumed => claims()
            .filter(|(_, t)| *t == own)
            .map(|(k, _)| k)
            .collect(),
    };
    let others: Vec<String> = live()
        .iter()
        .map(|t| name(t))
        .filter(|t| *t != own)
        .collect();
    let held: Vec<String> = claims()
        .filter(|(task, tree)| tasks.contains(task) && others.iter().any(|t| t == tree))
        .map(|(task, tree)| format!("{task} ({tree})"))
        .collect();
    if !held.is_empty() {
        return Err(format!("taken by another session, at work or its work not on staging yet: {} - leave these out of TASKS and of the brief, or start this once that tree's queue has ended and is filed", held.join(", ")));
    }
    if let Work::Tasks(tasks) = work {
        let keeps = !crate::trees::filed(&tree);
        let again =
            |l: &str| claimed(l).is_some_and(|(k, t)| t == own && (!keeps || tasks.contains(&k)));
        let mut kept: String = text
            .lines()
            .filter(|l| !again(l))
            .flat_map(|l| [l, "\n"])
            .collect();
        for task in tasks {
            kept += &format!("{task} {own} {now}\n");
        }
        std::fs::write(lane.join(TAKEN), kept).map_err(said)?;
    }
    Ok((tree, note))
}

#[cfg(test)]
mod tests;
