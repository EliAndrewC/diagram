// A record check's round on a page or pop-up: its dispatch recorded and counted, its launch and its return; and an edit of the page while
// its checks run, refused.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Map, Value};

use super::arbiter;
use super::project::Blocks;
use super::reply;
use super::{array_mut, git_stdout, map_mut, name_of, text};
use karo_base::sha256;
use karo_os::sha1;
use karo_text::pyjson::falsy;

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.page_frozen
// The checks whose subject is a question page or a pop-up, and so freeze it while they run.
pub const PAGE_CHECKS: &[&str] = &[
    "quote-check",
    "record-format",
    "source-reader",
    "intro-check",
    "record-style",
    "translation-check",
    "modal-form",
    "modal-research",
    "modal-depiction",
];
// What the guard on a round says where its search finds an old value still standing: `make spec-cycle` tells that refusal from any other by it.
pub const STALE: &str = "still carries the OLD value";
// Rounds a check may have on one subject before the round arbiter rules. The count follows its unit whatever feature is active, or the
// rounds of one unit spread over several features would never reach it.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped
pub const ROUND_CAP: u64 = 2;
// PROCESS: CHECKS_DECIDE_THEN_FREEZE.silent_check_closed
// A check still running this long after its dispatch is reported stale and may be closed by hand.
const STALE_S: f64 = 90.0 * 60.0;
// PROCESS: CHECKS_DECIDE_THEN_FREEZE.page_frozen
// A dispatch recorded at `PreToolUse` and never launched stops counting after this.
const PENDING_S: f64 = 120.0;
// PROCESS: CHECKS_DECIDE_THEN_FREEZE.page_frozen
// A `check-wave` unit's dispatch waits longer for its agent, since a long wave queues behind the workflow's cap on agents at once. A
// guess.
// PROCESS: AGENT_WAVE_THROUGH_WORKFLOW.wave_dispatch_waits
const WAVE_PENDING_S: f64 = 30.0 * 60.0;
// How long after its dispatch a `check-wave` row still waits for an agent to pair (`pair_wave`), pending or returned with no reply. A
// guess: the queue above plus the longest wave agent's run, about 10 minutes, many times over. Without a bound, a row returned empty
// would wait forever, and every agent's stop would read and rewrite the whole state for it. A reply later than this is not paired: its
// round is not counted and its blocks are not booked as the row's edits, as for any agent no row names.
// PROCESS: AGENT_WAVE_THROUGH_WORKFLOW.wave_dispatch_waits
const WAVE_WAIT_S: f64 = 6.0 * 3600.0;

// Whether a wave row in `state`, with or without a `reply`, dispatched at `t`, still waits for an agent at `now`.
#[must_use]
pub fn wave_waits(state: &str, reply: bool, t: f64, now: f64) -> bool {
    (state == "pending" || (state == "returned" && !reply)) && now - t < WAVE_WAIT_S
}
// The checks that one `modal-research` dispatch answers.
const RESEARCH_UNITS: [&str; 3] = ["modal-accuracy", "modal-references", "modal-gaps"];
// How much of a dropped block's words a later block must carry to be that block back.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.reversal_tripped
const SIMILAR: f64 = 0.6;

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static UNIT: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^unit: (\S+?):(\S.*?) \S+$"));
static UNIT_FP: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^unit: (\S+?:\S.*?) (\S+)$"));
static Q: LazyLock<Regex> = LazyLock::new(|| re(r"^\b(\d{4})(?:[.#-]|$)"));
static PAGE: LazyLock<Regex> = LazyLock::new(|| re(r"research/questions/(\d{4})-[^/]*\.html$"));
static NOTES_PAGE: LazyLock<Regex> =
    LazyLock::new(|| re(r"research/questions/(\d{4})-[^/]*\.notes\.html$"));
static NOTES: LazyLock<Regex> =
    LazyLock::new(|| re(r"ONLY the notes (.+?) and the blocks that carry them"));
static MODAL: LazyLock<Regex> =
    LazyLock::new(|| re(r"interactive/assets/modals/((?:sheet|hamlet|choice)/[^/]+)\.md$"));
static SOURCE_BUNDLE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^# Check bundle - source \S+"));
static UNIT_NOTE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^unit: [\w-]+:\d{4}(?:\.drawing)?#(\S+) \S+$"));
static BATCH: LazyLock<Regex> = LazyLock::new(|| re(r"^batch-\d+$"));
static OWED_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^owed: (.+)$"));
static UNIT_LINE: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^unit: "));
static SENTENCE: LazyLock<Regex> = LazyLock::new(|| re(r"(?<=[.!?])\s+"));
static WORD: LazyLock<Regex> = LazyLock::new(|| re(r"[a-z0-9]+"));
static GEN: LazyLock<Regex> = LazyLock::new(|| {
    re(
        r"\.(svg|json|jsonl|png|webp)$|^specs/|^dev/(run-log|perf-log|bypass-log|idle-log)/|^pool/.*\.notes\.md$",
    )
});
static SAFE_NAME: LazyLock<Regex> = LazyLock::new(|| re(r"[^A-Za-z0-9_-]"));

// `0105.drawing#note` -> `q:0105`; `sheet/bath` -> `modal:sheet/bath`; "" for a tail that names neither.
#[must_use]
pub fn subject_of_unit(tail: &str) -> String {
    let q = Q.captures(tail).ok().flatten().map(|c| c[1].to_owned());
    if tail.contains('/') && q.is_none() {
        return format!("modal:{tail}");
    }
    q.map_or_else(String::new, |n| format!("q:{n}"))
}

// The subjects a bundle's `unit:` lines name, sorted.
#[must_use]
pub fn subjects_of_manifest(text_of: &str) -> Vec<String> {
    let set: BTreeSet<String> = UNIT
        .captures_iter(text_of)
        .map_while(Result::ok)
        .map(|c| subject_of_unit(&c[2]))
        .filter(|s| !s.is_empty())
        .collect();
    set.into_iter().collect()
}

// The subject a file belongs to: a question's page, drawing page or notes; a pop-up's `.md` file.
#[must_use]
pub fn subject_of_path(path: &str) -> String {
    let p = path.replace(std::path::MAIN_SEPARATOR, "/");
    if let Some(c) = PAGE
        .captures(&p)
        .ok()
        .flatten()
        .or_else(|| NOTES_PAGE.captures(&p).ok().flatten())
    {
        return format!("q:{}", &c[1]);
    }
    MODAL
        .captures(&p)
        .ok()
        .flatten()
        .map_or_else(String::new, |c| format!("modal:{}", &c[1]))
}

// The notes a note-scoped bundle reads; empty for a bundle of the whole page. A source's bundle reads the notes its `unit:` lines name.
#[must_use]
pub fn notes_of_manifest(text_of: &str) -> BTreeSet<String> {
    let named: BTreeSet<String> = NOTES
        .captures_iter(text_of)
        .map_while(Result::ok)
        .flat_map(|c| {
            c[1].split(',')
                .map(|n| n.trim().to_owned())
                .collect::<Vec<_>>()
        })
        .filter(|n| !n.is_empty())
        .collect();
    if !named.is_empty() || !SOURCE_BUNDLE.is_match(text_of).unwrap_or(false) {
        return named;
    }
    UNIT_NOTE
        .captures_iter(text_of)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect()
}

pub(crate) fn t_of(d: &Value) -> f64 {
    d.get("t").and_then(Value::as_f64).unwrap_or(0.0)
}

fn wave_of(d: &Value) -> bool {
    !falsy(d.get("wave"))
}

fn live(d: &Value, now: f64) -> bool {
    text(d, "state") != "pending"
        || now - t_of(d)
            < if wave_of(d) {
                WAVE_PENDING_S
            } else {
                PENDING_S
            }
}

fn dispatches(state: &Value) -> Vec<&Value> {
    state
        .get("dispatches")
        .and_then(Value::as_object)
        .into_iter()
        .flat_map(Map::values)
        .collect()
}

fn subjects_of(d: &Value) -> Vec<String> {
    d.get("subjects")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect()
}

fn has_subject(d: &Value, subject: &str) -> bool {
    subjects_of(d).iter().any(|s| s == subject)
}

// The dispatches on `subject` that are running, or pending and still within their wait.
#[must_use]
pub fn running<'a>(state: &'a Value, subject: &str, now: f64) -> Vec<&'a Value> {
    dispatches(state)
        .into_iter()
        .filter(|d| {
            has_subject(d, subject)
                && matches!(text(d, "state"), "running" | "pending")
                && live(d, now)
        })
        .collect()
}

// The dispatches of the subject's current round: dispatched and not yet answered.
#[must_use]
pub fn open_round<'a>(state: &'a Value, subject: &str, now: f64) -> Vec<&'a Value> {
    dispatches(state)
        .into_iter()
        .filter(|d| has_subject(d, subject) && text(d, "state") != "answered" && live(d, now))
        .collect()
}

fn collapsed(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

// A workflow dispatch's key: its collapsed prompt's sha256, 16 hex digits.
#[must_use]
pub fn wave_key(t: &str) -> String {
    sha256::hex(collapsed(t).as_bytes())
        .chars()
        .take(16)
        .collect()
}

// A workflow agent's task text, whitespace collapsed: its first three user messages, each with the harness's frame line taken off
// (`karo_base::harness`).
fn task_texts(transcript: &str) -> Vec<String> {
    let mut out = Vec::new();
    let Some(lines) = reply::read_lossy(Path::new(transcript)) else {
        return out;
    };
    for raw in karo_text::py_text::py_lines(&lines) {
        let Ok(line) = serde_json::from_str::<Value>(raw) else {
            continue;
        };
        let msg = line.get("message").unwrap_or(&Value::Null);
        if text(msg, "role") != "user" {
            continue;
        }
        out.push(collapsed(&karo_base::harness::task_text(&message_text(
            msg.get("content"),
        ))));
        if out.len() >= 3 {
            break;
        }
    }
    out
}

fn message_text(content: Option<&Value>) -> String {
    match content {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(parts)) => parts
            .iter()
            .filter(|p| p.is_object())
            .map(|p| p.get("text").and_then(Value::as_str).unwrap_or(""))
            .collect::<Vec<_>>()
            .join(" "),
        _ => String::new(),
    }
}

fn prefix_hash(t: &str, n: usize) -> String {
    let prefix: String = t.chars().take(n).collect();
    sha256::hex(prefix.as_bytes()).chars().take(16).collect()
}

// Pairs a workflow agent that no `PostToolUse` gave an id to with the wave dispatch whose prompt opens its task text, and marks that
// dispatch running.
pub fn pair_wave(state: &mut Value, agent_id: &str, transcript: &str, now: f64) {
    if agent_id.is_empty() || dispatches(state).iter().any(|d| text(d, "aid") == agent_id) {
        return;
    }
    let texts = task_texts(transcript);
    let ds = map_mut(state, "dispatches");
    let mut hits: Vec<(String, u64, bool, f64)> = ds
        .iter()
        .filter(|(_, d)| {
            !falsy(d.get("wave"))
                && texts.iter().any(|t| {
                    prefix_hash(
                        t,
                        usize::try_from(d.get("wave_len").and_then(Value::as_u64).unwrap_or(0))
                            .unwrap_or(0),
                    ) == text(d, "wave")
                })
        })
        .map(|(id, d)| {
            (
                id.clone(),
                d.get("wave_len").and_then(Value::as_u64).unwrap_or(0),
                text(d, "state") != "pending",
                t_of(d),
            )
        })
        .collect();
    hits.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)).then(a.3.total_cmp(&b.3)));
    let Some(tid) = hits.into_iter().map(|h| h.0).find(|tid| {
        let d = &ds[tid];
        wave_waits(text(d, "state"), !falsy(d.get("reply")), t_of(d), now)
    }) else {
        return;
    };
    ds[&tid]["aid"] = json!(agent_id);
    ds[&tid]["state"] = json!("running");
    // No `PostToolUse` launches a wave's row, so its reading marks are applied here; without them the sentences and notes it read would
    // count as unread at the next round. The marks of every row of the run are applied at the run's first return: applied at each row's
    // own, a row's reset of its fresh round's edits would wipe the edits a sibling had recorded there, which the freeze reads.
    let run: Vec<String> = ds
        .iter()
        .filter(|(k, d)| same_run(k, &tid) && d.get("marks").is_some())
        .map(|(k, _)| k.clone())
        .collect();
    for k in run {
        let mut d = state["dispatches"][&k]
            .as_object()
            .cloned()
            .unwrap_or_default();
        apply_marks(state, &mut d);
        state["dispatches"][&k] = Value::Object(d);
    }
}

// The EDIT blocks that the returned and unanswered dispatches proposed for `subject`, read from their kept replies: every block of a
// dispatch on the subject, and another's blocks on the subject's own page.
fn returned_edits(state: &Value, subject: &str) -> Vec<Value> {
    let names_page = |d: &Value| {
        let files = d.get("edited").and_then(Value::as_array);
        let mut paths = files.into_iter().flatten().filter_map(Value::as_str);
        paths.any(|p| subject_of_path(p) == subject)
    };
    dispatches(state)
        .into_iter()
        .filter(|d| text(d, "state") == "returned" && (has_subject(d, subject) || names_page(d)))
        .flat_map(|d| {
            let own = has_subject(d, subject);
            reply::blocks(&reply::reply_file(text(d, "reply")))
                .into_iter()
                .filter(move |(p, _, _)| own || subject_of_path(p) == subject)
        })
        .map(|(p, o, n)| json!([p, o, n]))
        .collect()
}

// The pages the EDIT blocks of `reply_text` name.
pub(crate) fn block_pages(reply_text: &str) -> Vec<String> {
    let pages: BTreeSet<String> = reply::blocks(reply_text)
        .iter()
        .map(|(path, _, _)| subject_of_path(path))
        .filter(|s| !s.is_empty())
        .collect();
    pages.into_iter().collect()
}

// The pages whose edits and flags a launch of call `tid` or a return of agent `aid` may change: its own rows', or, for an agent no row
// names yet, every wave row's that [`pair_wave`] could give it or whose marks it could apply.
pub(crate) fn touched(state: &Value, tid: &str, aid: &str) -> Vec<String> {
    let rows = state.get("dispatches").and_then(Value::as_object);
    let rows: Vec<(&String, &Value)> = rows.into_iter().flatten().collect();
    let own = |(k, d): &&(&String, &Value)| *k == tid || (!aid.is_empty() && text(d, "aid") == aid);
    let mut of: Vec<&Value> = rows.iter().filter(own).map(|(_, d)| *d).collect();
    if of.is_empty() {
        let waits = |d: &&Value| wave_of(d) && (falsy(d.get("reply")) || d.get("marks").is_some());
        of = rows.iter().map(|(_, d)| *d).filter(waits).collect();
    }
    of.into_iter().flat_map(subjects_of).collect()
}

// Whether two wave rows were dispatched by one `check-wave` run: a row is `wave:<run>:<tag>`, the run its Workflow call's id.
fn same_run(a: &str, b: &str) -> bool {
    let run = |t: &str| t.match_indices(':').nth(1).map(|(i, _)| t[..i].to_owned());
    a == b || run(a).is_some_and(|r| run(b) == Some(r))
}

// Drops the dispatches of a refused `check-wave` run: it launches nothing, so none of them may freeze a page.
// PROCESS: AGENT_WAVE_THROUGH_WORKFLOW.units_guarded
pub fn drop_run(cwd: &str, prefix: &str) {
    let Some(path) = super::state_path(cwd).filter(|p| p.is_file()) else {
        return;
    };
    let Some(held) = super::locked(&path) else {
        return;
    };
    let mut state = super::load(&path);
    if let Some(ds) = state.get_mut("dispatches").and_then(Value::as_object_mut) {
        ds.retain(|t, _| !t.starts_with(prefix));
    }
    let _ = super::store::save_state(&path, &mut state, karo_os::iso::now());
    drop(held);
}

fn notes_list(d: &Value) -> Vec<String> {
    d.get("notes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect()
}

fn disjoint_wave(
    state: &Value,
    check: &str,
    subject: &str,
    notes: &BTreeSet<String>,
    now: f64,
) -> bool {
    let flying: Vec<&Value> = open_round(state, subject, now)
        .into_iter()
        .filter(|d| text(d, "check") == check)
        .collect();
    !notes.is_empty()
        && !flying.is_empty()
        && flying.iter().all(|d| {
            let n = notes_list(d);
            !n.is_empty() && n.iter().all(|x| !notes.contains(x))
        })
}

fn fresh_reading(state: &Value, unit: &str, notes: &BTreeSet<String>) -> bool {
    let read = state
        .get("notes_read")
        .and_then(|m| m.get(unit))
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect::<Vec<_>>()
        });
    let (check, subject) = unit.split_once('|').unwrap_or((unit, ""));
    let flying: Vec<String> = dispatches(state)
        .into_iter()
        .filter(|d| {
            text(d, "check") == check
                && has_subject(d, subject)
                && matches!(text(d, "state"), "pending" | "running")
        })
        .flat_map(|d| {
            let n = notes_list(d);
            if n.is_empty() {
                vec!["*".to_owned()]
            } else {
                n
            }
        })
        .collect();
    let read = match read {
        None if !flying.is_empty() => Some(flying),
        Some(mut r) => {
            r.extend(flying);
            Some(r)
        }
        None => None,
    };
    !notes.is_empty()
        && read.is_some_and(|r| !r.iter().any(|x| x == "*") && r.iter().all(|x| !notes.contains(x)))
}

// A subject's visible sentences, whitespace collapsed.
#[must_use]
pub fn sentences(blocks: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for b in blocks {
        let flat = collapsed(b);
        let mut last = 0;
        for m in SENTENCE.find_iter(&flat).map_while(Result::ok) {
            out.push(flat[last..m.start()].to_owned());
            last = m.end();
        }
        out.push(flat[last..].to_owned());
    }
    out.retain(|s| !s.is_empty());
    out
}

fn sentence_key(s: &str) -> String {
    sha1::hex(s.as_bytes()).chars().take(12).collect()
}

// The collapsed sentences of the EDIT blocks recorded for `unit` (its check's own proposals on its subject).
fn edit_sentences(state: &Value, unit: &str) -> Vec<String> {
    let edits: Vec<String> = state
        .get("own_edits")
        .and_then(|m| m.get(unit))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|n| n.as_str().map(str::to_owned))
        .collect();
    sentences(&edits)
}

// Whether sentence `s` carries an EDIT's words: one of the EDIT's sentences inside `s`, or `s` inside one, since an EDIT replaces a span
// inside a sentence as often as whole sentences.
fn from_edits(s: &str, edits: &[String]) -> bool {
    edits
        .iter()
        .any(|e| s.contains(e.as_str()) || e.contains(s))
}

// Whether this round is a first look and no repeat: every sentence the check has not read came from another check's EDITs on the subject,
// and none from its own. Text the session wrote by hand between rounds, such as its own fix of a finding that came with no EDIT, is the
// fix loop, so a round over it is a repeat and counts toward the cap.
fn first_look(state: &Value, unit: &str, current: &[String]) -> bool {
    let seen: BTreeSet<String> = state
        .get("seen")
        .and_then(|m| m.get(unit))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect();
    if seen.is_empty() {
        return false;
    }
    let unseen: Vec<&String> = current
        .iter()
        .filter(|s| !seen.contains(&sentence_key(s)))
        .collect();
    let (check, subject) = unit.split_once('|').unwrap_or((unit, ""));
    let own = edit_sentences(state, unit);
    let others: Vec<String> = state
        .get("own_edits")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter(|(k, _)| {
            k.split_once('|')
                .is_some_and(|(c, s)| c != check && s == subject)
        })
        .flat_map(|(k, _)| edit_sentences(state, k))
        .collect();
    !unseen.is_empty()
        && !unseen.iter().any(|s| from_edits(s, &own))
        && unseen.iter().all(|s| from_edits(s, &others))
}

// The bundle a split bundle's `batch-N/MANIFEST.md` belongs to, or "".
#[must_use]
pub fn batch_root(manifest: &str) -> String {
    let parent = Path::new(manifest)
        .parent()
        .unwrap_or_else(|| Path::new(""));
    if BATCH.is_match(&name_of(parent)).unwrap_or(false) {
        parent
            .parent()
            .map_or_else(String::new, |p| p.to_string_lossy().into_owned())
    } else {
        String::new()
    }
}

// What a dispatch needs beyond the state: who asks which check on what bundle, the clone, and the escapes taken.
pub struct Dispatch<'a> {
    pub tid: &'a str,
    pub check: &'a str,
    pub manifest: &'a str,
    pub text: &'a str,
    pub now: f64,
    pub root: Option<&'a Path>,
    pub freeze_ok: bool,
    pub arbiter_ok: bool,
    // What each subject's page holds now, as the project's program gave it.
    pub blocks: &'a Blocks,
    // The asking session and builder (the payload's `session_id`, `agent_id`): a reversal holds only its own author's dispatches.
    pub who: arbiter::Who<'a>,
}

// Each subject as it stands before the dispatch counts: whether the dispatch goes with one of the same check already in the round
// (another batch of its bundle, or a reading of other notes), and the sentences its check reads now.
struct SubjectView {
    sibling: BTreeMap<String, bool>,
    current: BTreeMap<String, Vec<String>>,
}

fn view(
    state: &Value,
    ask: &Dispatch,
    subjects: &[String],
    notes: &BTreeSet<String>,
) -> SubjectView {
    let now = |s: &String| ask.blocks.get(s).map_or_else(Vec::new, |b| sentences(b));
    let current = match ask.root {
        Some(_) => subjects.iter().map(|s| (s.clone(), now(s))).collect(),
        None => BTreeMap::new(),
    };
    let root_of = batch_root(ask.manifest);
    let sibling = subjects
        .iter()
        .map(|s| {
            let same_batch = !root_of.is_empty()
                && open_round(state, s, ask.now).iter().any(|d| {
                    text(d, "check") == ask.check && batch_root(text(d, "manifest")) == root_of
                });
            (
                s.clone(),
                same_batch || disjoint_wave(state, ask.check, s, notes, ask.now),
            )
        })
        .collect();
    SubjectView { sibling, current }
}

fn repeat(
    state: &Value,
    unit: &str,
    notes: &BTreeSet<String>,
    cur: &[String],
    sibling: bool,
) -> bool {
    !sibling && !fresh_reading(state, unit, notes) && !first_look(state, unit, cur)
}

// Records a check's dispatch, or says why it is refused.
pub fn dispatch(state: &mut Value, ask: &Dispatch) -> String {
    let subjects = if PAGE_CHECKS.contains(&ask.check) {
        subjects_of_manifest(ask.text)
    } else {
        Vec::new()
    };
    let notes = notes_of_manifest(ask.text);
    if let Some(root) = ask.root.filter(|_| !ask.arbiter_ok) {
        let held = arbiter::blocking_for(root, "", ask.who);
        if !held.is_empty() {
            return arbiter::refusal_unbatched(&held, root);
        }
    }
    let v = view(state, ask, &subjects, &notes);
    for s in &subjects {
        let check_ok = ask.freeze_ok || v.sibling[s];
        // PROCESS: CHECKS_DECIDE_THEN_FREEZE.round_not_resent
        let same = !check_ok
            && open_round(state, s, ask.now)
                .iter()
                .any(|d| text(d, "check") == ask.check && text(d, "state") != "pending");
        if same
            && running(state, s, ask.now)
                .iter()
                .any(|d| text(d, "state") == "running")
        {
            return format!(
                "`{}` is already in {s}'s round and that round has a check still running - all of a round's checks return, their edits go in in one pass, then the page is checked once",
                ask.check
            );
        }
        let unit = format!("{}|{s}", ask.check);
        let n = map_mut(state, "rounds")
            .get(&unit)
            .and_then(Value::as_u64)
            .unwrap_or(0);
        if let Some(root) = ask.root.filter(|_| !ask.arbiter_ok) {
            let cur = v.current.get(s).map_or(&[][..], Vec::as_slice);
            if repeat(state, &unit, &notes, cur, v.sibling[s]) {
                let why = cap_refusal(state, ask, root, s, n);
                if !why.is_empty() {
                    return why;
                }
            }
        }
    }
    let (counted, marks) = counted_and_marks(state, ask, &subjects, &notes, &v);
    let mut row = Map::new();
    row.insert("check".to_owned(), json!(ask.check));
    row.insert("subjects".to_owned(), json!(subjects));
    row.insert("manifest".to_owned(), json!(ask.manifest));
    row.insert("t".to_owned(), json!(ask.now));
    if let Some(root) = ask.root {
        row.insert("tree".to_owned(), json!(root.to_string_lossy()));
    }
    row.insert("state".to_owned(), json!("pending"));
    row.insert("counted".to_owned(), json!(counted));
    row.insert("marks".to_owned(), marks);
    let owed: Vec<String> = OWED_LINE
        .captures_iter(ask.text)
        .map_while(Result::ok)
        .map(|c| c[1].to_owned())
        .collect();
    row.insert("owed".to_owned(), json!(owed));
    row.insert("notes".to_owned(), json!(notes.iter().collect::<Vec<_>>()));
    row.insert(
        "prewrite".to_owned(),
        json!(ask.check == "source-reader" && !UNIT_LINE.is_match(ask.text).unwrap_or(false)),
    );
    map_mut(state, "dispatches").insert(ask.tid.to_owned(), Value::Object(row));
    String::new()
}

fn counted_and_marks(
    state: &mut Value,
    ask: &Dispatch,
    subjects: &[String],
    notes: &BTreeSet<String>,
    v: &SubjectView,
) -> (Vec<String>, Value) {
    let mut counted = Vec::new();
    let mut fresh = Vec::new();
    let mut seen = Map::new();
    let mut read = Map::new();
    // Asked once a dispatch, not once a subject: it runs git while the state's lock is held.
    let batch = json!(batch_of(ask.root.filter(|_| !subjects.is_empty())));
    for s in subjects {
        if open_round(state, s, ask.now).is_empty() {
            fresh.push(s.clone());
        }
        let unit = format!("{}|{s}", ask.check);
        let cur = v.current.get(s).map_or(&[][..], Vec::as_slice);
        if repeat(state, &unit, notes, cur, v.sibling[s]) {
            counted.push(unit.clone());
        }
        map_mut(state, "round_batch").insert(unit.clone(), batch.clone());
        if let Some(words) = v.current.get(s) {
            let keys: BTreeSet<String> = words.iter().map(|x| sentence_key(x)).collect();
            seen.insert(unit.clone(), json!(keys));
        }
        let names: BTreeSet<String> = if notes.is_empty() {
            BTreeSet::from(["*".to_owned()])
        } else {
            notes.clone()
        };
        read.insert(unit, json!(names));
    }
    (counted, json!({"fresh": fresh, "seen": seen, "read": read}))
}

// Adds to `list` each of `keys` it does not hold.
pub(crate) fn extend_unique(list: &mut Vec<Value>, keys: Option<&Value>) {
    let items: Vec<Value> = keys.and_then(Value::as_array).cloned().unwrap_or_default();
    for k in items {
        if !list.contains(&k) {
            list.push(k);
        }
    }
}

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.round_edits_alone
// Applies a launched dispatch's reading marks, once: its fresh rounds' edits reset, the sentences it has now seen and the notes it has
// read added.
//
// A foreground check's launch is booked only when it returns, so its siblings may have returned before it: the reset keeps the blocks of
// every check returned on the page and not yet answered, and drops the earlier round's. The freeze refuses any block no longer listed
// (`freeze::edit_refusal`).
fn apply_marks(state: &mut Value, d: &mut Map<String, Value>) {
    let marks = d.shift_remove("marks").unwrap_or(Value::Null);
    for s in marks
        .get("fresh")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
    {
        let keep = returned_edits(state, s);
        array_mut(map_mut(state, "edits"), s).retain(|e| keep.contains(e));
    }
    for (unit, keys) in marks
        .get("seen")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        extend_unique(array_mut(map_mut(state, "seen"), unit), Some(keys));
    }
    for (unit, keys) in marks
        .get("read")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        extend_unique(array_mut(map_mut(state, "notes_read"), unit), Some(keys));
    }
}

// Records a dispatch's launch. A foreground check has already returned by its `PostToolUse`, so its reply is taken here from the tool's
// response.
pub fn launched(
    state: &mut Value,
    tid: &str,
    agent_id: &str,
    background: bool,
    reply_text: &str,
    keep: Option<&Path>,
) {
    let Some(mut d) = state
        .get("dispatches")
        .and_then(|m| m.get(tid))
        .and_then(Value::as_object)
        .cloned()
    else {
        return;
    };
    d.insert("aid".to_owned(), json!(agent_id));
    d.insert("state".to_owned(), json!("running"));
    apply_marks(state, &mut d);
    map_mut(state, "dispatches").insert(tid.to_owned(), Value::Object(d));
    if !background {
        returned(state, agent_id, reply_text, keep);
    }
}

// Records where agent `agent_id`'s transcript is on each of its dispatches (`transcript`), so that a later reader opens it without
// listing the session folders for it.
pub fn placed(state: &mut Value, agent_id: &str, transcript: &str) {
    if agent_id.is_empty() || transcript.is_empty() {
        return;
    }
    for d in map_mut(state, "dispatches").values_mut() {
        if text(d, "aid") == agent_id {
            d["transcript"] = json!(transcript);
        }
    }
}

// Adds the files `reply_text`'s EDIT blocks name to dispatch `d` (`edited`, empty where it has none), so that `make apply-edits` parses
// only the replies that edit its own files. A dispatch that holds a kept reply and no list stays without one: that reply's files are
// unknown, and a reader takes a dispatch with no list as one to read.
fn note_edited(d: &mut Value, reply_text: &str) {
    if d.get("edited").is_none() && !falsy(d.get("reply")) {
        return;
    }
    let mut files = d
        .get("edited")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for (path, _, _) in reply::blocks(reply_text) {
        if !files.contains(&json!(path)) {
            files.push(json!(path));
        }
    }
    d["edited"] = Value::Array(files);
}

fn safe_tid(tid: &str) -> String {
    SAFE_NAME.replace_all(tid, "_").into_owned()
}

// The directory of the checks' kept replies, beside the state at `path`.
#[must_use]
pub fn replies(path: &Path) -> PathBuf {
    path.with_file_name("check-replies")
}

// The file in `replies` that the reply of the dispatch `tid` is kept in, the first that held any text; it is there once the check has
// returned.
#[must_use]
pub fn reply_kept(replies: &Path, tid: &str) -> PathBuf {
    replies.join(format!("{}.md", safe_tid(tid)))
}

fn keep_reply(keep: &Path, tid: &str, reply_text: &str) -> Option<String> {
    let _ = std::fs::create_dir_all(keep);
    let file = reply_kept(keep, tid);
    std::fs::write(&file, reply_text).ok()?;
    Some(file.to_string_lossy().into_owned())
}

// Records a check's return: its state, its EDIT blocks on its subjects and, with `keep`, its reply kept for the round arbiter.
pub fn returned(state: &mut Value, agent_id: &str, reply_text: &str, keep: Option<&Path>) {
    let tids: Vec<String> = state
        .get("dispatches")
        .and_then(Value::as_object)
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();
    for tid in tids {
        let mut d = state["dispatches"][&tid].clone();
        let mine = text(&d, "aid") == agent_id;
        if mine && !reply_text.trim().is_empty() {
            note_edited(&mut d, reply_text);
        }
        if mine && keep.is_some() && !reply_text.is_empty() && falsy(d.get("reply")) {
            if let Some(kept) = keep.and_then(|k| keep_reply(k, &tid, reply_text)) {
                d["reply"] = json!(kept);
            }
        }
        if mine && !reply_text.trim().is_empty() && falsy(d.get("rounded")) {
            let counted: Vec<String> = d
                .get("counted")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect();
            let feature = text(state, "feature").to_owned();
            for unit in counted {
                // The feature its count began in, where its rounds are filed and ruled.
                let homes = map_mut(state, "round_home");
                if !feature.is_empty() && !homes.contains_key(&unit) {
                    homes.insert(unit.clone(), json!(feature));
                }
                let rounds = map_mut(state, "rounds");
                let n = rounds.get(&unit).and_then(Value::as_u64).unwrap_or(0);
                rounds.insert(unit, json!(n + 1));
            }
            d["rounded"] = json!(true);
        }
        if mine && text(&d, "state") == "running" {
            d["state"] = json!("returned");
            for (path, old, new) in reply::blocks(reply_text) {
                let subjects = subjects_of(&d);
                // A check bundled by source may edit a page that is none of its subjects: the freeze looks there for the block.
                let page = subject_of_path(&path);
                if !page.is_empty() && !subjects.contains(&page) {
                    array_mut(map_mut(state, "edits"), &page).push(json!([path, old, new]));
                }
                for s in subjects {
                    array_mut(map_mut(state, "edits"), &s).push(json!([path, old, new]));
                    let unit = format!("{}|{s}", text(&d, "check"));
                    array_mut(map_mut(state, "own_edits"), &unit).push(json!(new));
                }
            }
        }
        // Nothing reads a rounded dispatch's `counted` after this, so it is pruned to keep the state small. Its
        // `marks` were applied by its launch or its wave's pairing; any still here are stale and must never be applied.
        if let Some(m) = d.as_object_mut().filter(|m| !falsy(m.get("rounded"))) {
            m.shift_remove("counted");
            m.shift_remove("marks");
        }
        state["dispatches"][&tid] = d;
    }
}

fn answer_names(check: &str) -> Vec<String> {
    let mut names = vec![check.to_owned()];
    if RESEARCH_UNITS.contains(&check) {
        names.push("modal-research".to_owned());
    }
    names
}

// Closes the dispatches of `check` on any of `subjects`, and says how many it closed.
pub fn answered_count(state: &mut Value, check: &str, subjects: &[String]) -> usize {
    let names = answer_names(check);
    let mut n = 0;
    if let Some(ds) = state.get_mut("dispatches").and_then(Value::as_object_mut) {
        for d in ds.values_mut() {
            let name_hit = names.iter().any(|x| x == text(d, "check"))
                || text(d, "check") == "*"
                || check == "*";
            let overlap = subjects_of(d).iter().any(|s| subjects.contains(s));
            if name_hit && overlap && text(d, "state") != "answered" {
                d["state"] = json!("answered");
                n += 1;
            }
        }
    }
    n
}

// Closes, once answers are recorded for `check` on the units `slugs` (`rust/gate/crates/owed/src/record/owed/answers.rs`), the dispatches
// of that check on those units' subjects.
pub fn record_answer(root: &Path, check: &str, slugs: &[String]) {
    let Some(path) = super::state_path(&root.to_string_lossy()).filter(|p| p.is_file()) else {
        return;
    };
    let Some(held) = super::locked(&path) else {
        return;
    };
    let mut state = super::load(&path);
    let subjects: BTreeSet<String> = slugs
        .iter()
        .map(|slug| subject_of_unit(slug.rsplit_once(':').map_or(slug.as_str(), |(_, t)| t)))
        .filter(|s| !s.is_empty())
        .collect();
    let subjects: Vec<String> = subjects.into_iter().collect();
    if answered_count(&mut state, check, &subjects) > 0 {
        let _ = super::store::save_state(&path, &mut state, karo_os::iso::now());
    }
    drop(held);
}

mod cap;
use cap::cap_refusal;
#[cfg(test)]
use cap::record_store;
pub use cap::{batch_of, home_rulings, unit_rulings};
mod freeze;
#[cfg(test)]
pub(crate) use freeze::counted;
pub use freeze::{
    applied_pages, applied_refusal, applies_unread, apply_refusal, changed_lines,
    changed_lines_for, close_dispatches, dispatch_times, dispatches_since, edit_refusal,
    oscillation, taken_at, window, Closed,
};

#[cfg(test)]
mod tests;
