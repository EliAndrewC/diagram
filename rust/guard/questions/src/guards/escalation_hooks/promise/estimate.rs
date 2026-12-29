// PROCESS: ESTIMATE_LISTS_WHAT_REMAINS.hour_range_held
//
// AN HOUR RANGE FOR THE WORK LEFT, WITH NO LIST OF WHAT REMAINS: a final message giving the GM an hour range for remaining work (`463
// is about 6 to 12 hours from done`) is held unless it lists the remaining pieces, two items or more under the estimate or under a
// lead-in that names what remains. Without the list an estimate counts only the tasks that are filed, and leaves out the plan steps no
// task box covers yet: a placeholder task that only files later steps' tasks counts as one task, however much those steps hold. A line
// of the final message that STARTS `ESTIMATE_OK: <reason>`, two words or more, recorded, is the escape.
//
// Read from the FINAL MESSAGE alone, its fences, code spans, quotations and `>` lines blanked. An estimate is a range of hours (`6 to
// 12 hours`, `6-12h`, `between 6 and 12 hours`) on a line that speaks of work left (`left`, `remaining`, `until`, `done`, `to go`,
// `finish`, ...); a range said of time spent (`took`, `spent`, `lasted`, `ran for`, `waited`) is a measurement and none (GUESS: the
// past-tense words are the narrow list a measurement is written in; a miss costs one `ESTIMATE_OK`).

use std::path::Path;

use super::{blank, gate, matches_any, re, said, short, words, Gate, Hit, Turn};
use super::{CODE, FENCE, ITEM, QUOTED};
use karo_base::state::field;
use karo_hooks::protocol::Event;
use karo_os::log;
use karo_os::session::Session;
use karo_text::regex::Lazy;

// A range of hours: `6 to 12 hours`, `6-12h`, `1.5 - 3 hrs`, `between 6 and 12 hours`.
static RANGE: Lazy = Lazy::new(words::hours, || {
    re(
        r"(?i)\b(?:between\s+)?\d+(?:\.\d+)?\s*(?:to|-|\x{2013}|and)\s*\d+(?:\.\d+)?\s*(?:more\s+)?(?:hours?|hrs?|h)\b",
    )
});
// Words of work left, on the range's line.
static LEFT: Lazy = Lazy::new(
    |t| {
        said(
            t,
            &[
                "left",
                "remain",
                "until",
                "done",
                "to go",
                "finish",
                "complet",
                "rest of",
                "outstanding",
            ],
        )
    },
    || {
        re(
            r"(?i)\b(?:left|remaining|remains?|until|done|to go|finish(?:ed|ing)?|complete|completion|rest of|outstanding)\b",
        )
    },
);
// Words of time already spent: the range is a measurement.
static SPENT: Lazy = Lazy::new(
    |t| said(t, &["took", "spent", "lasted", "ran for", "waited"]),
    || re(r"(?i)\b(?:took|spent|lasted|ran for|waited)\b"),
);
// A lead-in that names what remains, over a list. Bare `pieces` and `steps` are not such a lead-in: `Steps landed today:` names work
// done; `remaining pieces` and `steps left` still match through `remaining` and `left`.
static REMAINS: Lazy = Lazy::new(
    |t| {
        said(
            t,
            &[
                "left",
                "remain",
                "to go",
                "to do",
                "outstanding",
                "still open",
                "not yet",
            ],
        )
    },
    || re(r"(?i)\b(?:left|remaining|remains?|to go|to do|outstanding|still open|not yet)\b"),
);

// Is `s` an hour range for the work left?
// PROCESS: ESTIMATE_LISTS_WHAT_REMAINS.time_left_only
pub(crate) fn estimate(s: &str) -> bool {
    matches_any(&RANGE, s) && matches_any(&LEFT, s) && !matches_any(&SPENT, s)
}

// Does a list of two items or more stand under an estimate line or a lead-in naming what remains?
// PROCESS: ESTIMATE_LISTS_WHAT_REMAINS.remaining_pieces_listed
fn listed(lines: &[String]) -> bool {
    let mut at = 0;
    while at < lines.len() {
        if !matches_any(&ITEM, &lines[at]) {
            at += 1;
            continue;
        }
        let from = at;
        while at < lines.len() && matches_any(&ITEM, &lines[at]) {
            at += 1;
        }
        let lead = lines[..from].iter().rev().find(|l| !l.is_empty());
        let names = lead.is_some_and(|l| estimate(l) || matches_any(&REMAINS, l));
        if at - from > 1 && names {
            return true;
        }
    }
    false
}

// The rule, on one Stop of the coordinating session (`promise::stop` asks it beside the owed, promise and defer rules).
pub(crate) fn rule(
    _: &[Hit],
    _: &Turn,
    event: &Event,
    session: &Session,
    clone: &Path,
) -> Option<String> {
    let message = field(&event.input, "last_assistant_message");
    let body = blank(&FENCE, message).replace('\u{2019}', "'");
    let lines: Vec<String> = body
        .lines()
        .map(|raw| blank(&QUOTED, &blank(&CODE, raw.trim())))
        .filter(|s| !s.starts_with('>'))
        .collect();
    let hits: Vec<Hit> = lines
        .iter()
        .filter(|s| estimate(s))
        .map(|s| Hit {
            rule: "hour-range",
            phrase: String::new(),
            line: short(s),
            said: short(s),
        })
        .collect();
    let mine: Vec<&Hit> = hits.iter().collect();
    // ESCAPE RECORDED ELSEWHERE: ESTIMATE_OK
    match gate("estimate", "ESTIMATE_OK", &mine, event, session, clone) {
        Gate::Pass => return None,
        Gate::Refuse(text) => return Some(text),
        Gate::Check => {}
    }
    if listed(&lines) {
        return None;
    }
    let shown: Vec<String> = hits.iter().map(|h| format!("  {}", h.line)).collect();
    log::fire(
        "estimate",
        "blocked",
        &shown.join("; "),
        "hour-range",
        &event.input,
        session,
    );
    Some(format!("AN HOUR RANGE, NO LIST OF WHAT REMAINS: your final message gives an hour range for work left:\n{}\nList the remaining pieces as two or more bullets in the final message, under it or a `What remains:` lead-in - each plan step no task box covers yet among them (a placeholder task that only files later tasks does not cover them).\nThe range is not of work left? A line of the final message starting `ESTIMATE_OK: <reason: 2+ words, 8+ characters>`.", shown.join("\n")))
}

#[cfg(test)]
mod tests;
