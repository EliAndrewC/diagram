// The GM's words read for a complaint, beside the read for a correction (`miss.rs`), and the Stop's rule that one which stands open is not
// called done. The prompt, `complained.txt`, and its model are the measured ones, so a change is measured again the same way
// (`docs/process/GM_ESCALATIONS_FILTERED/measurements/results/2026-12-26T06-00-00Z/`).

use std::path::Path;

use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use serde_json::json;

use super::super::lapse::{Reader, FAILED, LARGE};
use super::super::miss::tail;
use super::super::owed::rows;
use super::super::{get, message_key, read_state, refuse_stop, write_fields};
use super::{file, moment, raise, shut, RULE, UNWRITTEN};

const COMPLAINED: &str = include_str!("complained.txt");

// How much of what the session wrote, and of what the GM wrote back, the read is given, in characters from the end.
// PROCESS: GUESS
const READ_CHARS: usize = 3_000;

// How much of a complaint's words the refusal gives, in characters.
// PROCESS: GUESS
const SHOWN: usize = 100;

// How much of a message is kept where the read's words are not in it, in characters.
// PROCESS: GUESS
const KEPT_CHARS: usize = 300;

// The message of `gm` that holds `words`, its time and them; where none does, the last one and its own first words, since the read is given
// the complaints on record too and may copy from those.
fn own(gm: &[(String, String)], words: &str) -> Option<(String, String)> {
    let held = gm.iter().rev().find(|(_, said)| moment::holds(said, words));
    let its_own = |(utc, said): &(String, String)| {
        let said = said.trim().chars().take(KEPT_CHARS).collect();
        (utc.clone(), said)
    };
    held.map(|(utc, _)| (utc.clone(), words.to_owned()))
        .or_else(|| gm.last().map(its_own))
}

// Reads what the GM wrote back to `before`, `gm` each message's time and words, and opens a row, or raises one again, where two reads agree that it complains.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub(crate) fn heard(
    clone: &Path,
    gm: &[(String, String)],
    before: &str,
    read: Reader,
) -> Result<(), &'static str> {
    let known: Vec<String> = (1..)
        .zip(&rows(&file(clone)))
        .map(|(id, r): (usize, _)| format!("#{id} \"{}\"", field(r, "words")))
        .collect();
    let known = if known.is_empty() {
        "none".to_owned()
    } else {
        known.join("\n")
    };
    let wrote: Vec<&str> = gm.iter().map(|(_, said)| said.as_str()).collect();
    let given = format!(
        "THE COMPLAINTS ON RECORD:\n{known}\n\nTHE SESSION WROTE:\n{}\n\nTHE GM WROTE:\n{}",
        tail(before, READ_CHARS),
        tail(&wrote.join("\n"), READ_CHARS)
    );
    let ask = || read(LARGE, COMPLAINED, &given).ok_or(FAILED);
    let first = ask()?;
    let holds = |said| field(said, "verdict") == "HOLD";
    if !holds(&first) || !holds(&ask()?) {
        return Ok(());
    }
    let mut new = json!({"words": field(&first, "words"), "gone": field(&first, "gone"), "called": field(&first, "called")});
    if ["words", "gone", "called"]
        .iter()
        .any(|k| field(&new, k).trim().is_empty())
    {
        return Err(FAILED);
    }
    let (utc, words) = own(gm, field(&new, "words")).ok_or(FAILED)?;
    new["utc"] = json!(utc);
    new["words"] = json!(words);
    let same = field(&first, "same").trim_start_matches('#').parse().ok();
    raise(clone, same, &new).map(|_| ()).map_err(|_| UNWRITTEN)
}

// What says that a thing is mended, and what takes that back.
const DONE: [&str; 8] = [
    "fixed",
    "done",
    "solved",
    "resolved",
    "mended",
    "gone",
    "cured",
    "no longer",
];
const DENIED: [&str; 14] = [
    "not", "isn't", "aren't", "wasn't", "won't", "can't", "never", "until", "once", "when", "if",
    "before", "whether", "yet",
];

// The sentence of `message` that calls the thing known by `called` done.
fn calls_done(message: &str, called: &str) -> Option<String> {
    let names: Vec<String> = called
        .split(',')
        .map(|n| n.trim().to_lowercase())
        .filter(|n| !n.is_empty())
        .collect();
    message
        .split_inclusive(['.', '!', '?', '\n', ';'])
        .find_map(|s| {
            let plain: String = s
                .to_lowercase()
                .replace('\u{2019}', "'")
                .chars()
                .map(|c| {
                    if c.is_alphanumeric() || c == '\'' || c == '-' {
                        c
                    } else {
                        ' '
                    }
                })
                .collect();
            let words: Vec<&str> = plain.split_whitespace().collect();
            let text = format!(" {} ", words.join(" "));
            let has = |w: &str| text.contains(&format!(" {w} "));
            let named = names.iter().any(|n| text.contains(&format!(" {n}")));
            (named && DONE.iter().any(|w| has(w)) && !DENIED.iter().any(|w| has(w)))
                .then(|| s.trim().to_owned())
        })
}

// The Stop refused, once a message, where it calls done a complaint whose test has not passed.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub(crate) fn stop(event: &Event, session: &Session, clone: &Path) -> Vec<Answer> {
    let message = field(&event.input, "last_assistant_message");
    let all = rows(&file(clone));
    let mut open = (1..).zip(&all).filter(|(_, r)| !shut(r));
    let Some((id, row, line)) = open.find_map(|(id, r): (usize, _)| {
        calls_done(message, field(r, "called")).map(|line| (id, r, line))
    }) else {
        return Vec::new();
    };
    let key = message_key(&event.input);
    if get(&read_state(clone), "complaint_told") == key {
        return Vec::new();
    }
    write_fields(clone, &[("complaint_told", key)]);
    let (words, why) = (field(row, "words"), field(row, "why"));
    let words: String = words.chars().take(SHOWN).collect();
    refuse_stop(event, session, RULE, format!("COMPLAINT NOT PROVED DONE: your message calls the GM's complaint #{id} (\"{words}\") done, but its test has not passed:\n  {line}\nIts status: {why}.\nPut that status in place of the line. If the line is about something else, send your message again as it was, and say nothing of this refusal to the GM."))
}
