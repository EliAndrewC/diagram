// THE BUILDERS AND THE GM'S QUESTIONS (449 T268): which running agents are builders and of which tasks - one, or a bundle's - and which
// open tasks an open GM question holds; split out of `set_down_hooks.rs` past the file-scale bar.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;

use serde_json::Value;

use super::{re, rows, BRIEF, TASK_ID};
use l7r_base::state::field;

// Does a task wait on the GM's answer (449 T268, the session's note 2026-11-22: "a task whose line waits on the GM (T252, filed for his
// answer) shouldn't be named as the next to start")? An open question of the feature's GM-review queue (`gm-review.jsonl`, a
// `question` row `owed` or `kept`, `make gm-review`'s two open states, the GM not yet reviewing it: [`crate::builder_queue::gm::open`],
// the one reading) names it in its text - T252's kept question ends "(T252)". Its end is recorded: the GM's answer moves the row out
// of those states or gives it a `reviewed` date (477 T507: `make gm-reviewed` leaves it `kept`), and the task can start. The
// question's text alone is read, not its `source`, which names the task that asked it (T252's names T228).
// GUARD_EDIT_OK: feature 477 T507 - one open-question reading, a reviewed one holding nothing
pub(super) fn asks_the_gm(root: &Path, feature: &str, id: &str) -> Result<bool, String> {
    let named = re(&format!(r"\b{}\b", fancy_regex::escape(id)));
    Ok(
        rows(&root.join("specs").join(feature).join("gm-review.jsonl"))?
            .iter()
            .any(|r| {
                crate::builder_queue::gm::open(r)
                    && named.is_match(field(r, "question")).unwrap_or(false)
            }),
    )
}

// DOES A BUILDER THE LANE'S RUNNER STARTED STILL RUN (494 T46): a builders' tree the pool under `common` holds, where the runner's
// launch record names a builder whose process lives ([`l7r_lane::lane_wake::launched::working`]; `SET_DOWN_PROC`, a test's
// `/proc`). Such a builder is a process of its own, in no list of the session's. WHY: at 01:08Z on 2026-12-19 the coordinator's
// Stop was refused as "nothing is running" on the start 496 T01's builder made in its pool tree, five runner builders at work.
// GUARD_EDIT_OK: feature 494 T46 - fixing a guard that holds correct work: the runner's live builders count as running
pub(super) fn runner_builds(common: &Path) -> bool {
    let proc = l7r_base::env::opt("SET_DOWN_PROC").unwrap_or_else(|| "/proc".to_owned());
    let record = l7r_lane::lane_wake::launched::path(common);
    l7r_base::builder_pool::read(common).iter().any(|t| {
        !t.free()
            && l7r_lane::lane_wake::launched::working(&record, Path::new(&proc), &t.tree).is_some()
    })
}

// The (feature number, tasks) a builder builds, read from agent `id`'s meta file in the session's `subagents` directory `dir`; None
// for any agent but a builder - one the session dispatched (`spawnDepth` 1) whose description opens with a feature number. Its tasks
// are the ids its description names before its first colon (`449 T271: ...`, `449 bundle T258, T268, T269: ...`); a bundle brief
// naming none (`449 record bundle: nine ...`) is read for the ids of its prompt's first line, the first record of the agent's own
// transcript (`Feature 449, a bundle of nine ...: T254, T255, ...`). WHY (449 T268, the session's note 2026-11-22: "A builder started
// under a bundle mark ... must count as running for its bundle's tasks"): the old `<feature> T<n>` brief matched neither live bundle
// description, so the Stop hook counted 1 of 3 builders running while three ran. `builder_stop_hooks` (451 T84) reads it too.
// A POOL builder's prompt holds the marker `make builder-brief` prints (`BUILDER-BRIEF 451 T340 KIND=fix ... TREE=...`, 451 T334),
// read first by its one reader (`l7r_lane::builder_brief::parse`): its feature and its task word's ids (`T370,T372`); a marker naming
// no id falls to the description. WHY (451 T310): the pool's builders are described `Fix: 451 T340 orphaned sleeps`, which the
// leading-number test refuses, so every one read as no builder and 140 of the 1,408 lines of the checks they launched carried no
// task, observed 2026-11-27 (method: the 451 log's last 24 h of lines whose agent's parent is a builder, counted by task).
#[must_use]
pub fn builder_brief(dir: &Path, id: &str) -> Option<(String, Vec<String>)> {
    let description = dispatched(dir, id)?;
    let prompt = prompt_text(&dir.join(format!("agent-{id}.jsonl")));
    if let Some(marker) = l7r_lane::builder_brief::parse(&prompt) {
        let tasks = task_ids(&marker.task);
        if !tasks.is_empty() {
            return Some((marker.feature, tasks));
        }
    }
    let number = BRIEF.captures(&description).ok().flatten()?[1].to_owned();
    let head = description.split(':').next().unwrap_or_default();
    let mut tasks = task_ids(head);
    if tasks.is_empty() {
        tasks = task_ids(prompt.lines().next().unwrap_or_default());
    }
    (!tasks.is_empty()).then_some((number, tasks))
}

// A task id, and the feature number before it where one stands there (`check_bundle_hooks/own.rs`'s and `left/whose.rs`'s reading).
static NAMED: LazyLock<Regex> = LazyLock::new(|| re(r"(?:\b(\d{3})\s+)?\b(T\d+[a-z]?)\b"));
// A page-session brief's file name: `t197-g2-checks.md`.
static BRIEF_FILE: LazyLock<Regex> = LazyLock::new(|| re(r"^t(\d+[a-z]?)-"));

// The brief the clone at `root`'s `page-sessions/index.txt` lists for session `sid` (its last line for `sid`), None where it lists
// none: whether a line's session is a page session at all (451 T167, `event_log_hooks/filed.rs`), apart from whether its brief names a
// task.
#[must_use]
pub fn page_session_listed(root: &Path, sid: &str) -> Option<PathBuf> {
    let index = std::fs::read_to_string(
        l7r_base::layout::common_git_dir(root).join("page-sessions/index.txt"),
    )
    .ok()?;
    index.lines().rev().find_map(|l| {
        l.split_once(' ')
            .filter(|(id, _)| *id == sid)
            .map(|(_, path)| PathBuf::from(path.trim()))
    })
}

// The (feature directory, task) page session `sid`'s brief names, the clone at `root` holding its `page-sessions/index.txt` (`<sid>
// <brief path>`, the runner's `L7R_PAGE_SESSION` its first column, its last line for `sid` read): the feature its `specs/<feature>/`
// path names, the task its first line names (`# Brief - feature 449 task T197, ...`), else its file name's (`t197-g2-checks.md`). None
// where any of those is missing. The one reader, which a check's own task (449 T258, `check_bundle_hooks/own.rs`) and the event log's
// booking of a page session's lines (451 T161, `event_log_hooks/filed.rs`) share.
#[must_use]
pub fn page_session_brief(root: &Path, sid: &str) -> Option<(String, String)> {
    let brief = page_session_listed(root, sid)?;
    let parts: Vec<String> = brief
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let at = parts.iter().rposition(|p| p == "specs")?;
    let feature = parts.get(at + 1)?.clone();
    let first = std::fs::read_to_string(&brief).unwrap_or_default();
    let line = first.lines().next().unwrap_or_default();
    let task = NAMED
        .captures(line)
        .ok()
        .flatten()
        .map(|c| c[2].to_owned())
        .or_else(|| {
            let name = brief.file_name()?.to_string_lossy().into_owned();
            BRIEF_FILE
                .captures(&name)
                .ok()
                .flatten()
                .map(|c| format!("T{}", &c[1]))
        })?;
    Some((feature, task))
}

// The tasks agent `id` builds by its builder's reading ([`builder_brief`]), else by the builder that dispatched it (its meta's
// `parentAgentId`, a review a builder launched), in the session's `subagents` directory `dir`: the feature number and tasks (451 T161,
// the event log's booking of a line whose agent's own description names no task).
#[must_use]
pub fn agent_builder(dir: &Path, id: &str) -> Option<(String, Vec<String>)> {
    builder_brief(dir, id).or_else(|| builder_brief(dir, &parent_of(dir, id)?))
}

// Agent `id`'s meta file in the session's `subagents` directory `dir`, read.
fn meta(dir: &Path, id: &str) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(dir.join(format!("agent-{id}.meta.json"))).ok()?)
        .ok()
}

// The agent that dispatched agent `id` (its meta's `parentAgentId`): None for one the session dispatched, or one with no meta.
pub(super) fn parent_of(dir: &Path, id: &str) -> Option<String> {
    Some(meta(dir, id)?.get("parentAgentId")?.as_str()?.to_owned())
}

// Whether agent `id` is one the session itself dispatched (its meta's `spawnDepth` 1), never a sub-agent's own (451 T183: the
// findings guard waits on the session's reviews alone).
#[must_use]
pub fn session_dispatched(dir: &Path, id: &str) -> bool {
    meta(dir, id).is_some_and(|m| m.get("spawnDepth").and_then(Value::as_u64) == Some(1))
}

// The description of agent `id`, one the session dispatched (its meta's `spawnDepth` 1); None for any other.
fn dispatched(dir: &Path, id: &str) -> Option<String> {
    let meta = meta(dir, id)?;
    if meta.get("spawnDepth").and_then(Value::as_u64) != Some(1) {
        return None;
    }
    Some(meta.get("description")?.as_str()?.to_owned())
}

// A range's widest span read member by member (451 T156): a CONVENTION past every bundle seen (T289-T300, twelve); a longer one, or
// one written backwards or with a letter, is read as its two ends, as before.
const SPAN: u64 = 200;

// Every task id in `text`, in order, each once; a range (`T278-T281`) is each of its members, its first id's width kept (`T02-T04`).
// WHY (451 T156, 2026-11-22): `449 T289-T300 bundle (fresh): ...` read as T289 and T300 alone, so the ten between were named free to
// start while their builder ran.
pub(super) fn task_ids(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for c in TASK_ID.captures_iter(text).map_while(Result::ok) {
        let (from, a) = (&c[1], &c[2]);
        let mut each = vec![format!("T{from}{a}")];
        if let Some(to) = c.get(3).map(|m| m.as_str()) {
            let b = c.get(4).map_or("", |m| m.as_str());
            let (lo, hi) = (from.parse().unwrap_or(0_u64), to.parse().unwrap_or(0_u64));
            if a.is_empty() && b.is_empty() && hi > lo && hi - lo <= SPAN {
                each = (lo..=hi)
                    .map(|n| format!("T{n:0w$}", w = from.len()))
                    .collect();
            } else {
                each.push(format!("T{to}{b}"));
            }
        }
        for t in each {
            if !out.contains(&t) {
                out.push(t);
            }
        }
    }
    out
}

// GUARD_EDIT_OK: feature 468 T142 - an agent's description and prompt, for the owed list's in-flight pass
// Agent `id`'s description (its meta's) and prompt as one text, in the session's `subagents` directory `dir` (468 T142).
pub(super) fn brief_text(dir: &Path, id: &str) -> String {
    let meta = meta(dir, id).unwrap_or(Value::Null);
    let description = meta
        .get("description")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let prompt = prompt_text(&dir.join(format!("agent-{id}.jsonl")));
    format!("{description}\n{prompt}")
}

// An agent's prompt: its own transcript's first record's text, "" where it has none (477 T489: the one reader,
// `builder_brief::live::prompt`, which the status probe's live builders read too).
fn prompt_text(transcript: &Path) -> String {
    l7r_lane::builder_brief::live::prompt(transcript)
}
