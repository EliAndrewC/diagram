// WHAT A TASK'S TIME, TURNS AND TOKENS WENT ON: the fields of a task's line beyond its totals, by rule and by no agent.
//
// - `parts`: one for each agent that worked on it - `agent` (a builder, a fix round, a fix-up, a repair, a plan review, a close-out's
//   step, else the agent's type), what it ran as (`type`), its brief's `kind` or its close-out's `step`, its `model`, and its own
//   `minutes` at work (its turns and calls, the idle time between two wakes left out), `turns`, `tokens` by kind, and `activity`, the
//   count of its own turns in each class: a reviewer's are told from its builder's so.
// - `activity`: the turns and tokens by what each turn was for ([`super::activity`]).
// - `minutes`: the clock by the categories `make task-time` prints, and `unattributed`, summing to `wall`.
// - `held`: the minutes that held the task up and those that ran beside them, a row a kind of work ([`held`]).
// - `builds`: the compiles its runs held.
// - `rule_block`: the turns its builders spent on the six questions on a process change, and the tokens, a turn's by the part of its calls
//   that was for them. A reviewer's are the review's cost and no part of it.
//
// THE CLOCK IS BOOKED ONCE, unlike `make task-time`'s minutes, which overlap: each second goes to the first of a builder's own turn, a
// build step its run held, the run itself, another agent at work, and a builder's wait. So a plan review is the minutes its builder
// waited on it. A check's own steps are [`STEPS`] and what of its run no step holds is [`NO_STEP`], told by the run's lines in the event
// log, so that a check started from a script is told as one too. No agent at work between the end of one builder and the start of the next is a category of its own ([`BETWEEN`]); any
// other such time, as while a builder lies between two wakes, is unattributed.

use std::collections::BTreeMap;

use karo_event_log::guards::event_log_hooks::bucket_of;
use serde_json::{json, Map, Value};

use super::super::events::Word;
use super::super::shared::cats::{is_wait, phase_cat, review_cat, run_cat, tool_cat, FIRST_TIER};
use super::super::shared::program::kept;
use super::super::where_time::columns::spent::NO_MODEL;
use super::super::where_time::columns::{minus, overlap, union, Run, Split};
use super::activity;
use super::phases::Phase;
use super::read::{Agent, Call, Head, Tok};
use super::rule_block;

mod held;

type Spans = Vec<(f64, f64)>;

// A share of the clock: its place in the order it is booked by, its category and its spans.
struct Layer {
    rank: Rank,
    cat: String,
    spans: Spans,
}

// The order a second goes by, the first that holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    OwnTurn,
    Step,
    Run,
    OtherAgent,
    Wait,
}

// The steps of a check that neither compiled, tested nor waited, and what of its run no step holds: `make pace` reads both by these names.
pub const STEPS: &str = "checks: steps";
pub const NO_STEP: &str = "checks: no step recorded";
// What a command is booked to that runs checks or tests, before its steps are split out.
const TESTS: &str = "tests";

// The calls that wait for an agent: the time is the agent's while it works.
const AGENT_TOOLS: [&str; 2] = ["Agent", "Task"];

// The fields of a line over `range` (a moment past its start, up to its end), or none where no turn falls in it. `fix_round` is
// whether a close-out sent the task's builders.
// PROCESS: TASK_USAGE_LOGGED.spend_by_rule
pub fn fields(
    agents: &[Agent],
    range: (f64, f64),
    phases: &[Phase],
    fix_round: bool,
) -> Option<Map<String, Value>> {
    let agents: Vec<Agent> = agents.iter().map(|a| cut(a, range)).collect();
    let (mut parts, mut by) = (Vec::new(), BTreeMap::<&str, (usize, Tok)>::new());
    let (mut turns, mut all) = (0, Tok::default());
    for agent in agents.iter().filter(|a| !a.turns.is_empty()) {
        let mut own = Tok::default();
        for turn in &agent.turns {
            own = own.plus(turn.tok);
            let class = by.entry(activity::class(turn)).or_default();
            *class = (class.0 + 1, class.1.plus(turn.tok));
        }
        turns += agent.turns.len();
        all = all.plus(own);
        parts.push(part(agent, own, fix_round));
    }
    if turns == 0 {
        return None;
    }
    let activity: Map<String, Value> = by
        .into_iter()
        .map(|(c, (n, tok))| (c.to_owned(), json!({"turns": n, "tokens": tokens(tok)})))
        .collect();
    let (minutes, builds) = clock(&agents, phases);
    let row = json!({
        "turns": turns, "tokens": tokens(all), "parts": parts, "activity": activity, "minutes": minutes, "builds": builds,
        "rule_block": rule_block::spent(&agents), "held": held::of(&agents, phases),
    });
    row.as_object().cloned()
}

// `agent` as it stood inside `range`: the turns that began past its start and by its end, the calls cut to it.
fn cut(agent: &Agent, (lo, hi): (f64, f64)) -> Agent {
    let mut out = agent.clone();
    out.turns.retain(|t| t.at > lo && t.at <= hi);
    for t in &mut out.turns {
        (t.from, t.to) = (t.from.max(lo), t.to.min(hi));
    }
    out.calls.retain_mut(|c| {
        // a call with no result was still running, or its session ended: no longer than the last row tells
        let last = out.turns.last().map_or(c.t0, |t| t.to);
        let end =
            c.t1.unwrap_or(if hi.is_finite() { hi } else { last })
                .min(hi);
        (c.t0, c.t1) = (c.t0.max(lo), Some(end));
        end > c.t0
    });
    out
}

fn tokens(t: Tok) -> Value {
    json!({
        "fresh": t.fresh, "cache_write": t.cache_write, "cache_read": t.cache_read, "output": t.output, "total": t.total()
    })
}

// Seconds as minutes to the hundredth.
fn minutes(secs: f64) -> f64 {
    (secs / 0.6).round() / 100.0
}

fn length(spans: &[(f64, f64)]) -> f64 {
    overlap(spans, f64::MIN, f64::MAX)
}

// The time `agent` was at work: its turns and its calls.
fn at_work(agent: &Agent) -> Spans {
    let turns = agent.turns.iter().map(|t| (t.from, t.to));
    union(turns.chain(agent.calls.iter().map(span)).collect())
}

fn span(call: &Call) -> (f64, f64) {
    (call.t0, call.t1.unwrap_or(call.t0))
}

// One agent's part, `own` its tokens.
fn part(agent: &Agent, own: Tok, fix_round: bool) -> Value {
    let mut models = BTreeMap::<&str, usize>::new();
    for t in &agent.turns {
        *models.entry(&t.model).or_default() += 1;
    }
    let model = models.into_iter().max_by_key(|(_, n)| *n);
    let mut by = BTreeMap::<&str, usize>::new();
    for t in &agent.turns {
        *by.entry(activity::class(t)).or_default() += 1;
    }
    let mut out = json!({
        "agent": role(agent, fix_round), "type": agent.kind,
        "model": model.map_or(NO_MODEL, |(m, _)| m), "minutes": minutes(length(&at_work(agent))),
        "turns": agent.turns.len(), "tokens": tokens(own), "activity": by,
    });
    match &agent.head {
        Head::Builder(m) => out["kind"] = m.kind.as_str().into(),
        Head::CloseOut(_, _, step) => out["step"] = step.as_str().into(),
        Head::Other => {}
    }
    out
}

// What `agent` was to the task.
fn role(agent: &Agent, fix_round: bool) -> &str {
    match &agent.head {
        Head::Builder(m) if m.kind == karo_lane_facts::builder_brief::FIXUP => "fix-up",
        Head::Builder(m) if m.feature == "main" => "repair",
        Head::Builder(_) if fix_round => "fix round",
        Head::Builder(_) => "builder",
        Head::CloseOut(..) => "close-out",
        Head::Other if agent.kind.starts_with("spec-fidelity") || agent.kind == "plan-review" => {
            "plan review"
        }
        Head::Other => &agent.kind,
    }
}

// The category another agent's time is booked to: its review kind's, as `make task-time` has it, else its own name.
fn agent_cat(agent: &Agent) -> String {
    match (&agent.head, review_cat(&agent.kind)) {
        (Head::CloseOut(..), _) => format!("close-out: agents ({})", agent.kind),
        (_, Some(cat)) => cat.to_owned(),
        (_, None) => format!("other agents ({})", agent.kind),
    }
}

// A command as the run `make task-time` books it by.
fn run_of(call: &Call) -> Run {
    Run {
        id: Word::default(),
        t0: call.t0,
        t1: span(call).1,
        sid: Word::default(),
        by: Word::default(),
        bg_id: Word::default(),
        makes: karo_base::make::invoked(&call.command),
        bucket: "other",
        task: Word::default(),
        bg: false,
        open: false,
        split: Split::default(),
        failed: false,
        tree: Word::default(),
    }
}

// The category of a command: its make target's or its program's.
fn command_cat(call: &Call) -> String {
    // asked by the command alone, so the bucket is read from its targets and not from the run's
    let mut run = run_of(call);
    run.makes.clear();
    // a word is kept to the program's end, and a command cut as the report cuts it is booked the same
    let command = kept(&call.command).into();
    run_cat(&run, &[(Word::default(), command)].into()).0
}

// A builder's layers, and the compiles its runs held.
fn builder(agent: &Agent, tree: &std::path::Path, phases: &[Phase]) -> (Vec<Layer>, usize) {
    let layer = |rank, cat: String, spans| Layer { rank, cat, spans };
    let cat = |tool: &str| tool_cat("builders", tool);
    let mut out: Vec<Layer> = agent
        .turns
        .iter()
        .map(|t| {
            let tool = t.uses.first().map_or("", |(tool, _)| tool);
            layer(Rank::OwnTurn, cat(tool), vec![(t.from, t.to)])
        })
        .collect();
    let bash = |c: &&Call| c.tool == "Bash";
    let runs = union(agent.calls.iter().filter(bash).map(span).collect());
    let of_mine =
        |p: &&Phase| p.sid == agent.sid && (p.tree == tree || p.tree.as_os_str().is_empty());
    let mine: Vec<&Phase> = phases.iter().filter(of_mine).collect();
    let split: Vec<(&'static str, Spans)> = mine
        .iter()
        .filter_map(|p| Some((p.cat?, inside(p.span, &runs))))
        .filter(|(_, s)| !s.is_empty())
        .collect();
    for (col, spans) in Split::of(&split).parts {
        out.push(layer(Rank::Step, phase_cat(col).to_owned(), spans));
    }
    for (cat, spans) in checks(agent, &mine) {
        out.push(layer(Rank::Step, cat.to_owned(), spans));
    }
    for call in &agent.calls {
        let (rank, cat) = if call.tool == "Bash" {
            let cat = match command_cat(call) {
                // its tests are steps of their own
                cat if cat == TESTS => NO_STEP.to_owned(),
                cat => cat,
            };
            let waits = is_wait(&cat)
                || karo_base::make::invoked(&call.command).contains(&"wait-reply".to_owned());
            (if waits { Rank::Wait } else { Rank::Run }, cat)
        } else if AGENT_TOOLS.contains(&call.tool.as_str()) {
            (Rank::Wait, cat(&call.tool))
        } else {
            (Rank::Run, cat(&call.tool))
        };
        out.push(layer(rank, cat, vec![span(call)]));
    }
    let compiles = split.iter().filter(|(cat, _)| *cat == "compile").count();
    (out, compiles)
}

// Whether `make` runs checks or tests, whose steps are told apart.
fn is_check(make: &str) -> bool {
    FIRST_TIER.contains(&make) || bucket_of(make) == TESTS
}

// What the checks of `agent` spent beside compiling, testing and waiting, by their steps `mine`: the named steps, then each run from its first
// step to its last. A second in a call of another make target's is that target's.
// PROCESS: TASK_USAGE_LOGGED.spend_by_rule
fn checks(agent: &Agent, mine: &[&Phase]) -> [(&'static str, Spans); 2] {
    let may_run = |c: &&Call| {
        let makes = karo_base::make::invoked(&c.command);
        c.tool == "Bash" && (makes.is_empty() || makes.iter().any(|m| is_check(m)))
    };
    let calls = union(agent.calls.iter().filter(may_run).map(span).collect());
    let of_checks = || mine.iter().filter(|p| is_check(&p.make));
    let named = of_checks().filter(|p| p.cat.is_none());
    let mut runs = BTreeMap::<(&str, u64), (f64, f64)>::new();
    for p in of_checks() {
        let Some(run) = p.run else { continue };
        let whole = runs.entry((&p.make, run)).or_insert(p.span);
        *whole = (whole.0.min(p.span.0), whole.1.max(p.span.1));
    }
    [
        (STEPS, named.flat_map(|p| inside(p.span, &calls)).collect()),
        (
            NO_STEP,
            runs.values().flat_map(|s| inside(*s, &calls)).collect(),
        ),
    ]
}

// The parts of `span` inside `runs`, disjoint and in order.
fn inside((a, b): (f64, f64), runs: &[(f64, f64)]) -> Spans {
    let cut = runs.iter().map(|(x, y)| (a.max(*x), b.min(*y)));
    cut.filter(|(x, y)| y > x).collect()
}

// The time a task lay between two of its builders: `make pace` reads it by this name.
pub const BETWEEN: &str = "idle: between two builders";

// The seconds of the gaps in `taken` that lie between two builders: one had ended, another had not begun, and none was between two wakes.
fn between(agents: &[Agent], taken: &[(f64, f64)]) -> f64 {
    let builders = agents
        .iter()
        .filter(|a| matches!(a.head, Head::Builder(_)))
        .map(at_work);
    let ends: Spans = builders
        .filter_map(|w| Some((w.first()?.0, w.last()?.1)))
        .collect();
    let gaps = taken.windows(2).map(|w| (w[0].1, w[1].0));
    let lies = |(from, to): &(f64, f64)| {
        let ended = ends.iter().filter(|e| e.1 <= *from).count();
        let to_come = ends.iter().filter(|e| e.0 >= *to).count();
        ended > 0 && to_come > 0 && ended + to_come == ends.len()
    };
    gaps.filter(lies).map(|(from, to)| to - from).sum()
}

// The clock of `agents` (the module's doc): `wall`, each category's minutes under `by`, and `unattributed`; and the compiles.
fn clock(agents: &[Agent], phases: &[Phase]) -> (Value, usize) {
    let (mut layers, mut builds) = (Vec::new(), 0);
    for agent in agents {
        if let Head::Builder(marker) = &agent.head {
            let (own, compiles) = builder(agent, &marker.tree, phases);
            layers.extend(own);
            builds += compiles;
        } else {
            layers.push(Layer {
                rank: Rank::OtherAgent,
                cat: agent_cat(agent),
                spans: at_work(agent),
            });
        }
    }
    layers.sort_by_key(|l| l.rank);
    let mut taken = Spans::new();
    let mut by = BTreeMap::<String, f64>::new();
    for layer in layers {
        let own = minus(&union(layer.spans), &taken);
        *by.entry(layer.cat).or_default() += length(&own);
        taken = union(taken.into_iter().chain(own).collect());
    }
    let whole = taken
        .first()
        .zip(taken.last())
        .map_or(0.0, |(a, b)| b.1 - a.0);
    let apart = between(agents, &taken);
    let idle = minutes(whole - length(&taken) - apart);
    by.insert(BETWEEN.to_owned(), apart);
    let by: Map<String, Value> = by
        .into_iter()
        .map(|(c, s)| (c, minutes(s)))
        .filter(|(_, m)| *m > 0.0)
        .map(|(c, m)| (c, m.into()))
        .collect();
    // the wall is the sum of what is printed, so the figures add up to the hundredth
    let booked: f64 = by.values().filter_map(Value::as_f64).sum();
    let wall = ((booked + idle) * 100.0).round() / 100.0;
    (
        json!({"wall": wall, "by": by, "unattributed": idle}),
        builds,
    )
}

#[cfg(test)]
mod tests;
