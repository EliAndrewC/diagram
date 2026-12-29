// The task time breakdown's reading and booking, where [`super::run`] and [`super::figures`] both start. [`gather`] reads the
// window's lines, the pool's logs, the transcripts and the runs once; [`booked`] books them to their tasks; [`waited`] and
// [`waited_in`] read a task's wait on a landing from the same gathering.

use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use super::super::events::{is, or_s, ts, Event, Lines, Raised};
use super::super::where_time::columns::{self, spent};
use super::book::{self, Batch, Ledger, Page};
use super::prepared::{self, Prepared};
use super::{all_logs, bases, cross, headless, held, iso_of, pages, tiers, warm};

// What the report and [`waited`] both read: the window's lines, the pool's logs and holds, the transcripts' subagents, the
// runs, the handouts, the carries, the landings' batches and the lane's runs.
pub(super) struct Gathered {
    pub(super) got: Prepared,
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

// The reading [`Gathered`] names, over the window from `since` to `until`, `back_h` hours read before it; the model calls one by one only
// where `calls` asks for them.
pub(super) fn gather(
    root: &Path,
    (since, until, back_h): (&str, &str, f64),
    projects: &Path,
    calls: bool,
) -> Result<Gathered, Raised> {
    let logs = all_logs(root);
    // read `back_h` hours before the window, so a landed task's tables carry its time before it (a knob: `BACK=`)
    let lo = ts(since)?;
    let written = prepared::read(&logs, &iso_of(lo - back_h * 3600.0), until)?;
    // a headless run-list builder's lines are retagged with its brief's task before anything is booked by them
    let features: Vec<String> = logs.iter().map(|(f, _)| f.clone()).collect();
    let briefed = headless::briefed(&written.sids, projects, &features);
    // the pool's logs are read once, for the holds, the handouts and the done rows; a pool tree's phases then get the task that
    // held the tree, before the runs are tied to them
    let pools = held::logs(&bases(root));
    let holds = held::holds_in(&pools);
    // the lane's runs' lines are tagged before the runs are tied, so that no session's run takes them too
    let lanes = book::lane::of(&bases(root));
    let sids = written.sids.clone();
    let (got, every) = written.prepared(&|lines| headless::retag(lines, &briefed), &|lines| {
        headless::retag(lines, &briefed);
        held::retask(lines, &holds, "");
        book::lane::tag(lines, &lanes);
    })?;
    let window = (lo, got.window.1);
    let makefile = karo_text::makefile::text(root).unwrap_or_default();
    let goal = columns::default_goal(&makefile);
    // an agent's calls are asked one by one only where a warm brief splits them
    let each = columns::Each {
        sessions: calls,
        agents: calls && warm::any(&pools),
    };
    let subs = columns::read_subagents(&sids, projects, got.window, each);
    let w = columns::Window {
        end: got.window.1,
        enqueued: &subs.enqueued,
        stopped: &subs.stopped,
        queued: &subs.queued,
        goal: &goal,
    };
    let runs = columns::runs(&got.stream, &every, &[], &w)?;
    every.whole()?;
    drop(every);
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
        stream: (&g.got.stream).into(),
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

// [`waited_in`] over the report's own window, the last thing that reads the runs one by one and the calls' commands: both are let go,
// 45 MB of a week's, before the text is made. The rest of [`columns::Runs`], its counts and its waits' spans, the text reads.
pub(super) fn waited_last(g: &mut Gathered) -> cross::Cross {
    let waited = waited_in(g, g.window);
    g.runs.runs = Vec::new();
    g.subs.commands = HashMap::new();
    karo_os::arena::trim();
    waited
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
    let g = gather(root, (&iso_of(lo), &iso_of(hi), back_h), projects, false)?;
    let out = pieces.iter().map(|p| waited_in(&g, *p)).collect();
    g.got.stream.whole()?;
    Ok(out)
}

// The agents in flight over the read-back and the window together, and the page sessions' phases.
pub(super) struct Flown {
    pub(super) agents: Vec<columns::Agent>,
    pub(super) pages: Vec<Page>,
}

pub(super) fn flown(g: &Gathered) -> Result<Flown, Raised> {
    let got = &g.got;
    let agent_lines: Vec<Event> = Lines::from(&got.stream)
        .each()
        .filter(|e| is(e, "ev", "SubagentStart") || is(e, "ev", "SubagentStop"))
        .map(Cow::into_owned)
        .collect();
    let mut agents = columns::flight(&g.runs, &agent_lines, &got.stream, got.window.1)?.agents;
    spent::clip(&mut agents, got.window);
    Ok(Flown {
        agents,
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
    karo_os::arena::trim();
    let (got, runs, subs, batches, window) = (&g.got, &g.runs, &g.subs, &g.batches, g.window);
    let carry_of: HashMap<String, String> = g
        .carried
        .iter()
        .map(|(id, _, detail)| (id.clone(), detail.clone()))
        .collect();
    let world = book::World {
        stream: (&got.stream).into(),
        runs,
        commands: &subs.commands,
        agents: &flown.agents,
        pages: &flown.pages,
        window: got.window,
        batches,
        carried: &carry_of,
        lanes: &g.lanes,
    };
    // one walk books both, a day at a time
    let (mut l, mut whole) = book::book_from(&world, window.0)?;
    // the correctness tier's checks, a category of their own on the landings' side, never blocking
    book::tier::check_tier(&mut whole, &got.aside, got.window);
    book::tier::check_tier(&mut l, &got.aside, window);
    // the lane's batch runs, by the lane log's spans, on the landings' side, never blocking
    book::lane::book(&mut whole, &got.aside, &g.lanes, batches, got.window);
    book::lane::book(&mut l, &got.aside, &g.lanes, batches, window);
    // a handout held past the memory line blocks its task from the refusal to its next handout
    let held = book::memheld::holds_in(&g.pools);
    let mut once: BTreeSet<String> = BTreeSet::new();
    // put in one by one: a set collected holds every line's in a list first, 28 MB of a week's
    for e in Lines::from(&got.stream).each() {
        once.insert(or_s(&e, "feature"));
    }
    let features: Vec<String> = once.into_iter().collect();
    book::memheld::book(&mut whole, &held, &features, got.window);
    book::memheld::book(&mut l, &held, &features, window);
    Ok((l, whole))
}
