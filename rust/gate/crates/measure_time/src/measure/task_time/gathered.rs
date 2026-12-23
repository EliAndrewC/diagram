// The task time breakdown's reading and booking, where [`super::run`] and [`super::figures`] both start. [`gather`] reads the
// window's lines, the pool's logs, the transcripts and the runs once; [`booked`] books them to their tasks; [`waited`] and
// [`waited_in`] read a task's wait on a landing from the same gathering.

use std::collections::HashMap;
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
    // The builder places where no handout line names a count: `L7R_BUILDERS`, else the clone's recorded count, else the pool's
    // own.
    pub(super) cap: usize,
    // The soft cap's windows, `(from, to)`, any session's (`book::capped::windows`): cut out of the cross-blocking.
    pub(super) caps: Vec<(f64, f64)>,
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
    let mut sids: Vec<String> = got.stream.iter().map(|e| s(e, "sid")).collect();
    sids.sort();
    sids.dedup();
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
        cap: cross::cap_of(std::env::var("L7R_BUILDERS").ok().as_deref(), Some(root)),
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

// What [`super::run`] and [`super::figures`] book from one [`Gathered`]: the window's ledger, that of the read-back and the
// window together (`whole`), the agents in flight and the page sessions' phases.
pub(super) struct Booked {
    pub(super) l: Ledger,
    pub(super) whole: Ledger,
    pub(super) agents: Vec<columns::Agent>,
    pub(super) pages: Vec<Page>,
}

pub(super) fn booked(g: &Gathered) -> Result<Booked, Raised> {
    let (got, runs, subs, batches, window) = (&g.got, &g.runs, &g.subs, &g.batches, g.window);
    let agent_lines: Vec<Event> = got
        .stream
        .iter()
        .filter(|e| is(e, "ev", "SubagentStart") || is(e, "ev", "SubagentStop"))
        .cloned()
        .collect();
    let mut flight = columns::flight(runs, &agent_lines, &got.stream, got.window.1)?;
    let mut inside = flight.agents.clone();
    spent::clip(&mut flight.agents, got.window);
    spent::clip(&mut inside, window);
    let pages = pages(&got.aside)?;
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
        pages: &pages,
        window,
        batches,
        carried: &carry_of,
        lanes: &g.lanes,
    };
    let mut whole = book::book(&world(&flight.agents, got.window))?;
    let mut l = book::book(&world(&inside, window))?;
    // the correctness tier's checks, a category of their own on the landings' side, never blocking
    book::tier::check_tier(&mut whole, &got.aside, got.window);
    book::tier::check_tier(&mut l, &got.aside, window);
    // the lane's batch runs, by the lane log's spans, on the landings' side, never blocking
    book::lane::book(&mut whole, &got.aside, &g.lanes, batches, got.window);
    book::lane::book(&mut l, &got.aside, &g.lanes, batches, window);
    // a handout held past the memory line blocks its task from the refusal to its next handout
    let held = book::memheld::holds_in(&g.pools);
    let mut features: Vec<String> = got.stream.iter().map(|e| or_s(e, "feature")).collect();
    features.sort();
    features.dedup();
    book::memheld::book(&mut whole, &held, &features, got.window);
    book::memheld::book(&mut l, &held, &features, window);
    Ok(Booked {
        l,
        whole,
        agents: flight.agents,
        pages,
    })
}
