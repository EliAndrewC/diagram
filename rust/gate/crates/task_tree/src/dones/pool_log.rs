// The pool's log as a hand-in reads it: the tree a done commit was made in, and what the lines since a tree's take say of its hold
// - its briefs, the entry and kind they name, and the done commits its handout built on.

use std::cell::RefCell;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;

use serde_json::Value;

use super::{Pool, BUILDS_ON};

// The tree the pool's log says a done commit was made in; the clone where it names none (every worktree shares its objects, so
// the carry finds the commit from any of them).
fn tree_of(p: &Pool, sha: &str) -> PathBuf {
    let log = std::fs::read_to_string(p.common.join("builder-pool.log")).unwrap_or_default();
    log.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|e| e["event"] == "done" && e["commit"] == sha)
        .filter_map(|e| e["tree"].as_str().map(PathBuf::from))
        .next_back()
        .unwrap_or_else(|| p.clone.clone())
}

// The `event` lines the pool's log holds for `tree` since the tree was last taken, made or adopted, oldest first, whatever their
// detail.
fn since_taken(p: &Pool, tree: &Path, event: &str) -> Vec<Value> {
    since(p, tree, event, false)
}

// [`since_taken`], but where `past_grown`, a take that a repair's grow wrote (`"grown": true`, `builder_tree/grow.rs`) starts no
// new hold: a grow keeps the hold it extends.
fn since(p: &Pool, tree: &Path, event: &str, past_grown: bool) -> Vec<Value> {
    let ours = hold_lines(p, tree);
    let from = if past_grown {
        None
    } else {
        ours.iter().rposition(starts)
    };
    let of = ours[from.unwrap_or(0)..].iter();
    of.filter(|e| e["event"] == event).cloned().collect()
}

// Whether a line of the pool's log starts a hold or extends one.
fn starts(e: &Value) -> bool {
    matches!(e["event"].as_str(), Some("take" | "make" | "adopt"))
}

// A log as it stood when it was read, its length and its time, and the tree asked of.
type Asked = (PathBuf, u64, Option<SystemTime>, PathBuf);

thread_local! {
    // The last answer of [`hold_lines`]: one hand-in asks it several times, of a log of tens of megabytes.
    static LAST: RefCell<Option<(Asked, Rc<Vec<Value>>)>> = const { RefCell::new(None) };
}

// `tree`'s lines since its hold began, a grow's take read past, oldest first; all of them where the log shows no start.
fn hold_lines(p: &Pool, tree: &Path) -> Rc<Vec<Value>> {
    let at = p.common.join("builder-pool.log");
    let stood = std::fs::metadata(&at).ok();
    let len = stood.as_ref().map_or(0, std::fs::Metadata::len);
    let time = stood.and_then(|m| m.modified().ok());
    let asked = (at, len, time, tree.to_path_buf());
    let last = LAST.with(|l| l.borrow().clone());
    if let Some((_, lines)) = last.filter(|(of, _)| *of == asked) {
        return lines;
    }
    let lines = Rc::new(read_back(&asked.0, tree));
    LAST.with(|l| *l.borrow_mut() = Some((asked, Rc::clone(&lines))));
    lines
}

// [`hold_lines`], read. The log is read from its end, only as far back as the hold's start: it grows by megabytes a day.
fn read_back(at: &Path, tree: &Path) -> Vec<Value> {
    let Ok(mut log) = File::open(at) else {
        return Vec::new();
    };
    let tree = tree.to_string_lossy();
    // a line that names the tree holds its path as it stands, but one another writer may have escaped is parsed to be told
    let plain = tree.is_ascii() && !tree.contains(['"', '\\']);
    let of_tree = |l: &&str| !plain || l.contains(&*tree);
    let mut at = log.metadata().map_or(0, |m| m.len());
    // the end of a line whose beginning stands in the piece before
    let mut rest = Vec::new();
    let mut ours = Vec::new();
    while at > 0 {
        let from = at.saturating_sub(PIECE);
        let Some(mut bytes) = piece(&mut log, from, at) else {
            return Vec::new();
        };
        bytes.append(&mut rest);
        let whole = match bytes.iter().position(|b| *b == b'\n') {
            _ if from == 0 => 0,
            Some(n) => n + 1,
            None => bytes.len(),
        };
        let text = String::from_utf8_lossy(&bytes[whole..]);
        for line in text.lines().rev().filter(of_tree) {
            let Ok(e) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            if e["tree"].as_str() != Some(&*tree) {
                continue;
            }
            let began = starts(&e) && e["grown"] != true;
            ours.push(e);
            if began {
                ours.reverse();
                return ours;
            }
        }
        bytes.truncate(whole);
        rest = bytes;
        at = from;
    }
    ours.reverse();
    ours
}

// How much of the log is read at a time, from its end back. Of nine holds of 2026-12-24 five began within the first and the farthest
// 4.4 MB back, in a log of 40.
// PROCESS: NONE
const PIECE: u64 = 1 << 20;

// The bytes of `log` from `from` up to `to`, none where they cannot be read.
fn piece(log: &mut File, from: u64, to: u64) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    log.seek(SeekFrom::Start(from)).ok()?;
    log.take(to - from).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

// The `event` lines the pool's log holds for `tree` and `holder` since the tree was last taken, made or adopted, oldest first.
fn since_held(p: &Pool, tree: &Path, holder: &str, event: &str) -> Vec<Value> {
    let mut lines = since_taken(p, tree, event);
    lines.retain(|e| e["detail"] == holder);
    lines
}

// The tasks already handed in from `tree`'s hold: those its `done` lines since the take name (a done line's detail is `<feature>
// <task>[,<task>...]`). A repair's builder may hand in some of its tasks and keep the tree for the rest, so a hold can outlive a
// done line. A grow's take is read past, so that a task handed in before the grow stays handed in.
#[must_use]
pub fn handed(p: &Pool, tree: &Path) -> Vec<String> {
    since(p, tree, "done", true)
        .iter()
        .filter_map(|e| {
            e["detail"]
                .as_str()?
                .split_once(' ')
                .map(|(_, t)| t.to_owned())
        })
        .flat_map(|t| t.split(',').map(str::to_owned).collect::<Vec<_>>())
        .collect()
}

// The `brief` lines of `tree`'s hold by `holder` ([`since_held`]).
#[must_use]
pub fn briefs(p: &Pool, tree: &Path, holder: &str) -> Vec<Value> {
    since_held(p, tree, holder, "brief")
}

// The done commits that `tree`'s handout to `holder` applied onto its base uncommitted, one `builds-on` line each. This hold's
// commit holds their work, so its done supersedes their refs.
#[must_use]
pub fn built_on(p: &Pool, tree: &Path, holder: &str) -> Vec<String> {
    since_held(p, tree, holder, BUILDS_ON)
        .iter()
        .filter_map(|e| e["commit"].as_str().map(str::to_owned))
        .collect()
}

// The queue entry that the tree's builder served: the last of its [`briefs`] that names one. A successor briefed on the tree it
// already held writes a `brief` line and no take, so it inherits the entry its tree was briefed for. None for a tree briefed for no
// entry.
#[must_use]
pub fn entry_of(p: &Pool, tree: &Path, holder: &str) -> Option<u64> {
    briefs(p, tree, holder)
        .iter()
        .filter_map(|e| e["entry"].as_u64())
        .next_back()
}

// The kind that the tree's builder was briefed as: the last of its [`briefs`] that names one. `make builder-brief` writes it, so no
// builder can choose the hand-in's milder mode for itself. None for a tree briefed by no command.
#[must_use]
pub fn kind_of(p: &Pool, tree: &Path, holder: &str) -> Option<String> {
    briefs(p, tree, holder)
        .iter()
        .filter_map(|e| e["kind"].as_str().map(str::to_owned))
        .next_back()
}

#[must_use]
pub fn carry_command(p: &Pool, sha: &str) -> String {
    format!("make carry FROM={} COMMIT={sha}", tree_of(p, sha).display())
}

// What a hand-in was built on: the commits, merges left out and oldest first, of the first-parent chain of `tree`'s start base that
// `origin/main` lacks. The hand-in's `done` line records them as `built_on`, by which the correctness tier holds the hand-in back
// while a change its base held is ejected and unrepaired (`rust/gate/crates/lane_tier/src/snapshot/waits.rs`). Read at the hand-in,
// because the base's ref goes at the release. It asks `origin/main` and not `develop`, because a change ejected on the way from
// `develop` to main is already on `develop`. Empty where the registry records no start, or the chain cannot be read.
pub fn base_held(p: &Pool, tree: &Path) -> Vec<String> {
    let Some(at) = l7r_base::builder_pool::started(&p.common, tree) else {
        return Vec::new();
    };
    let range = format!("refs/remotes/origin/main..{}", at.base);
    let (ok, out, _) = super::git(
        &p.clone,
        &[
            "rev-list",
            "--first-parent",
            "--no-merges",
            "--reverse",
            &range,
        ],
    );
    if !ok {
        return Vec::new();
    }
    out.lines().map(str::to_owned).collect()
}

// Whether `tree` is held by `holder` with no builder ever briefed in it: a tree the session took to keep it from a handout. The
// pool's log then shows its last take, make or adoption (a grow's take read past) naming `holder`, and no `brief` line of any
// detail after it. False where the log shows no such start, since what cannot be read is not known to be unbriefed.
#[must_use]
pub fn unbriefed(p: &Pool, tree: &Path, holder: &str) -> bool {
    let ours = hold_lines(p, tree);
    // the first of them starts the hold, unless the log shows no start
    ours.first()
        .is_some_and(|e| starts(e) && e["grown"] != true && e["detail"] == holder)
        && !ours.iter().any(|e| e["event"] == "brief")
}
