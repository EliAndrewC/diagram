// A STEP THAT WAITS ON A LANDING, WITH NOTHING TO WAKE THE SESSION FOR IT: the owed rule's neighbor on the coordinating session's Stop.
// A landing that owes the lane nothing wakes no one, so a step that waits on it and is written only in a final message is slept
// through, the watchdog running or not. A final message that puts the session's own next step off until a named task lands (`Once it
// lands, I'll resume the close-out`, `I'm still waiting on 490 T54`) is held while that task has not landed and nothing reads its
// landing - an open owed item whose `WHEN=` is `landed:` with the task, or a running `make wait-for` on it. The block names the `make
// owe` to run; a line of the final message that STARTS `LANDING_OK: <reason>`, two words or more, recorded, is the escape.
//
// Read from the FINAL MESSAGE alone, its fences, quotations and `>` lines blanked, as [`super::defer`] reads it. Two forms, each in
// one sentence: a trigger and `lands` (`once`, `when`, `after`, `as soon as`, `until` ... `lands`) beside what the session itself
// will do (`I'll`, `I will`, `I can`), and `I'm waiting on <task>`. A pronoun for the task (`once it lands`) is the last task its
// line names before it. A task named with no feature anywhere is not read, and a landing git cannot read holds nothing.
// [`worded`] finds a landing written as words in `make owe`'s `WHEN=` (`490 T51 landed`). Nothing would ever wake the session for such
// words, so `make owe` refuses them and names the condition to write.

use std::collections::BTreeMap;
use std::path::Path;

use super::{blank, gate, matches_any, owed, re, said, short, words, Gate, Hit, Turn};
use super::{FENCE, QUOTED};
use karo_base::state::field;
use karo_hooks::protocol::Event;
use karo_lane::wait_for;
use karo_lane_facts::wait_cond;
use karo_lane_facts::wait_cond::Cond;
use karo_os::log;
use karo_os::session::Session;
use karo_text::names::STANDALONE;
use karo_text::py_text::is_standalone;
use karo_text::regex::Lazy;

// A task as its feature and id (`490`, `T54`).
type Task = (String, String);

// A sentence: what a `.`, `!`, `?` or `;` before a blank, or the line's end, closes.
static SENTENCE: Lazy = Lazy::new(|_| true, || re(r"(?:(?![.!?;](?:\s|$)).)+"));
// A trigger and a landing.
static LANDS: Lazy = Lazy::new(
    |t| words::trigger(t) && said(t, &["land"]),
    || re(r"(?i)\b(?:once|when|after|as soon as|until)\b.*?\b(?:lands?|landed|landing)\b"),
);
// What the session itself will do.
static I_DO: Lazy = Lazy::new(
    |t| said(t, &["i'll", "i will", "i can"]),
    || re(r"(?i)\bI(?:'ll| will| can)\b"),
);
// The landing said of a pronoun.
static PRONOUN: Lazy = Lazy::new(words::trigger, || {
    re(r"(?i)^(?:once|when|after|as soon as|until)\s+(?:it|that|this|they|these|both)\b")
});
// `I'm waiting on 490 T54 and T55`, its tasks the match's own; `T54's review` is another thing's wait.
static WAITS: Lazy = Lazy::new(
    |t| words::task(t) && said(t, &["waiting"]),
    || {
        re(
            r"(?i)\bI(?:'m| am)\s+(?:\w+\s+){0,2}?waiting\s+(?:on|for)\s+(?:(?:the|both|tasks?)\s+){0,2}(?:F?\d{3}(?:\s+|\.))?[ST]\d+\b(?!'s)(?:(?:,\s*(?:and\s+)?|\s+and\s+|/)(?:F?\d{3}(?:\s+|\.))?[ST]\d+\b(?!'s))*",
        )
    },
);
static TASK: Lazy = Lazy::new(words::task, || re(r"\b(?:F?(\d{3})(?:\s+|\.))?([ST]\d+)\b"));

// The tasks `text` names, in order, with where each starts: a bare `T<n>` is the feature's `known` gives it, else the last feature
// `text` named before it; with neither it is left out. A standalone task (`S2`) has no feature, so its id alone names it.
fn tasks(text: &str, known: &BTreeMap<String, String>) -> Vec<(usize, Task)> {
    let mut last: Option<String> = None;
    let mut out = Vec::new();
    for c in TASK.captures_iter(text).map_while(Result::ok) {
        let group = |i: usize| c.get(i).map(|m| m.as_str().to_owned());
        let id = group(2).unwrap_or_default();
        let given = group(1);
        last = given.clone().or(last);
        let own = is_standalone(&id).then(|| STANDALONE.to_owned());
        if let Some(feature) = own
            .or(given)
            .or_else(|| known.get(&id).cloned())
            .or(last.clone())
        {
            out.push((c.get(0).map_or(0, |m| m.start()), (feature, id)));
        }
    }
    out
}

// The tasks whose landing one line's sentences put a step of the session's off until.
fn awaited(line: &str, known: &BTreeMap<String, String>) -> Vec<Task> {
    let named = tasks(line, known);
    let mut out = Vec::new();
    // no task named, or no landing and no wait: nothing is awaited, and no sentence is read
    if named.is_empty() || (LANDS.on(line).is_none() && WAITS.on(line).is_none()) {
        return out;
    }
    for s in SENTENCE.find_iter(line).map_while(Result::ok) {
        let find = |r: &'static Lazy| r.on(s.as_str())?.find(s.as_str()).ok().flatten();
        let mine = matches_any(&I_DO, s.as_str());
        let lands = mine.then(|| find(&LANDS)).flatten();
        for m in lands.iter().chain(find(&WAITS).iter()) {
            let (from, to) = (s.start() + m.start(), s.start() + m.end());
            let within = named.iter().filter(|(at, _)| (from..to).contains(at));
            let before = named.iter().rev().find(|(at, _)| *at < from);
            let pronoun = before.filter(|_| matches_any(&PRONOUN, m.as_str()));
            let mut got: Vec<Task> = within.map(|(_, t)| t.clone()).collect();
            if got.is_empty() {
                got.extend(pronoun.map(|(_, t)| t.clone()));
            }
            out.extend(got);
        }
    }
    out
}

// The lines of `message` that put a step off until a landing, each with its tasks.
pub(crate) fn waits(message: &str) -> Vec<(String, Vec<Task>)> {
    let body = blank(&FENCE, message).replace('\u{2019}', "'");
    let known: BTreeMap<String, String> = tasks(&body, &BTreeMap::new())
        .into_iter()
        .map(|(_, (feature, id))| (id, feature))
        .collect();
    body.lines()
        .map(|raw| blank(&QUOTED, raw.trim()))
        .filter(|s| !s.starts_with('>'))
        .map(|s| (short(&s), awaited(&s, &known)))
        .filter(|(_, t)| !t.is_empty())
        .collect()
}

// `tasks` as the condition that reads their landing, one a feature: `landed:490 T51,T54`.
fn conditions(tasks: &[Task]) -> Vec<String> {
    let mut by: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (feature, id) in tasks {
        let ids = by.entry(feature).or_default();
        if !ids.contains(id) {
            ids.push(id.clone());
        }
    }
    by.into_iter()
        .map(|(feature, tasks)| {
            let feature = feature.to_owned();
            Cond::Landed { feature, tasks }.to_string()
        })
        .collect()
}

// A landing said in words (`490 T51 landed`, `once 490 T51 and T54 land`) as its condition: the tasks before the last `land`.
pub(crate) fn worded(when: &str) -> Option<String> {
    static SAID: Lazy = Lazy::new(
        |t| words::task(t) && said(t, &["land"]),
        || re(r"(?i)^.*\b(?:F?\d{3}(?:\s+|\.)T|S)\d+\b.*\b(?:lands?|landed)\b"),
    );
    let m = SAID.on(when)?.find(when).ok().flatten()?;
    let named: Vec<Task> = tasks(m.as_str(), &BTreeMap::new())
        .into_iter()
        .map(|(_, t)| t)
        .collect();
    conditions(&named).into_iter().next()
}

// Whether `text` is a condition on the landing of `task`.
fn reads(text: &str, task: &Task) -> bool {
    matches!(wait_cond::parse(text), Some(Ok(Cond::Landed { feature, tasks }))
        if feature == task.0 && tasks.contains(&task.1))
}

// Whether a `make wait-for` in `proc` waits on the landing of `task`: an argument of a process that names `wait-for`.
fn waited(proc: &Path, task: &Task) -> bool {
    let all = std::fs::read_dir(proc).into_iter().flatten().flatten();
    all.filter_map(|d| std::fs::read(d.path().join("cmdline")).ok())
        .any(|bytes| {
            let text = String::from_utf8_lossy(&bytes);
            let args: Vec<&str> = text.split('\0').collect();
            args.contains(&"wait-for")
                && args
                    .iter()
                    .any(|a| reads(a.strip_prefix("COND=").unwrap_or(a), task))
        })
}

// Whether `task` has not landed, read as `make wait-for` reads it, and nothing reads its landing.
fn unread(clone: &Path, proc: &Path, task: &Task) -> bool {
    let owed = owed::list(clone)
        .iter()
        .any(|r| field(r, "state") == "open" && reads(field(r, "when"), task));
    let (feature, id) = task;
    let cond = Cond::Landed {
        feature: feature.clone(),
        tasks: vec![id.clone()],
    };
    !owed && !waited(proc, task) && wait_for::holds(&owed::dir(clone), &cond) == Ok(None)
}

// The rule, on one Stop of the coordinating session (`promise::stop` asks it beside the owed, promise, defer and estimate rules).
// PROCESS: `COORDINATOR_KEPT_AWAKE.wait_for_conditions`
pub(crate) fn rule(
    _: &[Hit],
    _: &Turn,
    event: &Event,
    session: &Session,
    clone: &Path,
) -> Option<String> {
    let message = field(&event.input, "last_assistant_message");
    let mut hits: Vec<Hit> = Vec::new();
    let mut open: Vec<Task> = Vec::new();
    for (line, mut tasks) in waits(message) {
        tasks.retain(|t| unread(clone, Path::new("/proc"), t));
        if tasks.is_empty() {
            continue;
        }
        open.extend(tasks);
        hits.push(Hit {
            rule: "landing-wait",
            phrase: String::new(),
            line: line.clone(),
            said: line,
        });
    }
    let mine: Vec<&Hit> = hits.iter().collect();
    // ESCAPE RECORDED ELSEWHERE: LANDING_OK
    match gate("landing", "LANDING_OK", &mine, event, session, clone) {
        Gate::Pass => return None,
        Gate::Refuse(text) => return Some(text),
        Gate::Check => {}
    }
    let lines: Vec<String> = hits.iter().map(|h| format!("  {}", h.line)).collect();
    log::fire(
        "landing",
        "blocked",
        &lines.join("; "),
        "landing-wait",
        &event.input,
        session,
    );
    let each: Vec<String> = conditions(&open)
        .iter()
        .map(|c| format!("  make owe NOTE=\"<the step>\" WHEN=\"{c}\""))
        .collect();
    Some(format!("A STEP WAITS ON A LANDING, NOTHING WAKES YOU FOR IT: your final message puts your next step off until a task lands, and no owed item or wait reads that landing:\n{}\nRun (the watchdog wakes this session at the landing):\n{}\nNo step of yours waits on it? A line of the final message starting `LANDING_OK: <reason: 2+ words, 8+ characters>`.", lines.join("\n"), each.join("\n")))
}

#[cfg(test)]
mod tests;
