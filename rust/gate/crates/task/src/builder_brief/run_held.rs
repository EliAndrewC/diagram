// ONE TASK, ONE BUILDER, THE RUN LIST'S TOO (477 T484): the lane's runner briefs the run list's next task as an ORDINARY brief (no
// `L7R_LANE_AGENT`, 477 T416), so its pool log line is marked no runner's and 468 T153's rule (`repair_of.rs`'s `one_builder`)
// never sees it; a later hand brief of the same task was handed the tree the runner's brief held. On 2026-12-13 the runner's
// builder of 477 T480 worked in b5 from 14:03Z and the session's hand brief at ~14:05Z printed `Tree (held for T480): b5`, so two
// builders wrote two fixes into one tree. A hand brief is refused while the lane's log holds a run-list dispatch of one of its
// tasks whose builder lives ([`l7r_shared::lane_wake::agent::lives`]: its pid under `/proc`, its marker in its environment) and
// whose end no [`ENDED`] move logs; the dispatch's marker, pid, output file and tree named. A builder gone or ended holds nothing,
// so the runner's own brief again (a restart, before its next dispatch line) passes. No escape: that builder's report, or its end
// with none, wakes the session (the lane's `dispatch/run.rs`), and briefing beside it is the defect itself.
//
// THE WINDOW BEFORE THE DISPATCH LINE, AND THE LAUNCH RECORD (477 T611): the runner writes its dispatch line only once its builder
// is started, so on 2026-12-16 the session's hand brief of 485 T126 at 08:44:28Z, two seconds after the runner's own brief took b2
// (08:44:26Z) and before its builder (pid 465037) started (~08:44:47Z), read no dispatch line and printed a block for b2; the
// hand-dispatched builder found the other's edits appearing mid-run. The runner now holds a BRIEFING LOCK of each task it briefs
// ([`briefing`]: `flock` on `l7r-lane/agents/briefing/<feature>-<task>.lock`, its pid written in it) from before its brief to
// after its dispatch line, and a hand brief of a task whose lock another holds is refused ([`briefing_refusal`]) - the runner's
// own brief, a process under the holder (read from `/proc`'s parent links), passes. A lock is let go by its holder's end, so a
// killed runner holds nothing. And a hand brief of a task whose held pool tree the runner's launch record names with a builder
// still alive (`l7r_shared::lane_wake::launched`, 477 T556's record) is refused whatever the log says. No escape, as above.

use std::fs::File;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use l7r_shared::builder_pool;
use l7r_shared::lane_wake::launched;
use l7r_shared::tool::{flock, flock_within};
use serde_json::Value;

// The move the lane's runner logs for each run-list builder it started (the lane's `dispatch::run::DISPATCHED`, which names it).
pub const DISPATCHED: &str = "run-dispatch";
// The move the lane's runner logs once a run-list builder ended, keyed by its output file (`dispatch::run::ENDED`).
pub const ENDED: &str = "run-ended";

// The refusal of a hand brief of `tasks` of feature `key`, under the git common directory `common` and the `/proc` read `proc`,
// where a run-list builder still working one of them is logged; none where none is.
pub(super) fn refusal(common: &Path, proc: &Path, key: &str, tasks: &[String]) -> Option<String> {
    let lines = l7r_shared::lane_log::lines_of(
        &l7r_shared::lane_wake::dir(common).join(l7r_shared::lane_wake::FILE),
    );
    let moved = |l: &Value, m: &str| l["event"] == "move" && l["move"] == m;
    let ended = |d: &Value| {
        lines
            .iter()
            .any(|e| moved(e, ENDED) && e["agent_log"] == d["agent_log"])
    };
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let d = lines.iter().rev().find(|d| {
        moved(d, DISPATCHED)
            && names(&text(&d["task"]), key, tasks)
            && !ended(d)
            && l7r_shared::lane_wake::agent::lives(
                proc,
                d["pid"].as_u64().unwrap_or(0),
                &text(&d["marker"]),
            )
    })?;
    Some(format!("builder-brief: refused - {} is the lane's runner's: its run-list builder {} (pid {}, output {}) works it in {} since {}, so a hand brief would start a second builder in its tree (477 T480, 2026-12-13). Its report, or its end with none, wakes the session\n", text(&d["task"]), text(&d["marker"]), d["pid"], text(&d["agent_log"]), text(&d["builder"]), text(&d["utc"])))
}

// The directory of the briefing locks, in the lane's agents' directory.
pub const BRIEFING: &str = "briefing";
// GUESS knob: the seconds the runner waits for a briefing lock a hand brief's look holds (it holds it for one `flock -n`).
// PROCESS: GUESS
pub const BRIEFING_WAIT_S: f64 = 5.0;

// The briefing lock of task `task` of feature `key` under the git common directory `common`.
#[must_use]
pub fn briefing_path(common: &Path, key: &str, task: &str) -> PathBuf {
    launched::path(common)
        .with_file_name(BRIEFING)
        .join(format!("{key}-{task}.lock"))
}

// The briefing locks a runner holds (the module's doc), let go when dropped.
#[derive(Debug)]
pub struct Briefing(Vec<File>);

impl Drop for Briefing {
    fn drop(&mut self) {
        // let go by `flock -u`, not the close: a child another thread forks holds a copy of the descriptor (461 T14)
        for f in &self.0 {
            let _ = flock(f, "-u");
        }
    }
}

// THE RUNNER'S BRIEFING LOCK (the module's doc) of each task its name `name` names (`477 T01,T02`, `477 T455 (repair r492)`)
// under `common`, the process `pid` (the runner's own) written in each; a lock it could not take or write is left untaken, so the
// runner briefs as before.
#[must_use]
pub fn briefing(common: &Path, name: &str, pid: u32) -> Briefing {
    let mut words = name.split_whitespace();
    let (Some(key), Some(ids)) = (words.next(), words.next()) else {
        return Briefing(Vec::new());
    };
    let held = ids
        .split(',')
        .filter_map(|t| {
            flock_within(&briefing_path(common, key, t), BRIEFING_WAIT_S)
                .ok()
                .flatten()
        })
        .map(|mut f| {
            let _ = f
                .set_len(0)
                .and_then(|()| f.write_all(pid.to_string().as_bytes()));
            f
        })
        .collect();
    Briefing(held)
}

// The process `pid`'s parent, read from `proc`'s `<pid>/stat` (the field after its state); none where it is not read.
fn parent(proc: &Path, pid: u64) -> Option<u64> {
    let stat = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).ok()?;
    let after = &stat[stat.rfind(')')? + 1..];
    after.split_whitespace().nth(1)?.parse().ok()
}

// Whether `holder` is a parent, or a parent's parent, of the process `me`, read under `proc` (at most 64 steps up).
fn under(proc: &Path, me: u64, holder: u64) -> bool {
    std::iter::successors(parent(proc, me), |&p| {
        (p > 1).then(|| parent(proc, p)).flatten()
    })
    .take(64)
    .any(|p| p == holder)
}

// The refusal of a hand brief of `tasks` of feature `key` by the process `me`, where another process than one above it holds a
// task's briefing lock under `common` (`proc` read for the parents); none where none does.
pub(super) fn briefing_refusal(
    common: &Path,
    proc: &Path,
    me: u64,
    key: &str,
    tasks: &[String],
) -> Option<String> {
    tasks.iter().find_map(|t| {
        let path = briefing_path(common, key, t);
        let f = File::open(&path).ok()?;
        if flock(&f, "-n") {
            let _ = flock(&f, "-u");
            return None;
        }
        let pid: u64 = std::fs::read_to_string(&path).ok()?.trim().parse().unwrap_or(0);
        (!under(proc, me, pid)).then(|| format!("builder-brief: refused - {key} {t} is being briefed by the lane's runner (pid {pid}) now: its run-list builder starts in the tree that brief takes, so a hand brief would start a second builder there (485 T126, 2026-12-16). Its report, or its end with none, wakes the session\n"))
    })
}

// The refusal of a hand brief of `tasks` of feature `key` whose tree the pool under `common` holds and the runner's launch record
// names with a builder alive under `proc`; none where none does.
pub(super) fn launched_refusal(
    common: &Path,
    proc: &Path,
    key: &str,
    tasks: &[String],
) -> Option<String> {
    let pool = builder_pool::read(common);
    let held = pool
        .iter()
        .find(|t| !t.free() && t.feature == key && tasks.iter().any(|x| t.tasks.contains(x)))?;
    let l = launched::working(&launched::path(common), proc, &held.tree)?;
    Some(format!("builder-brief: refused - {} is held for {key} {} and the lane's runner's builder {} (pid {}, launched {}, output {}) works in it, so a hand brief would start a second builder there (485 T126, 2026-12-16). Its report, or its end with none, wakes the session\n", held.tree.display(), held.tasks.join(","), l.marker, l.pid, l.utc, l.agent_log))
}

// Whether the runner's name `name` of a piece of work (`477 T416`, `477 T01,T02`, `477 T455 (repair r492)`) names one of `tasks`
// of feature `key`.
fn names(name: &str, key: &str, tasks: &[String]) -> bool {
    let mut words = name.split_whitespace();
    let (Some(feature), Some(ids)) = (words.next(), words.next()) else {
        return false;
    };
    feature == key && ids.split(',').any(|t| tasks.iter().any(|x| x == t))
}

#[cfg(test)]
mod tests {
    use super::names;

    #[test]
    fn a_runner_s_name_names_its_feature_s_tasks_alone() {
        let ts = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert!(names("477 T480", "477", &ts(&["T480"])));
        assert!(names("477 T01,T02", "477", &ts(&["T02", "T09"])));
        assert!(names("477 T455 (repair r492)", "477", &ts(&["T455"])));
        assert!(!names("477 T480", "468", &ts(&["T480"])));
        assert!(!names("477 T480", "477", &ts(&["T48"])));
        assert!(!names("477", "477", &ts(&["T480"])));
    }

    // 477 T611: the runner's briefing locks - one a task its name names, its pid written, let go when dropped; a name with no tasks,
    // or a lock that cannot be made, holds none.
    #[test]
    fn the_runner_s_briefing_holds_each_task_s_lock_until_dropped() {
        use super::{briefing, briefing_path};
        let t = l7r_shared::tempdir::TempDir::new("run-held-briefing");
        let common = t.path().join(".git");
        assert!(briefing(&common, "477", 7).0.is_empty());
        let held = briefing(&common, "477 T01,T02 (repair r9)", 7);
        assert_eq!(held.0.len(), 2);
        let path = briefing_path(&common, "477", "T02");
        assert!(
            path.ends_with("l7r-lane/agents/briefing/477-T02.lock"),
            "{}",
            path.display()
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "7");
        let taken = |p: &std::path::Path| {
            let f = std::fs::File::open(p).unwrap();
            let free = l7r_shared::tool::flock(&f, "-n");
            let _ = free && l7r_shared::tool::flock(&f, "-u");
            !free
        };
        assert!(taken(&path));
        drop(held);
        assert!(!taken(&path));
        // its directory a file: no lock made, none held
        let blocked = t.path().join("blocked");
        std::fs::write(&blocked, "").unwrap();
        assert!(briefing(&blocked, "477 T01", 7).0.is_empty());
    }
}
