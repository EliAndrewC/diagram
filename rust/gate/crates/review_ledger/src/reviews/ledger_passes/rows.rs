// The rows a pass owes: the one to add by hand ([`row_for`]), the one filled from the agent's own reply ([`filled_row`]), and a
// plan review's, which records its own verdict ([`plan_review_rows`]).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_check_rounds::checks::reply::reply_of;
use karo_event_log::guards::event_log_hooks::verdict_of;
use karo_gate_core::change_kind;
use karo_records::features::{no_verdict::NO_VERDICT, review_record, tasks::id_key};
use karo_text::py_text::py_lines;
use karo_text::py_text::{strip, SPACE_CLASS};
use serde_json::Value;

use super::settle::Transcripts;
use super::{field, required, row_of, text, Pass};
use crate::record::bundle::head;
use crate::reviews::census::FILLED;

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static BUNDLE: LazyLock<Regex> =
    LazyLock::new(|| re(&format!(r"/tmp/karo-check/([^/{SPACE_CLASS}]+)/")));
// The opening of a plan review's prompt. Its agent records the verdict itself with `make plan-verdict`.
pub(super) const PLAN_REVIEW: &str = "MODE 4: PLAN REVIEW";
// A reply that shows the verdict was recorded: the line the target prints, or the call the agent says it ran, since a reply may
// name the command and quote no line.
static PLAN_RECORDED: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\b(?:CLEAR|BLOCKED|NOT-REVIEWABLE) recorded for\b|(?m:^)(?>[^\n]*?make plan-verdict\b)[^\n]*\b(?:recorded|stored)\b|(?m:^)(?>[^\n]*?\b(?:recorded|stored)\b)[^\n]*make plan-verdict\b|make plan-verdict F=\d+",
    )
});
const PLAN_WHERE: &str = "the plan-verdict record (make plan-verdict)";
static PLAN_FEATURE: LazyLock<Regex> =
    LazyLock::new(|| re(r"feature ((?:\d{3}|standalone)-[\w-]+)"));
static PLAN_TASK: LazyLock<Regex> = LazyLock::new(|| re(r"\btask ([ST]\d+[a-z]?)\b"));
// The bundle a plan review's prompt names (`plan`'s `bundle.rs`): `plan-<feature>-T88-<8 hex>` of one task's section,
// `plan-<feature>-blocks-T09-T23-<8 hex>` of changed blocks, `...-blocks-plan-<8 hex>` where no block is a task's.
static PLAN_BUNDLE: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"/plan-(?:\d{3}|standalone)-[\w-]+?-(?:blocks-)?([ST]\d+[a-z]?(?:-[ST]\d+[a-z]?)*|plan)-[0-9a-f]{8}/",
    )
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
fn transcript_of(p: &Pass, index: &mut Transcripts) -> Option<PathBuf> {
    Some(text(p, "agent"))
        .filter(|a| !a.is_empty())
        .and_then(|a| index.find(a))
}

// The row to add by hand: what was measured filled in, the judgment cells left for the session (`?`).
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

// A check-wave unit's transcript, none for a pass with no agent ([`Transcripts::wave`]).
fn wave_transcript(p: &Pass, index: &mut Transcripts) -> Option<PathBuf> {
    Some(text(p, "agent"))
        .filter(|a| !a.is_empty())
        .and_then(|a| index.wave(a))
}

// A wave unit's reply and label from its run's journal: the last result line naming the agent, its `text` and `label` where the
// unit returned structured output (`{label, verdict, text}`, the label its bundle's name), the result itself where it returned
// text. The transcript cannot be used, because it ends in the `StructuredOutput` call and holds no reply.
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

// The session directory the pass's agent ran under, "" where it has no transcript: a hand-dispatched agent's
// `<session>/subagents/agent-<id>.jsonl`, a check-wave unit's `<session>/subagents/workflows/<run>/agent-<id>.jsonl`.
#[must_use]
pub(super) fn session_of(p: &Pass, index: &mut Transcripts) -> String {
    let name = |d: Option<&Path>| {
        d.and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
    };
    match transcript_of(p, index) {
        Some(t) => name(t.ancestors().nth(2)),
        None => wave_transcript(p, index).and_then(|t| name(t.ancestors().nth(4))),
    }
    .unwrap_or_default()
}

// The place cell of a plan review's row: its feature and each task it judged, with the kind its task line is tagged (`untagged`
// where it has none). None for any other pass, or where the prompt names neither a bundle nor a task. The first 80 characters of
// the subject, which other rows take, would not do, because they often end before the task's name, and what the reviews catch by
// kind of task is read from this cell. The tasks are read off the bundle's name in the whole prompt, since a block review's subject
// names none, else off the first task that the subject or the prompt names.
//
// Two readers go by the form: the landing's `rows_filed.rs` finds a row's task by `feature <dir>, task <id>`, and the calibration
// ties a `[regresses: ]` mark to `<number> <id>`.
//
// # Errors
//
// Where the transcript's first lines cannot be read as a prompt (`trace::prompt_in`).
fn plan_place(p: &Pass, transcript: Option<&Path>, repo: &Path) -> Result<Option<String>, String> {
    let subject = text(p, "subject");
    let by = text(p, "check");
    if !by.starts_with("spec-fidelity") && !["plan-review", "rule-check"].contains(&by) {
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
            // where the task stands now (`make task-move`): its line, and so its kind, moved with it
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

// The row written for a pass from the record alone, with nothing asked of the session but where it recorded what it did: the
// verdict and first line come from the agent's own reply, the class is `nothing` where the reply is clean or gives no verdict, and the acted-on cell
// names that place.
//
// # Errors
//
// Where the pass has no check, wall or tokens, or [`plan_place`] fails.
// PROCESS: HOUSE_STYLE_CORRECTED.tool_writes_corrected
// PROCESS: CHECK_PASS_OWES_LEDGER_ROW.row_from_reply
pub(super) fn filled_row(
    p: &Pass,
    place: &str,
    index: &mut Transcripts,
    repo: &Path,
) -> Result<String, String> {
    // a check-wave unit's reply and place from its run's journal, a hand-dispatched agent's from its transcript
    let hand = transcript_of(p, index);
    let reviewed = plan_place(p, hand.as_deref(), repo)?;
    let wave = hand
        .is_none()
        .then(|| wave_transcript(p, index))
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
            let lead = ln.trim_start_matches(karo_text::py_text::is_space);
            !strip(ln).is_empty() && !lead.starts_with('#') && !lead.starts_with("```")
        })
        .map_or("", |ln| ln.trim_matches([' ', '-', '*', '#']));
    // the reply's words in the house style, before the cut; the ledger is Markdown, so a quotation the prose rule holds, straight
    // quotes among them, keeps its own words
    let first = if first.is_empty() {
        "-".to_owned()
    } else {
        karo_hooks::guards::house_style_hooks::americanize(first)
    };
    let subject = text(p, "subject");
    let place_cell = reviewed
        .or(label)
        .or_else(|| group(&BUNDLE, subject))
        .unwrap_or_else(|| head(if subject.is_empty() { "?" } else { subject }, 80).to_owned());
    // a pass that gave no verdict found nothing either
    let nothing = karo_records::ledger::clean(&verdict) || verdict == NO_VERDICT;
    let cells = [
        field(p, "date").unwrap_or("?").to_owned(),
        required(p, "check")?.to_owned(),
        place_cell,
        verdict,
        head(&first, 110).to_owned(),
        if nothing { "nothing" } else { "judgment" }.to_owned(),
        "-".to_owned(),
        format!("{FILLED} {place} records"),
        required(p, "wall")?.to_owned(),
        required(p, "tokens")?.to_owned(),
    ];
    Ok(row_of(&cells))
}

// Whether a record's date is the pass's: none and null are equal, a string is its own text.
fn same(value: Option<&Value>, date: Option<&str>) -> bool {
    match (value, date) {
        (None | Some(Value::Null), None) => true,
        (Some(Value::String(s)), Some(d)) => s == d,
        _ => false,
    }
}

// An object's field, none where it lacks one; an error where the value is no object.
fn get<'a>(value: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    value
        .as_object()
        .map(|m| m.get(key))
        .ok_or_else(|| format!("AttributeError: {value} has no attribute 'get'"))
}

// The value, or `empty` where it is missing or falsy; borrowed, since a record's whole `tasks` is too large to copy for each pass.
fn or_empty<'a>(value: Option<&'a Value>, empty: &'a Value) -> &'a Value {
    value
        .filter(|v| !karo_text::pyjson::falsy(Some(v)))
        .unwrap_or(empty)
}

// Whether the review record of the pass's feature holds a verdict for its task (for a block review, for a block) dated the
// pass's day. The record is asked because a reply's words vary, and one that says only "I recorded it" quotes nothing.
//
// # Errors
//
// Where a part of the record that should be an object is something else.
pub fn in_the_record(p: &Pass, repo: &Path) -> Result<bool, String> {
    Records::default().holds(p, repo)
}

// Each feature's review record, read once a run, since many owed plan reviews can ask the same one; none where it is
// unreadable or not JSON.
#[derive(Default)]
pub(super) struct Records(HashMap<PathBuf, Option<Value>>);

impl Records {
    // [`in_the_record`], each record read once.
    fn holds(&mut self, p: &Pass, repo: &Path) -> Result<bool, String> {
        let Some(feature) = group(&PLAN_FEATURE, text(p, "subject")) else {
            return Ok(false);
        };
        // a moved task's record stands in its successor, under its new id (`make task-move`)
        let (feature, task) = match group(&PLAN_TASK, text(p, "subject")) {
            Some(task) => {
                let (feature, task) = super::left::moved(repo, feature, task);
                (feature, Some(task))
            }
            None => (feature, None),
        };
        let path = review_record::path(&karo_gate_core::spec_dir::dir(repo, &feature));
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
        // a closed task's entry may stand in the review's archived parts: read there where the live record has none
        let entry = get(tasks, task)?.cloned().unwrap_or_else(|| {
            let d = karo_gate_core::spec_dir::dir(repo, feature);
            let parts = karo_records::features::archive::review(
                &karo_records::features::archive::files(&d),
                review_record::text(&d),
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

// The row of each owed plan review that recorded its verdict. One that recorded nothing gets no row here, since the row would name
// a record that is not there.
//
// # Errors
//
// Where [`in_the_record`] or [`filled_row`] fails.
pub(super) fn plan_review_rows(
    owed: &[Pass],
    index: &mut Transcripts,
    repo: &Path,
) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for p in owed {
        if recorded_plan_review(p, index, repo)? {
            out.push(filled_row(p, PLAN_WHERE, index, repo)?);
        }
    }
    Ok(out)
}

// Whether `p` is a plan review whose reply shows that `make plan-verdict` recorded it, or whose record holds it.
// `--write-plan-reviews` writes the row of such a pass, and every route that files work runs that itself (a hand-in, `make
// file-staged`, `make land-tooling`).
//
// # Errors
//
// Where [`in_the_record`] fails.
pub(super) fn recorded_plan_review(
    p: &Pass,
    index: &mut Transcripts,
    repo: &Path,
) -> Result<bool, String> {
    if !text(p, "subject").starts_with(PLAN_REVIEW) {
        return Ok(false);
    }
    recorded_in(p, transcript_of(p, index), repo)
}

// [`recorded_plan_review`], with the reply's reading and each record kept for the run, so that a commit's notice does not read
// every owed review's reply again.
//
// # Errors
//
// As [`recorded_plan_review`].
pub(super) fn recorded_plan_review_in(
    p: &Pass,
    (index, records): (&mut Transcripts, &mut Records),
    repo: &Path,
) -> Result<bool, String> {
    if !text(p, "subject").starts_with(PLAN_REVIEW) {
        return Ok(false);
    }
    // the reading is kept with the transcript's cost while the transcript is unchanged; where none is kept, the reply is read and
    // the reading kept for the next run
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
