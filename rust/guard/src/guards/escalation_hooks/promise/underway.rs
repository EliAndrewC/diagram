// WORK SAID TO BE UNDER WAY WITH NOTHING DOING IT (489 T55): a final message that says the session's own work goes on past the turn
// (`I'm checking that now and will report the figures once it closes`) is held while nothing of the session runs and no open owed
// item the line names would wake it. The ways out: start the work, register its wake (`make owe`), or say what is left. A line that
// STARTS `UNDERWAY_OK: <reason>`, two words or more, recorded, is the escape. WHY: on 2026-12-18 at 14:26:42Z the coordinator ended
// a turn on those words with no agent, background command or wake for the check (the Stop's list empty), only an idle watchdog,
// and the GM caught it. `pool_idle_hooks` and the watchdog judge the lane, the builders and the owed list, never the words.
//
// Read from the FINAL MESSAGE alone, its fences, code spans, quotations and `>` lines blanked, as [`super::estimate`] reads it. Two
// shapes, the session its own subject: `I'm <a verb of work> ... now` (`currently`, `still`, `at the moment`), and `I'll report ...
// once <X>` (`tell you`, `let you know`, `get back to you`). Not read: another's work (`the builder will report once`), a hold
// (`I'm keeping`, `leaving`, `letting`), and a report that waits on the GM's own act (`When you're back, I'll report`). Replayed over
// the 291 final messages of 2026-12-12..18 whose Stop listed nothing running, the figures are in 489 T55's plan section.
//
// WHAT RUNS is the Stop's own `background_tasks`, the harness's list: an entry counts unless it is a shell that only watches
// (`make watchdog`, `make lane-wait`), which does none of the work said. Any other entry passes, whatever it does: the words name
// no task to match it by. A payload with no list says nothing of what runs, and is not judged.
// GUARD_EDIT_OK: feature 489 T55 - work said to be under way with nothing of the session running, held at the Stop

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use super::{blank, gate, matches_any, owed, re, short, Gate, Hit, Turn};
use super::{CODE, FENCE, GAP, ON_THE_GM, QUOTED, TRIGGER};
use crate::guards::stall_watchdog_hooks::pass;
use crate::protocol::Event;
use crate::shared::log;
use crate::shared::session::Session;
use crate::shared::shape::shlex;
use crate::shared::state::field;

// `I'm <a verb of work>` said of the present, the word of time before the verb, after it or before the `I`; `still` only before it
// (2026-12-13 22:24Z: `I'm running the old lane-wait, which still wakes on every ...` says it of another thing).
static WORKING: LazyLock<Regex> = LazyLock::new(|| {
    let verb = r"(?:check|runn|investigat|look|work|do|measur|test|fix|build|writ|read|verify|review|digg|trac|compar|go)ing\b";
    let now = r"\b(?:now|currently|still|at the moment)\b";
    let am = r"\bI(?:'m| am)\s+";
    re(&format!(
        r"(?i)(?:{am}(?:right\s+)?{now}\s+{verb}|{am}(?:also\s+)?{verb}{GAP}\b(?:now|currently|at the moment)\b|{now}{GAP}{am}{verb})"
    ))
});
// `I'll report ... once <X>`, its trigger on either side, or `I ... and will report ... once <X>`.
static REPORTS: LazyLock<Regex> = LazyLock::new(|| {
    let says = r"(?:(?!not\b)\w+\s+){0,2}?(?:report|tell\s+you|let\s+you\s+know|update\s+you|(?:get|come)\s+back|follow\s+up)\b";
    let will = r"\bI(?:'ll| will)\s+";
    re(&format!(
        r"(?i)(?:(?:{will}|\bI\b{GAP}\band\s+will\s+){says}{GAP}{TRIGGER}|{TRIGGER}{GAP}{will}{says})"
    ))
});
// A clause that waits on the GM's return, which [`ON_THE_GM`]'s verbs do not hold (2026-12-17 22:53Z: `When you're back, I'll report
// where things stand`): its sentence is blanked.
static GM_BACK: LazyLock<Regex> = LazyLock::new(|| {
    let rest = r"(?:(?![.!?](?:\s|$)).)*";
    re(&format!(
        r"(?i){rest}?\b(?:when|once|after|as soon as)\s+you(?:'re|\s+are)?\s+(?:back|return|ready|here|awake|up)\b{rest}[.!?]?"
    ))
});

static SENTENCE: LazyLock<Regex> = LazyLock::new(|| re(r"\S.*?(?:[.!?](?=\s)|$)"));

// Does `s` say the session's own work goes on past the turn?
pub(crate) fn underway(s: &str) -> bool {
    let own = blank(&GM_BACK, &blank(&ON_THE_GM, s));
    matches_any(&WORKING, &own) || matches_any(&REPORTS, &own)
}

// `raw` as the rule reads it: its code spans and quotations blanked.
fn own_words(raw: &str) -> String {
    blank(&QUOTED, &blank(&CODE, raw))
}

// The sentence of the line `raw` that says it, the one a refusal quotes: 14:26Z's stood past the 200 characters [`short`] keeps.
// The whole line where no sentence alone does.
fn saying(raw: &str) -> &str {
    let mut each = SENTENCE.find_iter(raw).map_while(Result::ok);
    each.find(|m| underway(&own_words(m.as_str())))
        .map_or(raw, |m| m.as_str())
}

// Does the shell `command` only watch: every make or gate call in it the watchdog's or the lane's wait, a `cd` aside? One the
// shell's words cannot be read from counts as work.
fn watches(command: &str) -> bool {
    let spaced = command.replace("&&", " && ").replace(';', " ; ");
    let words = shlex(&spaced).unwrap_or_default();
    let mut calls = words
        .split(|w| w == "&&" || w == ";")
        .filter(|c| c.first().is_some_and(|w| w != "cd"))
        .peekable();
    let watcher =
        |c: &[String]| pass::watchdog_make(c) || pass::lane_wait_make(c) || pass::waits_on_lane(c);
    calls.peek().is_some() && calls.all(watcher)
}

// The rule, on one Stop of the coordinating session (`promise::stop` asks it beside the owed, promise, defer and hour-range rules).
pub(crate) fn rule(
    _: &[Hit],
    _: &Turn,
    event: &Event,
    session: &Session,
    clone: &Path,
) -> Option<String> {
    let tasks = event.input.get("background_tasks")?.as_array()?;
    let works = |t: &Value| !watches(field(t, "command"));
    if tasks.iter().any(works) {
        return None;
    }
    let message = field(&event.input, "last_assistant_message");
    let body = blank(&FENCE, message).replace('\u{2019}', "'");
    // each line alone, so one owed item holds every line that names it
    let unheld = |s: &str| !owed::unheld(clone, &[s], "", "").0.is_empty();
    let hits: Vec<Hit> = body
        .lines()
        .map(|raw| (raw.trim(), own_words(raw.trim())))
        .filter(|(_, s)| !s.starts_with('>') && underway(s) && unheld(s))
        .map(|(raw, s)| Hit {
            rule: "work-under-way",
            phrase: String::new(),
            line: short(&s),
            said: short(saying(raw)),
        })
        .collect();
    let mine: Vec<&Hit> = hits.iter().collect();
    match gate("underway", "UNDERWAY_OK", &mine, event, session, clone) {
        Gate::Pass => return None,
        Gate::Refuse(text) => return Some(text),
        Gate::Check => {}
    }
    let shown = super::listed(&mine);
    log::fire(
        "underway",
        "blocked",
        &shown,
        "work-under-way",
        &event.input,
        session,
    );
    Some(format!("WORK SAID TO BE UNDER WAY, NOTHING RUNNING: your final message says you are on it, and no agent or background task of this session runs:\n{shown}\nDo one before the turn ends:\n  - start it: do it now, dispatch an agent, or run it with run_in_background: true\n  - register its wake: make owe NOTE=\"<what>\" WHEN=\"<its trigger>\", its #<id> on that line\n  - reword the line as what is left, not as under way\nSomething else will wake you? Start a line: UNDERWAY_OK: <reason>"))
}

#[cfg(test)]
mod tests;
