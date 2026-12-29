// THE GM'S COMPLAINTS, CARRIED TO THEIR END WITH NOBODY ASKING. Each stands in a record of the clone (the escalation guard's
// `complaint.rs`, whose header says what each state waits for), and what moves it is made here, so that none waits on the session's memory:
//
// - [`TICKED`]: `make complaint-tick`, once an hour while one stands open - the number taken again after its fixes, and what stands too long.
// - [`ASKED`]: the agent whose step it is, started: [`COUNT`] chooses the number and counts the sources, [`READ`], which built and chose none
//   of it, tries the number and tries to prove the thing not done. One agent at a time.
//
// An agent that ends with its step undone leaves the row as it was, and is started again after [`AGAIN_S`]. The tick says a row that no
// agent answers in two days, so a knob or a start that fails stays no secret.

use std::path::Path;

use serde_json::{json, Value};

use super::restart::{agent_command, bounded, is, text, At, REVIEW_S};
use crate::{log, moves};

// The agent that chooses a complaint's number, counts its sources and files what mends them.
pub const COUNT: &str = "complaint-count";
// The fresh reader, who tries the number and the end.
pub const READ: &str = "complaint-read";
// The move an agent started logs.
pub const ASKED: &str = "complaint-asked";
// The move a tick logs.
pub const TICKED: &str = "complaint-ticked";
// The seconds between two ticks. A number is a rate over hours, so an hour more says little.
// PROCESS: GUESS
const TICK_S: f64 = 3_600.0;
// How long after an agent was started for a step the same step may start another.
// PROCESS: GUESS
const AGAIN_S: f64 = 21_600.0;

// The agent a row in `state` waits for.
fn agent(state: &str) -> Option<&'static str> {
    match state {
        "open" | "tried" => Some(COUNT),
        "numbered" | "proving" => Some(READ),
        _ => None,
    }
}

// The complaints not closed, each with its id, its place from 1.
fn standing(common: &Path) -> Vec<(usize, Value)> {
    let rows = log::lines_of(&common.join("karo-complaints.jsonl"));
    let shut = |r: &Value| r["state"] == "closed" || r["state"] == "dropped";
    (1..).zip(rows).filter(|(_, r)| !shut(r)).collect()
}

// Whether the agent last started still lives: the runner does not count as idle while one does.
#[must_use]
pub fn in_flight(lines: &[Value], proc: &Path) -> bool {
    asked(lines).is_some_and(|a| super::lives(proc, a))
}

fn asked(lines: &[Value]) -> Option<&Value> {
    lines.iter().rfind(|l| is(l, ASKED))
}

// Whether more than `most` seconds have gone by since the line `l`.
fn past(at: At<'_>, l: &Value, most: f64) -> bool {
    karo_os::iso::parse(at.now).unwrap_or(0.0) - super::started_at(l) >= most
}

// The sweep at `at`: an agent past its bound ended, the hour's tick, and the next step's agent started. The move lines written.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
#[must_use]
pub fn sweep(at: At<'_>, proc: &Path) -> Vec<Value> {
    if standing(at.common).is_empty() {
        return Vec::new();
    }
    let lines = log::read(at.common);
    let mut made = Vec::new();
    let last = lines.iter().rfind(|l| is(l, TICKED));
    if last.is_none_or(|l| past(at, l, TICK_S)) {
        let refused = super::launch::release(at.common, at.env, "make complaint-tick").err();
        let mv = json!({"move": TICKED, "refused": refused});
        made.extend(
            log::append(at.common, at.now, moves::MOVE, &mv)
                .ok()
                .map(|()| mv),
        );
    }
    if let Some(a) = asked(&lines).filter(|a| super::lives(proc, a)) {
        let long = (
            REVIEW_S,
            "it worked on a complaint of the GM's past its bound",
        );
        made.extend(bounded(at, proc, &lines, a, long));
        return made;
    }
    // a step is one stay of a row in its state
    let tried = |id: usize, row: &Value| {
        let same =
            |l: &&Value| is(l, ASKED) && l["id"] == id && text(l, "since") == text(row, "since");
        let last = lines.iter().rfind(same);
        last.is_some_and(|l| !past(at, l, AGAIN_S))
    };
    let owed = standing(at.common).into_iter().find_map(|(id, row)| {
        let agent = agent(&text(&row, "state"))?;
        (!tried(id, &row)).then_some((id, row, agent))
    });
    let Some((id, row, agent)) = owed else {
        return made;
    };
    let program = crate::dispatch::program(at.env, crate::gate::exe().is_none())
        .filter(|_| karo_lane::tiers::run_dispatches(at.common) && super::room(at.common, at.env));
    if let Some(program) = program {
        made.extend(start(at, &program, (id, &row), agent));
    }
    made
}

// Starts `agent` on the row `id` by `program` in the coordinator's tree; the move written, one that says why where it did not start.
fn start(at: At<'_>, program: &str, (id, row): (usize, &Value), agent: &str) -> Option<Value> {
    let tree = karo_text::layout::Layout::from_common(at.common).coordinator();
    let state = text(row, "state");
    let prompt = format!("Complaint #{id} is {state}: take its step, as your instructions say.");
    let cmd = agent_command(at, &tree, (program, agent), &prompt);
    let mut mv =
        json!({"move": ASKED, "id": id, "since": row["since"], "state": state, "marker": agent});
    match crate::dispatch::start_said(at.common, &tree, agent, &cmd) {
        Ok(sent) => {
            mv["pid"] = json!(sent.pid);
            mv["agent_log"] = json!(sent.log.to_string_lossy());
        }
        Err(why) => mv["refused"] = json!(why),
    }
    log::append(at.common, at.now, moves::MOVE, &mv).ok()?;
    Some(mv)
}
