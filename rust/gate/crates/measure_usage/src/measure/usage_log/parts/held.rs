// WHAT HELD A TASK UP, AND WHAT RAN BESIDE IT: the `held` field of a task's line, a row a kind of work with two figures in minutes.
//
// THE FIRST is the clock booked once, as [`super::clock`] books it: each second goes to the first of a builder's own turn, the step its run
// was at, the run, another agent it waited for, and a wait with nothing at work behind it. So the rows add up to the task's minutes less
// the time it lay idle, which is in no row.
//
// THE SECOND is the seconds in which that kind of work went on while another kind held the task up: a plan review while its builder wrote
// code, a check that outlived the call it was started by. The two are never added.
//
// A ROW'S NAME says what was waited for: a review agent's time and the `make wait-reply` for it are one row. A check's time is told by its
// steps, the shortest that holds a second taking it, and what no step holds is `no step recorded` under the check's own name.
//
// A CALL OF SEVERAL MAKE TARGETS is cut where the steps of each begin and end. Targets that record no step and stand side by side cannot be
// told apart, and their row names them all.

use std::collections::BTreeMap;

use karo_base::make::{invoked, DEFAULT_GOAL};
use serde_json::{json, Map, Value};

use super::super::super::shared::cats::{is_wait, phase_cat, BOOKED_ELSEWHERE, FIRST_TIER};
use super::super::super::where_time::columns::{minus, union};
use super::super::phases::Phase;
use super::super::read::{Agent, Call, Head};
use super::{
    agent_cat, at_work, command_cat, inside, length, minutes, span, Rank, Spans, AGENT_TOOLS,
};

// The row of a builder's own turns, whatever tool they ended in.
const TURNS: &str = "the builder's own turns (the model at work)";
const FILES: &str = "reading and editing files, other tools";
const WAIT_REPLY: &str = "wait-reply";

// A share of the clock, as a row has it.
struct Piece {
    rank: Rank,
    row: String,
    spans: Spans,
    // Whether the seconds another row took ran beside it: not so of a wait, during which nothing of its own is at work.
    works: bool,
}

// The rows of `agents`: each its minutes that held the task up, and those that ran beside what did.
// PROCESS: GATE_TIME_ATTRIBUTED.blocking_told_apart
pub(super) fn of(agents: &[Agent], phases: &[Phase]) -> Value {
    let mut pieces = Vec::new();
    for agent in agents {
        if let Head::Builder(marker) = &agent.head {
            builder(agent, &marker.tree, phases, &mut pieces);
        } else {
            pieces.push(Piece {
                rank: Rank::OtherAgent,
                row: agent_row(&agent_cat(agent)),
                spans: at_work(agent),
                works: true,
            });
        }
    }
    // of two steps that hold a second the shorter says more of it
    pieces.sort_by(|a, b| {
        let by_length = || length(&a.spans).total_cmp(&length(&b.spans));
        let steps = a.rank == Rank::Step && b.rank == Rank::Step;
        a.rank.cmp(&b.rank).then_with(|| {
            if steps {
                by_length()
            } else {
                std::cmp::Ordering::Equal
            }
        })
    });
    let mut taken = Spans::new();
    let mut rows = BTreeMap::<String, (Spans, Spans)>::new();
    for piece in pieces {
        let spans = union(piece.spans);
        let own = minus(&spans, &taken);
        let row = rows.entry(piece.row).or_default();
        row.0.extend(own.iter().copied());
        if piece.works {
            row.1.extend(spans);
        }
        taken = union(taken.into_iter().chain(own).collect());
    }
    let mut out = Map::new();
    for (row, (held, whole)) in rows {
        let held = union(held);
        let beside = minutes(length(&minus(&union(whole), &held)));
        let held = minutes(length(&held));
        if held > 0.0 || beside > 0.0 {
            out.insert(row, json!([held, beside]));
        }
    }
    out.into()
}

// The row of an agent's category: what its builder waited for while it was at work.
fn agent_row(cat: &str) -> String {
    let what = cat.strip_suffix(": agents").unwrap_or(cat);
    if cat.starts_with("close-out") {
        cat.to_owned()
    } else {
        format!("waiting for the {what}")
    }
}

// The pieces of a builder: its turns, the steps of its runs and of the checks that outlived theirs, and its calls.
fn builder(agent: &Agent, tree: &std::path::Path, phases: &[Phase], out: &mut Vec<Piece>) {
    let turns = agent.turns.iter().map(|t| (t.from, t.to)).collect();
    out.push(Piece {
        rank: Rank::OwnTurn,
        row: TURNS.to_owned(),
        spans: turns,
        works: true,
    });
    let bash: Vec<Shell> = agent
        .calls
        .iter()
        .filter(|c| c.tool == "Bash")
        .map(Shell::of)
        .collect();
    let work = at_work(agent);
    let life = work.first().zip(work.last()).map(|(a, b)| (a.0, b.1));
    let of_mine = |p: &&Phase| {
        life.is_some_and(|(from, to)| p.span.1 > from && p.span.0 < to)
            && p.sid == agent.sid
            && (p.tree == tree || p.tree.as_os_str().is_empty())
    };
    let mine: Vec<&Phase> = phases.iter().filter(of_mine).collect();
    let mut stepped = Spans::new();
    for p in &mine {
        let on = bash.iter().filter(|c| c.waits_on(p));
        let held = inside(p.span, &union(on.map(|c| span(c.call)).collect()));
        stepped.extend(held.iter().copied());
        let beside = minus(&inside(p.span, &work), &held);
        // of the part that no call waited for, a second is the step's only where the builder did nothing else
        for (rank, spans) in [(Rank::Step, held), (Rank::OtherAgent, beside)] {
            out.push(Piece {
                rank,
                row: step_row(p),
                spans,
                works: true,
            });
        }
    }
    let stepped = union(stepped);
    for shell in &bash {
        for (rank, row, at) in told_apart(shell, &mine) {
            out.push(Piece {
                rank,
                row,
                spans: minus(&[at], &stepped),
                works: rank == Rank::Run,
            });
        }
    }
    for call in agent.calls.iter().filter(|c| c.tool != "Bash") {
        let waits = AGENT_TOOLS.contains(&call.tool.as_str());
        let (rank, row) = if waits {
            (Rank::Wait, "waiting for an agent to start or answer")
        } else {
            (Rank::Run, FILES)
        };
        out.push(Piece {
            rank,
            row: row.to_owned(),
            spans: vec![span(call)],
            works: !waits,
        });
    }
}

// A command of the shell.
struct Shell<'a> {
    call: &'a Call,
    // The make targets it runs, each once, in their order.
    targets: Vec<String>,
    // Its category, where it runs none.
    cat: String,
}

impl<'a> Shell<'a> {
    fn of(call: &'a Call) -> Self {
        let mut targets: Vec<String> = Vec::new();
        for t in invoked(&call.command) {
            if t != DEFAULT_GOAL && !targets.contains(&t) {
                targets.push(t);
            }
        }
        let cat = if targets.is_empty() {
            command_cat(call)
        } else {
            String::new()
        };
        Self { call, targets, cat }
    }

    // Whether it waited for the step `p`: it runs or follows the step's target, or does nothing but wait. Any other command only ran
    // while a check of an earlier call went on.
    fn waits_on(&self, p: &Phase) -> bool {
        let make = p.make.as_str();
        make.is_empty() || self.targets.iter().any(|t| t == make) || is_wait(&self.cat)
    }
}

// The row of a step.
fn step_row(p: &Phase) -> String {
    match p.cat {
        Some("compile") => "compiling".to_owned(),
        Some("tests") => "running tests".to_owned(),
        Some(cat) => phase_cat(cat).to_owned(),
        None => {
            let step = p.step.as_str();
            format!("checks: {}", step.strip_prefix("check:").unwrap_or(step))
        }
    }
}

// The pieces of `shell`: the rank, the row and the span of each. `steps` are its builder's.
fn told_apart(shell: &Shell, steps: &[&Phase]) -> Vec<(Rank, String, (f64, f64))> {
    let (start, end) = span(shell.call);
    if shell.targets.is_empty() {
        let rank = if is_wait(&shell.cat) {
            Rank::Wait
        } else {
            Rank::Run
        };
        return vec![(rank, shell.cat.clone(), (start, end))];
    }
    let mut out: Vec<(Rank, String, (f64, f64))> = Vec::new();
    let mut at = start;
    // the targets with no step of their own since the last cut
    let mut silent: Vec<(Rank, String)> = Vec::new();
    for target in &shell.targets {
        let own = target_row(target, shell.call);
        // a step that began before the call is of an earlier run, which this one only follows
        let ran = steps
            .iter()
            .filter(|p| p.make.as_str() == target && p.span.0 >= start && p.span.0 < end)
            .map(|p| p.span)
            .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
        let Some((from, to)) = ran else {
            if !silent.contains(&own) {
                silent.push(own);
            }
            continue;
        };
        if !silent.is_empty() {
            let from = from.max(at);
            out.push(joined(&mut silent, (at, from)));
            at = from;
        }
        let to = to.min(end).max(at);
        out.push((own.0, own.1, (at, to)));
        at = to;
    }
    if silent.is_empty() {
        // what follows the last step is its target's own end
        out.extend(
            out.last()
                .cloned()
                .map(|(rank, row, _)| (rank, row, (at, end))),
        );
    } else {
        out.push(joined(&mut silent, (at, end)));
    }
    out
}

// The piece `at` of the targets in `silent`, which it empties: the work of one of them, so no wait unless each is one.
fn joined(silent: &mut Vec<(Rank, String)>, at: (f64, f64)) -> (Rank, String, (f64, f64)) {
    let rank = silent.iter().map(|s| s.0).min().unwrap_or(Rank::Run);
    let names: Vec<String> = silent.drain(..).map(|s| s.1).collect();
    (rank, names.join(" + "), at)
}

// The rank and the row of the make target `target` in `call`.
fn target_row(target: &str, call: &Call) -> (Rank, String) {
    if target == WAIT_REPLY {
        let form = call
            .command
            .split_whitespace()
            .find_map(|w| w.strip_prefix("FORM="));
        let what = form.unwrap_or("reply").trim_matches(['"', '\'']);
        return (
            Rank::Wait,
            agent_row(&what.replace("plan-review", "plan review")),
        );
    }
    let alone = Call {
        command: format!("make {target}"),
        ..call.clone()
    };
    let cat = command_cat(&alone);
    let row = if cat == "tests" || FIRST_TIER.contains(&target) {
        format!("make {target}: no step recorded")
    } else if cat == BOOKED_ELSEWHERE {
        format!("make {target}")
    } else {
        cat
    };
    (Rank::Run, row)
}

#[cfg(test)]
mod tests;
