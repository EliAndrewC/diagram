// What a wait between turns was waiting on: the runs in flight - a background Bash run, an agent, a monitor - and each second of the
// wait booked to one of them.
//
// WHY. A session often hands its work to a background run and waits for the notice, so a report that calls every such wait "waiting on
// work" leaves most of a window unexplained. The wait is booked to the runs its `Stop` names `inflight`, else - a `Stop` that has no
// such field - to the session's own runs whose span holds it.
//
// SEVERAL IN FLIGHT. The wall clock books each second once, so each second goes to ONE run, by rank, the latest started breaking a
// tie: a Bash run whose bucket is a named column first, in [`PRECEDENCE`]'s order - the session's own landing is what it waits on
// before a builder's - then an agent, then a Bash run no named column claims (`background run`: most are the session's poll-waits on
// its builders), then a monitor, which watches another run and is named on nearly every `Stop`. A Bash run's second is split into
// compile and a landing's gate as a call's is ([`Split`]); an agent's goes to the column a foreground wait on it has (`waiting: <its
// kind>`, so a builder is `other subagent` and a `spec-fidelity` plan review). A second no run holds stays waiting on work.

use std::collections::HashMap;

use super::super::super::events::{get, is, or_s, t_of, Event, Lines, Raised};
use super::{Runs, Split, PRECEDENCE};

// What the critical path books a wait's seconds to that no run holds.
pub const UNBOOKED: &str = "waiting on work";

// One run a wait can be booked to.
#[derive(Debug, Default)]
struct Flier {
    sid: String,
    // A subagent's own run, which the session's wait is not on unless its `Stop` names it.
    theirs: bool,
    t0: f64,
    t1: f64,
    rank: usize,
    bucket: String,
    kind: &'static str,
    split: Split,
}

// The window's background runs and agents, by the id a `Stop`'s `inflight` names them by: a shell's background task id, an agent's id.
#[derive(Debug, Default)]
pub struct Flight {
    fliers: Vec<Flier>,
    by_id: HashMap<String, Vec<usize>>,
    // The feature's agents, each once, in the order of their first span: what was spent beside the critical path (`spent`).
    pub agents: Vec<Agent>,
}

// One agent of the window, every span of it (a resumed agent starts again under its id), read once with the waits' spans.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Agent {
    // Its id.
    pub aid: String,
    // Its kind, from the first start that names one, else the first stop that does (an agent no start line was logged for), else `?`.
    pub kind: String,
    // The task its lines name - the first stop's `task` (the agent's meta file, its launch's brief), else the first start's - or "". The
    // stop is asked first because in the oldest logs a start carries the task last started in the clone it ran in, which can be another
    // agent's.
    pub task: String,
    // Each span, a start to the agent's next line where that is a stop; else to its last own call before its next start, or, with no such
    // call, to that start or the window's end. Its own lines outside every such span - after a stop with no start line logged, or with no
    // start at all - are a span too, from the first of them to its next stop, else to its last own line before its next start: a builder
    // does write such lines, and without this its time there is in no column. Cut to the window and merged by `spent::clip` where the
    // command reads the agents' minutes.
    pub spans: Vec<(f64, f64)>,
    // Its last stop's `tok` (a stop is cumulative), with that stop's `adv`, if any stop carried one.
    pub tok: Option<super::spent::Tok>,
}

// The rank of an agent; a Bash run of a named column ranks by its place in [`PRECEDENCE`], before it.
const AGENT: usize = PRECEDENCE.len();
// The rank of a Bash run no named column claims, and of a monitor, last.
const OTHER: usize = AGENT + 1;
const MONITOR: usize = AGENT + 2;

// The window's [`Flight`]: every background run of `runs`, and every span of an agent of `agents` - its `SubagentStart` and
// `SubagentStop` lines from EVERY feature's log (`events::lines_of`), since they are filed by the active feature as the turn lines are,
// so an agent's start can sit in another feature's log than its launch. A resumed agent starts again under its id, so each start opens
// a span, and its own lines outside every such span open one as well ([`Agent::spans`]); a line two logs hold is read once. An agent
// is this feature's only where a line of `stream` (the feature's own log) names it - its launch's `aid` or its own calls' `by`:
// otherwise the agents the session ran for other features would be booked to this one's waits.
//
// # Errors
//
// An agent line's time the reader cannot read.
pub fn flight<'l>(
    runs: &Runs,
    agents: &[Event],
    stream: impl Into<Lines<'l>>,
    end: f64,
) -> Result<Flight, Raised> {
    let stream = stream.into();
    // grown name by name: collected, it would make room for two names a line before it saw that they repeat
    let mut mine = std::collections::HashSet::new();
    for e in stream.each() {
        mine.insert(or_s(&e, "aid"));
        mine.insert(or_s(&e, "by"));
    }
    let mut f = Flight::default();
    for r in runs.runs.iter().filter(|r| r.bg) {
        let named = PRECEDENCE
            .iter()
            .position(|b| *b == r.bucket && *b != "other");
        f.by_id
            .entry(r.bg_id.to_string())
            .or_default()
            .push(f.fliers.len());
        f.fliers.push(Flier {
            sid: r.sid.to_string(),
            theirs: !r.by.is_empty(),
            t0: r.t0,
            t1: r.t1,
            rank: named.unwrap_or(OTHER),
            bucket: named.map_or("background run", |_| r.bucket).to_owned(),
            kind: "shell",
            split: r.split.clone(),
        });
    }
    let mut seen = std::collections::HashSet::new();
    let mut lines: Vec<(f64, &Event)> = Vec::new();
    for e in agents.iter().filter(|e| mine.contains(&or_s(e, "aid"))) {
        if seen.insert((or_s(e, "aid"), or_s(e, "ev"), or_s(e, "t"))) {
            lines.push((t_of(e)?, e));
        }
    }
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    // aid -> its kind, from the first start that names one: a resumed agent's start may name none; its task, a stop's before a start's
    // (`Agent::task`); its last stop's tokens
    let (mut kinds, mut tasks) = (HashMap::new(), HashMap::new());
    let mut stop_kinds: HashMap<String, String> = HashMap::new();
    let mut toks: HashMap<String, super::spent::Tok> = HashMap::new();
    for start in [false, true] {
        for (_, e) in &lines {
            let (aid, kind, task) = (or_s(e, "aid"), or_s(e, "agent"), or_s(e, "task"));
            if is(e, "ev", "SubagentStart") == start {
                if !kind.is_empty() {
                    let by = if start { &mut kinds } else { &mut stop_kinds };
                    by.entry(aid.clone()).or_insert(kind);
                }
                if !task.is_empty() {
                    tasks.entry(aid.clone()).or_insert(task);
                }
                if let Some(tok) = (!start)
                    .then(|| super::spent::Tok::of(&get(e, "tok"), &get(e, "adv")))
                    .flatten()
                {
                    toks.insert(aid, tok);
                }
            }
        }
    }
    let own = own_calls(stream)?;
    let mut at: HashMap<String, usize> = HashMap::new();
    for (t0, t1, aid, sid) in opens(&lines, &own, end) {
        let kind = kinds.get(&aid).or_else(|| stop_kinds.get(&aid));
        let kind = kind.map_or("?", String::as_str);
        let i = *at.entry(aid.clone()).or_insert_with(|| {
            f.agents.push(Agent {
                aid: aid.clone(),
                kind: kind.to_owned(),
                task: tasks.get(&aid).cloned().unwrap_or_default(),
                tok: toks.get(&aid).copied(),
                ..Agent::default()
            });
            f.agents.len() - 1
        });
        f.agents[i].spans.push((t0, t1));
        f.by_id.entry(aid).or_default().push(f.fliers.len());
        f.fliers.push(Flier {
            sid,
            t0,
            t1,
            rank: AGENT,
            bucket: super::super::bucket(&format!("waiting: {kind}")).to_owned(),
            kind: "agent",
            ..Flier::default()
        });
    }
    Ok(f)
}

// One span: (its start, its end, the agent, the session).
type Open = (f64, f64, String, String);

// aid -> its session and its own calls' times ([`own_calls`]).
type Own = HashMap<String, (String, Vec<f64>)>;

// Every span of every agent of `lines` (the start and stop lines, in time order) and `own`, in time order: one from each start
// line, then one from each own line of an agent outside every span of it ([`Agent::spans`]).
fn opens(lines: &[(f64, &Event)], own: &Own, end: f64) -> Vec<Open> {
    let mut opens: Vec<Open> = Vec::new();
    let mut held: HashMap<String, Vec<(f64, f64)>> = HashMap::new();
    for (i, (t0, e)) in lines.iter().enumerate() {
        if is(e, "ev", "SubagentStart") {
            let aid = or_s(e, "aid");
            let calls = own.get(&aid).map(|o| &o.1);
            let t1 = span_end(&lines[i + 1..], &aid, (*t0, end), calls);
            held.entry(aid.clone()).or_default().push((*t0, t1));
            opens.push((*t0, t1, aid, or_s(e, "sid")));
        }
    }
    for (aid, (sid, calls)) in own {
        let spans = held.entry(aid.clone()).or_default();
        for &t in calls {
            if spans.iter().any(|s| s.0 <= t && t <= s.1) {
                continue;
            }
            let after = &lines[lines.partition_point(|(x, _)| *x < t)..];
            let t1 = span_end(after, aid, (t, end), Some(calls));
            // one line alone holds no time: no span
            if t1 > t {
                spans.push((t, t1));
                opens.push((t, t1, aid.clone(), sid.clone()));
            }
        }
    }
    opens.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.2.cmp(&b.2)));
    opens
}

// aid -> the session of its first own call (`by`) and the times of them all, in time order: where a span no stop ends does
// ([`span_end`]), and the lines outside every span that open one of their own.
fn own_calls(stream: Lines) -> Result<Own, Raised> {
    let mut own = Own::new();
    for e in stream.each() {
        let e = &*e;
        let by = or_s(e, "by");
        if !by.is_empty() {
            let o = own
                .entry(by)
                .or_insert_with(|| (or_s(e, "sid"), Vec::new()));
            o.1.push(t_of(e)?);
        }
    }
    for o in own.values_mut() {
        o.1.sort_by(f64::total_cmp);
    }
    Ok(own)
}

// The end of agent `aid`'s span begun at `t0`, `after` the lines after its start (or from its own line `t0` on, where that opens it): its
// next line if a stop. A start with no stop (an agent cut off, its stop in no log read) ends at its last own call before its next start
// or `end`; with no such call it ends at that next start or `end`. It is not simply run on to the window's end, since an agent long dead
// would then count as working.
fn span_end(
    after: &[(f64, &Event)],
    aid: &str,
    (t0, end): (f64, f64),
    own: Option<&Vec<f64>>,
) -> f64 {
    let next = after.iter().find(|(_, x)| or_s(x, "aid") == aid);
    match next {
        Some((t, x)) if is(x, "ev", "SubagentStop") => *t,
        _ => {
            let until = next.map_or(end, |(t, _)| *t);
            own.into_iter()
                .flatten()
                .copied()
                .filter(|t| t0 <= *t && *t <= until)
                .reduce(f64::max)
                .unwrap_or(until)
        }
    }
}

impl Flight {
    // PROCESS: GATE_TIME_ATTRIBUTED.between_turns_apart
    // The wait `[lo, hi]` of session `sid`, opened by the `Stop` `opener`, as (column, what held it - `shell`, `agent`, `monitor`, or
    // empty for none - seconds), each second once (the module's doc).
    #[must_use]
    pub fn book(
        &self,
        sid: &str,
        opener: Option<&Event>,
        lo: f64,
        hi: f64,
    ) -> Vec<(String, &'static str, f64)> {
        let monitor = Flier {
            t0: lo,
            t1: hi,
            rank: MONITOR,
            bucket: "background run".to_owned(),
            kind: "monitor",
            ..Flier::default()
        };
        let named = opener.map(|e| get(e, "inflight"));
        let cands: Vec<&Flier> = match named.as_ref().and_then(serde_json::Value::as_array) {
            Some(list) => list
                .iter()
                .flat_map(|x| {
                    let id = x
                        .get("id")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("");
                    match self.by_id.get(id) {
                        Some(all) => all.iter().map(|&i| &self.fliers[i]).collect(),
                        None => (x.get("type").and_then(serde_json::Value::as_str)
                            == Some("monitor"))
                        .then_some(vec![&monitor])
                        .unwrap_or_default(),
                    }
                })
                .collect(),
            None => self
                .fliers
                .iter()
                .filter(|c| c.sid == sid && !c.theirs)
                .collect(),
        };
        let mut cuts = vec![lo, hi];
        for c in &cands {
            cuts.extend([c.t0, c.t1].into_iter().filter(|t| lo < *t && *t < hi));
        }
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        let mut out = Vec::new();
        for w in cuts.windows(2) {
            let (x, y) = (w[0], w[1]);
            let best = cands
                .iter()
                .filter(|c| c.t0 <= x && y <= c.t1)
                .min_by(|a, b| a.rank.cmp(&b.rank).then(b.t0.total_cmp(&a.t0)));
            let Some(c) = best else {
                out.push((UNBOOKED.to_owned(), "", y - x));
                continue;
            };
            let mut split = 0.0;
            for (col, s) in c.split.booked(x, y) {
                out.push((col.to_owned(), c.kind, s));
                split += s;
            }
            out.push((c.bucket.clone(), c.kind, y - x - split));
        }
        out
    }
}

#[cfg(test)]
mod tests;
