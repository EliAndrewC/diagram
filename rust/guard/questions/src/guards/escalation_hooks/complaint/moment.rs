// The GM's own message behind a complaint's moment. A moment is a time and what they wrote then, and one typed by hand can join the time of
// one message to the words of another: until 2026-12-26 the first moment of the first complaint stood at 2026-12-24T14:21Z with words of
// 2026-12-26T04:22Z, and the numbers were tried at an hour that its words did not complain of. So the message is found in the session's
// transcripts, the time is its own, and the words must stand in it.

use std::path::Path;

use karo_base::state::field;
use karo_lane_facts::turns::transcripts;
use karo_os::iso::parse;
use karo_os::transcript::norm;

use super::super::backward_where;
use super::super::lapse::human;
use super::super::names;

// How far from the time given a message may lie, in seconds: a time is given to the minute.
// PROCESS: GUESS
const NEAR_S: f64 = 60.0;

// How much of what they wrote a refusal gives, in characters.
// PROCESS: GUESS
const SHOWN: usize = 300;

// Whether `message` holds `words`, whose cuts are marked `[...]`.
pub(crate) fn holds(message: &str, words: &str) -> bool {
    let (message, words) = (norm(message).to_lowercase(), norm(words).to_lowercase());
    let parts = words.split("[...]").map(str::trim);
    parts.clone().any(|p| !p.is_empty()) && parts.into_iter().all(|p| message.contains(p))
}

// The time of a transcript's record as the complaints write one.
pub(crate) fn utc(rec: &serde_json::Value) -> String {
    let at: String = field(rec, "timestamp").chars().take(19).collect();
    format!("{at}Z")
}

// The GM's messages of the transcript `path` near `at`, or all of them without one, last first, each its time and words, until `visit` says stop.
fn messages(path: &Path, at: Option<f64>, visit: &mut dyn FnMut(String, String) -> bool) {
    let human_line = |raw: &[u8]| names(raw, r#""human""#);
    let _ = backward_where(&path.to_string_lossy(), &human_line, &mut |rec| {
        let Some(words) = human(rec) else {
            return false;
        };
        let utc = utc(rec);
        let off = at.map_or(0.0, |at| parse(&utc).unwrap_or(0.0) - at);
        if off < -NEAR_S {
            return true;
        }
        off <= NEAR_S && visit(utc, words)
    });
}

// The time of the GM's message that holds `words`: the nearest to `at`, or without one the last.
//
// # Errors
// No such message, with what they did write then.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
pub(super) fn of(common: &Path, at: Option<&str>, words: &str) -> Result<String, String> {
    let when = at.and_then(parse);
    let (mut held, mut other): (Vec<String>, Vec<String>) = Default::default();
    for path in transcripts(common) {
        messages(&path, when, &mut |utc, said| {
            if holds(&said, words) {
                held.push(utc);
                return when.is_none();
            }
            if when.is_some() {
                let said: String = norm(&said).chars().take(SHOWN).collect();
                other.push(format!("  {utc}: \"{said}\""));
            }
            false
        });
    }
    let off = |utc: &String| when.map_or(0.0, |w| (parse(utc).unwrap_or(0.0) - w).abs());
    held.sort_by(|a, b| off(a).total_cmp(&off(b)).then_with(|| b.cmp(a)));
    if let Some(utc) = held.into_iter().next() {
        return Ok(utc);
    }
    Err(match at {
        None => "no message of the GM's holds WORDS=: copy them from one, a cut marked [...]".to_owned(),
        Some(at) if other.is_empty() => format!("the GM wrote nothing within a minute of AT={at}: leave AT= out, and the last message that holds WORDS= gives the time"),
        Some(at) => format!("WORDS= is not what the GM wrote at AT={at}. They wrote:\n{}\nTake the words from there, a cut marked [...]; or leave AT= out, and the last message that holds WORDS= gives the time", other.join("\n")),
    })
}
