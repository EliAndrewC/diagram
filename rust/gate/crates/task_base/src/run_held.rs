// ONE TASK, ONE BUILDER, THE RUN LIST'S TOO (477 T484): the lane's runner briefs the run list's next task as an ORDINARY brief (no
// `L7R_LANE_AGENT`, 477 T416), so its pool log line is marked no runner's and 468 T153's rule (`repair_of.rs`'s `one_builder`)
// never sees it; a later hand brief of the same task was handed the tree the runner's brief held. On 2026-12-13 the runner's
// builder of 477 T480 worked in b5 from 14:03Z and the session's hand brief at ~14:05Z printed `Tree (held for T480): b5`, so two
// builders wrote two fixes into one tree. A hand brief is refused while the lane's log holds a run-list dispatch of one of its
// tasks whose builder lives ([`l7r_lane::lane_wake::agent::lives`]: its pid under `/proc`, its marker in its environment) and
// whose end no [`ENDED`] move logs; the dispatch's marker, pid, output file and tree named. A builder gone or ended holds nothing,
// so the runner's own brief again (a restart, before its next dispatch line) passes. No escape: that builder's report, or its end
// with none, wakes the session (the lane's `dispatch/run.rs`), and briefing beside it is the defect itself.
//
// THE WINDOW BEFORE THE DISPATCH LINE, AND THE LAUNCH RECORD (477 T611): the runner writes its dispatch line only once its builder
// is started, so on 2026-12-16 the session's hand brief of 485 T126 at 08:44:28Z, two seconds after the runner's own brief took b2
// (08:44:26Z) and before its builder (pid 465037) started (~08:44:47Z), read no dispatch line and printed a block for b2; the
// hand-dispatched builder found the other's edits appearing mid-run. The runner now holds a BRIEFING LOCK of each task it briefs
// ([`briefing`]: `flock` on `l7r-lane/agents/briefing/<feature>-<task>.lock`, its pid written in it) from before its brief to
// after its dispatch line, and a hand brief of a task whose lock another holds is refused ([`locked`]) - the runner's
// own brief, a process under the holder (read from `/proc`'s parent links), passes. A lock is let go by its holder's end, so a
// killed runner holds nothing. And a hand brief of a task whose held pool tree the runner's launch record names with a builder
// still alive (`l7r_lane::lane_wake::launched`, 477 T556's record) is refused whatever the log says. No escape, as above.
//
// ONE LOCK FOR A TASK'S TREE (494 T49, [`turn`]): the same lock is taken by each command that changes what a brief of the task reads
// - a release of its tree (`builder_tree::release`), a hold of it (`make pool-hold`) and the stop of its builder (`make run-stop`) -
// and the runner's resume, under it, asks again whether the tree is its task's and the task unheld. WHY: 496 T21, held at 01:43:01Z
// on 2026-12-19, was briefed again at 01:47:13Z and its tree freed by hand twelve seconds later, a builder at work in it. Each writes
// its command beside its pid ([`stamped`]), and a refusal names that command (494 T78): a hand brief refused during a release said the
// runner was briefing the task and that a builder of it would start.
//
// A HAND BRIEF TAKES THAT LOCK TOO, AND ITS TREE IS ITS BUILDER'S (497 T72, [`enter`]): the session's brief of 495 T55 took light1 at
// 09:00:02Z on 2026-12-20, and the runner's own of it, picked before that, was given the same tree at 09:00:30Z, a tree its task holds
// being handed to any brief of it. A hand brief now holds its tasks' locks to its end, so the runner's waits for it and reads what it
// left; its line of the pool's log is marked ([`HAND`]); and the runner's brief of a task whose held tree was last briefed by hand is
// refused ([`handed`]) until a report or a handoff of the task written since says that builder ended. DECISIONS: a line with no mark
// (every one before T72) is no hand brief, so a resume of the runner's own builder passes; no escape, as the runner asks none.

use std::fs::File;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::builder_pool;
use l7r_base::tool::{flock, flock_within};
use l7r_lane::lane_wake::launched;
use serde_json::Value;

// The move the lane's runner logs for each run-list builder it started (the lane's `dispatch::run::DISPATCHED`, which names it).
pub const DISPATCHED: &str = "run-dispatch";
// The move the lane's runner logs once a run-list builder ended, keyed by its output file (`dispatch::run::ENDED`).
pub const ENDED: &str = "run-ended";

// The run-list dispatches of `tasks` of feature `key` in the lane's log under `common` whose end no [`ENDED`] move logs, oldest first.
#[must_use]
pub fn unended(common: &Path, key: &str, tasks: &[String]) -> Vec<Value> {
    let lines = l7r_lane::lane_log::lines_of(
        &l7r_base::names::lane_dir(common).join(l7r_base::names::LANE_LOG),
    );
    let moved = |l: &Value, m: &str| l["event"] == "move" && l["move"] == m;
    let ended = |d: &Value| {
        lines
            .iter()
            .any(|e| moved(e, ENDED) && e["agent_log"] == d["agent_log"])
    };
    lines
        .iter()
        .filter(|d| moved(d, DISPATCHED) && !ended(d))
        .filter(|d| names(d["task"].as_str().unwrap_or_default(), key, tasks))
        .cloned()
        .collect()
}

// The refusal of a hand brief of `tasks` of feature `key`, under the git common directory `common` and the `/proc` read `proc`,
// where a run-list builder still working one of them is logged; none where none is.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree
fn refusal(common: &Path, proc: &Path, key: &str, tasks: &[String]) -> Option<String> {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let d = unended(common, key, tasks).into_iter().rfind(|d| {
        let pid = d["pid"].as_u64().unwrap_or(0);
        l7r_lane::lane_wake::agent::lives(proc, pid, &text(&d["marker"]))
    })?;
    Some(format!("builder-brief: refused - {} is the lane's runner's: its run-list builder {} (pid {}, output {}) works it in {} since {}, so a hand brief would start a second builder in its tree (477 T480, 2026-12-13). Its report, or its end with none, wakes the session\n", text(&d["task"]), text(&d["marker"]), d["pid"], text(&d["agent_log"]), text(&d["builder"]), text(&d["utc"])))
}

// The directory of the briefing locks, in the lane's agents' directory.
pub const BRIEFING: &str = l7r_lane::lane_wake::briefing::DIR;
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

// What the lane's runner writes in a lock it takes to brief the task, beside its pid ([`stamped`]).
pub const BRIEFS: &str = "the lane's runner's brief of it";
// ...and in one it takes to set a held task aside at its builder's end (494 T76).
pub const SETS_ASIDE: &str = "the lane's runner, setting it aside as held";
// What a release of the task's tree writes there, whichever command frees it (`make builder-tree-release`, a hand-in, a landing).
pub const FREES: &str = "a release of its tree";
// What `make pool-hold` writes there.
pub const HOLDS: &str = "make pool-hold";
// What `make run-stop` writes there.
pub const STOPS: &str = "make run-stop";
// What a hand brief writes there (497 T72).
pub const BRIEFED: &str = "make builder-brief";

// The field of a `brief` line of the pool's log marking a hand brief (497 T72): neither the lane's runner's nor its run list's.
pub const HAND: &str = "hand";

// The briefing locks a command holds (the module's doc), let go when dropped; whether one was another's past the wait.
#[derive(Debug)]
pub struct Briefing(Vec<File>, bool);

impl Briefing {
    // Whether another command still held one of the locks when the wait for it ended.
    #[must_use]
    pub fn missed(&self) -> bool {
        self.1
    }
}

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
    briefing_within(common, name, (pid, BRIEFS), BRIEFING_WAIT_S)
}

// [`briefing`], each lock waited for `wait` seconds and stamped `by` the process and the command that takes it.
#[must_use]
pub fn briefing_within(common: &Path, name: &str, by: (u32, &str), wait: f64) -> Briefing {
    let mut words = name.split_whitespace();
    let (Some(key), Some(ids)) = (words.next(), words.next()) else {
        return Briefing(Vec::new(), false);
    };
    let mut got = Briefing(Vec::new(), false);
    for t in ids.split(',') {
        match flock_within(&briefing_path(common, key, t), wait) {
            Ok(Some(f)) => got.0.push(stamped(f, by)),
            Ok(None) => got.1 = true,
            // a lock that cannot be asked holds no one
            Err(_) => {}
        }
    }
    got
}

// The lock file `f` just taken, its holder written in it: its pid, a space and its `command`.
fn stamped(mut f: File, (pid, command): (u32, &str)) -> File {
    let _ = f
        .set_len(0)
        .and_then(|()| f.write_all(format!("{pid} {command}").as_bytes()));
    f
}

// GUESS knob: the seconds a release, a hold or a stop waits for a brief of its task under way; brief to launch took 15 s and 12 s
// (r621, 2026-12-18), so a wait past this is a brief that hangs.
// PROCESS: GUESS
pub const TURN_WAIT_S: f64 = 120.0;

// THE TASK'S TURN (the module's doc) of a command that frees, holds or stops `tasks` of feature `key` (a lane repair's key
// `repair`, its own turn's lock): each one's briefing lock under `common`, waited for `wait` seconds and stamped with this process
// and its `command`; one that this process or one above it holds (`proc` read for the parents) is its own command's, and passes.
//
// # Errors
//
// Which task's lock another command still holds then, that command and its pid.
pub fn turn(
    common: &Path,
    proc: &Path,
    (key, tasks): (&str, &[String]),
    (command, wait): (&str, f64),
) -> Result<Briefing, String> {
    let me = std::process::id();
    let mut got = Briefing(Vec::new(), false);
    for t in tasks {
        let path = briefing_path(common, key, t);
        let own = |pid: u64| pid == u64::from(me) || under(proc, u64::from(me), pid);
        let taken = match flock_within(&path, 0.0) {
            Ok(None) if own(stamp(&path).0) => continue,
            Ok(None) => flock_within(&path, wait),
            first => first,
        };
        match taken {
            Ok(Some(f)) => got.0.push(stamped(f, (me, command))),
            Ok(None) => {
                let (pid, holder) = stamp(&path);
                return Err(format!("{key} {t}'s briefing lock is taken by {holder} (pid {pid}): run this again once it ends"));
            }
            Err(_) => {}
        }
    }
    Ok(got)
}

// The pid and the command written in the lock file at `path`; 0 and `another command` where none is read (a lock stamped before 494
// T78 holds its pid alone).
fn stamp(path: &Path) -> (u64, String) {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let (pid, command) = text
        .split_once(' ')
        .unwrap_or((text.trim(), "another command"));
    (pid.parse().unwrap_or(0), command.to_owned())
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

// THE TURN OF A BRIEF of `tasks` of feature `key` that is not under the runner's marker (the module's doc): its tasks' briefing locks,
// held while the returned value lives, and whether it is the run list's own, a process under the runner that holds them (`proc` read
// for the parents).
//
// # Errors
//
// The refusal: a lock another command holds, a run-list builder at work on a task, or, for the run list's own brief, a tree a hand
// brief handed out.
pub fn enter(
    common: &Path,
    proc: &Path,
    key: &str,
    tasks: &[String],
) -> Result<(Briefing, bool), String> {
    let (held, runs) = locked(common, proc, key, tasks)?;
    let why = refusal(common, proc, key, tasks)
        .or_else(|| launched_refusal(common, proc, key, tasks))
        .or_else(|| handed(common, key, tasks).filter(|_| runs));
    why.map_or(Ok((held, runs)), Err)
}

// The briefing lock of each of `tasks` of feature `key` taken for this process's brief, and whether the runner above it holds one to
// brief the task; a lock that cannot be asked holds no one.
//
// # Errors
//
// The refusal where another process than one above this holds one, that command named. The runner's brief alone starts a builder; any
// other is soon done, so the refusal says to ask again.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree
fn locked(
    common: &Path,
    proc: &Path,
    key: &str,
    tasks: &[String],
) -> Result<(Briefing, bool), String> {
    let me = std::process::id();
    let (mut got, mut runs) = (Briefing(Vec::new(), false), false);
    for t in tasks {
        let path = briefing_path(common, key, t);
        match flock_within(&path, 0.0) {
            Ok(Some(f)) => {
                got.0.push(stamped(f, (me, BRIEFED)));
                continue;
            }
            Ok(None) => {}
            Err(_) => continue,
        }
        let (pid, holder) = stamp(&path);
        let runner = holder == BRIEFS;
        if under(proc, u64::from(me), pid) {
            runs |= runner;
        } else if runner {
            return Err(format!("builder-brief: refused - {key} {t} is being briefed by the lane's runner (pid {pid}) now: its run-list builder starts in the tree that brief takes, so a hand brief would start a second builder there (485 T126, 2026-12-16). Its report, or its end with none, wakes the session\n"));
        } else {
            return Err(format!("builder-brief: refused - {key} {t}'s briefing lock is taken by {holder} (pid {pid}) now: run this again once it ends\n"));
        }
    }
    Ok((got, runs))
}

// The refusal of the run list's brief of `tasks` of feature `key` whose held tree under `common` a hand brief handed out last, no
// report or handoff of the task written since ([`ended_since`]); none where none did.
fn handed(common: &Path, key: &str, tasks: &[String]) -> Option<String> {
    let pool = builder_pool::read(common);
    let held = pool
        .iter()
        .find(|t| !t.free() && t.feature == key && tasks.iter().any(|x| t.tasks.contains(x)))?;
    let log =
        l7r_lane::lane_log::lines_with(&common.join(l7r_base::names::POOL_LOG), &["\"brief\""]);
    let last = log.iter().rfind(|l| {
        l["event"] == "brief" && l["tree"].as_str().map(Path::new) == Some(held.tree.as_path())
    })?;
    let utc = last["utc"].as_str().unwrap_or_default();
    if last[HAND] != true || ended_since(common, key, &held.tasks, utc) {
        return None;
    }
    Some(format!("builder-brief: refused - {} was handed out for {key} {} by a hand brief at {utc}, and no report or handoff of its builder stands since: the run list's brief would start a second builder in it (495 T55, 2026-12-20)\n", held.tree.display(), held.tasks.join(",")))
}

// GUESS knob: the seconds a file's last write may read before a time stamp taken ahead of it ([`not_before`]): ten ticks of the
// slowest kernel clock (100 a second), no builder's start following another's last write that closely.
// PROCESS: GUESS
pub const CLOCK_SLACK_S: f64 = 0.1;

// Whether a file last written at `written` was written at or after `stamp`, a log line's `utc` (epoch seconds, both). The one
// reading of every site that asks whether a report or handoff is its own builder's (477 T543) or stands since a start. WHY A SLACK
// (499 T43's repair r691): a file's last write is read off the kernel's coarse clock, up to a tick behind the clock a stamp is cut
// from, so a report written just after a second turned read older than a start in that second: 20 of 25 written so, by at most
// 1.5 ms (2026-12-22, method: a probe writing each file as its second turned), and `outlived` left its builder unended.
#[must_use]
pub fn not_before(written: f64, stamp: f64) -> bool {
    written + CLOCK_SLACK_S >= stamp
}

// Whether a builder of one of `tasks` of feature `key` ended since `utc`: a file of its reports or handoffs under `common`
// (`<key>-<task>...`) written then or later. Its notes for a later builder (`-notes.md`) are written before its end and say none.
fn ended_since(common: &Path, key: &str, tasks: &[String], utc: &str) -> bool {
    let since = l7r_base::iso::parse(utc).unwrap_or(0.0);
    let names = |f: &str| {
        !f.ends_with("-notes.md")
            && tasks.iter().any(|t| {
                f.strip_prefix(&format!("{key}-{t}"))
                    .is_some_and(|r| !r.starts_with(|c: char| c.is_ascii_digit()))
            })
    };
    let written = |e: &std::fs::DirEntry| {
        let at = e.metadata().and_then(|m| m.modified()).ok();
        at.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .is_some_and(|d| not_before(d.as_secs_f64(), since))
    };
    ["l7r-reports", "l7r-handoffs"]
        .iter()
        .filter_map(|d| std::fs::read_dir(common.join(d)).ok())
        .flatten()
        .flatten()
        .any(|e| names(&e.file_name().to_string_lossy()) && written(&e))
}

// The refusal of a hand brief of `tasks` of feature `key` whose tree the pool under `common` holds and the runner's launch record
// names with a builder alive under `proc`; none where none does.
// PROCESS: BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree
fn launched_refusal(common: &Path, proc: &Path, key: &str, tasks: &[String]) -> Option<String> {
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
mod held_tests;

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
        let t = l7r_base::tempdir::TempDir::new("run-held-briefing");
        let common = t.path().join(".git");
        assert!(briefing(&common, "477", 7).0.is_empty());
        let held = briefing(&common, "477 T01,T02 (repair r9)", 7);
        assert_eq!(held.0.len(), 2);
        let path = briefing_path(&common, "477", "T02");
        assert!(path.ends_with("l7r-lane/agents/briefing/477-T02.lock"));
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            format!("7 {}", super::BRIEFS)
        );
        let taken = |p: &std::path::Path| {
            let f = std::fs::File::open(p).unwrap();
            let free = l7r_base::tool::flock(&f, "-n");
            let _ = free && l7r_base::tool::flock(&f, "-u");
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
