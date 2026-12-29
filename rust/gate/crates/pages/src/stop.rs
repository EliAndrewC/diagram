// `karo-gate page-session --stop <tree> <reason>` (`make page-session STOP=<tree> REASON="<why>"`): the queue running in a pages tree ended
// before its work is.
//
// PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.stopped_by_command
// THE RUNNER ENDS ITSELF. The reason is left for it (`page_queue::ask_stop`) and its session is ended; the runner then writes
// `STOPPED <reason>`, starts no other session, files its tree and says `ALL DONE`. A runner killed from outside does none of these: its
// log stays open for every reader of it, and its tree unfiled (2026-12-23: the GM's status line read a research session dead for nine
// minutes).

use std::path::Path;
use std::time::Duration;

use karo_gate_core::Reply;
use karo_maps_shared::page_queue;
use karo_text::builder_pool::pages_role;
use karo_text::layout::Layout;

use crate::reply;
use crate::runner::watch::{session_pids, terminate};
use crate::trees::{made, World};

// What a stop does to the machine: stand-ins in a test, which signals nothing and waits for nothing.
pub struct Act<'a> {
    pub end: &'a dyn Fn(i32),
    pub nap: &'a dyn Fn(Duration),
}

impl Act<'_> {
    #[must_use]
    pub fn standing() -> Self {
        Self {
            end: &terminate,
            nap: &std::thread::sleep,
        }
    }
}

// The seconds the runner is given to write its line; a session ends within a few of its signal.
// PROCESS: GUESS - under the two minutes a foreground call has
const LOOKS: u32 = 60;

// The running queue's own session ended until its log says `STOPPED` or `ALL DONE`, or its runner is gone: the log's words then, none
// where neither came.
fn ended(tree: &Path, q: &page_queue::Running, w: &World, act: &Act) -> Option<String> {
    for _ in 0..LOOKS {
        let gone = page_queue::running(tree, w.proc).as_ref() != Some(q);
        let log = std::fs::read(&q.run_log).unwrap_or_default();
        let log = String::from_utf8_lossy(&log).into_owned();
        let over = |l: &str| l.starts_with("STOPPED ") || l.starts_with("ALL DONE");
        if gone || log.lines().any(over) {
            return Some(log);
        }
        let last = log.lines().rev().find_map(|l| l.strip_prefix("started "));
        let sid = last.and_then(|l| l.split(' ').next()).unwrap_or_default();
        for pid in session_pids(sid, w.proc) {
            (act.end)(pid);
        }
        (act.nap)(Duration::from_secs(1));
    }
    None
}

// The queue in the tree `name` stopped for `why`: what to say of it, or why it was not.
fn stop(w: &World, name: &str, why: &str, act: &Act) -> Result<String, String> {
    if why.is_empty() {
        return Err("REASON=\"<why>\" is required: the run log keeps it".to_owned());
    }
    let trees = Layout::of(w.cwd).map(|l| made(&l)).unwrap_or_default();
    let tree = trees
        .iter()
        .find(|t| pages_role(t).as_deref() == Some(name));
    let tree = tree.ok_or_else(|| format!("{name} is no pages tree (pages, pages2 and so on)"))?;
    let Some(q) = page_queue::running(tree, w.proc) else {
        let more = if page_queue::occupied(tree, w.proc) {
            "; a session started by hand stands in it - end that one where it runs"
        } else {
            ""
        };
        return Err(format!("no queue runs in {name}{more}"));
    };
    let line = format!("by make page-session STOP={name}: {why}");
    page_queue::ask_stop(tree, &q.run_log, &line)?;
    let log = &q.run_log;
    let Some(said) = ended(tree, &q, w, act) else {
        return Err(format!("the queue in {name} (pid {}) was asked to stop and has not said so in {LOOKS} s - run this again, or read {log}", q.pid));
    };
    // its last session may have ended by itself first, and a runner killed meanwhile wrote nothing
    let how = if said.lines().any(|l| l.starts_with("STOPPED ")) {
        "is stopped; it files its tree next, and ALL DONE ends"
    } else {
        "ended before the stop reached it; read"
    };
    Ok(format!("page-session: the queue in {name} {how} {log}\npage-session: the lane's runner fills a free place while work waits - to keep it empty, lower make tiers SET=research-trees=<n>\n"))
}

// `karo-gate page-session --stop <tree> <reason>`; exit 2 where no queue was stopped.
#[must_use]
pub fn cli(w: &World, args: &[String], act: &Act) -> Reply {
    let arg = |i: usize| args.get(i).map_or("", |a| a.trim());
    // one line of the log, whatever the reason's own lines
    let why = arg(1).split_whitespace().collect::<Vec<_>>().join(" ");
    match stop(w, arg(0), &why, act) {
        Ok(said) => reply(said, String::new(), 0),
        Err(e) => reply(
            String::new(),
            format!("page-session: NOT STOPPED - {e}\n"),
            2,
        ),
    }
}
