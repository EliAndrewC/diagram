// PROCESS: `GM_ESCALATIONS_FILTERED`
//
// `escalation-hooks`: findings do not reach the GM until an independent check has filtered them, since a review's findings can
// rest on no project norm. A review agent's dispatch arms a requirement and an `escalation-check` dispatch disarms it; the turn
// may not close between (refused once per armed review, never a loop). A question or offer in the final message with no review
// behind it owes the filter too, and a question kept for the GM is named the turn it is kept. `ESCALATION_OK` with a reason in
// the dispatch prompt is the escape.
//
// Promises: a Stop also reads the turn for a deferred one-off, held until it is on the owed list, and a standing change in how
// the session works, held until the filter has ruled it - `promise.rs` the detection and the two rules, `owed.rs` the list and
// its commands.
//
// A lapse of the session's own admitted to the GM with nothing that mends it is read for by a small model from the Stop's background
// check, never here: `lapse.rs`. The GM's own words are read there too, for a correction that a question of our lists should have
// caught; the Stop is refused until that question is named: `miss.rs`.
//
// Only the session's own reviews count, once each, after they return. A sub-agent's dispatch (its payload's `agent_id`) neither
// arms nor disarms: a builder's own building-review is the builder's to dispose, and the session never relays its findings. A
// review the session dispatched is `out` until its `SubagentStop` (an agent the session dispatched, `spawnDepth` 1, of the armed
// type), and a Stop while it is out passes, since its return wakes the session; then the turn is refused once for it.

use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use fancy_regex::Regex;
use serde_json::{Map, Value};

use l7r_base::escape::{enough, reason};
use l7r_base::state::field;
use l7r_hooks::protocol::timing::part;
use l7r_hooks::protocol::{Answer, Event, Guard, Reply};
use l7r_lane_facts::shown;
use l7r_os::log::{self, civil};
use l7r_os::session::Session;
use l7r_os::sha1;
use l7r_records::gm_questions::{self, Level, Status};
use l7r_records::ledger;
use l7r_text::py_text::lines_kept;
use l7r_text::regex::Lazy;
use words::said;

pub const GUARD: Guard = Guard {
    name: "escalation-hooks",
    // a prompt is an event here because it is told the due owed items and the owed arbiter triggers
    // and a line to be displayed is one because a turn the GM did not start shows them only what a mark opens
    events: &[
        "PreToolUse",
        "SubagentStop",
        "Stop",
        "UserPromptSubmit",
        "MessageDisplay",
    ],
    matcher: "Agent",
    decide,
};

// The agents whose findings reach the GM: a short, stated roster, so a new reviewer is a deliberate addition.
// PROCESS: GM_ESCALATIONS_FILTERED.review_filtered
const REVIEW_AGENTS: [&str; 3] = ["settlement-review", "building-review", "size-audit"];
const FILTER: &str = "escalation-check";

const TOLD_AT_DISPATCH: &str = "A review is running, so its findings will need the escalation-check filter before any of them reach the GM: dispatch `escalation-check` with your DRAFT writeup as the prompt, and it returns keep/cut/rewrite per item with the norms it could not verify. The GM asked for this after three findings reached them that no project norm supported (2026-09-12). If you will relay nothing, say so with ESCALATION_OK=\"<reason: 2+ words, 8+ characters>\".";

fn re(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// Each pattern is built only for a text that passes its word check, a necessary condition of a match (`words`).
static FENCE: Lazy = Lazy::new(|t| t.contains("```"), || re(r"(?s)```.*?```"));
static CODE: Lazy = Lazy::new(|t| t.contains('`'), || re(r"`[^`\n]*`"));
static QUOTED: Lazy = Lazy::new(
    |t| t.contains(['"', '\u{201c}']),
    || re("\"[^\"\\n]*\"|\u{201c}[^\u{201d}\\n]*\u{201d}"),
);
// An ask in a question's own words. `which` counts only as the interrogative: `which of them give wrong answers`, `which would
// mean` and `which one clone holds` are statements.
// PROCESS: GM_ESCALATIONS_FILTERED.question_filtered
static ASK: Lazy = Lazy::new(
    |t| {
        said(
            t,
            &[
                "should i",
                "should we",
                "shall i",
                "do you",
                "would you",
                "want me to",
                "is that",
                "can you confirm",
                "let me know wh",
                "say go",
                "say the word",
                "say yes",
                "approve or decline",
            ],
        )
    },
    || {
        re(
            r"(?i)\b(should I|shall I|do you want|would you (like|prefer|rather)|want me to|which (one |of (these|those|them|the two) )?(do you|would you|should I|shall I)|or should (I|we)|do you agree|is that (ok|okay|right|what you)|can you confirm|let me know (whether|which)|say (go|the word|yes)|approve or decline)\b",
        )
    },
);
// A decision stated to be the GM's: an ask, unless its clause says no such thing waits (`NEGATED`: "Nothing is waiting on you.")
// or it names a measure (`MEASURED`: "442 minutes of waiting on you"; `NAME_OF`: "**Waiting on you** is still reported").
static STATED: Lazy = Lazy::new(
    |t| {
        said(
            t,
            &[
                "your call",
                "for you to",
                "ask you",
                "ask of you",
                "needs your",
                "waiting on you",
                "waiting for you",
                "yours to",
            ],
        )
    },
    || {
        re(
            r"(?i)\b(your call|for you to (decide|approve|choose|pick|confirm|rule)|ask (of )?you|needs your (words?|approval|decision|ruling|go-ahead|call|answer)|waiting (on|for) (you|your)|yours to (decide|call|choose))\b",
        )
    },
);
// The text before a stated ask, when its clause negates it: a `nothing`-like subject, or a `not` within two words of it, with no
// exceptive between (`This can't land without your call.` and `Nothing is left but your call.` stay asks).
static NEGATED: Lazy = Lazy::new(
    |t| said(t, &["no", "neither", "never", "n't", "n\u{2019}t"]),
    || {
        re(
            r"(?i)(\b(nothing|none|nobody|neither|no one)\b((?!\b(but|except|without|until|unless|besides|than)\b)[^.;:!?,])*|\b(not|never|\w+n['\u{2019}]t)\s+((?!(but|except|without|until|unless|besides|than)\b)\w+\s+){0,2})$",
        )
    },
);
// The text after a negated stated ask that excepts it back in its clause (`Nothing else needs your decision except the budget.`); past
// a comma it is a new clause (`Nothing is waiting on you, but the page session is still running.` stays a statement).
static EXCEPTED: Lazy = Lazy::new(
    |t| said(t, &["but", "except", "besides", "other than", "apart from"]),
    || re(r"(?i)^[^.;:!?,]*\b(but|except|besides|other than|apart from)\b"),
);
static MEASURED: Lazy = Lazy::new(
    |t| said(t, &["of", "spent"]),
    || re(r"(?i)\b(of|spent)\s+$"),
);
// `Waiting on you` opening its sentence as a measure's name: the subject of `is`/`was` (`**Waiting on you** is still reported`), or a
// table cell with no `:` in it (`| Waiting for you to answer | 0.5 |`). With a colon (`**Waiting on you:** the command`) it is a label,
// and with neither (`Waiting on your go-ahead to land it.`) an ask.
static SENTENCE_START: Lazy = Lazy::new(|_| true, || re(r"(^|[.!?]\s+)[\s*_|#>\d.-]*$"));
static NAME_OF: Lazy = Lazy::new(
    |t| said(t, &["is", "was", "were"]),
    || re(r"(?i)^[*_]*\s+(is|was|were)\b"),
);
// A kind of question described, not one put (`| **Normal** | Something needs your answer | Once a day |`, `- **Normal**: something needs
// your answer, said once a day`): the subject is no particular thing, and it opens a table's cell or what a list item's label is said to
// be (`KIND`), its clause ending there (`KIND_ENDS`). A colon or a `?` after it names the thing (`Something needs your answer: the
// budget.`), and in a sentence of its own it is still an ask.
// PROCESS: GM_ESCALATIONS_FILTERED.question_filtered
static KIND: Lazy = Lazy::new(
    |t| said(t, &["something", "anything", "a question", "a decision"]),
    || {
        re(
            r"(?i)(\|[\s*_]*|^([-*]|\d+[.)])\s+[^:|]+:[\s*_]*)(something|anything|a question|a decision)\s+((that|which)\s+)?((is|are)\s+)?(still\s+)?$",
        )
    },
);
static KIND_ENDS: Lazy = Lazy::new(|_| true, || re(r"^[*_]*\s*([|,.;][^:?]*)?$"));
static CELL: Lazy = Lazy::new(|t| t.contains('|'), || re(r"\|\s*$"));
static LABEL: Lazy = Lazy::new(|t| t.contains(':'), || re(r"^[^.|]*:"));
// `what's waiting on you` as one item of a list of contents (`a morning handoff file in the repo: what landed, what's open, what
// was measured, what's waiting on you.`) names a kind of content, no decision: the `what` clause follows a list's `,` `;` `:` or
// `and`/`or`, and its own clause ends there or goes on to a sibling `what`. Naming the thing that waits is still an ask (`what's
// waiting on you: the budget`, `what's waiting on you is the split`, `what's waiting on your budget answer`, `what's waiting on
// you (the budget)`), and so is the clause with no list before it (`Here is what's waiting on you.`).
static LISTED: Lazy = Lazy::new(
    |t| said(t, &["what"]),
    || {
        re(
            r"(?i)([,;:]\s*((and|or)\s+)?|\b(and|or)\s+)what(['\u{2019}]s|\s+is|\s+was|\s+were)\s+(still\s+)?$",
        )
    },
);
static LIST_GOES_ON: Lazy = Lazy::new(
    |_| true,
    || re(r"(?i)^[*_]*\s*([.|]|$|,?\s*((and|or)\s+)?what\b)"),
);
// A figure of the time spent waiting on the GM (`485 minutes of blocking were waiting on you, 27% of the window's blocking.`) is
// a measurement: a count of minutes, hours or a share is the subject of `was`/`were` before it (never `is`/`are`: `Two hours of
// review are waiting on you.` is work put to him), and its clause ends after it or goes on to another figure. A count of things
// that wait (`3 questions were waiting on you`), a duration something has waited (`has been 40 minutes waiting on you`) and the
// thing that waits named after it (`: the budget's words`, `, the budget answer`) are still asks.
static FIGURE: Lazy = Lazy::new(
    |t| said(t, &["was", "were"]),
    || {
        re(
            r"(?i)\b\d[\d.,]*\s*(%|(percent|minutes?|mins?|hours?|hrs?|seconds?|days?)\b)(\s+of\s+[^.;:!?,]*)?\s+(was|were)\s+$",
        )
    },
);
static FIGURE_ENDS: Lazy = Lazy::new(
    |_| true,
    || re(r"(?i)^[*_]*\s*([.;|)]|$|,\s+(about\s+)?\d)"),
);
// `waiting on you` as a category of a breakdown set apart from the others (`Blocking minutes, with waiting on you kept
// separate:`): `with` before it and the setting apart after it.
static WITH: Lazy = Lazy::new(|t| said(t, &["with"]), || re(r"(?i)\bwith\s+$"));
static SET_APART: Lazy = Lazy::new(
    |t| said(t, &["separate", "apart", "aside", "out"]),
    || {
        re(
            r"(?i)^\s+(kept|counted|reported|shown|listed|left|held)\s+(separate(ly)?|apart|aside|out)\b",
        )
    },
);
// A report of an ask's own wording (`"For you to confirm" does ask you for a confirmation, so the hook was right`): a quoted or
// backticked phrase is the subject of `does`/`did ask you`. Read before the spans are blanked, since the span is what tells it
// from the session's own `I do ask you`.
static DESCRIBED: Lazy = Lazy::new(
    |t| t.contains(['`', '"', '\u{201c}']) && said(t, &["ask"]),
    || {
        re(
        "(?i)(`[^`\\n]*`|\"[^\"\\n]*\"|\u{201c}[^\u{201d}\\n]*\u{201d})\\s+(does|did)\\s+ask\\s+(of\\s+)?you\\b",
    )
    },
);
// A check described by the question it asks (`It asks: is a pool tree free, and does the queue hold a task ...?`): the line's
// last sentence runs from `asks:` / `asks whether` / `asks if` to its `?` and names no `you` or `your`. A reported question that
// is put to him (`The review asks: are the wider banks acceptable to you?`) and a question of the session's own before or after
// it (`What do you make of the check? It asks: is a tree free?`, `... asks whether a tree is free. Can I hand it over?`) are
// still asks: the line's one `?` is the reported question's.
static REPORTED: Lazy = Lazy::new(
    |t| t.ends_with('?') && said(t, &["asks"]),
    || re(r"(?i)^[^?]*\basks(:|\s+(whether|if)\b)((?!\b(you|your)\b)[^.!?])*\?$"),
);
// A checklist's own questions, listed (`3. What do you expect to save?` under `It has six questions that a performance change
// answers in its plan:`): an item of a list of two or more whose every item is a question, under a lead-in ending `:` that names
// a checklist, or questions something `has`, `asks`, `holds`, `lists`, `poses`, `carries` or `answers`, and names neither the GM
// nor the session (`OWN`). Not every list is one: `Two questions for you:`, `Open questions:` and `I have two questions:` put
// their items to him, and an item in a question's own words (`ASK`, `STATED`) fires wherever it stands.
static ITEM: Lazy = Lazy::new(words::item, || re(r"^(\d+[.)]|[-*])\s+\S"));
static CHECKLIST: Lazy = Lazy::new(
    |t| t.ends_with(':') && said(t, &["checklist", "questions"]),
    || {
        re(
            r"(?i)\b(checklist\b|(has|asks|holds|lists|poses|carries|answers)\b[^.?!]*\bquestions\b)[^.?!]*:$",
        )
    },
);
// A request that the GM finish a message of his that cut off (`Your second sentence cut off at "Also, now that ...". What did you
// want to ask about that?`): the line quotes where his words stopped (a quoted span, read before blanking), says they stopped
// (`CUT_OFF`), and its one question, its last sentence, asks only for the rest (`FINISH`). No decision waits in it; an ask in a
// question's own words beside it (`ASK`, `STATED`) fires wherever it stands, and so does a second question.
static CUT_OFF: Lazy = Lazy::new(
    |t| {
        said(
            t,
            &["cut", "truncated", "trailed", "broke", "stopped", "ended"],
        )
    },
    || {
        re(
            r"(?i)\b(cut off|got cut|was cut|cuts off|truncated|trailed off|broke off|stopped (at|after|mid)|ended (at|after|mid))\b",
        )
    },
);
static FINISH: Lazy = Lazy::new(
    |t| t.ends_with('?'),
    || {
        re(
            r"(?i)(^|[.!:;,]\s+|\s-\s+|\bso\s+)(what (did|do|were) you (want|mean|going|intend)\w* to (ask|say|add|write)( about (that|it|this))?|what was the rest( of it)?|how did (it|that|the (sentence|message|line)) end|(could|can|would) you (please )?(finish|resend|re-send|complete|repeat|retype) (it|that|the (rest|sentence|message|line))|(could|can|would) you (please )?(send|give) (me )?the rest( of it)?)\?$",
        )
    },
);

// Does line `s` (blanked; `raw` as written) only ask the GM to finish his cut-off words (`FINISH`)?
fn finish_asked(s: &str, raw: &str) -> bool {
    s.matches('?').count() == 1
        && matches_any(&QUOTED, raw)
        && matches_any(&CUT_OFF, s)
        && matches_any(&FINISH, s)
}
static OWN: Lazy = Lazy::new(|_| true, || re(r"(?i)\b(you|your|I|my|me|we|our)\b"));
// What the GM is said to be happy with, and an invitation to look at a thing, leave them nothing to decide.
// PROCESS: GM_ESCALATIONS_FILTERED.offer_significant
static OFFER: Lazy = Lazy::new(
    |t| {
        said(
            t,
            &[
                "if you",
                "let me know if",
                "happy to",
                "say so and i'll",
                "easy to re",
                "easy to undo",
                "i can ",
            ],
        )
    },
    || {
        re(
            r"(?i)\b(if you('d| would)? (want|like|prefer|rather)(?! to (look|read|browse)\b)|if you agree|let me know if|(?<!you're )(?<!you are )(?<!you were )happy to|say so and I'll|easy to (revert|reverse|undo)|I can (also |easily )?(revert|reverse|undo|switch|change|restore|raise|add|drop|re-?run|put (it|them) back))\b",
        )
    },
);
// `Say if ...` opening a sentence; `I can't say if it helps` is no offer.
static SAY_IF: Lazy = Lazy::new(
    |t| said(t, &["say if"]),
    || re(r"(?i)(^|[.!?:]\s+)[\s*_-]*say if\b"),
);
static ADDRESSED: Lazy = Lazy::new(
    |t| t.contains('I') || t.contains("you"),
    || re(r"\b(you|your|I)\b"),
);

// Does a stated decision in `s` put something to the GM?
fn stated_ask(s: &str) -> bool {
    STATED.find_iter(s).map_while(Result::ok).any(|m| {
        let (before, after) = (&s[..m.start()], &s[m.end()..]);
        let words = m.as_str().to_lowercase();
        let named = words.starts_with("waiting")
            && matches_any(&SENTENCE_START, before)
            && (matches_any(&NAME_OF, after)
                || (matches_any(&CELL, before) && !matches_any(&LABEL, after)));
        let you = words.starts_with("waiting") && words.ends_with("you");
        let listed = you && matches_any(&LISTED, before) && matches_any(&LIST_GOES_ON, after);
        let figure = you && matches_any(&FIGURE, before) && matches_any(&FIGURE_ENDS, after);
        let apart = you && matches_any(&WITH, before) && matches_any(&SET_APART, after);
        let kind = matches_any(&KIND, before) && matches_any(&KIND_ENDS, after);
        let negated = matches_any(&NEGATED, before) && !matches_any(&EXCEPTED, after);
        !(named || listed || figure || apart || kind || negated || matches_any(&MEASURED, before))
    })
}

fn matches_any(pattern: &Lazy, text: &str) -> bool {
    pattern.is_match(text)
}

fn blank(pattern: &Lazy, text: &str) -> String {
    let (mut out, mut from) = (String::new(), 0);
    for m in pattern.find_iter(text).map_while(Result::ok) {
        out.push_str(&text[from..m.start()]);
        from = m.end();
    }
    out + &text[from..]
}

fn short(line: &str) -> String {
    line.chars().take(200).collect()
}

// Is line `at` one of a checklist's own questions (`CHECKLIST`)?
fn checklist_item(lines: &[String], at: usize) -> bool {
    let item = |l: &String| matches_any(&ITEM, l);
    let Some(first) = (0..=at).rev().take_while(|i| item(&lines[*i])).last() else {
        return false;
    };
    let block: Vec<&String> = lines[first..].iter().take_while(|l| item(l)).collect();
    let lead = lines[..first].iter().rev().find(|l| !l.is_empty());
    block.len() > 1
        && block.iter().all(|l| l.ends_with('?'))
        && lead.is_some_and(|l| matches_any(&CHECKLIST, l) && !matches_any(&OWN, l))
}

// (the lines that ASK the reader, the lines that only OFFER): an ask wins over an offer on the same line.
#[cfg(test)]
pub(crate) fn classify(text: &str) -> (Vec<String>, Vec<String>) {
    let (asks, offers) = sorted(text);
    let shown = |v: Vec<(String, String)>| v.into_iter().map(|(s, _)| short(&s)).collect();
    (shown(asks), shown(offers))
}

// Lines each with the line as written beside it (`sorted`'s halves).
type Pairs = Vec<(String, String)>;

// `classify`'s lines in full, each with the line as written: a kept id is read from the line as written, since the blanking takes
// a backquoted `451#3` out and the shown line stops at 200 characters.
fn sorted(text: &str) -> (Pairs, Pairs) {
    let (mut asks, mut offers) = (Vec::new(), Vec::new());
    let body = blank(&FENCE, text);
    let raws: Vec<String> = lines_kept(&body)
        .into_iter()
        .map(|raw| raw.trim().to_owned())
        .collect();
    let lines: Vec<String> = raws
        .iter()
        .map(|raw| blank(&QUOTED, &blank(&CODE, &blank(&DESCRIBED, raw))))
        .collect();
    for (at, s) in lines.iter().enumerate() {
        if s.starts_with('>') {
            continue;
        }
        let offer = matches_any(&OFFER, s) || matches_any(&SAY_IF, s);
        let question = !offer
            && s.ends_with('?')
            && matches_any(&ADDRESSED, s)
            && !matches_any(&REPORTED, s)
            && !checklist_item(&lines, at)
            && !finish_asked(s, &raws[at]);
        let pair = (s.clone(), raws[at].clone());
        if matches_any(&ASK, s) || stated_ask(s) || question {
            asks.push(pair);
        } else if offer {
            offers.push(pair);
        }
    }
    (asks, offers)
}

#[cfg(test)]
thread_local! {
    // the lines parsed on this thread, for the test that pins the pre-filter
    // PROCESS: NONE (a test count)
    pub(crate) static PARSED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// The transcript's records, last first, read from the end (a main transcript runs to hundreds of MB), until `visit` says stop.
pub(crate) fn backward(path: &str, visit: &mut dyn FnMut(&Value) -> bool) -> io::Result<()> {
    backward_where(path, &|_| true, visit)
}

// [`backward`] over the lines `keep` takes by their bytes alone, the others never parsed: read by the shared reader from the
// transcript's end (`transcript::backward::lines`). The rules that read back to the GM's last message pass many lines on the way,
// most of them tools' results, and parsing each would add up to about 0.6 s to every Stop on a long transcript.
pub(crate) fn backward_where(
    path: &str,
    keep: &dyn Fn(&[u8]) -> bool,
    visit: &mut dyn FnMut(&Value) -> bool,
) -> io::Result<()> {
    l7r_base::transcript::backward::lines(Path::new(path), &mut |raw| {
        if !keep(raw) {
            return false;
        }
        #[cfg(test)]
        PARSED.with(|n| n.set(n.get() + 1));
        serde_json::from_slice::<Value>(raw).is_ok_and(|rec| visit(&rec))
    })
    .map(|_| ())
}

// Whether `raw` names `word` (a quoted JSON key and value, or a name, as the transcript writes it, compact).
fn names(raw: &[u8], word: &str) -> bool {
    std::str::from_utf8(raw).map_or_else(
        |_| String::from_utf8_lossy(raw).contains(word),
        |s| s.contains(word),
    )
}

// Whether the line `raw` may be the GM's message ([`is_gm_message`]) by its bytes: a user record that is not a tool's result alone -
// a result's line names a `tool_use_id` and, where it holds no block of words (`"type":"text"`), nothing the GM said.
fn may_be_gm(raw: &[u8]) -> bool {
    names(raw, r#""type":"user""#)
        && (!names(raw, r#""tool_use_id""#) || names(raw, r#""type":"text""#))
}

fn is_gm_message(rec: &Value) -> bool {
    if field(rec, "type") != "user"
        || rec
            .get("isMeta")
            .is_some_and(|m| !m.is_null() && *m != Value::Bool(false))
    {
        return false;
    }
    match rec.pointer("/message/content") {
        Some(Value::String(c)) => !c.starts_with('<'),
        Some(Value::Array(c)) => c.iter().any(|x| field(x, "type") == "text"),
        _ => false,
    }
}

// Was `escalation-check` dispatched after the GM's last message? True when the transcript cannot be read: never refuse on one the hook cannot see.
fn filtered_since_gm(path: &str) -> bool {
    let mut seen = false;
    let read = backward_where(
        path,
        &|raw| may_be_gm(raw) || names(raw, FILTER),
        &mut |rec| {
            if is_gm_message(rec) {
                return true;
            }
            let blocks = rec.pointer("/message/content").and_then(Value::as_array);
            let filter = field(rec, "type") == "assistant"
                && blocks.into_iter().flatten().any(|x| {
                    field(x, "type") == "tool_use"
                        && ["Agent", "Task"].contains(&field(x, "name"))
                        && x.pointer("/input/subagent_type").and_then(Value::as_str) == Some(FILTER)
                });
            seen = filter;
            filter
        },
    );
    seen || read.is_err()
}

fn gm_last_at(path: &str) -> String {
    let mut at = String::new();
    let _ = backward_where(path, &may_be_gm, &mut |rec| {
        if is_gm_message(rec) {
            at = field(rec, "timestamp").chars().take(19).collect();
            return true;
        }
        false
    });
    at
}

// `ask<TAB>line` or `offer<TAB>line` when the turn owes the filter, or None. An ask or an offer that names a question
// `escalation-check` kept (its id on the line, open in the GM's list) has been filtered: its restatement in a later turn
// owes the filter nothing. An urgent one is put to him first and judged after.
// PROCESS: GM_ESCALATIONS_FILTERED.question_filtered
// PROCESS: GM_ESCALATIONS_FILTERED.offer_significant
pub(crate) fn judge_ask(input: &Value, clone: &Path) -> Option<(&'static str, String)> {
    let (asks, offers) = sorted(field(input, "last_assistant_message"));
    let cwd_given = field(input, "cwd");
    let kept: Vec<String> = gm_questions::open(if cwd_given.is_empty() {
        clone
    } else {
        Path::new(cwd_given)
    })
    .into_iter()
    .filter(|q| q.status == Status::Kept || q.level == Level::Urgent)
    .map(|q| q.id)
    .collect();
    let fresh = |v: Vec<(String, String)>| -> Vec<String> {
        v.into_iter()
            .filter(|(_, raw)| !kept.iter().any(|k| gm_questions::holds(raw, k)))
            .map(|(s, _)| short(&s))
            .collect()
    };
    let (asks, offers) = (fresh(asks), fresh(offers));
    if (asks.is_empty() && offers.is_empty()) || filtered_since_gm(field(input, "transcript_path"))
    {
        return None;
    }
    asks.into_iter()
        .next()
        .map(|a| ("ask", a))
        .or_else(|| offers.into_iter().next().map(|o| ("offer", o)))
}

// The state's file: the session's, so every tree keeps it in the git common directory the layout resolver reads - `<clone>/.git`,
// or the main checkout's `.git` in the develop branch layout; none where no `.git` stands above `clone`.
fn state_path(clone: &Path) -> Option<PathBuf> {
    l7r_text::layout::common_dir(clone).map(|c| c.join("escalation-state.json"))
}

fn read_state(clone: &Path) -> Map<String, Value> {
    state_path(clone)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn get(state: &Map<String, Value>, key: &str) -> String {
    state
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

fn write_fields(clone: &Path, fields: &[(&str, String)]) {
    let mut state = read_state(clone);
    for (k, v) in fields {
        state.insert((*k).to_owned(), Value::String(v.clone()));
    }
    if let Some(path) = state_path(clone) {
        let _ = l7r_os::file_swap::put(&path, Value::Object(state).to_string().as_bytes());
    }
}

fn now_stamp() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (y, mo, d, h, mi, s) = civil(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

// The clone's review ledger, its month files joined; none where it is missing or not UTF-8.
fn ledger_text(clone: &Path) -> Option<String> {
    l7r_records::ledger::folder::read(&clone.join(l7r_records::ledger::folder::DIR)).ok()
}

// How many measured rows the ledger holds when a review is dispatched; "0" where it cannot be read.
fn ledger_count(clone: &Path) -> String {
    ledger_text(clone).map_or_else(
        || "0".to_owned(),
        |t| ledger::measured_rows(&t).len().to_string(),
    )
}

// Whether the review's own rows written since it was dispatched dispose of every finding.
// PROCESS: GM_ESCALATIONS_FILTERED.disposed_review_passes
fn all_disposed(clone: &Path, agent: &str, rows: &str) -> bool {
    ledger_text(clone).is_some_and(|t| ledger::disposed_since(&t, agent, rows))
}

fn arm(clone: &Path, agent: &str) {
    write_fields(
        clone,
        &[
            ("ledger_rows", ledger_count(clone)),
            ("armed_by", agent.to_owned()),
            ("armed_at", now_stamp()),
            ("told", String::new()),
        ],
    );
}

fn disarm(clone: &Path) {
    write_fields(
        clone,
        &[("armed_by", String::new()), ("told", String::new())],
    );
}

fn top_of(here: &Path) -> Option<PathBuf> {
    here.ancestors()
        .find(|a| a.join(".git").exists())
        .map(Path::to_path_buf)
}

fn message_key(input: &Value) -> String {
    let said = [field(input, SAID), field(input, UNSHOWN)].concat();
    sha1::hex(said.as_bytes())
}

// A review the session dispatched has returned: no longer `out`.
// PROCESS: GM_ESCALATIONS_FILTERED.review_filtered
fn returned(event: &Event, clone: &Path) {
    let input = &event.input;
    let state = read_state(clone);
    let (armed, id) = (get(&state, "armed_by"), field(input, "agent_id"));
    if armed.is_empty() || field(input, "agent_type") != armed || get(&state, "out").is_empty() {
        return;
    }
    let dir = match field(input, "agent_transcript_path") {
        "" => Path::new(field(input, "transcript_path"))
            .with_extension("")
            .join("subagents"),
        own => Path::new(own)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default(),
    };
    if l7r_event_log::agents::session_dispatched(&dir, id) {
        write_fields(clone, &[("out", String::new())]);
    }
}

// PROCESS: GM_ESCALATIONS_FILTERED.review_filtered
fn pretool(event: &Event, session: &Session, clone: &Path) -> Vec<Answer> {
    // a sub-agent's own dispatch is its own to filter
    if event.tool() != "Agent" || !field(&event.input, "agent_id").is_empty() {
        return Vec::new();
    }
    let null = Value::Null;
    let input = event.input.get("tool_input").unwrap_or(&null);
    let (kind, prompt) = (field(input, "subagent_type"), field(input, "prompt"));
    let fire =
        |what: &str, rule: &str| log::fire("escalation", what, kind, rule, &event.input, session);
    if kind == FILTER {
        // the filter is out until it returns, which the promise rule's Stop reads
        promise::filter_out(clone, true);
        disarm(clone);
        fire("permitted", "filter-ran");
        return Vec::new();
    }
    if !REVIEW_AGENTS.contains(&kind) {
        return Vec::new();
    }
    // PROCESS: GUARD_ESCAPE_STATES_REASON.prompt_excepted
    let why = reason(prompt, "ESCALATION_OK");
    if enough(&why) {
        log::fire(
            "escalation",
            "escaped",
            &why,
            "escalation-ok",
            &event.input,
            session,
        );
        disarm(clone);
        return Vec::new();
    }
    arm(clone, kind);
    let at = get(&read_state(clone), "armed_at");
    write_fields(clone, &[("out", at)]);
    fire("armed", "review-dispatched");
    vec![Answer::Notice(TOLD_AT_DISPATCH.to_owned())]
}

fn refuse_stop(event: &Event, session: &Session, rule: &str, text: String) -> Vec<Answer> {
    log::fire("escalation", "blocked", "stop", rule, &event.input, session);
    vec![Answer::Refuse(text)]
}

// The way past a restatement of what an earlier escalation-check kept: its kept id named on the line.
const KEPT_BEFORE: &str = "An escalation-check kept it earlier? Name its id (`Q7`) on the line; one kept ad hoc takes an id from\n`make gm-question Q=\"<the question>\" SOURCE=\"<what raised it>\" LEVEL=urgent|normal|know`, then `make gm-escalated ID=<id> VERDICT=KEEP REASON=\"<the check's reason>\"`.";

// A question with no review behind it is filtered too, refused once per message.
// PROCESS: GM_ESCALATIONS_FILTERED.question_filtered
// PROCESS: GM_ESCALATIONS_FILTERED.offer_significant
fn ask_unfiltered(event: &Event, session: &Session, clone: &Path) -> Vec<Answer> {
    let Some((what, line)) = judge_ask(&event.input, clone) else {
        return Vec::new();
    };
    let key = message_key(&event.input);
    if get(&read_state(clone), "asked_told") == key {
        return Vec::new();
    }
    write_fields(clone, &[("asked_told", key)]);
    if what == "offer" {
        return refuse_stop(event, session, "offer-unfiltered", format!("OFFER UNFILTERED: your final message offers a decision back to the GM and no escalation-check has read it:\n  {line}\nDispatch `escalation-check` with the draft as its prompt and send what it keeps.\n{KEPT_BEFORE}\nIf the line offers him nothing, go on and say nothing of this to him."));
    }
    refuse_stop(event, session, "question-unfiltered", format!("QUESTION UNFILTERED: your final message puts something to the GM and no escalation-check has read it:\n  {line}\nDispatch `escalation-check` with the draft as its prompt and send what it keeps.\n{KEPT_BEFORE}\nIf the line puts nothing to him, go on and say nothing of this to him."))
}

// PROCESS: GM_ESCALATIONS_FILTERED.review_filtered
// PROCESS: GM_ESCALATIONS_FILTERED.disposed_review_passes
fn stop(event: &Event, session: &Session, clone: &Path) -> Vec<Answer> {
    let unsaid = part("questions", || questions::stop_now(event, session, clone));
    if !unsaid.is_empty() {
        return unsaid;
    }
    // nothing is relayed or asked in a message that is not shown
    if event.input.get(UNSHOWN).is_some() {
        return Vec::new();
    }
    let state = read_state(clone);
    let armed = get(&state, "armed_by");
    if armed.is_empty() {
        return ask_unfiltered(event, session, clone);
    }
    if all_disposed(clone, &armed, &get(&state, "ledger_rows")) {
        disarm(clone);
        log::fire(
            "escalation",
            "permitted",
            &armed,
            "findings-disposed",
            &event.input,
            session,
        );
        return Vec::new();
    }
    let key = get(&state, "armed_at");
    // still out: its return wakes the session, and the turn that relays it is the one refused
    if get(&state, "told") == key || get(&state, "out") == key {
        return Vec::new();
    }
    write_fields(clone, &[("told", key)]);
    refuse_stop(event, session, "findings-unfiltered", format!("FINDINGS UNFILTERED: {armed} returned and no escalation-check has read what you are about to tell the GM.\nDispatch `escalation-check` with your draft as the prompt - it cuts the items that name no norm,\nthe ones the record already answers, and your own process narrative (\"a bug, then I fixed it\").\nRelaying nothing from this review? Write its ledger row with every finding disposed (fixed, verified, accepted,\nfiled as a row - feature 375), or re-dispatch with ESCALATION_OK=\"<reason: 2+ words, 8+ characters>\"."))
}

// The field of a Stop's input that holds the turn's final message.
const SAID: &str = "last_assistant_message";
// The field that holds it where the GM was not shown it, [`SAID`] then being empty.
const UNSHOWN: &str = "unshown_message";

// Whether the turn is one the GM did not start, in the session's own words and not a subagent's.
fn quiet_turn(event: &Event, clone: &Path) -> bool {
    field(&event.input, "agent_id").is_empty()
        && l7r_text::layout::common_dir(clone)
            .is_some_and(|c| shown::is_quiet(&c, field(&event.input, "session_id")))
}

// What the screen shows of a line of a message: the harness takes the text in the place of the line, and its own where none is given.
// PROCESS: GM_ESCALATIONS_FILTERED.unasked_turn_quiet
fn displayed(event: &Event, clone: &Path) -> Vec<Answer> {
    if !quiet_turn(event, clone) {
        return Vec::new();
    }
    let input = &event.input;
    let line = (
        field(input, "message_id"),
        input.get("index").and_then(Value::as_u64).unwrap_or(0),
    );
    let common = l7r_text::layout::common_dir(clone).unwrap_or_default();
    shown::display(
        &common,
        field(input, "session_id"),
        line,
        field(input, "delta"),
    )
    .map(|text| {
        let out = serde_json::json!({"hookEventName": "MessageDisplay", "displayContent": text});
        Answer::Print(serde_json::json!({"hookSpecificOutput": out}).to_string())
    })
    .into_iter()
    .collect()
}

// PROCESS: GM_ESCALATIONS_FILTERED.review_filtered
pub(crate) fn judge(event: &Event, session: &Session, here: &Path) -> Vec<Answer> {
    // a headless session, one the lane's runner started or another session's child, shares the clone's state but is not the
    // session that talks to the GM: it neither arms nor disarms, and its Stop neither is refused for the coordinator's returned
    // review nor spends that one refusal
    if l7r_lane_facts::agent::headless_here() {
        return Vec::new();
    }
    let Some(clone) = top_of(here) else {
        return Vec::new();
    };
    if event.name == "MessageDisplay" {
        displayed(event, &clone)
    } else if event.name == "Stop" {
        let quiet = quiet_turn(event, &clone);
        // what the GM was not shown put nothing to them and promised them nothing
        let unshown = quiet && shown::marked(field(&event.input, SAID)).is_none();
        let blank = unshown.then(|| {
            let mut e = Event {
                name: event.name.clone(),
                input: event.input.clone(),
            };
            e.input[UNSHOWN] = e.input[SAID].take();
            e.input[SAID] = Value::String(String::new());
            e
        });
        let event = blank.as_ref().unwrap_or(event);
        part("news", || owed::news::said(event, &clone, quiet));
        let mut answers = part("filter", || stop(event, session, &clone));
        answers.extend(part("gm-ready", || gm_ready::stop(event, session, &clone)));
        answers.extend(part("complaint", || {
            complaint::heard::stop(event, session, &clone)
        }));
        if let Some(Answer::Refuse(why)) = answers.last_mut().filter(|_| quiet) {
            why.push('\n');
            why.push_str(unasked::MARKED);
        }
        answers.extend(promise::stop(event, session, &clone));
        owed::reads::start(&clone, field(&event.input, "transcript_path"));
        answers
    } else if event.name == "SubagentStop" {
        // the filter's return ends the promise rule's wait
        if field(&event.input, "agent_type") == FILTER {
            promise::filter_out(&clone, false);
        }
        returned(event, &clone);
        Vec::new()
    } else if event.name == "UserPromptSubmit" {
        // the due owed items, the owed arbiter triggers, and the line on a turn the GM did not start; a subagent's
        // prompt is not the session's
        let mine = field(&event.input, "agent_id").is_empty();
        let transcript = field(&event.input, "transcript_path");
        if !mine {
            return Vec::new();
        }
        let prompt = field(&event.input, "prompt");
        let unasked = part("unasked", || unasked::note(prompt, transcript));
        let his = unasked.is_none() && !prompt.trim().is_empty() && !unasked::sent(prompt);
        let unstarted = unasked.is_some();
        let common = l7r_text::layout::common_dir(&clone).unwrap_or_default();
        if unstarted {
            shown::quiet(
                &common,
                field(&event.input, "session_id"),
                woken::woken(prompt),
            );
        }
        let (held, day) = if his {
            (shown::gm_wrote(&common), shown::day_said(&common))
        } else {
            (Vec::new(), None)
        };
        let reads = part("reads", || owed::reads::latest(&clone, transcript));
        let lines: Vec<String> = [
            part("questions", || {
                questions::note_now(&clone, prompt, (his, unstarted))
            }),
            part("owed", || owed::note(&clone, &reads)),
            part("arbiter", || owed::arbiter(&clone, &reads)),
            unasked,
            (unstarted && woken::woken(prompt)).then(|| woken::JUDGE.to_owned()),
            unasked::listed(&held),
            day,
            miss::day::page_said(&common),
            his.then(|| complaint::said(&common)).flatten(),
        ]
        .into_iter()
        .flatten()
        .collect();
        owed::reads::start(&clone, transcript);
        (!lines.is_empty())
            .then(|| Answer::Print(lines.join("\n")))
            .into_iter()
            .chain(woken::said(prompt).map(Answer::Show))
            .collect()
    } else {
        pretool(event, session, &clone)
    }
}

fn decide(event: &Event, session: &Session) -> Vec<Answer> {
    let here = std::env::current_dir().unwrap_or_default();
    judge(event, session, &here)
}

// The guard's entries that are no hook event: `state`, and the fixture-only `arm` and `disarm` seams.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let here = std::env::current_dir().unwrap_or_default();
    run_cli(args, &here)
}

fn run_cli(args: &[String], here: &Path) -> Reply {
    let say = |stdout: String, stderr: String, code: i32| Reply {
        stdout,
        stderr,
        code,
    };
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    if let Some(reply) = owed::cli(args)
        .or_else(|| miss::cli(args))
        .or_else(|| complaint::cli(args))
    {
        return reply;
    }
    match arg(0) {
        "state" => {
            let at = if arg(1).is_empty() {
                here
            } else {
                Path::new(arg(1))
            };
            let clone = top_of(at);
            let state = clone.as_deref().map(read_state).unwrap_or_default();
            let shown = clone.map_or("<none>".to_owned(), |c| c.display().to_string());
            say(
                format!(
                    "clone     {shown}\narmed by  {}\narmed at  {}\ntold      {}",
                    get(&state, "armed_by"),
                    get(&state, "armed_at"),
                    get(&state, "told")
                ),
                String::new(),
                0,
            )
        }
        "arm" | "disarm" => {
            let path = arg(1);
            if !(path.contains("/test-") || path.contains("/tmp.") || path.starts_with("/tmp/")) {
                return say(
                    String::new(),
                    format!(
                        "escalation-hooks: {} is a test seam and takes a fixture path",
                        arg(0)
                    ),
                    2,
                );
            }
            if arg(0) == "arm" {
                let agent = if arg(2).is_empty() {
                    "settlement-review"
                } else {
                    arg(2)
                };
                arm(Path::new(path), agent);
            } else {
                disarm(Path::new(path));
            }
            say(String::new(), String::new(), 0)
        }
        _ => say(String::new(), String::new(), 0),
    }
}

mod complaint;
mod gm_ready;
pub mod lapse;
mod miss;
pub(crate) mod owed;
pub(crate) mod promise;
mod questions;
mod unasked;
mod woken;
mod words;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod builds;
