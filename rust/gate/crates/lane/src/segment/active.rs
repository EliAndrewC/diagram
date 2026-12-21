// THE BUILDERS ACTIVE (477 T417; the GM 2026-12-12: "instead of X build slots, it will say Y / X builders active"): Y of the line's
// head is the builders working now - each builders' tree of the pool's registry a task holds (`builder_pool::read`: the lane's, the
// correctness tier's, the coordinator's and the tools' role trees left out; a repair's tree the lane's runner briefed kept in) whose
// holder has written a line of the event log (`<git common dir>/l7r-events/<feature>.jsonl`, every tool call's `PreToolUse` and
// `PostToolUse` and each start and stop filed under its `task`) within [`LIVE_S`]. A tree held by a builder that died, or by a
// session that stopped and never freed it, reads as no builder active once its last line is that old.
//
// WHY THE EVENT LOG: it is the one file every builder writes at each step, the session's and the runner's headless ones alike, and
// it names the task; `make builder-status` reads the session's transcript, which the status line's refresh cannot name. A
// session builder's line is filed under its own feature's file; a repair's (`main`, `r<n>`) under whichever feature its brief
// named, so a `main` tree's task is looked for in every file.
//
// KEPT CHEAP (the refresh runs every 10 s, `kept.rs`): only the files modified within [`LIVE_S`] are opened, and of each only its
// last [`TAIL`] bytes are read. The feature log's lines stamped 19:56Z to 20:11Z on 2026-12-12, 15 minutes of five builders at
// work, are 259,301 bytes (484 lines, 84,356 bytes of them other than `Phase` lines), measured 2026-12-12 21:15Z
// (`docs/process/audits/status-builders-active.md`'s command over `477-lane-builder-followups.jsonl`).
//
// TWO MORE SIGNS OF A BUILDER AT WORK (477 T745): at ~14:55Z 2026-12-17 the line read 2 / 5 while 5 builders worked - two repairs
// (`main r601`, `main r602`), whose tool lines carry no task, a session's in-process builder, whose lines were filed under the
// session's own task, and quiet runs past [`LIVE_S`]. So a held tree also counts where a recent line names it as its `clone` (every
// make run's `Phase` line does, whoever ran it), or where a live process's working directory (`/proc/<pid>/cwd`) lies in it - a
// headless builder's own `claude -p` runs there, and so does a long compile or test whatever writes no line meanwhile.
//
// AND AN IN-PROCESS BUILDER'S OWN LINES (492 T02, moved from 477 T758): what 477 T745 left - a session's in-process builder between its
// make runs, its tool lines filed under the session's task and its process the session's - is counted by the `tree` each of its lines
// carries, the tree its `BUILDER-BRIEF` named (`event_log_hooks/dispatches.rs`), whatever task or file the line is filed under.
//
// THE LANE'S OWN BUILDERS STAND APART (489 T72; the GM 2026-12-18: "instead of saying e.g. `7 / 6 builders active` then when there is
// a lane repair builder running, I'd prefer to see e.g. `6 + 1LR / 6 builders active`"): the builders the lane's runners started are
// outside the builder count (468 T219, `repairs::runner_held`), so each active one is counted by its kind ([`mark`]) after the ones
// the count bounds ([`Active`]). A repair the runner gave back to the session counts as any. One a stage's phrase names as running
// has no mark (489 T87, `segment.rs`'s EACH THING IS SAID ONCE), nor has one whose brief is still under way (497 T08): its tree is
// being made ready, no builder in it yet.
//
// ONE COUNT WITH THE RUNNER'S (497 T21): a tree HELD IDLE (`l7r_queue::handout::idle`: its run-list builder ended, briefed no more, no
// review of its restart open) is no builder active, as the handout's count leaves it out - on 2026-12-19 at 22:08Z the line read
// `7 / 6` with six builders alive, b7's builder ended minutes before and its tree still writing recent lines.

use std::collections::BTreeSet;
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use l7r_base::builder_pool::Tree;
use l7r_lane::lane_wake::{briefing, Reading};
use l7r_queue::builder_queue::repairs::{self, Repair};
use serde_json::Value;

// GUESS knob: how recent a holder's last event-log line must be for its tree to count as a builder active - 900 s, past the
// 600 s a builder's longest foreground call runs before it writes its next line (`common.md`'s FOREGROUND: a guard rewrites a
// long check to the foreground at 600,000 ms).
// PROCESS: GUESS
pub(super) const LIVE_S: u64 = 900;

// GUESS knob: how much of each recently written event file's end is read - 4 MiB, some sixteen times the 15 minutes measured above.
// PROCESS: GUESS
pub(super) const TAIL: u64 = 4 * 1024 * 1024;

// The feature a pool tree held by a repair carries (`make builder-done T=r<n> F=main`).
const MAIN: &str = "main";

// A recent line's file name (its stem), its task, the tree it names as its `clone` and the tree its builder's brief named (`tree`),
// each where it carries one.
struct Recent {
    stem: String,
    task: Option<String>,
    clone: Option<PathBuf>,
    tree: Option<PathBuf>,
}

// The marks of the builders outside the count, in the order the line says them: a lane repair's (a repair of no task's, `main
// r<n>`, and any the landing lane filed), a batch's fix-up's, and a repair of a change the correctness tier ejected.
const MARKS: [&str; 3] = ["LR", "FU", "CR"];

// The mark of repair `r`'s builder.
fn mark(r: &Repair) -> &'static str {
    if r.kind == repairs::FIXUP {
        "FU"
    } else if r.key != MAIN && r.batch.starts_with("check-") {
        "CR"
    } else {
        "LR"
    }
}

// The builders active: those the builder count bounds, then those outside it, by [`MARKS`]. Said as the line's head opens (its fields
// `builders`, `doc`, `lr`, `fu`, `cr`, 499 T44): `6`, or `6 + 1fix`, `4 + 3fix` (one sum since 499 T81, each kind still its field) - the light builders, which compile nothing (497 T07), next after the first count: `6 + 2doc`, the GM's
// form of 2026-12-19 (specs/497-lane-builder-followups-6/request.md).
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Active {
    pub(super) counted: usize,
    // The light builders (497 T07), bounded by their own count.
    pub(super) light: usize,
    pub(super) outside: [usize; 3],
}

// The builders' trees held under `logs`' git common directory whose builder is active at `now`, the processes read under `proc`
// (`/proc`); a runner's builder of a repair the line's phrases name (`named`) is in neither count.
pub(super) fn count(
    logs: &Reading,
    proc: &Path,
    now: SystemTime,
    named: &BTreeSet<String>,
) -> Active {
    let common = logs.common();
    let mut held: Vec<Tree> = l7r_base::builder_pool::read(common)
        .into_iter()
        .filter(|t| !t.free())
        .collect();
    let mut out = Active::default();
    if held.is_empty() {
        return out;
    }
    let since = now
        .checked_sub(Duration::from_secs(LIVE_S))
        .unwrap_or(SystemTime::UNIX_EPOCH);
    let recent = recent_lines(&events_dir(common), since);
    let cwds = cwds(proc);
    held.retain(|t| live(t, &recent) || cwds.iter().any(|c| c.starts_with(&t.tree)));
    // 497 T21: a held-idle tree (its builder ended, no review of its restart open) is no place, as the runner's count reads it
    let idle: Vec<PathBuf> = l7r_queue::handout::idle::held_idle_in(common, proc, &held)
        .into_iter()
        .map(|(t, _)| t.tree.clone())
        .collect();
    held.retain(|t| !idle.contains(&t.tree));
    let outside = repairs::runner_held_for(logs, &held);
    // a light task's repair holds a light tree: outside the count by its mark, never a light builder as well (497 T07)
    let light = |t: &&Tree| t.light() && !outside.iter().any(|(o, _)| o.tree == t.tree);
    out.light = held.iter().filter(light).count();
    out.counted = held.len() - out.light - outside.len();
    let readied = briefing::under_way(common);
    for (i, m) in MARKS.iter().enumerate() {
        out.outside[i] = outside
            .iter()
            .filter(|(_, r)| mark(r) == *m && !named.contains(&r.id) && !readied.contains(&r.id))
            .count();
    }
    out
}

// The working directory of each process under `proc`, where it can be read (another user's, or one gone meanwhile, is skipped).
fn cwds(proc: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .bytes()
                .all(|b| b.is_ascii_digit())
        })
        .filter_map(|e| std::fs::read_link(e.path().join("cwd")).ok())
        .collect()
}

// The event log's directory: `L7R_EVENTS_DIR` over `<common>/l7r-events`, as its writer reads it (`event_log_hooks::log_path`).
fn events_dir(common: &Path) -> PathBuf {
    Some(l7r_base::env::var("L7R_EVENTS_DIR"))
        .filter(|e| !e.is_empty())
        .map_or_else(|| common.join("l7r-events"), PathBuf::from)
}

// The lines stamped at `since` or later of the event files modified since then.
fn recent_lines(dir: &Path, since: SystemTime) -> Vec<Recent> {
    let at = since
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let fresh = entry
            .metadata()
            .and_then(|m| m.modified())
            .is_ok_and(|m| m >= since);
        if !fresh || path.extension().is_none_or(|e| e != "jsonl") {
            continue;
        }
        let stem = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        for line in tail(&path).unwrap_or_default().lines() {
            let Ok(v) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            let stamped = v["t"].as_str().and_then(l7r_base::iso::parse);
            if stamped.is_some_and(|t| t >= at) {
                out.push(Recent {
                    stem: stem.clone(),
                    task: v["task"].as_str().map(str::to_owned),
                    clone: v["clone"].as_str().map(PathBuf::from),
                    tree: v["tree"].as_str().map(PathBuf::from),
                });
            }
        }
    }
    out
}

// The last [`TAIL`] bytes of `path`, its first line dropped where the read began inside one; none where it cannot be read.
fn tail(path: &Path) -> Option<String> {
    let mut f = std::fs::File::open(path).ok()?;
    let from = f.metadata().ok()?.len().saturating_sub(TAIL);
    f.seek(SeekFrom::Start(from)).ok()?;
    let mut bytes = Vec::new();
    f.read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    if from == 0 {
        return Some(text);
    }
    text.split_once('\n').map(|(_, rest)| rest.to_owned())
}

// Whether `tree`'s holder wrote one of the `recent` lines: a line naming the tree as its `clone` or its `tree`, or a line of one of its tasks in its
// feature's file (`<feature>` or `<feature>-<name>`), or in any file for a repair's tree.
fn live(tree: &Tree, recent: &[Recent]) -> bool {
    let feature = tree.feature.as_str();
    recent.iter().any(|r| {
        let here = Some(tree.tree.as_path());
        let named = r.clone.as_deref() == here || r.tree.as_deref() == here;
        let own = r.task.as_ref().is_some_and(|t| tree.tasks.contains(t))
            && (feature == MAIN || r.stem == feature || r.stem.starts_with(&format!("{feature}-")));
        named || own
    })
}
