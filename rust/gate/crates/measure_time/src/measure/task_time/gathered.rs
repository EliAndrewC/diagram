// The task time breakdown's reading and booking, where [`super::run`] and [`super::figures`] both start. [`gather`] reads the
// window's lines, the pool's logs, the transcripts and the runs once; [`booked`] books them to their tasks; [`waited`] and
// [`waited_in`] read a task's wait on a landing from the same gathering.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use super::super::events::{is, or_s, s, ts, Event, Raised};
use super::super::where_time::columns::{self, spent};
use super::book::{self, Batch, Ledger, Page};
use super::{all_logs, bases, cross, headless, held, iso_of, load, pages, tiers, Loaded};

// What the report and [`waited`] both read: the window's lines, the pool's logs and holds, the transcripts' subagents, the
// runs, the handouts, the carries, the landings' batches and the lane's runs.
pub(super) struct Gathered {
    pub(super) got: Loaded,
    pub(super) pools: Vec<String>,
    pub(super) holds: Vec<held::Hold>,
    pub(super) window: (f64, f64),
    pub(super) subs: columns::Subagents,
    pub(super) runs: columns::Runs,
    pub(super) takes: Vec<tiers::Take>,
    pub(super) carried: Vec<tiers::Carry>,
    pub(super) batches: Vec<Batch>,
    pub(super) lanes: Vec<book::lane::LaneRun>,
    // The builder places where no handout line names a count: the clone's recorded count, else the pool's
    // own.
    pub(super) cap: usize,
    // The soft cap's windows, `(from, to)`, any session's (`book::capped::windows`): cut out of the cross-blocking.
    pub(super) caps: Vec<(f64, f64)>,
}

// Each text `of` reads of the lines, once, in order; no list of one a line is ever held.
fn each_once(lines: &[Event], of: impl Fn(&Event) -> String) -> Vec<String> {
    let once: BTreeSet<String> = lines.iter().map(of).collect();
    once.into_iter().collect()
}

// Whether no table of the times reads the line `p`: a `Phase` line of the Rust tools that is booked to no category and counted as no run (a
// format pass, a word on the build slots), of no check whose lines are booked by the union of all their spans (the correctness tier's and
// the lane's runs').
fn unread(p: &Event) -> bool {
    is(p, "ev", "Phase")
        && is(p, "src", "rust")
        && columns::category(p).is_none()
        && columns::ran::kind(p).is_none()
        && !is(p, "make", book::tier::CHECK_GOAL)
        && p.get(book::lane::TAG).is_none()
}

// The reading [`Gathered`] names, over the window from `since` to `until`, `back_h` hours read before it.
pub(super) fn gather(
    root: &Path,
    (since, until, back_h): (&str, &str, f64),
    projects: &Path,
) -> Result<Gathered, Raised> {
    let logs = all_logs(root);
    // read `back_h` hours before the window, so a landed task's tables carry its time before it (a knob: `BACK=`)
    let lo = ts(since)?;
    let mut got = load(&logs, &iso_of(lo - back_h * 3600.0), until)?;
    // a headless run-list builder's lines are retagged with its brief's task before anything is booked by them
    let sids = each_once(&got.stream, |e| s(e, "sid"));
    let features: Vec<String> = logs.iter().map(|(f, _)| f.clone()).collect();
    let briefed = headless::briefed(&sids, projects, &features);
    headless::retag(&mut got.stream, &briefed);
    headless::retag(&mut got.aside, &briefed);
    // the pool's logs are read once, for the holds, the handouts and the done rows; a pool tree's phases then get the task that
    // held the tree, before the runs are tied to them
    let pools = held::logs(&bases(root));
    let holds = held::holds_in(&pools);
    held::retask(&mut got.aside, &holds, "");
    // the lane's runs' lines are tagged before the runs are tied, so that no session's run takes them too
    let lanes = book::lane::of(&bases(root));
    book::lane::tag(&mut got.aside, &lanes);
    // a fifth of a week's lines (2026-12-25), let go before the most is held
    got.aside.retain(|p| !unread(p));
    got.aside.shrink_to_fit();
    let window = (lo, got.window.1);
    let makefile = std::fs::read_to_string(root.join("Makefile")).unwrap_or_default();
    let goal = columns::default_goal(&makefile);
    let subs = columns::read_subagents(&sids, projects, got.window);
    let w = columns::Window {
        end: got.window.1,
        enqueued: &subs.enqueued,
        stopped: &subs.stopped,
        queued: &subs.queued,
        goal: &goal,
    };
    let runs = columns::runs(&got.stream, &got.aside, &[], &w)?;
    let takes = tiers::takes_in(&pools);
    let carried = tiers::carries(&runs, &subs.commands, (&takes, &tiers::hand_ins_in(&pools)));
    let batches = tiers::batches((&got.stream, &got.aside), &runs, &subs.commands, &carried)?;
    let caps = book::capped::windows(&got.stream)?
        .into_iter()
        .map(|(_, a, b)| (a, b))
        .collect();
    Ok(Gathered {
        got,
        pools,
        holds,
        window,
        subs,
        runs,
        takes,
        carried,
        batches,
        lanes,
        cap: cross::cap_of(Some(root)),
        caps,
    })
}

// A task's wait on a landing over `window` (`cross.rs`), from the pool's log and the event log.
pub(super) fn waited_in(g: &Gathered, window: (f64, f64)) -> cross::Cross {
    let dones = cross::dones_in(&g.pools);
    let records = cross::Records {
        runs: &g.runs,
        stream: &g.got.stream,
        commands: &g.subs.commands,
        dones: &dones,
        takes: &g.takes,
        carried: &g.carried,
    };
    let refused = cross::refusals(&records, window.1);
    let logged = cross::places_in(&g.pools);
    cross::measure_at(
        &g.holds,
        &g.batches,
        (&refused, &g.caps),
        window,
        (g.cap, &logged),
    )
}

// The cross-blocking figure of each of `pieces`, for `make tier-counts`: what `make task-time SINCE=<from> UNTIL=<to>` prints
// for that piece, with the logs and transcripts read once, from `back_h` hours before the first piece's start to the last one's
// end.
//
// # Errors
//
// A log, line or transcript the reader cannot read.
pub fn waited(
    root: &Path,
    pieces: &[(f64, f64)],
    back_h: f64,
    projects: &Path,
) -> Result<Vec<cross::Cross>, Raised> {
    let (Some(lo), Some(hi)) = (
        pieces.iter().map(|p| p.0).reduce(f64::min),
        pieces.iter().map(|p| p.1).reduce(f64::max),
    ) else {
        return Ok(Vec::new());
    };
    let g = gather(root, (&iso_of(lo), &iso_of(hi), back_h), projects)?;
    Ok(pieces.iter().map(|p| waited_in(&g, *p)).collect())
}

// The agents in flight over the read-back and the window together, those cut to the window, and the page sessions' phases.
pub(super) struct Flown {
    pub(super) agents: Vec<columns::Agent>,
    inside: Vec<columns::Agent>,
    pub(super) pages: Vec<Page>,
}

pub(super) fn flown(g: &Gathered) -> Result<Flown, Raised> {
    let (got, window) = (&g.got, g.window);
    let agent_lines: Vec<Event> = got
        .stream
        .iter()
        .filter(|e| is(e, "ev", "SubagentStart") || is(e, "ev", "SubagentStop"))
        .cloned()
        .collect();
    let mut agents = columns::flight(&g.runs, &agent_lines, &got.stream, got.window.1)?.agents;
    let mut inside = agents.clone();
    spent::clip(&mut agents, got.window);
    spent::clip(&mut inside, window);
    Ok(Flown {
        agents,
        inside,
        pages: pages(&got.aside)?,
    })
}

// What [`super::run`] and [`super::figures`] book from one [`Gathered`]: the window's ledger, and that of the read-back and the window
// together. The commands are all the booking reads of the transcripts, so the rest of them, the calls and their tokens, is let go here: a
// week's are tens of megabytes. Whoever counts them does so before.
pub(super) fn booked(g: &mut Gathered, flown: &Flown) -> Result<(Ledger, Ledger), Raised> {
    g.subs = columns::Subagents {
        commands: std::mem::take(&mut g.subs.commands),
        ..columns::Subagents::default()
    };
    // what the reading and that freed is given back before the booking adds its own
    l7r_base::arena::trim();
    let (got, runs, subs, batches, window) = (&g.got, &g.runs, &g.subs, &g.batches, g.window);
    let carry_of: HashMap<String, String> = g
        .carried
        .iter()
        .map(|(id, _, detail)| (id.clone(), detail.clone()))
        .collect();
    let world = |agents, window| book::World {
        stream: &got.stream,
        runs,
        commands: &subs.commands,
        agents,
        pages: &flown.pages,
        window,
        batches,
        carried: &carry_of,
        lanes: &g.lanes,
    };
    let mut whole = book::book(&world(&flown.agents, got.window))?;
    l7r_base::arena::trim();
    let mut l = book::book(&world(&flown.inside, window))?;
    // the correctness tier's checks, a category of their own on the landings' side, never blocking
    book::tier::check_tier(&mut whole, &got.aside, got.window);
    book::tier::check_tier(&mut l, &got.aside, window);
    // the lane's batch runs, by the lane log's spans, on the landings' side, never blocking
    book::lane::book(&mut whole, &got.aside, &g.lanes, batches, got.window);
    book::lane::book(&mut l, &got.aside, &g.lanes, batches, window);
    // a handout held past the memory line blocks its task from the refusal to its next handout
    let held = book::memheld::holds_in(&g.pools);
    let features = each_once(&got.stream, |e| or_s(e, "feature"));
    book::memheld::book(&mut whole, &held, &features, got.window);
    book::memheld::book(&mut l, &held, &features, window);
    Ok((l, whole))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    // Red if a line that a table reads were let go: a category's, a counted run's, another tool's, or one of a check read by its spans.
    #[test]
    fn only_a_line_no_table_reads_is_let_go() {
        let gone = |more: Value| {
            let mut v = json!({"ev": "Phase", "src": "rust", "step": "format"});
            v.as_object_mut()
                .unwrap()
                .extend(more.as_object().unwrap().clone());
            unread(&v.as_object().unwrap().clone().into())
        };
        assert!(gone(json!({})) && gone(json!({"step": "slot-tell"})));
        for kept in [
            json!({"ev": "BgEnd"}),
            json!({"src": "land"}),
            json!({"step": "slot-wait"}),
            json!({"step": "lint"}),
            json!({"make": book::tier::CHECK_GOAL}),
            json!({book::lane::TAG: "lane-1"}),
        ] {
            assert!(!gone(kept.clone()), "{kept}");
        }
    }
}
