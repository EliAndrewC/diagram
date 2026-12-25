// Finds a builder that waits on something that will never wake it, so that the idle check can name it. A watch can end without
// its notice reaching the builder, which then waits on nothing. Nothing else looks for that, and a hold silences the open-task
// block.
//
// A builder that the session's transcript reads as running (launched or resumed, or its last notice interim) counts as running
// only while it has live work. It has some where the Stop's `background_tasks`, the harness's own list of what runs, names the
// builder itself or a run its own transcript launched, or where a sub-agent of its own is still writing. One with none, whose own
// transcript has not moved within [`STALL_SECS`] and whose task is still open, is stalled. The idle check names it with its last
// line and the wake command, even through a hold, which holds new tasks and never the wake of a started builder.
//
// Only a builder of an open task is asked, a CONVENTION: of every agent read as running without live work, most are interim
// agents that never notified again and whose work others have done.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::{Duration, SystemTime};

use serde_json::Value;

use super::last_words::kept_read;
use super::{
    builder_brief, holds, instant, landings, open_boxes, read_in_order, rows, subagents, waits_on,
    Lands,
};
use l7r_base::state::field;

// How long a builder with no live work may be silent before it is named, in seconds: `L7R_STALL_SECS`, a GUESS of 600. It is
// about twice the longest silence measured of an agent at work, 281 s. A foreground call may last longer (the Bash tool's cap is
// 600 s) and is no stall, because the harness lists an agent in mid-turn as a running `subagent`, which is live work.
// PROCESS: AGENT_STALL_REPORTED.stalled_builder_named
pub(super) const STALL_SECS: u64 = 600;

// How many characters of a builder's last line the notice quotes. A CONVENTION: about one line of a terminal.
const LAST: usize = 160;

// A builder read as running with no live work and a silent transcript.
#[derive(Debug)]
pub(super) struct Stall {
    pub id: String,
    // Its meta's description.
    pub description: String,
    // The first line of its last reply.
    pub last: String,
    // When its transcript last moved, seconds past the epoch.
    pub since: i64,
    // Whether its context is past the cap (`knobs::context_cap_at`), when only a fresh dispatch from its handoff may resume it.
    // PROCESS: BUILDER_CONTEXT_CAP.idle_shared
    pub capped: bool,
}

// What [`stalled`] found. `soonest` is how long until the next builder crosses the bound, of those with no live work and still
// within it; None where there is none.
#[derive(Debug, Default)]
pub(super) struct Found {
    pub stalls: Vec<Stall>,
    pub soonest: Option<Duration>,
    // Whether a builder of an open task has live work that may end with no notice to the session (its own run, its child), so
    // that the idle check looks again while it waits (`idle`).
    pub watched: bool,
    // The builders of open tasks that have live work or are still within the bound, each as its status line for the status probe
    // (`idle::status`). One that the harness's list names itself is not among them.
    pub working: Vec<String>,
}

impl Stall {
    // Its line of the notice, with its wake command.
    pub(super) fn line(&self) -> String {
        format!(
            "- {} \"{}\", silent since {} UTC, last line \"{}\". {}",
            self.id,
            self.description,
            l7r_base::once::hhmm(self.since),
            self.last,
            if self.capped {
                "Past the context cap: dispatch a fresh builder from its handoff, not a SendMessage (FR-006).".to_owned()
            } else {
                format!(
                    "Wake it: SendMessage to {} \"Background work ended; read its output, go on from your handoff.\"",
                    self.id
                )
            }
        )
    }
}

// How long ago `file` was last written; None where it cannot be read or was written after `now`.
fn age(file: &Path, now: SystemTime) -> Option<Duration> {
    let at = std::fs::metadata(file).and_then(|m| m.modified()).ok()?;
    now.duration_since(at).ok()
}

// Whether one of a builder's tasks `ids` of feature `number` is in progress now in the clone at `root`. An open box is not
// enough: a builder whose task waits on another, or whose feature was set down, has ended rightly and must not be named. A task
// is in progress where all of these hold:
//
// - Its box is open (the `- [ ]` lines of `specs/open/features/<number>-*/tasks.md`).
// - It was started since its last landing: a row of its own in `task-starts.jsonl` is later than that landing (the feature's
//   event log, [`landings`]), or the marks of `make task-start`, which cover every tree of the clone, name it.
// - Nothing holds it: no unmet `(waits: ...)` ([`waits_on`], which the refusal that nothing is running reads too), no binding
//   ruling that names it ([`holds::named`]), and no `make set-down` of its feature at or after its last start.
//
// A ruling that holds new work ([`holds::held`]) does not count, because it holds only tasks not yet started. A log of starts
// that cannot be read starts nothing. One of set-downs, landings or rulings that cannot be read holds nothing, so the builder may
// be named.
//
// `reads` keeps the logs, the marks and the features of each number as the first builder of a [`stalled`] call read them, so that
// later builders read nothing again. The tasks of a feature are read only where its directory opens with `number`. Read afresh
// for each builder, the event logs and every feature's tasks take seconds.
pub(super) fn in_progress(root: &Path, number: &str, ids: &[String], reads: &mut Reads) -> bool {
    // a builder may be named by the old reference of a task moved since, so its task is read where it stands now
    let moved: Vec<(String, String)> = ids
        .iter()
        .filter_map(|id| l7r_records::features::moved::moved_to(root, number, id))
        .collect();
    if moved
        .iter()
        .any(|(f, t)| in_progress(root, f, std::slice::from_ref(t), reads))
    {
        return true;
    }
    let Reads {
        logs,
        features,
        lands,
    } = reads;
    let (starts, downs, marks) = logs.get_or_insert_with(|| {
        let git = l7r_text::layout::common_git_dir(root);
        (
            rows(&git.join("task-starts.jsonl")).unwrap_or_default(),
            rows(&git.join("set-downs.jsonl")).unwrap_or_default(),
            l7r_records::features::marks::all(&git),
        )
    });
    features
        .entry(number.to_owned())
        .or_insert_with(|| numbered(root, number))
        .iter()
        .any(
            |Feature {
                 name: feature,
                 boxes,
                 landed,
                 named,
             }| {
                let mine =
                    |r: &&Value, id: &str| field(r, "feature") == feature && field(r, "task") == id;
                boxes
                    .iter()
                    .filter(|(id, _)| ids.contains(id))
                    .any(|(id, title)| {
                        let start = starts
                            .iter()
                            .filter(|r| mine(r, id))
                            .map(|r| field(r, "utc"))
                            .max();
                        let marked = marks.iter().any(|m| {
                            field(m, "feature") == feature
                                && l7r_records::features::marks::tasks_of(m).contains(id)
                        });
                        let since_landing = start
                            .and_then(instant)
                            .is_some_and(|at| landed.get(id).is_none_or(|l| at > *l));
                        let set_down = start.is_some_and(|s| {
                            downs
                                .iter()
                                .any(|r| field(r, "feature") == feature && field(r, "utc") >= s)
                        });
                        (since_landing || marked)
                            && !set_down
                            && !named.contains(id)
                            && matches!(
                                waits_on(root, feature, boxes, (id, title), lands),
                                Ok(None)
                            )
                    })
            },
        )
}

// What [`in_progress`] reads, kept for one call of [`stalled`]: the task starts, the set-downs and the marks; the features of
// each number; and the landings that the waits read ([`waits_on`]'s own map, shared by every builder).
#[derive(Default)]
pub(super) struct Reads {
    logs: Option<(Vec<Value>, Vec<Value>, Vec<Value>)>,
    pub(super) features: HashMap<String, Vec<Feature>>,
    lands: Lands,
}

// One feature of a number, as [`in_progress`] reads it: the name of its directory, its open boxes, its landings and the tasks a
// ruling holds by name.
pub(super) struct Feature {
    name: String,
    boxes: Vec<(String, String)>,
    landed: HashMap<String, i64>,
    named: Vec<String>,
}

// The features whose directory in the clone at `root` opens with `number-` and holds a tasks file. No other feature's tasks are
// read.
fn numbered(root: &Path, number: &str) -> Vec<Feature> {
    let prefix = format!("{number}-");
    l7r_records::features::feature_dirs(&root.join("specs"))
        .iter()
        .filter_map(|d| {
            let name = d.file_name()?.to_string_lossy().into_owned();
            if !name.starts_with(&prefix) {
                return None;
            }
            // a tasks.md too long for one file is read with its parts
            std::fs::read_to_string(d.join("tasks.md")).ok()?;
            let text = l7r_records::features::tasks::open_text(d).ok()?;
            Some(Feature {
                boxes: open_boxes(&text),
                landed: landings(root, &name).unwrap_or_default(),
                named: holds::named(root, &name),
                name,
            })
        })
        .collect()
}

// The builders that the session's transcript reads as running, of a task in progress in the clone at `root`, that have no live
// work by `live` (the ids of the Stop's `background_tasks`) and whose own transcript has been silent past `bound`, in the order
// of their ids; and how soon the next such builder still within the bound crosses it. An id with no transcript of its own, as a
// shell, is never one. A read error names none, which errs toward silence as the idle check's other readers do.
// PROCESS: AGENT_STALL_REPORTED.stalled_builder_named
pub(super) fn stalled(
    transcript: &Path,
    root: &Path,
    live: &HashSet<String>,
    bound: Duration,
) -> Found {
    // the session's reading is kept by its transcript's growth, since a long transcript takes seconds to read whole
    let Ok((mut running, _)) = kept_read(transcript, |read| {
        read.ids.keys().cloned().collect::<Vec<String>>()
    }) else {
        return Found::default();
    };
    let dir = subagents(transcript);
    let now = SystemTime::now();
    let own = |id: &str| dir.join(format!("agent-{id}.jsonl"));
    running.sort_unstable();
    let mut found = Found::default();
    let mut reads = Reads::default();
    for id in &running {
        let file = own(id);
        let Some(silent) = age(&file, now) else {
            continue;
        };
        if live.contains(id) {
            continue;
        }
        let Some((number, tasks)) = builder_brief(&dir, id) else {
            continue;
        };
        // the open-task test comes before the builder's own transcript is read, so that most builders' transcripts are never read
        if !in_progress(root, &number, &tasks, &mut reads) {
            continue;
        }
        let Ok(work) = read_in_order(&file, id) else {
            continue;
        };
        let busy = work
            .ids
            .keys()
            .any(|w| live.contains(w) || age(&own(w), now).is_some_and(|a| a <= bound));
        if busy {
            found.watched = true;
            found.working.push(format!(
                "- {id} \"{}\": working, its own run or sub-agent live.",
                description(&dir, id)
            ));
            continue;
        }
        if silent <= bound {
            let left = bound - silent;
            found.soonest = Some(found.soonest.map_or(left, |s| s.min(left)));
            found.working.push(format!(
                "- {id} \"{}\": working, its transcript moved {} s ago.",
                description(&dir, id),
                silent.as_secs()
            ));
            continue;
        }
        let since = now.checked_sub(silent).unwrap_or(now);
        found.stalls.push(Stall {
            id: id.clone(),
            description: description(&dir, id),
            last: last_line(&file),
            since: since
                .duration_since(SystemTime::UNIX_EPOCH)
                .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX)),
            capped: l7r_lane_facts::context::context(&file)
                .is_some_and(|c| c >= l7r_lane_facts::knobs::context_cap_at(root)),
        });
    }
    found
}

// Agent `id`'s description from its meta file, "" where it has none.
fn description(dir: &Path, id: &str) -> String {
    std::fs::read_to_string(dir.join(format!("agent-{id}.meta.json")))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|m| Some(m.get("description")?.as_str()?.to_owned()))
        .unwrap_or_default()
}

// The first line of the last text an agent's transcript holds from the model (an `assistant` record's text block), cut to [`LAST`]
// characters; "" where it holds none.
fn last_line(file: &Path) -> String {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let mut last = String::new();
    for line in text.lines() {
        let Ok(record) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if record.get("type").and_then(Value::as_str) != Some("assistant") {
            continue;
        }
        if let Some(said) = record["message"]["content"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|b| b["type"] == "text")
            .find_map(|b| b["text"].as_str())
        {
            said.lines()
                .find(|l| !l.trim().is_empty())
                .unwrap_or_default()
                .clone_into(&mut last);
        }
    }
    last.chars().take(LAST).collect()
}
