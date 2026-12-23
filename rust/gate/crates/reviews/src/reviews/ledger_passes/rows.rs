// The rows a pass owes: the one to add by hand (`row_for`), the one a session's end writes from the agent's own reply (`filled_row`),
// and a plan review's, which records itself (`plan_review_rows`, feature 385 T72).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_base::py_text::py_lines;
use l7r_base::py_text::{strip, SPACE_CLASS};
use l7r_check_rounds::checks::reply::reply_of;
use l7r_event_log::guards::event_log_hooks::verdict_of;
use l7r_gate_core::change_kind;
use l7r_records::features::tasks::id_key;
use l7r_records::ledger::cost::transcript;
use serde_json::Value;

use super::{field, required, row_of, text, Pass};
use crate::record::bundle::head;
use crate::reviews::census::FILLED;

fn re(pattern: &str) -> Regex {
    l7r_base::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static BUNDLE: LazyLock<Regex> =
    LazyLock::new(|| re(&format!(r"/tmp/l7r-check/([^/{SPACE_CLASS}]+)/")));
// A PLAN REVIEW RECORDS ITSELF (feature 385 T72, plan D92): its agent runs `make plan-verdict`, whose line its reply quotes
pub(super) const PLAN_REVIEW: &str = "MODE 4: PLAN REVIEW";
// ...the target's own line quoted, or the call the agent says it ran (T74's first review wrote "I recorded T74 as BLOCKED ... with
// `make plan-verdict F=385 ...`" and quoted no line)
static PLAN_RECORDED: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\b(?:CLEAR|BLOCKED|NOT-REVIEWABLE) recorded for\b|(?m:^)(?>[^\n]*?make plan-verdict\b)[^\n]*\b(?:recorded|stored)\b|(?m:^)(?>[^\n]*?\b(?:recorded|stored)\b)[^\n]*make plan-verdict\b|make plan-verdict F=\d+",
    )
});
const PLAN_WHERE: &str = "the plan-verdict record (make plan-verdict)";
static PLAN_FEATURE: LazyLock<Regex> = LazyLock::new(|| re(r"feature (\d{3}-[\w-]+)"));
static PLAN_TASK: LazyLock<Regex> = LazyLock::new(|| re(r"\btask (T\d+[a-z]?)\b"));
// The bundle a plan review's prompt names (`plan`'s `bundle.rs`): `plan-<feature>-T88-<8 hex>` of one task's section,
// `plan-<feature>-blocks-T09-T23-<8 hex>` of changed blocks, `...-blocks-plan-<8 hex>` where no block is a task's.
static PLAN_BUNDLE: LazyLock<Regex> = LazyLock::new(|| {
    re(r"/plan-\d{3}-[\w-]+?-(?:blocks-)?(T\d+[a-z]?(?:-T\d+[a-z]?)*|plan)-[0-9a-f]{8}/")
});

fn group(pattern: &Regex, text: &str) -> Option<String> {
    pattern
        .captures(text)
        .ok()
        .flatten()
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_owned())
}

// The agent's newest transcript, none for a pass with no agent.
fn transcript_of(p: &Pass, root: &Path) -> Option<std::path::PathBuf> {
    Some(text(p, "agent"))
        .filter(|a| !a.is_empty())
        .and_then(|a| transcript(a, root))
}

// The row to add: what was measured filled in, the judgment cells left for the session (`?`) (`row_for`). A pass reaching it has
// its check, wall and tokens (the log's filter and `unanswered` read them first).
#[must_use]
pub fn row_for(p: &Pass) -> String {
    let subject = text(p, "subject");
    let mut cells = vec![
        field(p, "date").unwrap_or("?").to_owned(),
        text(p, "check").to_owned(),
        if subject.is_empty() { "?" } else { subject }.to_owned(),
    ];
    cells.extend(std::iter::repeat_n("?".to_owned(), 5));
    cells.extend([text(p, "wall").to_owned(), text(p, "tokens").to_owned()]);
    row_of(&cells)
}

// A check-wave unit's transcript (451 T151): a Workflow agent's sits under `<session>/subagents/workflows/<run>/`, one level below where
// `transcript` looks (measured 2026-11-22: the session's 35 owed impl-drift units, every one under `workflows/wf_*/`); the last by path
// where two runs hold one id. The costing (`settle`) still looks only where `transcript` looks, so a wave pass keeps its logged cells
// and the wave rows already written still answer their passes.
fn wave_transcript(p: &Pass, root: &Path) -> Option<PathBuf> {
    let name = format!("agent-{}.jsonl", text(p, "agent"));
    let mut hits = Vec::new();
    for project in dirs(root) {
        for session in dirs(&project) {
            for run in dirs(&session.join("subagents").join("workflows")) {
                hits.push(run.join(&name));
            }
        }
    }
    hits.retain(|t| t.is_file());
    hits.pop().filter(|_| !text(p, "agent").is_empty())
}

// The directories under `dir`, sorted, none where it is no directory.
fn dirs(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    out.sort();
    out
}

// A wave unit's reply and label from its run's journal (451 T151): the last result line naming the agent, its `text` and `label` where
// the unit returned structured output (`{label, verdict, text}`, the label its bundle's name), the result itself where it returned
// text. Its transcript ends in the `StructuredOutput` call, so the journal holds the reply a hand-dispatched agent's transcript holds.
fn journal_reply(p: &Pass, wave: &Path) -> Option<(String, Option<String>)> {
    let journal = wave.parent()?.join("journal.jsonl");
    let body = std::fs::read_to_string(journal).ok()?;
    let agent = text(p, "agent");
    let line = py_lines(&body)
        .into_iter()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v.get("type").and_then(Value::as_str) == Some("result"))
        .rfind(|v| v.get("agentId").and_then(Value::as_str) == Some(agent))?;
    let result = line.get("result")?;
    let said = result.get("text").unwrap_or(result);
    let reply = said
        .as_str()
        .map_or_else(|| said.to_string(), str::to_owned);
    let label = result
        .get("label")
        .and_then(Value::as_str)
        .map(str::to_owned);
    Some((reply, label))
}

// The session directory the pass's agent ran under, "" where it has no transcript (`_session_of`): a hand-dispatched agent's
// `<session>/subagents/agent-<id>.jsonl`, a check-wave unit's `<session>/subagents/workflows/<run>/agent-<id>.jsonl` (451 T151).
#[must_use]
pub fn session_of(p: &Pass, root: &Path) -> String {
    let name = |d: Option<&Path>| {
        d.and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
    };
    match transcript_of(p, root) {
        Some(t) => name(t.ancestors().nth(2)),
        None => wave_transcript(p, root).and_then(|t| name(t.ancestors().nth(4))),
    }
    .unwrap_or_default()
}

// A PLAN REVIEW'S ROW NAMES ITS TASKS AND THEIR KINDS (489 T88): its feature and each task it judged, with the kind its task line is
// tagged (`untagged` where it has none); none for any other pass, or where the prompt names neither a bundle nor a task. WHY: the cell
// was the logged subject cut at 80 characters, which named its task in 2 of 751 rows, so what the reviews catch by kind of task had
// to be read from the agents' transcripts (489 T82). The tasks are read off the bundle's name in the whole prompt, a block review's
// subject naming none, else from the subject. FORM: `feature <dir>, task <id>` is what the landing's `rows_filed.rs` reads a row's
// task by, `<number> <id>` what the calibration ties a `[regresses: ]` mark to.
//
// # Errors
//
// Where the transcript's first lines made the Python raise (`trace::prompt_in`).
fn plan_place(p: &Pass, transcript: Option<&Path>, repo: &Path) -> Result<Option<String>, String> {
    let subject = text(p, "subject");
    if !text(p, "check").starts_with("spec-fidelity") {
        return Ok(None);
    }
    let asked = format!("{subject}\n{}", super::trace::prompt_in(transcript)?);
    let ids = group(&PLAN_BUNDLE, &asked).or_else(|| group(&PLAN_TASK, &asked));
    let (Some(feature), Some(ids)) = (group(&PLAN_FEATURE, &asked), ids) else {
        return Ok(None);
    };
    if !asked.contains(PLAN_REVIEW) {
        return Ok(None);
    }
    if ids == "plan" {
        return Ok(Some(format!(
            "{PLAN_REVIEW} - feature {feature}, no task's section"
        )));
    }
    let named: Vec<String> = ids
        .split('-')
        .map(|id| {
            // where the task stands now (`make task-move`, 489 T36): its line, and so its kind, moved with it
            let (home, task) = super::left::moved(repo, feature.clone(), id.to_owned());
            let number = home.split('-').next().unwrap_or_default();
            let kind = change_kind::lines(repo, number)
                .get(&id_key(&task))
                .and_then(|line| change_kind::of(line)?.ok())
                .map_or_else(|| "untagged".to_owned(), |tag| tag.written());
            format!("feature {home}, task {task} ({number} {task}, {kind})")
        })
        .collect();
    Ok(Some(format!("{PLAN_REVIEW} - {}", named.join("; "))))
}

// The row a headless page session's pass gets at the session's end, from the record alone: its verdict and first line from the
// agent's own reply, `nothing` where the reply is clean, and the acted-on cell naming where the session recorded what it applied or
// filed (`filled_row`). Page sessions wrote no ledger rows - 124 passes of 343's and 368's sessions were owed at landing
// (2026-10-11) - and their own record of each check is the brief's checks file.
//
// # Errors
//
// Where the pass has no check, wall or tokens (the Python's `KeyError`), or `plan_place` raises.
// PROCESS: HOUSE_STYLE_CORRECTED.tool_writes_corrected
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.row_from_reply
pub fn filled_row(p: &Pass, place: &str, root: &Path, repo: &Path) -> Result<String, String> {
    // a check-wave unit's reply and place from its run's journal (451 T151), a hand-dispatched agent's from its transcript
    let hand = transcript_of(p, root);
    let reviewed = plan_place(p, hand.as_deref(), repo)?;
    let wave = hand
        .is_none()
        .then(|| wave_transcript(p, root))
        .flatten()
        .and_then(|t| journal_reply(p, &t));
    let (reply, label) = match (hand, wave) {
        (Some(t), _) => (reply_of(&t.to_string_lossy(), ""), None),
        (None, Some(w)) => w,
        (None, None) => (String::new(), None),
    };
    let said = verdict_of(&reply);
    let verdict = if said.is_empty() {
        "see reply".to_owned()
    } else {
        said
    };
    let first = py_lines(&reply)
        .into_iter()
        .find(|ln| {
            let lead = ln.trim_start_matches(l7r_base::py_text::is_space);
            !strip(ln).is_empty() && !lead.starts_with('#') && !lead.starts_with("```")
        })
        .map_or("", |ln| ln.trim_matches([' ', '-', '*', '#']));
    // the reply's words in the house style (feature 449 T242), before the cut; the ledger is Markdown, so a quotation the prose rule
    // holds, straight quotes among them, keeps its own words
    let first = if first.is_empty() {
        "-".to_owned()
    } else {
        l7r_hooks::guards::house_style_hooks::americanize(first)
    };
    let subject = text(p, "subject");
    let place_cell = reviewed
        .or(label)
        .or_else(|| group(&BUNDLE, subject))
        .unwrap_or_else(|| head(if subject.is_empty() { "?" } else { subject }, 80).to_owned());
    let clean = l7r_records::ledger::clean(&verdict);
    let cells = [
        field(p, "date").unwrap_or("?").to_owned(),
        required(p, "check")?.to_owned(),
        place_cell,
        verdict,
        head(&first, 110).to_owned(),
        if clean { "nothing" } else { "judgment" }.to_owned(),
        "-".to_owned(),
        format!("{FILLED} {place} records"),
        required(p, "wall")?.to_owned(),
        required(p, "tokens")?.to_owned(),
    ];
    Ok(row_of(&cells))
}

// `a == b` of a JSON value read with `.get` and the pass's date: none and null equal, a string its own text.
fn same(value: Option<&Value>, date: Option<&str>) -> bool {
    match (value, date) {
        (None | Some(Value::Null), None) => true,
        (Some(Value::String(s)), Some(d)) => s == d,
        _ => false,
    }
}

// `x.get(key)` on what the Python called `.get` on: an object's field, none where it lacks one, the raise where it is no object.
fn get<'a>(value: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    value
        .as_object()
        .map(|m| m.get(key))
        .ok_or_else(|| format!("AttributeError: {value} has no attribute 'get'"))
}

// `x or {}`: a falsy value read as an empty object, borrowed (477 T336: the copy of a record's whole `tasks` was taken per pass).
fn or_empty<'a>(value: Option<&'a Value>, empty: &'a Value) -> &'a Value {
    value
        .filter(|v| !l7r_base::pyjson::falsy(Some(v)))
        .unwrap_or(empty)
}

// The pass's feature's `plan-review.json` holds a verdict for its task (or, for a block review, a block) dated the pass's day - the
// record itself, where the reply's words vary (T78's second review wrote only "I recorded it") (`in_the_record`).
//
// # Errors
//
// Where the record's shape made the Python raise (a `.get` on no object).
pub fn in_the_record(p: &Pass, repo: &Path) -> Result<bool, String> {
    Records::default().holds(p, repo)
}

// Each feature's `plan-review.json` read once a run (477 T336): a commit's notice parsed it again for each owed plan review its reply
// did not settle, 20 parses and 68M of its 1.26G instructions (callgrind, 2026-12-09); none where it is unreadable or not JSON.
#[derive(Default)]
pub(super) struct Records(HashMap<PathBuf, Option<Value>>);

impl Records {
    // [`in_the_record`], each record read once.
    fn holds(&mut self, p: &Pass, repo: &Path) -> Result<bool, String> {
        let Some(feature) = group(&PLAN_FEATURE, text(p, "subject")) else {
            return Ok(false);
        };
        // a moved task's record stands in its successor, under its new id (`make task-move`, 489 T36)
        let (feature, task) = match group(&PLAN_TASK, text(p, "subject")) {
            Some(task) => {
                let (feature, task) = super::left::moved(repo, feature, task);
                (feature, Some(task))
            }
            None => (feature, None),
        };
        let path = l7r_gate_core::spec_dir::file(repo, &feature, "plan-review.json");
        let rec = self.0.entry(path).or_insert_with_key(|path| {
            std::fs::read_to_string(path)
                .ok()
                .filter(|_| path.is_file())
                .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        });
        rec.as_ref().map_or(Ok(false), |rec| {
            held(p, repo, &feature, task.as_deref(), rec)
        })
    }
}

// The record `rec` of `feature` holds the pass's verdict on `task` (none: on its plan's blocks), as [`in_the_record`] says.
fn held(
    p: &Pass,
    repo: &Path,
    feature: &str,
    task: Option<&str>,
    rec: &Value,
) -> Result<bool, String> {
    let date = field(p, "date");
    let empty = Value::Object(serde_json::Map::new());
    if let Some(task) = task {
        let tasks = or_empty(get(rec, "tasks")?, &empty);
        // a closed task's entry may stand in the review's parts since the split (462 T545): read there where the live record has none
        let entry = get(tasks, task)?.cloned().unwrap_or_else(|| {
            let d = l7r_gate_core::spec_dir::dir(repo, feature);
            let parts = l7r_records::features::archive::review(
                &l7r_records::features::archive::files(&d),
                task,
            );
            parts["tasks"]
                .get(task)
                .cloned()
                .unwrap_or_else(|| Value::Object(serde_json::Map::new()))
        });
        return Ok(same(get(&entry, "reviewed")?, date));
    }
    let blocks = or_empty(get(rec, "blocks")?, &empty);
    let values = blocks
        .as_object()
        .ok_or_else(|| "AttributeError: blocks have no attribute 'values'".to_owned())?;
    Ok(values
        .values()
        .any(|b| b.as_object().is_some_and(|m| same(m.get("reviewed"), date))))
}

// The row of each owed plan review whose reply shows `make plan-verdict` recorded it (81 hand-written on 2026-10-18; the plan review
// asked that a pass that recorded nothing get no row naming a record) (`plan_review_rows`).
//
// # Errors
//
// Where `in_the_record` or `filled_row` raises.
pub fn plan_review_rows(owed: &[Pass], root: &Path, repo: &Path) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for p in owed {
        if recorded_plan_review(p, root, repo)? {
            out.push(filled_row(p, PLAN_WHERE, root, repo)?);
        }
    }
    Ok(out)
}

// A plan review whose reply shows `make plan-verdict` recorded it, or whose record holds it: the pass `--write-plan-reviews` writes a
// row for, which every route that files work runs itself (a hand-in, `make file-staged`, `make land-tooling`; 385 T72, 486 T09).
//
// # Errors
//
// Where `in_the_record` raises.
pub fn recorded_plan_review(p: &Pass, root: &Path, repo: &Path) -> Result<bool, String> {
    if !text(p, "subject").starts_with(PLAN_REVIEW) {
        return Ok(false);
    }
    recorded_in(p, transcript_of(p, root), repo)
}

// [`recorded_plan_review`], its transcript asked of the run's own index (477 T322, `settle.rs`'s `Transcripts`): each plan review's
// lookup probed all 501 sessions, 1.0 s of a commit's notice at load 77 (2026-12-09).
//
// # Errors
//
// As [`recorded_plan_review`].
pub(super) fn recorded_plan_review_in(
    p: &Pass,
    (index, records): (&mut super::settle::Transcripts, &mut Records),
    repo: &Path,
) -> Result<bool, String> {
    if !text(p, "subject").starts_with(PLAN_REVIEW) {
        return Ok(false);
    }
    // the reply's reading kept with its cost while its transcript is unchanged (477 T336, `settle.rs`'s `Transcripts`), else read and
    // kept for the next run
    let transcript = Some(text(p, "agent"))
        .filter(|a| !a.is_empty())
        .and_then(|a| index.find(a));
    let quoted = transcript.is_some_and(|t| {
        index.quoted(&t).unwrap_or_else(|| {
            let said = quotes(&t);
            index.learn(&t, said);
            said
        })
    });
    Ok(quoted || records.holds(p, repo)?)
}

// A plan review's verdict recorded: quoted in its reply (`transcript`'s last), else in its feature's record.
fn recorded_in(p: &Pass, transcript: Option<PathBuf>, repo: &Path) -> Result<bool, String> {
    Ok(transcript.is_some_and(|t| quotes(&t)) || in_the_record(p, repo)?)
}

// The reply in `transcript` quotes its recorded verdict (`PLAN_RECORDED`).
fn quotes(transcript: &Path) -> bool {
    PLAN_RECORDED
        .is_match(&reply_of(&transcript.to_string_lossy(), ""))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests;
