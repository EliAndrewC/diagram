// The owed list and the promise rulings: the two files the promise rules ([`super::promise`]) read, and their commands - `make
// owe`, `make owed`, `make owed-done`, `make wait-for`, `make promise-ruled`, `make stop-pass` ([`stop_pass`]) - with the replay that shows what the detection
// reads in a transcript, `l7r-guard --escalation promise-scan <transcript> <YYYY-MM-DD>`.
//
// Both files are in the clone's common git directory, one JSON line a row, so writing one is no tracked write and works while a
// landing's gate runs, which is when items are owed: `l7r-owed.jsonl` - `utc`, `at` (its seconds), `note`, `when`, `state`
// (`open` or `done`), `reminded` (the seconds it was last named by a held Stop), and once closed `done` and `done_note`; an
// item's id is its line number. `l7r-promises.jsonl` - `utc`, `ruling`, `promise`, `named`.
//
// Only a due item is named, since naming every open item at each Stop and prompt costs a turn and its text each time. An item is
// due once its `when` is a date, `YYYY-MM-DD` with an optional `THH:MM`, at or past ([`due`]), or a condition that holds
// (`wait_for`). A `when` that names an event in words is the session's to act on when the event comes - the hook cannot see it -
// and `make owed` lists it; a Stop never names it. A Stop is held over a due item only when it was written, or last named,
// [`HOLD_MINUTES`] or more ago - once an item an interval, never every turn of a long wait. The prompt's line ([`note`]) names
// the due items, holding nothing, or is one short count while none is due: a `UserPromptSubmit`'s output is read by the session,
// where a Stop's word holds the turn.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use super::promise::{boundary, detect, landing, parts, promises, read, Hit, Part};
use super::top_of;
use l7r_base::log;
use l7r_hooks::protocol::Reply;

use l7r_base::state::field;
#[cfg(test)]
pub(crate) use l7r_lane::owed_due::due;
use l7r_lane::owed_due::{due_or_held, stamp};
use l7r_lane::wait_for;
use l7r_lane_facts::wait_cond;
use l7r_records::features::{task_file, task_view};

// GUESS knob (no measurement yet; `L7R_OWED_HOLD_MINUTES` overrides): how long an open item stands before a Stop is held over it,
// and before it is named again. An hour is the order of a landing's gate, the wait most items are owed across.
// PROCESS: GM_ESCALATIONS_FILTERED.one_off_owed
const HOLD_MINUTES: u64 = 60;
// GUESS knob (`L7R_PROMISE_WAIT_MINUTES` overrides): how long a Stop passes for an `escalation-check` that is out over an open
// promise before the check is taken as lost. About five times the longest run of that check found, 110 s; most take about half a
// minute.
// PROCESS: GM_ESCALATIONS_FILTERED.standing_change_ruled
const WAIT_MINUTES: u64 = 10;
// CONVENTION: how many due items the prompt's note names before `and <n> more due`.
const NOTED: usize = 3;
// GUESS knob: how many significant words a promise's line shares with an open item's note and trigger for the item to hold it. A
// promise and the item that recorded it have been seen to share five.
// PROCESS: GM_ESCALATIONS_FILTERED.one_off_owed
const SHARED: usize = 3;
// CONVENTION: words of four letters or more that say nothing of what a promise is about.
const PLAIN: [&str; 24] = [
    "once",
    "that",
    "this",
    "then",
    "when",
    "with",
    "after",
    "will",
    "have",
    "been",
    "both",
    "from",
    "into",
    "there",
    "their",
    "them",
    "what",
    "which",
    "later",
    "afterwards",
    "each",
    "lands",
    "land",
    "main",
];
const RULINGS: [&str; 4] = ["ALREADY-ENFORCED", "EXTEND", "FILE", "NOT-ENFORCED"];

pub(crate) fn hold_minutes() -> u64 {
    let set = l7r_base::env::opt("L7R_OWED_HOLD_MINUTES");
    set.and_then(|v| v.parse().ok()).unwrap_or(HOLD_MINUTES)
}

pub(crate) fn wait_minutes() -> u64 {
    let set = l7r_base::env::opt("L7R_PROMISE_WAIT_MINUTES");
    set.and_then(|v| v.parse().ok()).unwrap_or(WAIT_MINUTES)
}

// Now, in seconds: a suite's `L7R_OWED_NOW`, else the clock.
pub(crate) fn now() -> u64 {
    let set = l7r_base::env::opt("L7R_OWED_NOW").and_then(|v| v.parse().ok());
    let clock = SystemTime::now().duration_since(UNIX_EPOCH);
    set.unwrap_or_else(|| clock.map_or(0, |d| d.as_secs()))
}

pub(crate) fn dir(clone: &Path) -> PathBuf {
    l7r_base::layout::common_git_dir(clone)
}

fn owed_file(clone: &Path) -> PathBuf {
    dir(clone).join("l7r-owed.jsonl")
}

fn rulings_file(clone: &Path) -> PathBuf {
    dir(clone).join("l7r-promises.jsonl")
}

fn rows(path: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    text.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

fn write_rows(path: &Path, rows: &[Value]) -> bool {
    let lines: Vec<String> = rows.iter().map(ToString::to_string).collect();
    let text = lines.join("\n") + "\n";
    let tmp = path.with_extension("jsonl.tmp");
    std::fs::write(&tmp, text).is_ok() && std::fs::rename(tmp, path).is_ok()
}

// The owed list, every item, in order.
pub(crate) fn list(clone: &Path) -> Vec<Value> {
    rows(&owed_file(clone))
}

// How many of `rows` were written at or after `start` (a turn's, to the second).
pub(crate) fn written(rows: &[Value], start: &str) -> usize {
    rows.iter().filter(|r| written_since(r, start)).count()
}

fn written_since(row: &Value, start: &str) -> bool {
    let utc: String = field(row, "utc").chars().take(19).collect();
    utc.as_str() >= start
}

// The rulings recorded at or after `start`.
pub(crate) fn rulings_since(clone: &Path, start: &str) -> Vec<Value> {
    let all = rows(&rulings_file(clone));
    all.into_iter()
        .filter(|r| written_since(r, start))
        .collect()
}

fn secs(row: &Value, key: &str) -> u64 {
    row.get(key).and_then(Value::as_u64).unwrap_or(0)
}

fn shown(id: usize, row: &Value) -> String {
    let (note, when, utc) = (field(row, "note"), field(row, "when"), field(row, "utc"));
    format!("#{id} {note} (when: {when}; owed {utc})")
}

// Work in hand: an item is held by a running agent of the session whose description or prompt names `#<id>`. Its words alone hold
// nothing: an item's note shares about as many significant words with unrelated agents' prompts as with its own agent's, so only
// the id is read.
fn in_hand(briefs: &[String], id: usize) -> bool {
    briefs.iter().any(|b| names(b, id))
}

// The briefs of the agents the session's `transcript` reads as running; none where it cannot be read.
fn running(transcript: &str) -> Vec<String> {
    if transcript.is_empty() {
        return Vec::new();
    }
    let read = l7r_set_down::guards::set_down_hooks::running_briefs(Path::new(transcript));
    read.unwrap_or_default()
}

// The due open items written, or last named, a hold interval or more before `now`, but those a running agent of the session at
// `transcript` holds ([`in_hand`]): each is marked named at `now` and returned as its line. The transcript is read only once an
// item would be named.
// PROCESS: GM_ESCALATIONS_FILTERED.one_off_owed
pub(crate) fn remind(clone: &Path, now: u64, transcript: &str) -> Vec<String> {
    let mut items = list(clone);
    let hold = hold_minutes() * 60;
    let capped = capped(clone);
    let mut late = Vec::new();
    let mut briefs: Option<Vec<String>> = None;
    for (i, row) in items.iter_mut().enumerate() {
        let last = secs(row, "at").max(secs(row, "reminded"));
        // the condition is read last, since reading it is a git run
        if field(row, "state") != "open"
            || now < last + hold
            || named_under(row, capped.as_deref())
            || due_or_held(&dir(clone), row, now).is_none()
        {
            continue;
        }
        if in_hand(briefs.get_or_insert_with(|| running(transcript)), i + 1) {
            continue;
        }
        late.push(shown(i + 1, row));
        row["reminded"] = json!(now);
        if let Some(utc) = &capped {
            row[CAP_NAMED] = json!(utc);
        }
    }
    if !late.is_empty() {
        write_rows(&owed_file(clone), &items);
    }
    late
}

// The soft cap's pause: while `make pool-pause SOFT_CAP=1` stands, a due item is named once - at a Stop or a prompt, whichever
// comes first - its row marked `cap_named` with the pause's `utc`, and not again until that pause lifts; a new pause names it
// once more. The session is told to wind down then, so once is enough: naming the item at each stop and each prompt would spend
// what the cap is saving.
const CAP_NAMED: &str = "cap_named";

// The `utc` of the soft cap's pause standing over the clone's git directory, none under no pause or the GM's own.
fn capped(clone: &Path) -> Option<String> {
    let pause = l7r_lane::pool_hold::paused(&dir(clone))?;
    pause.soft_cap.map(|_| pause.utc)
}

// Whether `row` was already named under the soft cap's pause made at `capped`.
fn named_under(row: &Value, capped: Option<&str>) -> bool {
    capped.is_some_and(|utc| field(row, CAP_NAMED) == utc)
}

// The rows `ids` marked named under the soft cap's pause made at `utc`.
fn mark_named(clone: &Path, ids: &[usize], utc: &str) {
    let mut items = list(clone);
    for id in ids {
        if let Some(row) = items.get_mut(id - 1) {
            row[CAP_NAMED] = json!(utc);
        }
    }
    write_rows(&owed_file(clone), &items);
}

fn open_rows(clone: &Path) -> Vec<(usize, Value)> {
    let items = list(clone).into_iter().enumerate();
    items
        .filter(|(_, r)| field(r, "state") == "open")
        .map(|(i, r)| (i + 1, r))
        .collect()
}

// A text's significant words, lowercased: four letters or more and not [`PLAIN`], or a word with a digit and a letter (a task
// id, `t129`).
fn words(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    let mut out: Vec<String> = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| {
            let digit = w.chars().any(|c| c.is_ascii_digit());
            let letter = w.chars().any(|c| c.is_ascii_alphabetic());
            (digit && letter) || (!digit && w.len() >= 4 && !PLAIN.contains(w))
        })
        .map(str::to_owned)
        .collect();
    out.sort();
    out.dedup();
    out
}

// Whether `text` names `#<id>`, the id not the start of a longer number.
fn names(text: &str, id: usize) -> bool {
    let tag = format!("#{id}");
    text.match_indices(&tag)
        .any(|(at, _)| !text[at + tag.len()..].starts_with(|c: char| c.is_ascii_digit()))
}

// The promises the list already holds, which a Stop need not be held for: each of `lines` is held by an open item not yet taken,
// in two passes - first one whose `#<id>` the line names or whose note and trigger share [`SHARED`] significant words with it,
// then, for the lines still unheld, one `message` names (a name in the final message holds any line, so it takes only what the
// words left). Returns the indices of the lines no item holds, and how many items written at or after `start`, open or closed (an
// item owed and done in one turn still counts), the matching did not take.
// PROCESS: GM_ESCALATIONS_FILTERED.one_off_owed
pub(crate) fn unheld(
    clone: &Path,
    lines: &[&str],
    message: &str,
    start: &str,
) -> (Vec<usize>, usize) {
    let all = list(clone);
    let open: Vec<usize> = (0..all.len())
        .filter(|&i| field(&all[i], "state") == "open")
        .collect();
    let mut taken = vec![false; all.len()];
    let mut held = vec![false; lines.len()];
    let holds = |i: usize, line: &str, named: bool| {
        if named {
            return names(message, i + 1);
        }
        let about = words(&format!(
            "{} {}",
            field(&all[i], "note"),
            field(&all[i], "when")
        ));
        let shared = words(line).iter().filter(|w| about.contains(w)).count();
        names(line, i + 1) || shared >= SHARED
    };
    for named in [false, true] {
        for (l, line) in lines.iter().enumerate() {
            if held[l] {
                continue;
            }
            if let Some(&i) = open.iter().find(|&&i| !taken[i] && holds(i, line, named)) {
                taken[i] = true;
                held[l] = true;
            }
        }
    }
    let loose = (0..lines.len()).filter(|&l| !held[l]).collect();
    let left: Vec<Value> = (0..all.len())
        .filter(|&i| !taken[i])
        .map(|i| all[i].clone())
        .collect();
    (loose, written(&left, start))
}

// The open items' lines, one whose condition holds now said so.
fn open_items(clone: &Path) -> Vec<String> {
    open_rows(clone)
        .iter()
        .map(|(id, r)| {
            let held = wait_for::row_holds(&dir(clone), r);
            shown(*id, r) + &held.map_or_else(String::new, |e| format!(" - HOLDS NOW: {e}"))
        })
        .collect()
}

// The clock a wait goes by: the time in seconds, and its sleep of so many.
#[derive(Clone, Copy)]
pub(crate) struct Pace<'a> {
    clock: &'a dyn Fn() -> u64,
    sleep: &'a dyn Fn(u64),
}

// The wait of `make wait-for` and a conditional `make owe`: [`wait_for::wait`] on `cond` by `pace`, said - exit 0 where it
// holds (at once or at its event), 1 at its ceiling naming the wait to arm again (`again`, its `make wait-for` arguments), 2
// where it cannot be read; `item`, an owed item's id, is named for its `make owed-done`.
// PROCESS: `COORDINATOR_KEPT_AWAKE.wait_for_conditions`
fn waited(
    clone: &Path,
    cond: &wait_cond::Cond,
    item: Option<usize>,
    again: &str,
    pace: Pace,
) -> Reply {
    match wait_for::wait(&dir(clone), cond, wait_for::knobs(), pace.clock, pace.sleep) {
        wait_for::Ended::Holds { evidence, at_once } => {
            let when = if at_once {
                ", already as the wait started"
            } else {
                ""
            };
            let then = item.map_or_else(String::new, |id| {
                format!("\ndo it now, then: make owed-done ID={id}")
            });
            ok(format!("{cond} HOLDS{when}: {evidence}{then}"))
        }
        wait_for::Ended::Ceiling(s) => Reply {
            stdout: format!("{cond} does not hold yet after {s} s (the wait's ceiling, L7R_WAIT_FOR_CEILING_S): arm it again - make wait-for {again} with run_in_background - or drop it\n"),
            stderr: String::new(),
            code: 1,
        },
        wait_for::Ended::Unreadable(e) => no(&format!("make wait-for: {cond} cannot be read: {e}")),
    }
}

// `make wait-for COND=<condition>` or `OWED=<id>` (the owed item's own `when`): `what` is either.
fn wait_cmd(clone: &Path, what: &str, pace: Pace) -> Reply {
    let what = what.trim();
    let id = what.trim_start_matches('#').parse::<usize>().ok();
    let (text, again) = match id {
        Some(id) => {
            let items = list(clone);
            let row = id.checked_sub(1).and_then(|i| items.get(i));
            let Some(row) = row.filter(|r| field(r, "state") == "open") else {
                return no(&format!(
                    "make wait-for: no open owed item #{id}; `make owed` lists them"
                ));
            };
            (field(row, "when").to_owned(), format!("OWED={id}"))
        }
        None => (what.to_owned(), format!("COND=\"{what}\"")),
    };
    match wait_cond::parse(&text) {
        Some(Ok(cond)) => waited(clone, &cond, id, &again, pace),
        Some(Err(e)) => no(&format!("make wait-for: {e}")),
        None => no(&format!(
            "make wait-for: COND=\"{text}\" is no condition: {}",
            wait_cond::FORMS
        )),
    }
}

// The prompt's note: one short count while no open item is due; else the due items on one line - [`NOTED`], then a count - and
// the open count. Nothing while nothing is open. A due item a running agent of the session at `transcript` holds is not named
// ([`in_hand`]).
pub(crate) fn note(clone: &Path, transcript: &str) -> Option<String> {
    let open = open_rows(clone);
    if open.is_empty() {
        return None;
    }
    let now = now();
    let capped = capped(clone);
    let dated: Vec<&(usize, Value)> = open
        .iter()
        .filter(|(_, r)| !named_under(r, capped.as_deref()))
        .filter(|(_, r)| due_or_held(&dir(clone), r, now).is_some())
        .collect();
    let briefs = if dated.is_empty() {
        Vec::new()
    } else {
        running(transcript)
    };
    let dated: Vec<&(usize, Value)> = dated
        .into_iter()
        .filter(|(id, _)| !in_hand(&briefs, *id))
        .collect();
    if let Some(utc) = capped.as_deref().filter(|_| !dated.is_empty()) {
        let ids: Vec<usize> = dated.iter().map(|(id, _)| *id).collect();
        mark_named(clone, &ids, utc);
    }
    let due: Vec<String> = dated.into_iter().map(|(id, r)| shown(*id, r)).collect();
    let n = open.len();
    if due.is_empty() {
        return Some(format!("owed: {n} open, none due - `make owed`"));
    }
    let more = due.len().saturating_sub(NOTED);
    let mut named: Vec<String> = due.into_iter().take(NOTED).collect();
    if more > 0 {
        named.push(format!("and {more} more due"));
    }
    named.push(format!("{n} open - `make owed`"));
    Some(format!(
        "OWED, DUE - do each, then `make owed-done ID=<n>`:\n  {}",
        named.join("; ")
    ))
}

// The age a prompt says an owed trigger has stood: whole days past a day, hours past an hour, else minutes.
fn age(seconds: u64) -> String {
    match seconds {
        s if s >= 86_400 => format!("{}d", s / 86_400),
        s if s >= 3_600 => format!("{}h", s / 3_600),
        s => format!("{}m", s / 60),
    }
}

// The owed arbiter triggers: the round arbiter's unruled triggers of `arbiter-owed.json`, oldest first - [`NOTED`], then a count
// - each with its age, and the command that rules them; nothing while none is owed. Without this a trigger can stand unruled for
// hours while every prompt says `none due`. A builder's own reversal (its row's `by`) is left out: it holds only that builder's
// dispatches (`checks::arbiter::blocking_for`), so it is not the session's to rule. So is a plan review's trigger while a
// builder's tree holds its task (`checks::arbiter::plan_tree`): that builder asks for its ruling itself. So is every round on a research
// page ([`page_round`]): the session at work on that page rules it, and while it is unruled the page's next check is refused, so it is met
// where it matters whether or not a queue runs. About 110 of them stood in this line at each prompt of 2026-12-24, and the session was
// told to leave them. A pop-up's round is left out while its page queue runs (`checks::arbiter::Queues`) and named once that queue ends.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.owed_trigger_named
pub(crate) fn arbiter(clone: &Path) -> Option<String> {
    let now = now();
    let queues = l7r_check_rounds::checks::arbiter::Queues::of(clone, &l7r_base::env::opt);
    let mut rows: Vec<(f64, String)> = l7r_check_rounds::checks::arbiter::owed(clone)
        .into_iter()
        .filter(|(_, v)| field(v, "kind") != "reversal" || field(v, "by").is_empty())
        .filter(|(t, v)| l7r_check_rounds::checks::arbiter::plan_tree(clone, t, v).is_none())
        .filter(|(_, v)| !page_round(v) && !queues.hold(v))
        .map(|(t, v)| (v.get("t").and_then(Value::as_f64).unwrap_or(f64::NAN), t))
        .collect();
    if rows.is_empty() {
        return None;
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    let more = rows.len().saturating_sub(NOTED);
    let mut named: Vec<String> = rows
        .into_iter()
        .take(NOTED)
        .map(|(at, t)| {
            if !at.is_finite() {
                return t;
            }
            // a row's `t` is the epoch seconds `trip` wrote; a clock behind it reads 0m
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "whole seconds of an epoch time, floored at 0"
            )]
            let then = at.max(0.0) as u64;
            format!("{t} ({})", age(now.saturating_sub(then)))
        })
        .collect();
    if more > 0 {
        named.push(format!("and {more} more"));
    }
    Some(format!(
        "ARBITER OWED - rule each: make arbiter-bundle TRIGGER=\"<it>\", dispatch `round-arbiter` on its MANIFEST:\n  {}",
        named.join("; ")
    ))
}

// Whether the owed `row` is a check round on a research page (`q:NNNN`).
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.owed_trigger_named
fn page_round(row: &Value) -> bool {
    l7r_check_rounds::checks::arbiter::record_round(row)
        && field(row, "unit")
            .split_once('|')
            .is_some_and(|(_, subject)| subject.starts_with("q:"))
}

fn record(guard: &str, event: &str, detail: &str, rule: &str) {
    let _ = log::write(&log::Entry {
        guard,
        event,
        detail,
        rule,
        context: None,
        input: &Value::Null,
        session_name: "",
    });
}

fn ok(text: String) -> Reply {
    Reply {
        stdout: text + "\n",
        stderr: String::new(),
        code: 0,
    }
}

fn no(text: &str) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: format!("{text}\n"),
        code: 2,
    }
}

// The item recorded is WHAT= and NOTE= joined, or whichever one is given: a note alone may not say what is owed.
fn owe(clone: &Path, (what, note): (&str, &str), when: &str, why: &str, pace: Pace) -> Reply {
    let said: Vec<&str> = [what.trim(), note]
        .into_iter()
        .filter(|s| !s.trim().is_empty())
        .collect();
    let note = said.join(" - ");
    let note = note.as_str();
    if note.trim().is_empty() || when.trim().is_empty() {
        return no("make owe: NOTE=\"<what is owed>\" and WHEN=\"<YYYY-MM-DD[THH:MM], or its trigger in words>\" are both required - only a dated WHEN is ever reminded");
    }
    if let Some(text) = filing::refused(note, when, why) {
        return no(&text);
    }
    // PROCESS: `COORDINATOR_KEPT_AWAKE.wait_for_conditions`
    // a WHEN= that is a condition is checked as written, then read at once and waited on; a landing said in words, which nothing
    // reads, is refused with its condition
    let cond = match (wait_cond::parse(when), landing::worded(when)) {
        (Some(Err(e)), _) => return no(&format!("make owe: WHEN={e}")),
        (Some(Ok(c)), _) => Some(c),
        (None, Some(read)) => return no(&format!("make owe: WHEN=\"{when}\" names a landing in words, which nothing reads; with run_in_background: true:\n  make owe NOTE=\"{note}\" WHEN=\"{read}\"\nAnything else it waits on goes in NOTE=.")),
        (None, None) => None,
    };
    // a condition git cannot read (an unknown ref or commit) is refused, nothing written: its item would never be due, with no
    // date and a condition that never reads as holding
    if let Some(Err(e)) = cond.as_ref().map(|c| wait_for::holds(&dir(clone), c)) {
        return no(&format!("make owe: WHEN={when} cannot be read: {e}"));
    }
    let (mut items, at) = (list(clone), now());
    items.push(json!({"utc": stamp(at), "at": at, "note": note, "when": when, "state": "open", "reminded": 0}));
    if !write_rows(&owed_file(clone), &items) {
        return no("make owe: the owed list could not be written");
    }
    record("owed", "owed", note, when);
    let id = items.len();
    if let Some(cond) = cond {
        let mut r = waited(clone, &cond, Some(id), &format!("OWED={id}"), pace);
        r.stdout = format!("owed #{id}: {note} (when: {when})\n{}", r.stdout);
        return r;
    }
    ok(format!(
        "owed #{id}: {note} (when: {when})\nclose it with: make owed-done ID={id}"
    ))
}

fn open_list(clone: &Path) -> Reply {
    let mut open = open_items(clone);
    // and each task left open under the ticked host it was built inside
    open.extend(built_inside::lines(clone));
    if open.is_empty() {
        return ok("nothing is owed".to_owned());
    }
    ok(open.join("\n"))
}

fn done(clone: &Path, id: &str, note: &str) -> Reply {
    let mut items = list(clone);
    let at = id.parse::<usize>().ok().and_then(|n| n.checked_sub(1));
    let Some(row) = at
        .and_then(|i| items.get_mut(i))
        .filter(|r| field(r, "state") == "open")
    else {
        return no(&format!(
            "make owed-done: no open item ID={id}; `make owed` lists them"
        ));
    };
    row["state"] = json!("done");
    row["done"] = json!(stamp(now()));
    row["done_note"] = json!(note);
    let closed = format!("closed #{id}: {}", field(row, "note"));
    record("owed", "done", field(row, "note"), note);
    write_rows(&owed_file(clone), &items);
    ok(closed)
}

// PROCESS: GM_ESCALATIONS_FILTERED.standing_change_ruled
fn ruled(clone: &Path, ruling: &str, promise: &str, named: &str) -> Reply {
    if !RULINGS.contains(&ruling) || promise.trim().is_empty() {
        return no(&format!(
            "make promise-ruled: RULING= is one of {} and PROMISE=\"<its words>\" is required",
            RULINGS.join(", ")
        ));
    }
    if ruling != "NOT-ENFORCED" && named.trim().is_empty() {
        return no(&format!("make promise-ruled: RULING={ruling} names its guard or its task: NAMED=\"<the guard file, or the task's id>\""));
    }
    let ranked = if ruling == "FILE" {
        match rank(clone, promise, named.trim()) {
            Ok(said) => format!("\n{said}"),
            Err(why) => return no(&why),
        }
    } else {
        String::new()
    };
    let path = rulings_file(clone);
    let mut all = rows(&path);
    all.push(json!({"utc": stamp(now()), "ruling": ruling, "promise": promise, "named": named}));
    write_rows(&path, &all);
    let event = format!("ruled-{}", ruling.to_lowercase());
    record("promise", &event, promise, named);
    let tail = if ruling == "NOT-ENFORCED" {
        "\nsay in the final message that it is an intention and no guarantee"
    } else {
        ""
    };
    ok(format!("promise ruled {ruling}: {promise}{ranked}{tail}"))
}

// A FILE ruling ranks its task, so that the promise is not left to wait as ordinary work: NAMED is `<feature> T<n>`, an open box
// of that feature's tasks.md, and the box is tagged `[bugfix]` after its id - the scheduling policy's bugfix class
// (`builder_queue::policy::bugfix`), ranked before ordinary work of any feature. A box already `[bugfix]` or `[blocking]` is left
// as it is. A bare id is refused, naming the re-run with its feature; a title or a task with no open box is refused, naming `make
// task-add ... BUGFIX=1` and the re-run: the filing allots its id under the feature's lock (the gate's), which this command does
// not take, so it files nothing itself.
fn rank(clone: &Path, promise: &str, named: &str) -> Result<String, String> {
    use l7r_queue::builder_queue::policy;
    let key = l7r_base::env::opt("SPECIFY_FEATURE").unwrap_or_default();
    let key: String = key.chars().take_while(char::is_ascii_digit).collect();
    let feature = if key.is_empty() {
        "<feature>"
    } else {
        key.as_str()
    };
    let words: Vec<&str> = named.split_whitespace().collect();
    let digits = |w: &str| !w.is_empty() && w.bytes().all(|b| b.is_ascii_digit());
    let is_id = |w: &str| w.strip_prefix('T').is_some_and(digits);
    let rerun =
        |id: &str| format!("make promise-ruled RULING=FILE PROMISE=\"{promise}\" NAMED=\"{id}\"");
    let (f, id) = match words[..] {
        [f, id] if is_id(id) && digits(f) => (f, id),
        [id] if l7r_base::py_text::is_standalone(id) => (l7r_base::names::STANDALONE, id),
        [id] if is_id(id) => {
            return Err(format!("make promise-ruled: RULING=FILE names its task with its feature, so the box can be ranked: {}", rerun(&format!("{feature} {id}"))));
        }
        _ => {
            return Err(format!("make promise-ruled: RULING=FILE names a task to rank, and NAMED=\"{named}\" is no `<feature> T<n>`. File it in the bugfix class, then record the ruling on its id:\n  make task-add F={feature} BUGFIX=1 TITLE=\"{named}\"\n  {}", rerun(&format!("{feature} T<n>"))));
        }
    };
    let filing = || {
        format!("make promise-ruled: RULING=FILE NAMED=\"{f} {id}\" names no open task (no open box in feature {f}): file one in the bugfix class, then record the ruling on its id:\n  make task-add F={f} BUGFIX=1 TITLE=\"<what enforces: {promise}>\"\n  {}", rerun(&format!("{f} T<n>")))
    };
    let found = l7r_records::features::spec_dir::matching(clone, f);
    let Some(dir) = found
        .iter()
        .find(|p| l7r_records::features::spec_dir::has_tasks(p))
    else {
        return Err(filing());
    };
    if let Some((path, open)) = l7r_records::features::task_view::file_of(dir, id) {
        return if open {
            rank_file(clone, &path, &format!("{f} {id}"))
        } else {
            Err(filing())
        };
    }
    // the box is tagged in the file it stands in, a rolled-over tasks.md's part where one holds it
    let path = l7r_records::features::archive::tasks_parts::holding(dir, id);
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let open = format!("- [ ] {id} ");
    let Some(at) = text.lines().position(|l| l.trim_start().starts_with(&open)) else {
        return Err(filing());
    };
    let shown = path
        .strip_prefix(clone)
        .unwrap_or(&path)
        .display()
        .to_string();
    let line = text.lines().nth(at).unwrap_or_default();
    let (lead, rest) = line.split_at(line.find(&open).unwrap_or(0) + open.len());
    if policy::bugfix(rest) || policy::blocking(rest) {
        return Ok(ranked_already(&format!("{f} {id}")));
    }
    let tagged = format!("{lead}{} {rest}", policy::BUGFIX_TAG);
    let mut lines: Vec<&str> = text.lines().collect();
    lines[at] = &tagged;
    let mut out = lines.join("\n");
    if text.ends_with('\n') {
        out.push('\n');
    }
    std::fs::write(&path, out).map_err(|e| format!("make promise-ruled: {shown} cannot be written ({e}), so {f} {id} is not ranked; nothing recorded"))?;
    Ok(ranked(clone, &format!("{f} {id}"), &shown))
}

fn ranked_already(task: &str) -> String {
    format!("{task} is already ranked (its box is tagged [bugfix] or [blocking]): nothing written")
}

// What is said of `task`, tagged in the file `shown`.
fn ranked(clone: &Path, task: &str, shown: &str) -> String {
    let staged = l7r_lane_facts::knobs::value(clone, l7r_lane_facts::knobs::HAND_IN_BASE)
        .is_ok_and(|v| v == "staged");
    let then = if staged {
        "file it onto staging so the queue reads it: make file-staged MSG=\"<subject>\""
    } else {
        "commit it with your next filing"
    };
    format!("{task} tagged [bugfix] in {shown}: the scheduling policy's bugfix class ranks it before ordinary work; {then}")
}

// [`rank`] of the open task `task` (`<feature> T<n>`) that is a file of its own, at `path`: its tag is the header's field `bugfix: yes`.
fn rank_file(clone: &Path, path: &Path, task: &str) -> Result<String, String> {
    let shown = path.strip_prefix(clone).unwrap_or(path).display();
    let unread = |why: String| {
        format!("make promise-ruled: {shown} cannot be tagged ({why}), so {task} is not ranked; nothing recorded")
    };
    let text = std::fs::read_to_string(path).map_err(|e| unread(e.to_string()))?;
    let (fields, _) = task_file::split(&text).map_err(|why| unread(why.join("; ")))?;
    if fields
        .iter()
        .any(|(k, _)| ["bugfix", "blocking"].contains(k))
    {
        return Ok(ranked_already(task));
    }
    task_view::set_field(path, "bugfix", "yes").map_err(unread)?;
    Ok(ranked(clone, task, &shown.to_string()))
}

// The replay: the main session's final messages of `day` in the transcript `path` (each assistant record that ends a turn), with
// what the detection reads in each - in the final message alone, and in the whole turn as the Stop rule reads it. A hit is
// counted once a turn.
fn scan(path: &str, day: &str) -> Reply {
    let Ok(file) = std::fs::File::open(path) else {
        return no(&format!("promise-scan: {path} cannot be read"));
    };
    let mark = format!("\"timestamp\":\"{day}");
    let (mut finals, mut held_final, mut held_turn) = (0, 0, 0);
    let (mut turn, mut seen, mut out): (Vec<Part>, Vec<Hit>, Vec<String>) = Default::default();
    let mut released = 0;
    for line in BufReader::new(file).lines().map_while(Result::ok) {
        if !line.contains(&mark) {
            continue;
        }
        let Ok(rec) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if boundary(&rec) {
            turn.clear();
            seen.clear();
        }
        let now = parts(&rec);
        let text = read(&now).text;
        turn.extend(now);
        if field(&rec, "type") != "assistant" {
            continue;
        }
        if rec.pointer("/message/stop_reason").and_then(Value::as_str) != Some("end_turn") {
            continue;
        }
        finals += 1;
        let alone = detect(&text);
        let (held, done) = promises(&read(&turn), "");
        released += done.len();
        let fresh: Vec<Hit> = held.into_iter().filter(|h| !seen.contains(h)).collect();
        held_final += usize::from(alone.iter().any(|h| fresh.contains(h)));
        held_turn += usize::from(!fresh.is_empty());
        let at: String = field(&rec, "timestamp").chars().skip(11).take(5).collect();
        for h in &fresh {
            let scope = if alone.contains(h) { "final" } else { "turn " };
            out.push(format!(
                "{at} {scope} {} | {} | {}",
                h.rule, h.phrase, h.line
            ));
        }
        seen.extend(fresh);
    }
    let count = |rule: &str| out.iter().filter(|l| l.contains(rule)).count();
    out.push(format!(
        "{finals} final messages on {day}: {held_turn} held reading the whole turn, {held_final} reading the final message alone; {} deferred one-offs, {} standing changes; {released} released as filed in their turn",
        count(super::promise::DEFERRAL),
        count(super::promise::CHANGE)
    ));
    ok(out.join("\n"))
}

// The commands, each `<name> <clone> ...`; None for a word that is none of them.
pub(crate) fn cli(args: &[String]) -> Option<Reply> {
    let clock = || {
        let d = SystemTime::now().duration_since(UNIX_EPOCH);
        d.map_or(0, |d| d.as_secs())
    };
    let sleep = |s: u64| std::thread::sleep(std::time::Duration::from_secs(s));
    cli_by(
        args,
        Pace {
            clock: &clock,
            sleep: &sleep,
        },
    )
}

// [`cli`] with a wait that takes no time: each sleep runs `meanwhile` and moves the clock on by its seconds.
#[cfg(test)]
pub(crate) fn cli_held(args: &[String], meanwhile: &dyn Fn()) -> Option<Reply> {
    let at = std::cell::Cell::new(1_000);
    let sleep = |s: u64| {
        meanwhile();
        at.set(at.get() + s);
    };
    cli_by(
        args,
        Pace {
            clock: &|| at.get(),
            sleep: &sleep,
        },
    )
}

// [`cli`] by the clock its waits go by.
fn cli_by(args: &[String], pace: Pace) -> Option<Reply> {
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    if arg(0) == "promise-scan" {
        return Some(scan(arg(1), arg(2)));
    }
    if ![
        "owe",
        "owed",
        "owed-done",
        "promise-ruled",
        "stop-pass",
        "wait-for",
    ]
    .contains(&arg(0))
    {
        return None;
    }
    let Some(clone) = top_of(Path::new(arg(1))) else {
        return Some(no(&format!("{}: {} is in no git tree", arg(0), arg(1))));
    };
    Some(match arg(0) {
        "owe" => owe(&clone, (arg(4), arg(2)), arg(3), arg(5), pace),
        "owed" => open_list(&clone),
        "owed-done" => done(&clone, arg(2), arg(3)),
        "wait-for" => wait_cmd(&clone, arg(2), pace),
        "stop-pass" => stop_pass::pass(&clone, arg(2), arg(3)),
        _ => ruled(&clone, arg(2), arg(3), arg(4)),
    })
}

mod built_inside;
mod filing;
#[cfg(test)]
mod queue_tests;
pub(crate) mod stop_pass;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod wait_tests;
