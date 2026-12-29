// Where a line is filed: in the log of the feature whose task the line carries, never by the clone's `.tooling/feature.json` alone.
// `make task-start` rewrites that file to the feature whose task started last, so with two features worked in one clone every line
// would land in one feature's log and `make where-time` would read both wrong.
//
// The first of these that answers names the line's feature:
//
// - a make command's `F=`, read outside its heredocs, where the command carries its own `T=` or no brief names a feature;
// - the dispatch's brief ([`brief_feature`]): an Agent call's own `description`, or the one in a subagent's meta file, or, at an
//   agent's first start, before that file is written, its dispatch's (`dispatches.rs`);
// - the feature of the builder or page session whose reading gave the task (below);
// - the feature whose task start names the line's task, a start older than [`STALE_START_S`] naming none;
// - the feature that the builder pool says holds the line's tree ([`pool_feature`]);
// - the fallback, `feature_of`: the session's environment, then feature.json. The line is marked `"fallback": true` unless the
//   environment named the feature.
//
// And the first of these its task:
//
// - the `T=` of a `tick`, `task-start`, `decide` or `land` command;
// - for an Agent call with a description, the `T<n>` of that description, else of its prompt's first line (with no description,
//   that first line is asked only after the next two);
// - the agent's correction ([`renumbered`]), else the `T<n>` its brief names;
// - for an agent's line, the task it builds, or its dispatching builder's ([`agent_builder`]);
// - a page session's brief's ([`page_session_brief`]);
// - for the main session's own line alone, a gate tool's row among them, the task that the builder pool says holds the line's tree
//   ([`pool_task`]), else the last one started for the line's feature. An agent's or a page session's line that names no task
//   carries none, since the clone's last start says nothing of it.
//
// The correction. A builder that the coordinator gives another number keeps the task that the correction names on every later line,
// its feature still the brief's. Two things say it:
//
// - the coordinator's `SendMessage` to the agent. A message that only names another task is no correction, as most that name one
//   are not, so only `T<new>, not T<old>` counts, with `T<old>` the task the agent is filed under now ([`CORRECTION`]);
// - the `T=` of the builder's own `make decide` or `make task-start`. It comes late in a builder's run, so
//   it is for a correction that was worded otherwise, and files only the lines after it.
//
// Lines written before the correction stay as filed.
//
// A fallback line's task is a guess when two features are worked at once, so the line says so, and a reader of the task field can
// keep that time apart. The session's environment (`KARO_FEATURE_DIRECTORY`, `SPECIFY_FEATURE`) is asked only in the fallback, after
// every word of the line's own, because the hook's environment is the whole session's, shared by every builder it dispatches: it
// cannot tell two builders apart, and a line's own words can.

use std::cell::OnceCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use super::{
    dispatches, feature_of, first_group, first_of, make_target, re, text_of, TASK, TASK_NAMED,
};
use crate::agents::{agent_builder, page_session_brief, page_session_listed};
use karo_text::layout::common_git_dir;
use karo_text::layout::{events_dir, log_in};
use karo_text::shape::strip_heredocs;

// GUESS knob: how old a task start may be and still name the feature of a brief that gives a bare task (`T47 plan review`). Without
// a bound, such a brief in a clone that never started that task is filed by another feature's start of the same number, weeks old.
// Of 571 such briefs, the start of the task was at most 1.8 hours old for nine in ten and 34.1 hours for the oldest that was right;
// the wrong ones were 313 hours old or more. 72 hours stands between the two.
// PROCESS: HOOK_EVENTS_LOGGED.own_task_filed
pub(super) const STALE_START_S: f64 = 72.0 * 3600.0;

pattern!(FEATURE_ARG, r#"(?:^|\s)F=["']?([A-Za-z0-9][\w.-]*)"#);
// a brief's feature: the number before its task (`451 T26: ...`, `spec-fidelity on 451 T03's section`), or the word before a
// standalone task's (`standalone S2`) ...
pattern!(
    FEATURE_BEFORE_TASK,
    r"\bF?(\d+|standalone)(?:\s+|\.)[ST]\d+[a-z]?\b"
);
// ... else a number standing alone - never one inside a hyphenated word (`FR-008`, `qingshigao-122`, `375-a1`)
pattern!(BARE_NUMBER, r"(?<![\w-])(\d+)(?![\w-])");
// a coordinator's correction: `T101, not T100`. A GUESS knob, fitted to one real case. A correction worded otherwise is missed
// here, and the builder's own closing step files its lines from that call on
pattern!(
    CORRECTION,
    r"\b([ST]\d+[a-z]?),?\s+\(?not\s+([ST]\d+[a-z]?)\b"
);

// The make targets whose `T=` names the task that a builder itself works on.
const OWN_STEPS: [&str; 2] = ["decide", "task-start"];

// The feature that a dispatch's brief names: the number before a task id, where it names one feature directory; else a number
// standing alone that names one, of which this clone has started a task. The second is held to started features because the numbers
// of a brief are mostly counts and source ids ("Triage T09's 108 moved claims", "source-reader Qingshigao 122"), and nearly every
// number is some old feature's.
pub fn brief_feature(
    brief: &str,
    named: &dyn Fn(&str) -> Option<String>,
    worked: &dyn Fn(&str) -> bool,
) -> Option<String> {
    let numbers = |p: &Regex| -> Vec<String> {
        p.captures_iter(brief)
            .map_while(Result::ok)
            .filter_map(|c| c.get(1).map(|m| m.as_str().to_owned()))
            .collect()
    };
    numbers(&FEATURE_BEFORE_TASK)
        .iter()
        .find_map(|n| named(n))
        .or_else(|| {
            numbers(&BARE_NUMBER)
                .iter()
                .find_map(|n| named(n).filter(|f| worked(f)))
        })
}

// Where a line goes: its feature, that feature's log, its task, and whether the feature was only the fallback's.
pub(super) struct Filed {
    pub feature: String,
    pub log: PathBuf,
    pub task: Option<String>,
    pub fallback: bool,
}

// The feature directories' names, read at most once a line, and only when a word asks.
struct Specs<'a> {
    root: &'a Path,
    names: OnceCell<Vec<String>>,
}

impl Specs<'_> {
    // The one feature directory `word` names: `<word>` itself, else the single `<word>-*`; None for none or several. The standalone
    // tasks' home by its directory's name, whichever of its names `word` is, so that their lines stand in one log.
    fn named(&self, word: &str) -> Option<String> {
        if karo_records::features::lookup::is_home(word) {
            let home = karo_records::features::spec_dir::dir(self.root, word);
            return Some(karo_records::features::spec_dir::name(&home));
        }
        if karo_records::features::spec_dir::dir(self.root, word).is_dir() {
            return Some(word.to_owned());
        }
        let names = self.names.get_or_init(|| {
            karo_records::features::spec_dir::all(self.root)
                .iter()
                .map(|d| karo_records::features::spec_dir::name(d))
                .collect()
        });
        let prefix = format!("{word}-");
        let mut hits = names.iter().filter(|n| n.starts_with(&prefix));
        match (hits.next(), hits.next()) {
            (Some(one), None) => Some(one.clone()),
            _ => None,
        }
    }
}

// The dispatch's briefs: an Agent call's own `description`; else, for a subagent's line, its meta file's (`<transcript_path without
// .jsonl>/subagents/agent-<agent_id>.meta.json`); else, at an agent's first start, before that file is written, those of the
// dispatches it may have come from (`dispatches.rs`). None where nothing is readable. There are several only for a start, and the
// caller takes what they agree on.
fn briefs(payload: &Value, events: &Path, now: &str) -> Vec<String> {
    if text_of(payload.get("tool_name")) == "Agent" {
        let own = text_of(payload.get("tool_input").and_then(|t| t.get("description")));
        if !own.is_empty() {
            return vec![own];
        }
    }
    let aid = text_of(payload.get("agent_id"));
    if aid.is_empty() || text_of(payload.get("transcript_path")).is_empty() {
        return Vec::new();
    }
    if let Some(own) = meta_brief(payload, &aid) {
        return vec![own];
    }
    if text_of(payload.get("hook_event_name")) == "SubagentStart" {
        return dispatches::briefs_at_start(events, payload, now);
    }
    Vec::new()
}

// Agent `aid`'s meta file's `description`; None where the file is not readable.
fn meta_brief(payload: &Value, aid: &str) -> Option<String> {
    meta(payload, aid).map(|m| text_of(m.get("description")))
}

// Agent `aid`'s meta file's `toolUseId`, the Agent call that started it; None where the file is not readable or names none.
pub(super) fn meta_call(payload: &Value, aid: &str) -> Option<String> {
    meta(payload, aid)
        .map(|m| text_of(m.get("toolUseId")))
        .filter(|c| !c.is_empty())
}

// Agent `aid`'s meta file, in the session the payload's `transcript_path` names; None where none is readable.
fn meta(payload: &Value, aid: &str) -> Option<Value> {
    let transcript = Some(text_of(payload.get("transcript_path"))).filter(|t| !t.is_empty())?;
    let session = transcript.strip_suffix(".jsonl").unwrap_or(&transcript);
    std::fs::read_to_string(Path::new(session).join(format!("subagents/agent-{aid}.meta.json")))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
}

// The feature number and tasks that agent `aid` builds, or that the builder which dispatched it does ([`agent_builder`]), in the
// session that the payload's `transcript_path` names; None where neither is a builder.
fn builder_named(payload: &Value, aid: &str) -> Option<(String, Vec<String>)> {
    let transcript = Some(text_of(payload.get("transcript_path"))).filter(|t| !t.is_empty())?;
    let session = transcript.strip_suffix(".jsonl").unwrap_or(&transcript);
    agent_builder(&Path::new(session).join("subagents"), aid)
}

// Whether `word` is a task id: `T`, digits, at most one lowercase letter (`T07`, `T7a`).
pub(super) fn is_task(word: &str) -> bool {
    let Some(rest) = word.strip_prefix(['T', 'S']) else {
        return false;
    };
    let digits = rest.trim_end_matches(|c: char| c.is_ascii_lowercase());
    rest.len() - digits.len() <= 1
        && !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
}

// The task that a builder's own closing step names: the `T=` of a command that runs one of [`OWN_STEPS`], read outside its
// heredocs; None for any other command.
fn own_step(command: &str) -> Option<String> {
    let steps = karo_base::make::invoked(command);
    if !steps.iter().any(|t| OWN_STEPS.contains(&t.as_str())) {
        return None;
    }
    first_of(&TASK, &strip_heredocs(command))
}

// The task that agent `aid`'s lines are filed under now, whatever this line itself says: its correction, else the `T<n>` of its
// description, else the first task it builds.
fn current(events: &Path, payload: &Value, sid: &str, aid: &str) -> Option<String> {
    dispatches::corrected(events, sid, aid)
        .or_else(|| meta_brief(payload, aid).and_then(|b| first_of(&TASK_NAMED, &b)))
        .or_else(|| builder_named(payload, aid).and_then(|(_, tasks)| tasks.into_iter().next()))
}

// The agent that a payload gives another task, and that task, which `dispatches::record` keeps for the agent's later lines. It is
// either the main session's delivered `SendMessage` to an agent, its summary or message reading `T<new>, not T<old>` with `T<old>`
// the agent's task now ([`CORRECTION`]), or a builder's own [`OWN_STEPS`] call naming a task that neither its brief names nor it is
// filed under now. None for any other payload.
// PROCESS: HOOK_EVENTS_LOGGED.correction_followed
pub(super) fn renumbered(payload: &Value, events: &Path) -> Option<(String, String)> {
    let field = |k: &str| text_of(payload.get(k));
    let input = |k: &str| text_of(payload.get("tool_input").and_then(|i| i.get(k)));
    let (sid, by) = (field("session_id"), field("agent_id"));
    let (aid, task) = match (
        field("tool_name").as_str(),
        field("hook_event_name").as_str(),
    ) {
        ("SendMessage", "PostToolUse") if by.is_empty() => {
            let to = input("to");
            if !dispatches::plain(&to) {
                return None;
            }
            let filed_as = current(events, payload, &sid, &to)?;
            let text = format!("{}\n{}", input("summary"), input("message"));
            let renamed = CORRECTION
                .captures_iter(&text)
                .map_while(Result::ok)
                .find(|c| c.get(2).is_some_and(|m| m.as_str() == filed_as))
                .and_then(|c| c.get(1).map(|m| m.as_str().to_owned()))?;
            (to, renamed)
        }
        ("Bash", "PreToolUse") if !by.is_empty() => {
            let task = own_step(&input("command"))?;
            // a task that its brief names is the builder's own and no correction: `make decide T=T29` by the builder of `451
            // T28+T29` would otherwise move all its later lines to T29, its writes for T28 among them
            let brief = meta_brief(payload, &by).unwrap_or_default();
            // the same holds of a bundle's task that only the first line of its prompt names (`449 sheet bundle (fresh 3)`)
            let briefed = TASK_NAMED
                .captures_iter(&brief)
                .map_while(Result::ok)
                .any(|c| c.get(1).is_some_and(|m| m.as_str() == task))
                || builder_named(payload, &by).is_some_and(|(_, tasks)| tasks.contains(&task));
            if briefed || current(events, payload, &sid, &by).as_deref() == Some(task.as_str()) {
                return None;
            }
            (by, task)
        }
        _ => return None,
    };
    Some((aid, task))
}

// The one value every brief gives, None for none or a disagreement.
fn agreed(each: impl Iterator<Item = Option<String>>) -> Option<String> {
    let mut each = each.peekable();
    let first = each.peek()?.clone();
    each.all(|v| v == first).then_some(first).flatten()
}

// An Agent call's prompt's first line, "" for any other call. A later line may name other tasks, so only the first is read.
fn prompt_head(payload: &Value) -> &str {
    if payload.get("tool_name").and_then(Value::as_str) != Some("Agent") {
        return "";
    }
    payload
        .get("tool_input")
        .and_then(|t| t.get("prompt"))
        .and_then(Value::as_str)
        .and_then(|p| p.lines().next())
        .unwrap_or_default()
}

// One task start: its feature, its task, its epoch seconds where its `utc` parses.
pub type Start = (String, String, Option<f64>);

// The task starts made in the tree at `root`, in file order. A start that names another tree is another builder's and is left out;
// one that names no tree is from before starts named theirs, and counts. A line that does not parse is skipped, and a missing file
// is no starts. Read from what the tree's last call kept (`own_starts`).
#[must_use]
pub fn starts(root: &Path) -> Vec<Start> {
    own_starts::read(root, &common_git_dir(root)).0
}

// Every task start of the clone, whichever tree made it, for `make events-refile`, which files old lines again and does not ask
// which tree each was written in.
#[must_use]
pub fn every_start(root: &Path) -> Vec<Start> {
    // a start that `make task-unstart` took back is no start
    karo_records::features::marks::starts_text(&common_git_dir(root))
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok())
        .map(|e| {
            let at = karo_os::iso::parse(&text_of(e.get("utc")));
            (text_of(e.get("feature")), text_of(e.get("task")), at)
        })
        .filter(|(f, t, _)| !f.is_empty() && !t.is_empty())
        .collect()
}

// The task last started for `feature`.
#[must_use]
pub fn in_force(starts: &[Start], feature: &str) -> Option<String> {
    starts
        .iter()
        .rev()
        .find(|(f, _, _)| f == feature)
        .map(|(_, t, _)| t.clone())
}

// The task that the builder pool says holds the tree at `root` for `feature`: the first of the registry's tasks for this tree
// (`<git common dir>/builder-pool.json`), where the registry's feature, a number or a directory's name, is the line's. None for a
// tree that the pool does not list, a free one, and one held for another feature, all of which leave the last start to answer.
//
// A start made in the tree after the handout (`since`) is the builder's own later word and names the task instead: the second task
// of a bundle, begun with `make task-start`. A start with no time is not one, and a handout whose time does not parse is older than
// every timed start.
//
// The pool is asked before the starts because a handout makes no start, and many builders never run `make task-start`: the last
// start in such a tree is an earlier builder's, and the check runs of one task after another would be booked to it. The handout
// does not write a start of its own, because other readers take a start to mean that someone began the task: the landing, the stall
// check and the time breakdown. Taking it back at the tree's release would also erase the builder's own starts of the task.
// PROCESS: HOOK_EVENTS_LOGGED.own_task_filed
fn pool_task(root: &Path, common: &Path, feature: &str, starts: &[Start]) -> Option<String> {
    let held = karo_text::builder_pool::read(common)
        .into_iter()
        .find(|t| karo_records::features::marks::same_tree(&t.tree, root))
        .filter(|t| feature == t.feature || feature.starts_with(&format!("{}-", t.feature)))?;
    let since = karo_os::iso::parse(&held.since);
    starts
        .iter()
        .rev()
        .find(|(f, _, _)| f == feature)
        .filter(|(_, _, at)| at.is_some() && *at >= since)
        .map(|(_, t, _)| t.clone())
        .or_else(|| held.tasks.first().cloned())
}

// The feature directory that the builder pool says holds the tree at `root`, its registry entry's feature read as a word of the
// line's own ([`Specs::named`]). None for a tree that the pool does not list, a free one, and a feature that names no one
// directory. It is asked after every word that the line carries and before the fallback, and [`pool_task`] then names the holder's
// task. A pool tree may have no `.tooling/feature.json`, or one that an earlier builder left, so the fallback would file its lines
// under no feature or the wrong one. It comes before the session's environment too, which every builder of the session shares,
// where the registry names this tree's holder.
// PROCESS: HOOK_EVENTS_LOGGED.own_task_filed
fn pool_feature(root: &Path, common: &Path, specs: &Specs) -> Option<String> {
    karo_text::builder_pool::read(common)
        .into_iter()
        .find(|t| karo_records::features::marks::same_tree(&t.tree, root))
        .filter(|t| !t.feature.trim().is_empty())
        .and_then(|t| specs.named(&t.feature))
}

// The feature that a task belongs to by the starts: the latest whose last started task it is, else the latest that started it at
// all. A start more than [`STALE_START_S`] before `now` counts for neither; one with no time, or a `now` with none, is never stale.
// `make events-refile` asks this with the starts made by a line's time and that time as `now`, so that the two file a line alike.
// PROCESS: HOOK_EVENTS_LOGGED.own_task_filed
#[must_use]
pub fn started(starts: &[Start], task: &str, now: Option<f64>) -> Option<String> {
    let mut last: HashMap<&str, &str> = HashMap::new();
    for (f, t, _) in starts {
        last.insert(f, t);
    }
    let fresh = |at: &Option<f64>| match (at, now) {
        (Some(at), Some(now)) => now - at <= STALE_START_S,
        _ => true,
    };
    starts
        .iter()
        .rev()
        .find(|(f, t, at)| t == task && fresh(at) && last.get(f.as_str()) == Some(&task))
        .or_else(|| {
            starts
                .iter()
                .rev()
                .find(|(_, t, at)| t == task && fresh(at))
        })
        .map(|(f, _, _)| f.clone())
}

// The page session that a line is of: the environment's `KARO_PAGE_SESSION`, else the line's own `session_id` where the clone's
// `page-sessions/index.txt` lists it; None for any other session. The index is asked too because every payload holds a session id,
// so that a page session's line is never booked to the clone's last started task for want of the variable.
// PROCESS: HOOK_EVENTS_LOGGED.own_task_filed
fn page_session(
    payload: &Value,
    root: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Option<String> {
    env("KARO_PAGE_SESSION")
        .filter(|s| !s.trim().is_empty())
        .or_else(|| {
            let own = text_of(payload.get("session_id"));
            page_session_listed(root, &own).map(|_| own)
        })
}

// Does the hook's environment name the session's feature (`feature_of`'s first two sources)?
fn declared(root: &Path, env: &dyn Fn(&str) -> Option<String>) -> bool {
    let own = env("KARO_FEATURE_DIRECTORY").unwrap_or_default();
    let named = env("SPECIFY_FEATURE").unwrap_or_default();
    let named = named.trim().trim_matches('/');
    !own.trim().trim_end_matches('/').is_empty()
        || (!named.is_empty() && karo_records::features::spec_dir::dir(root, named).is_dir())
}

// Where the payload's line is filed at `now` (the line's `t`). `carried` is the task that its own command names (`T=`); `named` is
// the feature that a gate tool names for its own line, read as a make command's `F=` is and before it.
// PROCESS: HOOK_EVENTS_LOGGED.own_task_filed
pub(super) fn filed(
    payload: &Value,
    carried: Option<&str>,
    named: Option<&str>,
    root: &Path,
    now: &str,
    env: &dyn Fn(&str) -> Option<String>,
) -> Filed {
    let specs = Specs {
        root,
        names: OnceCell::new(),
    };
    // a heredoc's body is text written to a file and not the command's own words: an `F=` quoted in one would file the call in that
    // feature's log
    let command = if text_of(payload.get("tool_name")) == "Bash" {
        strip_heredocs(&text_of(
            payload.get("tool_input").and_then(|t| t.get("command")),
        ))
    } else {
        String::new()
    };
    // a blank word names no feature (`specs/` itself is a directory)
    let said = named
        .filter(|w| !w.trim().is_empty())
        .and_then(|w| specs.named(w))
        .or_else(|| {
            if make_target(&command).is_empty() {
                None
            } else {
                first_group(&FEATURE_ARG, &command).and_then(|w| specs.named(&w))
            }
        });
    // read once a line and handed on: a gate run logs thousands of lines, and each reading resolves the path on the disk
    let common = common_git_dir(root);
    let events = events_dir(&|| common.clone(), env);
    let briefs = briefs(payload, &events, now);
    let starts = own_starts::read(root, &common).0;
    let briefed = agreed(briefs.iter().map(|b| {
        brief_feature(b, &|n| specs.named(n), &|f| {
            starts.iter().any(|(s, _, _)| s == f)
        })
    }));
    // a closing step's own `T=` is its line's task, as a tick's is. The own words of an Agent call that has a description name the
    // task it serves, so they come before a correction of the agent that makes the call, which in turn comes before that agent's
    // brief. The first line of an Agent call's prompt is asked for a task and never for a feature: it is free text, and a bare
    // number in it could name the wrong one
    let carried = carried.map(str::to_owned).or_else(|| own_step(&command));
    let briefed_task = agreed(briefs.iter().map(|b| first_of(&TASK_NAMED, b)));
    let own_brief = text_of(payload.get("tool_name")) == "Agent"
        && !text_of(payload.get("tool_input").and_then(|t| t.get("description"))).is_empty();
    let head = || first_of(&TASK_NAMED, prompt_head(payload));
    let task = carried
        .clone()
        .or_else(|| {
            own_brief
                .then(|| briefed_task.clone().or_else(head))
                .flatten()
        })
        .or_else(|| {
            dispatches::corrected(
                &events,
                &text_of(payload.get("session_id")),
                &text_of(payload.get("agent_id")),
            )
        })
        .or(briefed_task)
        .or_else(head);
    // an agent whose own description names no task is booked by the task it builds, or by its dispatching builder's, and a page
    // session's line by its brief. Only the main session's own line goes to the clone's last started task (below): an agent's edits
    // booked there would be taken for another task's, and a landing that asks whose edits it carries would refuse them
    let aid = text_of(payload.get("agent_id"));
    // the page session, looked up at most once a line and only where nothing before it answers
    let listed = OnceCell::new();
    let page = || {
        listed
            .get_or_init(|| page_session(payload, root, env))
            .clone()
    };
    let mut theirs = None;
    let task = task.or_else(|| {
        let (feature, task) = Some(&aid)
            .filter(|a| !a.is_empty())
            .and_then(|a| builder_named(payload, a))
            .and_then(|(n, tasks)| Some((specs.named(&n), tasks.into_iter().next()?)))
            .or_else(|| {
                let (f, t) = page_session_brief(root, &page()?)?;
                Some((Some(f), t))
            })?;
        theirs = feature;
        Some(task)
    });
    // a builder's `make task-add F=449` names the feature the call writes to and not the one it works for, and the line would pair
    // that feature with its own brief's task. So the brief wins, unless the command carries its own `T=`. `make events-refile`
    // follows the same rule
    let feature = if carried.is_some() {
        said.or(briefed)
    } else {
        briefed.or(said)
    }
    .or(theirs)
    .or_else(|| {
        task.as_deref()
            .and_then(|t| started(&starts, t, karo_os::iso::parse(now)))
    })
    .or_else(|| pool_feature(root, &common, &specs));
    let (feature, fallback) = match feature {
        Some(f) => (f, false),
        // where the environment declares the session's feature, the whole session is that feature's and nothing is guessed, so the
        // line is not marked
        None => (feature_of(root, env), !declared(root, env)),
    };
    let task = task.or_else(|| {
        if feature.is_empty() || !aid.is_empty() || page().is_some() {
            None
        } else {
            pool_task(root, &common, &feature, &starts).or_else(|| in_force(&starts, &feature))
        }
    });
    Filed {
        log: log_in(&events, &feature),
        feature,
        task,
        fallback,
    }
}

mod own_starts;

#[cfg(test)]
mod moved_tests {
    use super::Specs;

    // A word names its feature by name or number, whether its directory stands in the folder of open or of closed
    // features; a word that matches none or several names nothing.
    // Asserts HOOK_EVENTS_LOGGED.own_task_filed.
    #[test]
    fn a_word_names_its_feature_in_either_layout() {
        let d = karo_os::tempdir::TempDir::new("filed-specs-moved");
        for f in [
            "open/features/451-a",
            "open/features/498-b",
            "closed/features/498-c",
            "closed/features/12-d",
        ] {
            std::fs::create_dir_all(d.join("specs").join(f)).unwrap();
        }
        let specs = Specs {
            root: d.path(),
            names: std::cell::OnceCell::new(),
        };
        // the standalone tasks' home is one log by either of its names, and a brief names it by its word
        let home = Some("standalone-tasks");
        for word in ["standalone", "standalone-tasks"] {
            assert_eq!(specs.named(word).as_deref(), home, "{word}");
        }
        let brief = "BUILDER-BRIEF standalone S2 KIND=fix";
        let named = super::brief_feature(brief, &|n| specs.named(n), &|_| false);
        assert_eq!(named.as_deref(), home);
        let brief = "the review of F451.T26, 12 of its claims";
        let named = super::brief_feature(brief, &|n| specs.named(n), &|_| false);
        assert_eq!(named.as_deref(), Some("451-a"));
        for (word, name) in [
            ("451", Some("451-a")),
            ("12", Some("12-d")),
            ("498-b", Some("498-b")),
            ("498", None),
            ("7", None),
        ] {
            assert_eq!(specs.named(word).as_deref(), name, "{word}");
        }
    }
}
