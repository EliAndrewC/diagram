// Work that old code starts, which no other finding tells of: the lane moves, every process lives, and the work is wrong. On
// 2026-12-23 `develop` took out a tool builder, and the promotion runner, whose launcher stood in a tree nobody had moved for
// three days, went on starting it: 160 binaries in 11 hours, seen by nobody. So each check looks for:
//
// - A launcher behind `develop` ([`BEHIND`]): a live process whose command line names a script of a worktree, where that tree's
//   HEAD has lacked `develop`'s commits for [`Bounds::behind_s`]; or where the tree is the lane's while validation is switched
//   off, so that nothing moves it, and its launching scripts are not `develop`'s.
// - A build folder nobody owns ([`BUILDS`]): [`Bounds::builds`] tool binaries or more made within [`BUILDS_S`] for a source tree
//   that is no worktree and not the shared tools' own, by the log of every ask of a build (`scripts/hooks/lib/tool-store.sh`).
//
// Not a launcher behind: a tree that a builder holds, or one that a live session stands in or runs its commands from, since its
// owner moves it. The main checkout is no worktree here: every session's hooks run from it, and its render runner moves it.
//
// A check costs the listing of the processes, the command lines of those not yet settled ([`Seen`]), the log's last [`TAIL`] bytes
// and a stat of each tree it names. Git and the watchdog's own log are read only for a fault found. Each fault is said once, by its tree, and then hourly.
//
// PROCESS: `COORDINATOR_KEPT_AWAKE.stray_code_said`

use std::collections::BTreeMap;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

use karo_gate_task_tree::builder_tree::occupied::parent;
use karo_lane_facts::{session_proc::runs_claude, session_proc::session};
use serde_json::{json, Value};

use super::Finding;

// GUESS knob (`LANE_WATCHDOG_BEHIND_S`): how long a launcher's tree may lack `develop`'s commits. Twelve hours is past any builder's
// task, and short against the three days of the tree this was written for.
// PROCESS: `COORDINATOR_KEPT_AWAKE.stray_code_said`
pub const BEHIND_S: f64 = 12.0 * 60.0 * 60.0;
pub const BEHIND_KNOB: &str = "LANE_WATCHDOG_BEHIND_S";
// GUESS knob (`LANE_WATCHDOG_BUILDS`): how many binaries within [`BUILDS_S`] make a folder one that is being built into. Three is
// what one refresh of the tools makes; the removed builder made 6 to 21 an hour.
// PROCESS: `COORDINATOR_KEPT_AWAKE.stray_code_said`
pub const BUILDS_N: f64 = 3.0;
pub const BUILDS_KNOB: &str = "LANE_WATCHDOG_BUILDS";
// GUESS: the span the binaries are counted over, the brief's own hour.
// PROCESS: `COORDINATOR_KEPT_AWAKE.stray_code_said`
pub const BUILDS_S: f64 = 60.0 * 60.0;
// GUESS: how much of the asks' log is read from its end. A line is about 150 bytes, so this is some 1,700 asks, where the busiest
// hours hold a few hundred.
// PROCESS: GUESS
const TAIL: u64 = 256 * 1024;
// PROCESS: NONE - the most characters of a command, and the most processes of a tree, that a line shows
const SHOWN: (usize, usize) = (160, 3);

// The findings' kinds in the watchdog's log.
pub const BEHIND: &str = "launcher-behind";
pub const BUILDS: &str = "stray-builds";

// Where `tool-refresh.sh` checks out what the shared tools are built from, under their directory: `src` the tools every hook needs,
// `side/src` the search and browser programs (`tools_side_build`). A test holds these to the script's own.
// PROCESS: `COORDINATOR_KEPT_AWAKE.stray_code_said`
const SOURCES: [&str; 2] = ["src", "side/src"];
// Where it checks out another project's own programs: `src` in a folder of this one for each project (`tools_side_of`).
// PROCESS: `COORDINATOR_KEPT_AWAKE.stray_code_said`
const PROJECTS: &str = "projects";

// What a tree's launcher is made of: the scripts that decide which tool is built and run.
const LAUNCHES: [&str; 2] = ["scripts/gates/karo-gate.sh", "scripts/hooks/lib"];

// The bounds, each its knob's value or its default. `again_s` is the stalls' period (`super::stall::Bounds`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub behind_s: f64,
    pub builds: f64,
    pub again_s: f64,
}

impl Bounds {
    // The bounds from `env`, the period `again_s`.
    //
    // # Errors
    // A knob that is no number.
    pub fn of(env: &dyn Fn(&str) -> Option<String>, again_s: f64) -> Result<Self, String> {
        Ok(Self {
            behind_s: crate::locks::knob(env, BEHIND_KNOB, BEHIND_S)?,
            builds: crate::locks::knob(env, BUILDS_KNOB, BUILDS_N)?,
            again_s,
        })
    }
}

// The shared tools' directory from `env`, as `tool-source.sh`'s `tools_at` finds it.
#[must_use]
pub fn tools(env: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    let home = || PathBuf::from(env("HOME").unwrap_or_default()).join(".cache/l7r-tools");
    env("KARO_TOOLS_DIR").map_or_else(home, PathBuf::from)
}

// A source tree that nobody owns and the binaries made for it.
struct Built {
    tree: PathBuf,
    // What its processes name: the folder that holds its sources and its target, or the tree itself.
    folder: PathBuf,
    n: usize,
    // The make goal of the last ask, `-` or empty where none was written.
    goal: String,
}

// The live processes that name a place looked for, by pid with their words, and the pids of the sessions.
#[derive(Default)]
struct Live {
    named: BTreeMap<u32, Vec<String>>,
    sessions: Vec<u32>,
}

// The processes settled as naming no tree, by pid: at how many checks each was read so, and whether it is a session. One read so
// twice, a minute apart, is past the `exec`s of its start and is not read again while it lives. Reading all 530 took 11 ms of CPU.
#[derive(Default)]
pub struct Seen(BTreeMap<u32, (u8, bool)>);

// The faults that stand at `now` under `common`, its processes under `proc` (`/proc`) and the shared tools in `tools`, less those that
// the watchdog's own log, read by `log`, has said within the period.
#[must_use]
pub fn found(
    (common, proc, tools): (&Path, &Path, &Path),
    seen: &mut Seen,
    log: &dyn Fn(&Path) -> Vec<Value>,
    now: f64,
    b: &Bounds,
) -> Vec<Finding> {
    let trees = karo_text::layout::Layout::from_common(common).trees_dir();
    let built = unowned(tools, now, b.builds);
    if !built.is_empty() {
        // a settled process may name the folder found now, which was not looked for before
        *seen = Seen::default();
    }
    let places: Vec<&Path> = built
        .iter()
        .map(|x| x.folder.as_path())
        .chain([trees.as_path()])
        .collect();
    let live = scan(proc, &places, seen);
    let mut out = behind(common, proc, &trees, &live, (now, b.behind_s));
    out.extend(built.iter().map(|x| builds(proc, x, &live)));
    if out.is_empty() {
        return out;
    }
    let said = said(&log(common), now - b.again_s);
    out.retain(|f| !said.contains(&key(f.kind, &f.evidence)));
    out
}

// A finding's kind and tree, by which it is said once.
fn key(kind: &str, evidence: &Value) -> (String, String) {
    let tree = evidence["tree"].as_str().unwrap_or_default();
    (kind.to_owned(), tree.to_owned())
}

// What the wake lines of `log` written at `after` or later said, by [`key`].
fn said(log: &[Value], after: f64) -> Vec<(String, String)> {
    log.iter()
        .filter(|l| l["event"] == "wake" && l["t"].as_f64().is_some_and(|t| t >= after))
        .flat_map(|l| l["found"].as_array().into_iter().flatten())
        .map(|f| key(f["kind"].as_str().unwrap_or_default(), &f["evidence"]))
        .collect()
}

// The processes under `proc` with a word that opens with one of `places`, and those that are sessions. A session's own words are
// left out: its prompt can name any path.
fn scan(proc: &Path, places: &[&Path], seen: &mut Seen) -> Live {
    let mut live = Live::default();
    let mut kept = BTreeMap::new();
    for e in std::fs::read_dir(proc).into_iter().flatten().flatten() {
        let Some(pid) = e.file_name().to_str().and_then(|n| n.parse::<u32>().ok()) else {
            continue;
        };
        let (mut times, mut is_session) = seen.0.get(&pid).copied().unwrap_or_default();
        if times < 2 {
            // a process that ended meanwhile has no command line
            let line = std::fs::read(e.path().join("cmdline")).unwrap_or_default();
            is_session = runs_claude(&line);
            let names = |w: &[u8]| {
                let opens = |p: &&Path| w.starts_with(p.as_os_str().as_encoded_bytes());
                places.iter().any(opens)
            };
            if !is_session && line.split(|c| *c == 0).any(names) {
                live.named.insert(pid, words_of(&line));
                continue;
            }
            times += 1;
        }
        if is_session {
            live.sessions.push(pid);
        }
        kept.insert(pid, (times, is_session));
    }
    // a pid no longer listed is forgotten, so that the next process to bear it is read
    seen.0 = kept;
    live
}

// The words of the command line `line`.
fn words_of(line: &[u8]) -> Vec<String> {
    line.split(|c| *c == 0)
        .filter(|w| !w.is_empty())
        .map(|w| String::from_utf8_lossy(w).into_owned())
        .collect()
}

// The tree of `trees` whose script `word` names: `<trees>/<tree>/scripts/...`.
fn tree_of(trees: &Path, word: &str) -> Option<PathBuf> {
    let mut parts = Path::new(word).strip_prefix(trees).ok()?.components();
    let name = parts.next()?;
    (parts.next()?.as_os_str() == "scripts").then(|| trees.join(name))
}

// Process `pid` in a line: its command, and the process that started it where that one lives.
fn told(proc: &Path, pid: u32) -> String {
    let command = |pid: u32| {
        let line = std::fs::read(proc.join(pid.to_string()).join("cmdline")).unwrap_or_default();
        let words = words_of(&line).join(" ");
        format!(
            "pid {pid} `{}`",
            words.chars().take(SHOWN.0).collect::<String>()
        )
    };
    match parent(proc, pid).filter(|&p| p > 1) {
        Some(up) => format!("{}, started by {}", command(pid), command(up)),
        None => format!("{}, whose starter has ended", command(pid)),
    }
}

// Those of `pids` whose parent is none of them, in a line, the first few named.
fn roots(proc: &Path, pids: &[u32]) -> String {
    let tops: Vec<u32> = pids
        .iter()
        .filter(|p| !parent(proc, **p).is_some_and(|up| pids.contains(&up)))
        .copied()
        .collect();
    let named: Vec<String> = tops.iter().take(SHOWN.1).map(|p| told(proc, *p)).collect();
    let more = match tops.len().saturating_sub(SHOWN.1) {
        0 => String::new(),
        n => format!("; and {n} more"),
    };
    format!("{}{more}", named.join("; "))
}

// The findings of the trees under `trees` whose scripts started a process of `live` and whose code is behind ([`why_behind`]).
fn behind(common: &Path, proc: &Path, trees: &Path, live: &Live, at: (f64, f64)) -> Vec<Finding> {
    let mut by: BTreeMap<PathBuf, Vec<u32>> = BTreeMap::new();
    for (pid, words) in &live.named {
        if let Some(tree) = words.iter().find_map(|w| tree_of(trees, w)) {
            by.entry(tree).or_default().push(*pid);
        }
    }
    if by.is_empty() {
        return Vec::new();
    }
    let held = karo_text::builder_pool::read(common);
    let stood: Vec<PathBuf> = live
        .sessions
        .iter()
        .filter_map(|p| std::fs::read_link(proc.join(p.to_string()).join("cwd")).ok())
        .collect();
    by.into_iter()
        .filter(|(tree, _)| !held.iter().any(|t| !t.free() && t.tree == *tree))
        .filter(|(tree, _)| !stood.iter().any(|c| c.starts_with(tree)))
        .filter_map(|(tree, mut pids)| {
            // asked last, since it reads every process above each
            pids.retain(|p| session(proc, *p).is_none());
            if pids.is_empty() {
                return None;
            }
            let why = why_behind(common, &tree, at)?;
            let shown = tree.display().to_string();
            Some(Finding {
                kind: BEHIND,
                line: format!(
                    "watchdog: old code is being run - {} - from {shown}, {why}; bring that tree to develop (git -C {shown} checkout \
                     --detach develop), or end what runs from it",
                    roots(proc, &pids)
                ),
                evidence: json!({"tree": shown, "pids": pids}),
            })
        })
        .collect()
}

// Why the code of `tree` is behind `develop` at `now`: it is the lane's tree with validation switched off and its launching scripts
// are not `develop`'s, or `develop` left its HEAD more than `bound` seconds ago. None where neither holds or git cannot say.
fn why_behind(common: &Path, tree: &Path, (now, bound): (f64, f64)) -> Option<String> {
    const DEVELOP: &str = "refs/heads/develop";
    let lane = || {
        karo_text::builder_pool::read_all(common)
            .iter()
            .any(|t| t.lane() && t.tree == tree)
    };
    let differs = || {
        let mut args = vec!["diff", "--name-only", "HEAD", DEVELOP, "--"];
        args.extend(LAUNCHES);
        crate::git::git(tree, &args).is_some_and(|o| !o.is_empty())
    };
    if karo_lane::validation::off(common) && lane() && differs() {
        return Some(
            "the tree of validation, which is switched off, and its launching scripts are not develop's"
                .to_owned(),
        );
    }
    let range = format!("HEAD..{DEVELOP}");
    let args = ["rev-list", "--first-parent", "--timestamp", &range, "--"];
    let lacks = crate::git::git(tree, &args)?;
    // the oldest commit it lacks is when `develop` moved on without it
    let left: f64 = lacks.lines().last()?.split(' ').next()?.parse().ok()?;
    let hours = (now - left) / 3600.0;
    (now - left > bound).then(|| format!("which develop left {hours:.0} hours ago"))
}

// The source trees that `least` binaries or more were built for within [`BUILDS_S`] of `now`, by the asks' log of `tools`, and that
// nobody owns.
fn unowned(tools: &Path, now: f64, least: f64) -> Vec<Built> {
    let text = tail(&tools.join("store/asks.log")).unwrap_or_default();
    let mut by: BTreeMap<&str, (usize, &str)> = BTreeMap::new();
    // the log is in the order of time, so the reading ends at the first line past the hour; a torn line has no time
    let old = |l: &str| {
        let at = l.split('\t').next().and_then(karo_os::iso::parse);
        at.is_some_and(|t| now - t >= BUILDS_S)
    };
    for line in text.lines().rev().take_while(|l| !old(l)) {
        // time, tree, binary, key, outcome, make goal, task, why
        let f: Vec<&str> = line.split('\t').collect();
        // `unkept` is a binary built and not shared
        if matches!(f.get(4), Some(&("built" | "unkept"))) {
            let last = (0, f.get(5).copied().unwrap_or_default());
            by.entry(f[1]).or_insert(last).0 += 1;
        }
    }
    #[expect(clippy::cast_precision_loss, reason = "a count of log lines")]
    let enough = |n: usize| n as f64 >= least;
    by.into_iter()
        .filter(|(_, (n, _))| enough(*n))
        .map(|(tree, (n, goal))| (PathBuf::from(tree), n, goal.to_owned()))
        .filter(|(tree, _, _)| !owned(tools, tree))
        .map(|(tree, n, goal)| Built {
            folder: tree
                .parent()
                .filter(|p| p.join("target").is_dir())
                .unwrap_or(&tree)
                .to_path_buf(),
            tree,
            n,
            goal,
        })
        .collect()
}

// Whether somebody owns the source tree `tree`: it is a place the shared tools are built from today ([`SOURCES`]), a project's
// own ([`PROJECTS`]) or a worktree, a builder's among them. One that is gone can be built into no more.
fn owned(tools: &Path, tree: &Path) -> bool {
    let project = || tree.parent().and_then(Path::parent) == Some(&*tools.join(PROJECTS));
    SOURCES.iter().any(|s| tree == tools.join(s))
        || (tree.ends_with("src") && project())
        || !tree.is_dir()
        || karo_text::layout::settled_git_dir(tree).is_some()
}

// The last [`TAIL`] bytes of `file`; its first line may be a part of one.
fn tail(file: &Path) -> std::io::Result<String> {
    let mut f = std::fs::File::open(file)?;
    let len = f.metadata()?.len();
    f.seek(SeekFrom::Start(len.saturating_sub(TAIL)))?;
    let mut bytes = Vec::new();
    f.read_to_end(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

// The finding of the binaries `x`, with the processes of `live` that name its folder.
fn builds(proc: &Path, x: &Built, live: &Live) -> Finding {
    let pids: Vec<u32> = live
        .named
        .iter()
        .filter(|(_, words)| words.iter().any(|w| Path::new(w).starts_with(&x.folder)))
        .map(|(pid, _)| *pid)
        .collect();
    let by = if pids.is_empty() {
        let goal = Some(x.goal.as_str()).filter(|g| !matches!(*g, "" | "-"));
        let goal = goal.map_or_else(String::new, |g| format!("; the last was asked by make {g}"));
        format!("no process of it lives now{goal}")
    } else {
        roots(proc, &pids)
    };
    let folder = x.folder.display();
    Finding {
        kind: BUILDS,
        line: format!(
            "watchdog: tools are built into a folder nobody owns - {} binaries in the last hour under {folder}, no worktree's and not \
             the shared tools' - {by}; find what starts it and bring that tree to develop",
            x.n
        ),
        evidence: json!({"tree": x.tree.display().to_string(), "built": x.n, "pids": pids}),
    }
}

#[cfg(test)]
mod tests;
