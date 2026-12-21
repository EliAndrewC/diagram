// A BUILDER WAITING ON A WATCH THAT NEVER FIRES IS SEEN AND WOKEN (451 T193; the GM 2026-11-23: "I don't see any work happening").
// WHY: 451 T184's builder (`a676c53072fd7258b`) ended its turn at 20:27:39Z waiting on its Monitor `bx5gtybg3`. The watch ended at
// 20:39 - the coordinator's Stops listed it in `background_tasks` until 20:39:12 and never after - but its notice reached the
// builder's transcript only after the coordinator's message at 21:35 (record 846, stamped 20:39:12, written after record 842, stamped
// 21:35:26), so the builder waited about an hour on nothing, and the idle check said nothing: 451's hold (`holds`, "451 starts no new
// task") silences the open-task block, and nothing else looked at the builder (measured 2026-11-23 from the coordinator's transcript
// `c6fd72d1-...jsonl`, its subagents directory and 451's event log).
//
// A builder the session's transcript reads as running (launched or resumed, or its last notice interim) COUNTS AS RUNNING ONLY WHILE
// IT HAS LIVE WORK: the Stop's `background_tasks` (the harness's own list of what runs, subagents' shells and sub-agents among them -
// the builder's `bx5gtybg3` listed while it ran) names the builder itself or one of the runs its own transcript launched, or a
// sub-agent of its own is still writing; or its own transcript moved within [`STALL_SECS`]. One with neither, whose task is still
// open, is STALLED, and the idle check names it with its last line and the wake command - through a hold, which holds new tasks,
// never a started builder's wake.
//
// WHY A BUILDER WITH AN OPEN TASK (a CONVENTION, the easier route where the record is silent): replayed over the coordinator's 42 idle
// checks of 2026-11-23, every agent read as running with no live work named 21 agents at a check, the oldest silent for 6.7 days -
// interim agents that never notified again, their work done by others; a builder (`builder_brief`) of a task still open named 3 in
// all: T184's, and 451 T51's and 449 T158's, abandoned a day earlier with their tasks still open. Each is said once (`idle`).

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::{Duration, SystemTime};

use serde_json::Value;

use super::last_words::kept_read; // GUARD_EDIT_OK: 477 T370 - the session transcript read by the kept fold
use super::{
    builder_brief, holds, instant, landings, open_boxes, read_in_order, rows, subagents, waits_on,
    Lands,
};
use l7r_base::state::field;

// How long a builder with no live work may be silent before it is named, in seconds: `L7R_STALL_SECS`, a GUESS of 600. Measured
// 2026-11-23 over the 479 subagent transcripts written that day: the longest silence of an agent at work - a gap that ends in its own
// reply or a tool's result, not in a notice or a prompt that woke it - was 280.6 s (an advisor call; p99.9 181 s, 20,003 gaps), so
// 600 s is about twice it. A foreground call longer than that (the Bash tool's cap is 600 s) is no stall either way: the harness lists
// an agent mid-turn as a running `subagent`, which is live work.
pub(super) const STALL_SECS: u64 = 600;

// How many characters of a builder's last line the notice quotes (a CONVENTION: one line of a terminal).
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
    // Whether its context is past the cap (`context::CAP_TOKENS`): FR-006 resumes it only by a fresh dispatch from its handoff.
    // PROCESS: BUILDER_CONTEXT_CAP.idle_shared
    pub capped: bool,
}

// What [`stalled`] found: the stalled builders; how long until the next one that would be crosses the bound - a builder with no
// live work still within it - None where none waits so; and whether one has live work that may yet end.
#[derive(Debug, Default)]
pub(super) struct Found {
    pub stalls: Vec<Stall>,
    pub soonest: Option<Duration>,
    // Whether a builder of an open task has live work that may end with no notice to the session (its own run, its child), so the
    // idle check looks again while it waits (`idle`).
    pub watched: bool,
    // The other builders of open tasks read as running, each its status line (the status probe's, `idle::status`).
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

// Whether one of a builder's tasks `ids` of feature `number` is IN PROGRESS NOW in the clone at `root` (451 T201; the coordinator's
// live false positives of 2026-11-23: 451 T51's builder, its line `(waits: T138 lands)` with T138 open, and 449 T158's, done and
// parked, 449 set down at 2026-11-23T10:34:24Z after the task's start at 2026-11-22T06:12:24Z - both named only because their boxes
// were open). A task is in progress where its box is open (`specs/<number>-*/tasks.md`'s `- [ ]` lines), it is STARTED since its
// last landing - a `task-starts.jsonl` row of its own later than that landing (the feature's event log, [`landings`]), or the
// clone's marks (`make task-start`'s, one a task in any tree, 451 T254) naming it - and nothing holds it: no unmet `(waits: ...)`
// ([`waits`], the reading the nothing-running refusal shares), no binding ruling holding it by name ([`holds::named`]), no `make set-down` of its
// feature at or after its last start (`active`'s set-down test). A ruling that holds NEW work ([`holds::held`]) does not hold it: it
// holds the tasks not yet started (T183), and T184's builder - started 2026-11-23T19:22:55Z under 451's hold, after a page
// session's set-down at 11:06:29 - is the one T193 was built to name. A log that cannot be read starts nothing: it fails toward
// silence, as the idle check's other readers do.
//
// READ ONCE A CALL (477 T370): `reads` holds the logs, the marks and each feature number's features as [`stalled`]'s first builder
// read them, so its later builders read nothing again; a feature's tasks are read only where its directory opens with `number`.
// WHY: `make builder-status` took 17.5 s at load 35 (2026-12-12), 8.0 s of it 33 builders each reading all 401 features' tasks and
// 477's 56 MB event log afresh.
pub(super) fn in_progress(root: &Path, number: &str, ids: &[String], reads: &mut Reads) -> bool {
    // GUARD_EDIT_OK: 489 T27 - a new operation: a builder named by a moved task's old reference read where the task stands now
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
        let git = l7r_base::layout::common_git_dir(root);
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

// What [`in_progress`] reads, kept for one [`stalled`] call (477 T370): the task starts, the set-downs and the marks; each feature
// number's features; and the landings the waits read ([`waits`]' own map, shared by every builder).
#[derive(Default)]
pub(super) struct Reads {
    logs: Option<(Vec<Value>, Vec<Value>, Vec<Value>)>,
    pub(super) features: HashMap<String, Vec<Feature>>,
    lands: Lands,
}

// One feature of a number, as [`in_progress`] reads it: its directory name, open boxes, landings and the tasks a ruling holds.
pub(super) struct Feature {
    name: String,
    boxes: Vec<(String, String)>,
    landed: HashMap<String, i64>,
    named: Vec<String>,
}

// The features whose directory opens with `number-` in the clone at `root`, a tasks file of their own read (a rolled-over one's
// parts too); no other feature's tasks are read.
fn numbered(root: &Path, number: &str) -> Vec<Feature> {
    let prefix = format!("{number}-");
    l7r_records::features::feature_dirs(&root.join("specs"))
        .iter()
        .filter_map(|d| {
            let name = d.file_name()?.to_string_lossy().into_owned();
            if !name.starts_with(&prefix) {
                return None;
            }
            // GUARD_EDIT_OK: 477 T330 the open boxes read whole, a rolled-over tasks.md's parts too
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

// The builders the session's transcript reads as running, of a task still open in the clone at `root`, that have no live work by
// `live` (the Stop's `background_tasks` ids) and whose own transcript has been silent past `bound`, in id order, and how soon the next
// such builder still within the bound crosses it. An id with no transcript of its own (a shell) is never one; a read error names none
// (failing toward silence, as the idle check's other readers do).
pub(super) fn stalled(
    transcript: &Path,
    root: &Path,
    live: &HashSet<String>,
    bound: Duration,
) -> Found {
    // the session's reading kept by its transcript's growth (477 T373's fold; 477 T370: read whole here, the coordinator's 820 MB
    // transcript cost 5.9 s a call at load 35, 2026-12-12)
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
        // the open-task test before the builder's own transcript is read (477 T370: 37 of them read for 33 builders none in progress)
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
            capped: l7r_lane::context::context(&file)
                .is_some_and(|c| c >= l7r_lane::context::CAP_TOKENS),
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
