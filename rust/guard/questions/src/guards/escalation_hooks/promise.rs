// THE PROMISE CHECK AND THE OWED LIST'S STOP RULES. A session forgets what it says it will do later, so each such promise is read and
// either written down or judged for whether a tool should enforce it. Two kinds of promise are read from what the session said this
// TURN, and no other future tense:
//
// - a DEFERRED ONE-OFF (`I'll file X once the landing finishes`) is held until `make owe` has written it to the owed list
//   ([`super::owed`]), and a later Stop is held over an open item that is due, at most once in each hold interval;
// - a STANDING CHANGE in how the session works (`What I'll change, starting now`) is held, across turns, until `escalation-check`
//   (its MODE PROMISE) was dispatched for it and its ruling recorded (`make promise-ruled`); a Stop passes while the check is out,
//   for `owed::wait_minutes` and no longer; a NOT ENFORCED ruling also owes the final message the plain words that it is an
//   intention and no guarantee.
//
// A FILING DONE IN ITS OWN TURN OWES NOTHING ([`promises`]): `I'll file X after the landing`, then a `make task-add` or `make claim`
// later in the same turn whose result is no error. `file` is the one verb with a command that does it; a tag, a
// note or a spec edit put off and then done is an edit like any other of the work in hand, so its answer is `make stop-pass`. This spares
// a rare case, not a common one.
//
// THE WHOLE TURN IS READ, not the final message alone, since a promise is as often said mid-turn (`so I'll tag it once that lands`)
// and never repeated at the end. A turn starts at the last `user` record that is no tool result and no hook feedback (`isMeta`): the
// GM's message or a task notification - so a Stop refused and stopped again is still the same turn, its promise still in view.
//
// NOT READ: the next step of the work in hand (`when T125 lands I'll restart the lane`, `I'll brief T129 next`), which the lane rule at
// the Stop and the watchdog's wakes cover - but a step waiting on a named task's landing is [`landing`]'s - and an offer that waits on
// the GM's word (`Say go and I'll file ...`). The detection is narrow on purpose: a deferral is one of a short list of bookkeeping verbs
// (file, tag, add, record, write, ...) with its trigger in the same sentence or in its list's lead-in, never `restart`, `land`, `brief`,
// `carry`, `run`; a to-do heading (`Still to do:`) defers its items that open with the bare verb. The lists are fitted to final messages
// the session wrote (`karo-guard --escalation promise-scan` shows what they read in a transcript); the escapes are a line of the final
// message that STARTS `PROMISE_OK: <reason>`, two words or more, recorded, and for the owed and the unfiled holds a command,
// `make stop-pass` (`owed::stop_pass`): a deferral is held only where nothing of the session's carries it ([`carried`]).

use std::path::Path;

use karo_text::regex::Lazy;
use serde_json::{Map, Value};

use super::{backward, blank, get, matches_any, owed, re, read_state, short, write_fields};
use super::{said, words, CODE, FENCE, FILTER, ITEM, QUOTED};
use karo_base::escape::enough;
use karo_base::state::field;
use karo_hooks::protocol::{Answer, Event};
use karo_os::log;
use karo_os::session::Session;
use karo_os::sha1;

// The rest of a clause: anything up to a `.`, `!`, `?`, `;` or `:` that ends it (one before a blank or the line's end, so `report.md`
// ends none). The colon too: `I'll add it to T294: when a landing proceeds ...` names what is added, no trigger.
const GAP: &str = r"(?:(?![.!?;:](?:\s|$)).)*?";
// The bookkeeping verbs: the one-offs a session defers and drops. `write ... rows` is left out: a ledger row owed to the landing in
// hand is that landing's next step; so is `write` the feature's next document, the task list or the plan (`Once the review clears,
// I'll write the task list and start building phase 1`), but not a plan section. `bring` only as `bring <it> in(to) line` (`I'll bring
// the spec in line once this is landed`): `I'll bring T125's change into my clone` is the work in hand.
macro_rules! verbs {
    () => {
        r"(?:file|tag|add|record|write(?!\s+(?:the\s+|that\s+|those\s+|its\s+)?(?:(?:ledger\s+)?rows?|task\s+list|tasks|plan)\b(?!\s+section))|note|update|document|amend|fix|log|raise|rename|remove|delete|bring(?=\s+(?:\S+\s+){1,5}?in(?:to)?\s+line\b))\b"
    };
}
// The first word of each verb of `verbs!`, for the word check: a pattern of theirs takes some 30 to 60 ms of processor to build, so none
// is built for an `I'll` that names no such verb (`I'll have it ready when you're back`).
const VERBS: [&str; 16] = [
    "file", "tag", "add", "record", "write", "note", "update", "document", "amend", "fix", "log",
    "raise", "rename", "remove", "delete", "bring",
];
// `I'll <a bookkeeping verb>`.
const I_DO: &str = concat!(r"\bI(?:'ll| will)\s+(?:also\s+|then\s+)?", verbs!());
// A heading that puts its list off with no `I'll` and no trigger word (`**Still to do:**` over `- File the T82 bundle gap.`).
const TO_DO: &str = r"\b(?:still to do|left to do|to do later|to do after(?:wards)?|still owed)\b";
// What defers it. `at least once` is a count (`a closure that runs at least once`).
const TRIGGER: &str = r"\b(?:afterwards?|after|(?<!at least )once|when|later|as soon as)\b";
// The session speaking of itself.
const FIRST: &str = r"\bI(?:'ll|'m| will| am| won't| will not)\b";
// A change that stands.
const STANDS: &str =
    r"\b(?:from now on|starting now|going forward|from here on|in (?:the )?future|henceforth)\b";

static DEFERRED: Lazy = Lazy::new(
    |t| words::will_do(t, &VERBS) && words::trigger(t),
    || {
        re(&format!(
            "(?i)(?:{I_DO}{GAP}{TRIGGER}|{TRIGGER}{GAP}{I_DO})"
        ))
    },
);
// A sentence whose condition is the GM's word, blanked before a deferral is read (`Say go and I'll file the placeholder feature ...
// when the set is in`): his reply opens the turn that does it, so nothing put off is dropped. Only that sentence: a deferral beside
// it on the line is still read.
static ON_THE_GM: Lazy = Lazy::new(
    |t| said(t, &["say", "you"]),
    || {
        let rest = r"(?:(?![.!?](?:\s|$)).)*";
        re(&format!(
            r"(?i){rest}?(?:\bsay\s+(?:go|yes|the word|so)\b|\b(?:if|once|when|after|as soon as)\s+you(?:'ve|'re|\s+have|\s+are)?\s+(?:\w+\s+)?(?:agree|approve|confirm|decide|say|said|repl|answer|finish|give|gave|want|prefer|ok|choose|pick|rule)\w*|\b(?:with|on)\s+your\s+(?:go-ahead|approval|ok|okay|word|go|say-so)\b){rest}[.!?]?"
        ))
    },
);
// A list item that opens `I'll <verb>`, deferred by its list's lead-in (`- I'll file the deadlock` under `**When it lands:**`).
static ITEM_DOES: Lazy = Lazy::new(
    |t| words::item(t) && words::will_do(t, &VERBS),
    || re(&format!(r"(?i)^(?:[-*]|\d+[.)])\s+[*_]*{I_DO}")),
);
// A list item that opens with the bare verb (`- File the T82 bundle gap.`), read only under a to-do heading: under a trigger's
// lead-in (`When the gate fails:`) a bare verb is as often what a tool does.
static ITEM_BIDS: Lazy = Lazy::new(words::item, || {
    re(concat!(r"(?i)^(?:[-*]|\d+[.)])\s+[*_]*", verbs!()))
});
static TRIGGERED: Lazy = Lazy::new(words::trigger, || re(&format!("(?i){TRIGGER}")));
static TO_DO_LEAD: Lazy = Lazy::new(
    |t| said(t, &["to do", "still owed"]),
    || re(&format!("(?i){TO_DO}")),
);
// `I'll always`, `I'll make sure to always` (`where it always has` is no promise), `I'll make future briefs` and `What I'll change
// now.` (a heading over how the session will work).
static STANDING: Lazy = Lazy::new(could_stand, || {
    re(&format!(
        r"(?i)(?:{FIRST}{GAP}{STANDS}|{STANDS},?\s+I\b|\bI(?:'ll| will)\s+(?:\w+\s+){{0,3}}?always\b|\bI(?:'ll| will)\s+make\s+(?:all\s+|every\s+|my\s+)?future\b|\bwhat I(?:'ll| will)\s+(?:change|do differently)\b|{CEASE})"
    ))
});
// A promise to cease or keep to a behavior with no `from now on` in it (`I'll stop telling builders to build on other branches' tips`).
// Most `I'll stop` and `I won't` a session says are one-offs, so each is read only in the form that stands: `I'll stop` only before a
// gerund (`I'll stop it`, `I'll stop and report`, `I'll stop there` are the work in hand), `I won't` only with `again`, `anymore` or
// `ever` and no `until` after it (`I won't touch the tree until it finishes`); `I'll no longer`, `I'll never` and `I'll make sure to`
// as they stand.
const CEASE: &str = concat!(
    r"\bI(?:'ll| will)\s+(?:stop\s+(?!(?:no|any|every|some)thing\b)\w+ing\b|no\s+longer\b|never\b|(?:make|be)\s+sure\s+to\b)",
    r"|\bI\s+(?:won't|will\s+not)\b(?:(?![.!?;:](?:\s|$)).)*?\b(?:again|anymore|any\s+more|any\s+longer|ever)\b",
    r"(?!(?:(?![.!?;:](?:\s|$)).)*?\b(?:until|till|unless|before|while)\b)"
);
// Whether `text` could match [`STANDING`], a branch of the pattern a line: the session's `I` beside a phrase that stands; `I'll ...
// always`; `what I'll change`; `I'll` and what ceases or keeps to a behavior; `I won't` beside a word of repeating.
fn could_stand(text: &str) -> bool {
    let stands = [
        "from now on",
        "starting now",
        "going forward",
        "from here on",
        "future",
        "henceforth",
    ];
    let changes = || said(text, &["what i'll", "what i will"]);
    let ceases = || {
        words::will_do(text, &["stop", "never"])
            || (words::will_do(text, &["no"]) && said(text, &["longer"]))
            || (words::will_do(text, &["make", "be"]) && said(text, &["sure"]))
    };
    let wont = || words::will_do(text, &["not"]) || words::follows(text, &["i"], 1, &["won't"]);
    let again = || said(text, &["again", "any", "ever"]) && wont();
    (said(text, &stands) && words::first_person(text))
        || (words::will(text) && said(text, &["always"]))
        || changes()
        || ceases()
        || again()
}
// A command that files: a task or a feature.
static FILING: Lazy = Lazy::new(
    |t| t.contains("make") && (t.contains("task-add") || t.contains("claim")),
    || re(r"\bmake\b[^;&|\n]*?\s(?:task-add|claim)\b"),
);
// A deferral whose verb is `file`: the one verb with a command that does it.
static FILES: Lazy = Lazy::new(|t| said(t, &["file"]), || re(r"(?i)\bfile\b"));
// What a NOT ENFORCED promise must be called in the final message.
static INTENTION: Lazy = Lazy::new(|t| said(t, &["intention"]), || re(r"(?i)\bintention\b"));
static NO_GUARANTEE: Lazy = Lazy::new(
    |t| said(t, &["guarantee"]),
    || re(r"(?i)\b(?:no|not a|not|without a?)\s*guarantee"),
);

// The rule a line was read by.
pub(crate) const DEFERRAL: &str = "deferred-one-off";
pub(crate) const CHANGE: &str = "standing-change";

// One promise read: its rule, the words that matched, its line as read (code spans and quotations blanked) and its line as SAID, the
// one a refusal quotes. Quoted with its code spans blanked, the line would read as a different sentence, and the session would think
// that rewording its ruling could lift the hold.
#[derive(Debug, PartialEq, Eq, Clone)]
pub(crate) struct Hit {
    pub rule: &'static str,
    pub phrase: String,
    pub line: String,
    pub said: String,
}

fn found(pattern: &Lazy, text: &str) -> Option<String> {
    let m = pattern.on(text)?.find(text).ok().flatten()?;
    Some(m.as_str().to_owned())
}

// The promises `text` makes, each line once a rule: fences, code spans, quotations and quoted lines are not the session's words.
pub(crate) fn detect(text: &str) -> Vec<Hit> {
    let body = blank(&FENCE, text).replace('\u{2019}', "'");
    let raws: Vec<&str> = body.lines().map(str::trim).collect();
    let lines: Vec<String> = raws
        .iter()
        .map(|raw| blank(&QUOTED, &blank(&CODE, raw)))
        .collect();
    let mut out: Vec<Hit> = Vec::new();
    for (at, s) in lines.iter().enumerate() {
        if s.starts_with('>') {
            continue;
        }
        let lead = || {
            let before = lines[..at].iter().rev();
            let mut rest = before.skip_while(|l| l.is_empty() || matches_any(&ITEM, l));
            rest.next()
                .filter(|l| l.trim_end_matches(['*', '_']).ends_with(':'))
        };
        let under = || {
            let head = lead()?;
            let (does, to_do) = (found(&ITEM_DOES, s), found(&TO_DO_LEAD, head));
            let bid = || to_do.as_ref().and_then(|_| found(&ITEM_BIDS, s));
            let item = does.or_else(bid)?;
            let why = to_do.clone().or_else(|| found(&TRIGGERED, head))?;
            Some(format!("{why} ... {item}"))
        };
        // a sentence blanked takes its words whole, so a line that could hold no deferral as written holds none with it gone
        let own = DEFERRED.on(s).map(|_| blank(&ON_THE_GM, s));
        let deferred = own.and_then(|own| found(&DEFERRED, &own)).or_else(under);
        let hits = [(DEFERRAL, deferred), (CHANGE, found(&STANDING, s))];
        for (rule, phrase) in hits {
            let Some(phrase) = phrase else { continue };
            let (line, said) = (short(s), short(raws[at]));
            if !out.iter().any(|h| h.rule == rule && h.line == line) {
                out.push(Hit {
                    rule,
                    phrase,
                    line,
                    said,
                });
            }
        }
    }
    out
}

// Does `rec` start a turn: a `user` record that is no hook feedback and no tool result?
pub(crate) fn boundary(rec: &Value) -> bool {
    if field(rec, "type") != "user"
        || rec
            .get("isMeta")
            .is_some_and(|m| !m.is_null() && *m != Value::Bool(false))
    {
        return false;
    }
    match rec.pointer("/message/content") {
        Some(Value::String(_)) => true,
        Some(Value::Array(c)) => {
            let any = |kind: &str| c.iter().any(|x| field(x, "type") == kind);
            any("text") && !any("tool_result")
        }
        _ => false,
    }
}

// What a record of a turn holds for the rules: words the session said, a dispatch of the filter, a filing command by its call's
// id, and a call's result - whether it failed.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Said(String),
    Filter,
    Filing(String),
    Result(String, bool),
}

// Does `command` file, its exit status the filing's own? Whatever follows the `make` - a pipe (`| tail`), a `;`, a background
// `&` - reports its own status in the filing's place, so a refused filing would read as done: such a command releases nothing.
// `&&` and `2>&1` hide no failure.
fn files(command: &str) -> bool {
    let Some(m) = FILING
        .on(command)
        .and_then(|r| r.find(command).ok().flatten())
    else {
        return false;
    };
    let rest = command[m.end()..].replace("2>&1", "").replace("&&", "");
    !rest.contains(['|', ';', '&', '\n'])
}

// The parts of one record, in its order.
pub(crate) fn parts(rec: &Value) -> Vec<Part> {
    let blocks = rec.pointer("/message/content").and_then(Value::as_array);
    let assistant = field(rec, "type") == "assistant";
    let part = |x: &Value| match (assistant, field(x, "type")) {
        (true, "text") => Some(Part::Said(field(x, "text").to_owned())),
        (true, "tool_use") => {
            let filter = ["Agent", "Task"].contains(&field(x, "name"))
                && x.pointer("/input/subagent_type").and_then(Value::as_str) == Some(FILTER);
            let command = x.pointer("/input/command").and_then(Value::as_str);
            let filing = command.is_some_and(files);
            if filter {
                Some(Part::Filter)
            } else {
                filing.then(|| Part::Filing(field(x, "id").to_owned()))
            }
        }
        (false, "tool_result") => {
            let failed = x.get("is_error").and_then(Value::as_bool) == Some(true);
            Some(Part::Result(field(x, "tool_use_id").to_owned(), failed))
        }
        _ => None,
    };
    blocks.into_iter().flatten().filter_map(part).collect()
}

// This turn: when it started ("" where no start is found), what the session said in it, what it said AFTER the last filing command
// that did not fail (all of it where there is none), the `I'll file ...` lines its filings answer - ONE a filing, the oldest said
// before it and not yet answered, so two filings promised and one made leave one held - and whether `escalation-check` was
// dispatched in it - true where the transcript cannot be read, as the question rule reads it.
pub(crate) struct Turn {
    pub start: String,
    pub text: String,
    pub after: String,
    pub filed: Vec<Hit>,
    pub filtered: bool,
}

// A turn's parts, in order, read.
pub(crate) fn read(parts: &[Part]) -> Turn {
    let done = |id: &String| parts.contains(&Part::Result(id.clone(), false));
    let filed = parts
        .iter()
        .rposition(|p| matches!(p, Part::Filing(id) if done(id)));
    let words = |from: usize| {
        let said = parts[from..].iter().filter_map(|p| match p {
            Part::Said(text) => Some(text.as_str()),
            _ => None,
        });
        said.collect::<Vec<_>>().join("\n")
    };
    let (mut waiting, mut answered): (Vec<Hit>, Vec<Hit>) = Default::default();
    for p in parts {
        match p {
            Part::Said(text) => {
                let a_filing = |h: &Hit| h.rule == DEFERRAL && matches_any(&FILES, &h.phrase);
                waiting.extend(detect(text).into_iter().filter(a_filing));
            }
            Part::Filing(id) if done(id) && !waiting.is_empty() => answered.push(waiting.remove(0)),
            _ => {}
        }
    }
    Turn {
        start: String::new(),
        text: words(0),
        after: words(filed.unwrap_or(0)),
        filed: answered,
        filtered: parts.contains(&Part::Filter),
    }
}

// The turn at the transcript's end.
pub(crate) fn turn(path: &str) -> Turn {
    let (mut start, mut records) = (String::new(), Vec::new());
    let walked = backward(path, &mut |rec| {
        if boundary(rec) {
            start = field(rec, "timestamp").chars().take(19).collect();
            return true;
        }
        records.push(parts(rec));
        false
    });
    let all: Vec<Part> = records.into_iter().rev().flatten().collect();
    let turn = read(&all);
    Turn {
        start,
        filtered: turn.filtered || walked.is_err(),
        ..turn
    }
}

// The promises a turn and its final message make, and those RELEASED: a deferred `I'll file ...` said before a filing command of
// the same turn that did not fail, and not said again after it - the turn did what it put off (the one verb with a command that
// does it; for the rest the escape stands), one line a filing ([`Turn::filed`]). A line that puts a second thing off (`I'll file it
// afterwards, and I'll tag T117 once that lands`) is released of nothing.
pub(crate) fn promises(turn: &Turn, last: &str) -> (Vec<Hit>, Vec<Hit>) {
    let all = detect(&format!("{}\n{last}", turn.text));
    let still = detect(&format!("{}\n{last}", turn.after));
    let alone = |h: &Hit| detect(&h.line.replacen(&h.phrase, "", 1)).is_empty();
    all.into_iter().partition(|h| {
        let filed = turn.filed.contains(h) && alone(h);
        !filed || still.contains(h)
    })
}

// The reason after `token` where it starts a line of `message`; None where no line starts with it.
fn escape(token: &str, message: &str) -> Option<String> {
    // seven rules ask it at every Stop, each of its own token
    if !message.contains(token) {
        return None;
    }
    let pattern = re(&format!(r"(?m)^[ \t]*{token}[ \t]*[=:][ \t]*(.*)$"));
    karo_base::escape::given(&pattern, message)
}

fn listed(hits: &[&Hit]) -> String {
    let lines: Vec<String> = hits.iter().map(|h| format!("  {}", h.said)).collect();
    lines.join("\n")
}

// What one rule's hits owe before any list or ruling is read: nothing, a refusal, or the check itself.
enum Gate {
    Pass,
    Refuse(String),
    Check,
}

// The escape and the once-a-set `detected` record of one rule's hits.
fn gate(
    guard: &str,
    token: &str,
    hits: &[&Hit],
    event: &Event,
    session: &Session,
    clone: &Path,
) -> Gate {
    let fire = |what: &str, detail: &str, rule: &str| {
        log::fire(guard, what, detail, rule, &event.input, session);
    };
    match escape(token, field(&event.input, "last_assistant_message")) {
        Some(why) if enough(&why) => {
            // ESCAPE RECORDED HERE: DEFER_OK, ESTIMATE_OK, LANDING_OK, PROMISE_OK, UNDERWAY_OK
            fire("escaped", &why, token);
            return Gate::Pass;
        }
        Some(_) => {
            fire("blocked", "no reason", &format!("{token}-no-reason"));
            return Gate::Refuse(format!("{token} WITH NO REASON: say why on the same line: `{token}: <reason: 2+ words, 8+ characters>`."));
        }
        None => {}
    }
    if hits.is_empty() {
        return Gate::Pass;
    }
    seen(guard, hits, event, session, clone);
    Gate::Check
}

// The hash of the lines `hits` of the rule `guard`, kept as the ones it last held over; a set not seen before is recorded `detected`.
fn seen(guard: &str, hits: &[&Hit], event: &Event, session: &Session, clone: &Path) -> String {
    let (key, seen) = (sha1::hex(listed(hits).as_bytes()), format!("{guard}_seen"));
    if get(&read_state(clone), &seen) != key {
        write_fields(clone, &[(seen.as_str(), key.clone())]);
        for h in hits {
            log::fire(guard, "detected", &h.line, h.rule, &event.input, session);
        }
    }
    key
}

// Whether the rule `guard` holds over `hits`: there are some, and `make stop-pass` was not given for these lines.
fn holds(guard: &str, hits: &[&Hit], event: &Event, session: &Session, clone: &Path) -> bool {
    !hits.is_empty()
        && owed::stop_pass::given(clone, guard, &seen(guard, hits, event, session, clone)).is_none()
}

// The two lines that were these rules' escapes until 2026-12-24. They are read no more, so a message that still carries one is held once a
// session and told so: the GM reads them, and a session's own notes go on asking for them.
// PROCESS: GM_ESCALATIONS_FILTERED.one_off_owed
fn retired(event: &Event, session: &Session, clone: &Path) -> Option<String> {
    let message = field(&event.input, "last_assistant_message");
    let line = ["OWED_OK", "UNFILED_OK"]
        .into_iter()
        .find(|t| escape(t, message).is_some())?;
    let sid = field(&event.input, "session_id");
    let told = get(&read_state(clone), "lines_retired");
    if told.split_whitespace().any(|t| t == sid) {
        return None;
    }
    write_fields(clone, &[("lines_retired", format!("{told} {sid}"))]);
    log::fire(
        "owed",
        "blocked",
        line,
        "line-retired",
        &event.input,
        session,
    );
    Some("OWED_OK: and UNFILED_OK: ARE READ NO MORE. Leave both out of this message, later ones and your notes. A hold that still stands names the command that answers it.".to_owned())
}

// The owed list's rule: a deferred one-off of this turn is owed, and an open item that is due is named, once in each hold interval.
// PROCESS: GM_ESCALATIONS_FILTERED.one_off_owed
fn owed_rule(
    hits: &[Hit],
    turn: &Turn,
    event: &Event,
    session: &Session,
    clone: &Path,
) -> Option<String> {
    let mine: Vec<&Hit> = hits.iter().filter(|h| h.rule == DEFERRAL).collect();
    let lines: Vec<&str> = mine.iter().map(|h| h.line.as_str()).collect();
    let message = field(&event.input, "last_assistant_message");
    let (loose, written) = owed::unheld(clone, &lines, message, &turn.start);
    let mine: Vec<&Hit> = loose.iter().map(|&i| mine[i]).collect();
    if written < mine.len() {
        if let Some(by) = carried::by(event) {
            log::fire("owed", "permitted", &by, "carried", &event.input, session);
        } else if holds("owed", &mine, event, session, clone) {
            log::fire(
                "owed",
                "blocked",
                &mine[0].line,
                DEFERRAL,
                &event.input,
                session,
            );
            return Some(format!("PROMISED FOR LATER, NOT OWED: this turn puts {} one-off(s) off and the owed list holds {written} written this turn:\n{}\nOne each, even while a gate runs: make owe NOTE=\"<what>\" WHEN=\"<its trigger>\"\nAlready done? make stop-pass RULE=owed WHY=\"<2+ words, under 100 characters>\", nothing of it in the message.", mine.len(), listed(&mine)));
        }
    }
    let transcript = field(&event.input, "transcript_path");
    let reads = owed::reads::latest(clone, transcript);
    let late = owed::remind(clone, owed::now(), transcript, &reads);
    if late.is_empty() {
        return None;
    }
    log::fire(
        "owed",
        "blocked",
        &late.join("; "),
        "owed-open",
        &event.input,
        session,
    );
    Some(format!("OWED, DUE:\n  {}\nDo each and close it: make owed-done ID=<n> [NOTE=\"<what was done>\"]\nIts work out already? A Stop passes while an agent whose prompt names #<n> runs.\nOne left open is named again in {} minutes; `make owed` lists them.", late.join("\n  "), owed::hold_minutes()))
}

// The filter's own dispatch and return, kept for the promise rule: the check runs in the background and its return is a task
// notification, a NEW turn, so the turn's text alone cannot say a check is out. Out, it is marked with the second of its dispatch: a
// check not back `owed::wait_minutes` later (killed, no `SubagentStop`) is waited for no longer.
pub(crate) fn filter_out(clone: &Path, out: bool) {
    let mark = if out {
        owed::now().to_string()
    } else {
        String::new()
    };
    write_fields(clone, &[("filter_out", mark)]);
}

// When the `escalation-check` that is still out was dispatched, in seconds; none where none is.
fn filter_since(state: &Map<String, Value>) -> Option<u64> {
    get(state, "filter_out").parse().ok()
}

// Whether an `escalation-check` is out at `now` and not yet overdue: a Stop asks for no verdict that it is about to bring.
pub(super) fn filter_awaited(state: &Map<String, Value>, now: u64) -> bool {
    filter_since(state).is_some_and(|at| now < at + owed::wait_minutes() * 60)
}

fn clear(clone: &Path) {
    let none = String::new;
    write_fields(
        clone,
        &[("promise_open", none()), ("promise_filtered", none())],
    );
}

// The promise check: a standing change is OPEN from the turn that makes it - across the turns after, its lines kept in the hook's
// state - until `escalation-check` was dispatched for it and a ruling recorded since that turn began. While the check is out a
// Stop passes (its return wakes the session, as a review's does); a NOT ENFORCED ruling also owes the plain words.
// PROCESS: GM_ESCALATIONS_FILTERED.standing_change_ruled
fn promise_rule(
    hits: &[Hit],
    turn: &Turn,
    event: &Event,
    session: &Session,
    clone: &Path,
) -> Option<String> {
    let mine: Vec<&Hit> = hits.iter().filter(|h| h.rule == CHANGE).collect();
    let message = field(&event.input, "last_assistant_message");
    match gate("promise", "PROMISE_OK", &mine, event, session, clone) {
        Gate::Refuse(text) => return Some(text),
        Gate::Pass if escape("PROMISE_OK", message).is_some() => {
            clear(clone);
            return None;
        }
        Gate::Pass | Gate::Check => {}
    }
    let state = read_state(clone);
    let mut open = get(&state, "promise_open");
    if !mine.is_empty() && open != listed(&mine) {
        let at = if open.is_empty() {
            turn.start.clone()
        } else {
            get(&state, "promise_at")
        };
        open = listed(&mine);
        write_fields(clone, &[("promise_open", open.clone()), ("promise_at", at)]);
    }
    if open.is_empty() {
        return None;
    }
    let state = read_state(clone);
    let filtered = turn.filtered || !get(&state, "promise_filtered").is_empty();
    if turn.filtered {
        write_fields(clone, &[("promise_filtered", "1".to_owned())]);
    }
    let block = |rule: &str, text: String| {
        log::fire("promise", "blocked", &open, rule, &event.input, session);
        Some(text)
    };
    let ruled = owed::rulings_since(clone, &get(&state, "promise_at"));
    if ruled.is_empty() && filtered && filter_since(&state).is_some() {
        if filter_awaited(&state, owed::now()) {
            return None;
        }
        let wait = owed::wait_minutes();
        return block("check-not-back", format!("STANDING PROMISE, ITS CHECK NOT BACK: escalation-check, dispatched over {wait} minutes ago, has returned no ruling on:\n{open}\nDispatch it again (`MODE: PROMISE`, each line) and record each ruling: make promise-ruled RULING=<its ruling> PROMISE=\"<its words>\" NAMED=\"<the guard or the task>\"\nNo standing change in it? A line of the final message starting `PROMISE_OK: <reason: 2+ words, 8+ characters>`."));
    }
    // a ruling recorded with no dispatch is named as such: told only that it is not ruled, the session would record the ruling again in
    // other words, and the hold reads no wording at all
    if !ruled.is_empty() && !filtered {
        return block("ruled-unchecked", format!("STANDING PROMISE, RULED WITHOUT ITS CHECK: a ruling was recorded without an `escalation-check` dispatch; only the check's ruling counts (re-recording changes nothing):\n{open}\nDispatch `escalation-check` with `MODE: PROMISE` and each promise line above - a Stop passes while it is out - then record the ruling it returns:\n  make promise-ruled RULING=ALREADY-ENFORCED|EXTEND|FILE|NOT-ENFORCED PROMISE=\"<its words>\" NAMED=\"<the guard or the task>\"\nNo standing change in it? A line of the final message starting `PROMISE_OK: <reason: 2+ words, 8+ characters>`."));
    }
    if ruled.is_empty() || !filtered {
        return block("promise-unruled", format!("STANDING PROMISE, NOT RULED: you promised a change in how you work, and escalation-check's ruling on it is not recorded:\n{open}\nDispatch `escalation-check` with `MODE: PROMISE` and each line - a Stop passes while it is out - then record each ruling it returns:\n  make promise-ruled RULING=ALREADY-ENFORCED|EXTEND|FILE|NOT-ENFORCED PROMISE=\"<its words>\" NAMED=\"<the guard or the task>\"\nNo standing change in it? A line of the final message starting `PROMISE_OK: <reason: 2+ words, 8+ characters>`."));
    }
    let plain = matches_any(&INTENTION, message) && matches_any(&NO_GUARANTEE, message);
    let loose: Vec<String> = ruled
        .iter()
        .filter(|r| field(r, "ruling") == "NOT-ENFORCED")
        .map(|r| format!("  {}", field(r, "promise")))
        .collect();
    if loose.is_empty() || plain {
        clear(clone);
        return None;
    }
    block("not-enforced-unsaid", format!("PROMISE NOT ENFORCED, AND NOT SAID SO: escalation-check ruled that nothing enforces\n{}\nSay so in the final message in plain words: it is an intention and no guarantee.", loose.join("\n")))
}

// One rule of the Stop: its refusal, or none.
type Rule = fn(&[Hit], &Turn, &Event, &Session, &Path) -> Option<String>;

// Every rule of this module on one Stop of the session, each timed as a part of its own, so that a slow Stop names the rule that spent
// the time; a subagent's message is never read.
pub(crate) fn stop(event: &Event, session: &Session, clone: &Path) -> Vec<Answer> {
    let input = &event.input;
    if !field(input, "agent_id").is_empty() {
        return Vec::new();
    }
    let turn = karo_hooks::protocol::timing::part("turn", || turn(field(input, "transcript_path")));
    let (hits, released) = karo_hooks::protocol::timing::part("detect", || {
        promises(&turn, field(input, "last_assistant_message"))
    });
    for h in &released {
        log::fire(
            "owed",
            "permitted",
            &h.line,
            "filed-in-turn",
            input,
            session,
        );
    }
    let rules: [(&'static str, Rule); 7] = [
        ("owed", owed_rule),
        ("standing", promise_rule),
        ("defer", defer::rule),
        ("estimate", estimate::rule),
        ("underway", underway::rule),
        ("landing", landing::rule),
        ("unfiled", unfiled::rule),
    ];
    rules
        .iter()
        .filter_map(|(name, rule)| {
            karo_hooks::protocol::timing::part(name, || rule(&hits, &turn, event, session, clone))
        })
        .chain(retired(event, session, clone))
        .map(Answer::Refuse)
        .collect()
}

mod carried;
mod defer;
mod estimate;
mod underway;

pub(crate) mod landing;
mod unfiled;

#[cfg(test)]
mod tests;
