//! The page sessions running, each booked as a builder's family is (471 T08; T293's task line asks a page session "its task,
//! context and minutes by category as a builder's"): the runner's log names each session it started (`started <sid> <brief>`), and
//! those sessions' own event-log lines - each session's, its agents' and their Bash runs, every line carrying its `sid` - are booked
//! by [`super::super::book::book`] through [`Read::booked`], a call open now closed at the moment as a builder's is. Before, a page
//! session was one line from the runner's log alone: no pool tree and no `SubagentStart` ties a detached session to a block.

use std::collections::HashSet;
use std::path::Path;

use l7r_shared::context::context;

use super::super::super::events::{is, names, or_s, Event, Raised};
use super::scene::{self, Scene};
use super::{render, PageNow, Read};

/// A runner's log as read: its line, and the sessions it started (the session open now last, where one is).
pub struct Runner {
    /// The line the report has always given it.
    line: String,
    /// Every session its log started, in order.
    sids: Vec<String>,
    /// The session started and not ended, where one is.
    open: Option<String>,
}

impl Runner {
    /// Whether session `sid` is one this runner started.
    pub fn has(&self, sid: &str) -> bool {
        self.sids.iter().any(|s| s == sid)
    }
}

/// The page sessions running: each run log of the clone (`<git dir>/page-sessions/run-*.log`) written since the read-back that has
/// not said `ALL DONE`, with the brief it is in. A log untouched since the read-back is taken as a dead runner's: a runner killed
/// leaves its log without the line for good (73 of the directory's 299 entries held it on 2026-11-26, `grep -l`).
pub fn runners(common: &Path, (lo, now): (f64, f64)) -> Vec<Runner> {
    let dir = common.join("page-sessions");
    let mut out = Vec::new();
    for n in names(&dir)
        .into_iter()
        .filter(|n| n.starts_with("run-") && Path::new(n).extension().is_some_and(|e| e == "log"))
    {
        let path = dir.join(&n);
        let written = std::fs::metadata(&path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0.0, |d| d.as_secs_f64());
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        if written < lo || text.lines().any(|l| l == "ALL DONE") {
            continue;
        }
        let word = |l: &str, i: usize| l.split(' ').nth(i).map(str::to_owned);
        let ended: HashSet<String> = text
            .lines()
            .filter(|l| l.starts_with("ended "))
            .filter_map(|l| word(l, 1))
            .collect();
        let started: Vec<&str> = text.lines().filter(|l| l.starts_with("started ")).collect();
        let brief = started
            .last()
            .and_then(|l| word(l, 2))
            .unwrap_or_else(|| "no brief started".to_owned());
        let sids: Vec<String> = started.iter().filter_map(|l| word(l, 1)).collect();
        out.push(Runner {
            line: format!(
                "page session {}: in {brief}, {} min since its log's last line ({}); {} of its briefs ended",
                n.trim_end_matches(".log"),
                render::m(now - written),
                render::hms(written),
                ended.len()
            ),
            open: sids.iter().rfind(|s| !ended.contains(*s)).cloned(),
            sids,
        });
    }
    out
}

/// Runner `r` booked: its sessions' lines and open calls, the `Phase` lines they wrote, the task their lines name and the open
/// session's context from its transcript (`<projects>/*/<sid>.jsonl`).
///
/// # Errors
///
/// A line's time the booking cannot read.
pub fn book(read: &Read, scene: &Scene, r: Runner, projects: &Path) -> Result<PageNow, Raised> {
    let now = read.span.1;
    let mine = |e: &Event| r.has(&or_s(e, "sid"));
    let mut lines: Vec<Event> = read.stream.iter().filter(|e| mine(e)).cloned().collect();
    lines.extend(
        scene
            .open
            .iter()
            .filter(|e| mine(e))
            .map(|e| scene::closed(e, now)),
    );
    let phases: Vec<Event> = read
        .aside
        .iter()
        .filter(|e| !is(e, "ev", "Phase") || mine(e))
        .cloned()
        .collect();
    let rows = if lines.is_empty() {
        Vec::new()
    } else {
        read.booked(&lines, &phases)?.1
    };
    let task = lines
        .iter()
        .find(|e| !or_s(e, "task").is_empty())
        .map_or_else(
            || "no task".to_owned(),
            |e| format!("{} {}", scene::number(&or_s(e, "feature")), or_s(e, "task")),
        );
    let ctx = r.open.as_ref().and_then(|sid| {
        names(projects)
            .into_iter()
            .find_map(|p| context(&projects.join(p).join(format!("{sid}.jsonl"))))
            .map(|n| (n, "its transcript's last call"))
    });
    Ok(PageNow {
        line: r.line,
        task,
        open: r.open,
        ctx,
        rows,
    })
}
