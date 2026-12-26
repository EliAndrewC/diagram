// The booking behind `make task-time`: every actor's time by (feature, task), category, and make target or program, as MINUTES of machine
// time and as BLOCKING minutes of a main session's clock.
//
// What each kind of time is booked to:
// - A MODEL TURN is the gap from an actor's line to its next call, and is named by the tool that call is: Read, Grep and Glob are reading
//   code, Edit and Write are writing code, and a gap that ends at a `Stop` is writing the reply. A tool's own run joins its turn's
//   category. The main session's turns and the builders' are kept apart.
// - A REVIEW AGENT's whole span is booked to its kind ([`review_cat`]), never to reading and writing code.
// - A BASH RUN is booked by its make target, through the guard's table of targets, with its phases split out. A target that the table
//   does not book has a category of its own ([`run_cat`]), and a run with no make target is booked by its program ([`super::program`]).
// - A BUILDER THAT IS STOPPED, from a `SubagentStop` to its next line, has no minutes. A wait on it is booked to its own work in flight,
//   else to [`STOPPED`].
//
// Blocking walks each main session's own time. Its turns and calls are booked as its own. A wait is booked, instant by instant, to the
// work in flight that ends last, since work that ends sooner did not lengthen the wait. Where that is a builder, the walk goes down into
// the builder's own time in the same way. A wait with nothing in flight is booked as that.
//
// Which task a piece of time blocks is the task whose next step waited on it. A clue given with the work names it: a `Blocks: <feature>
// T<n>`, `Blocks: T<n>` or `Blocks: none` line in a dispatch or a page's brief, or `L7R_BLOCKS=<feature>:T<n>` on a command. Without a
// clue there are defaults, each a GUESS, since the figure need not be exact:
// - A main session's own turns and waits block the task its lines carry.
// - A builder's time blocks the builder's own task, else its waiter's.
// - A run or a review agent blocks its waiter's task, a background run only once its waiter waits on it.
// - A page session or a research pass blocks nothing.
//
// EACH task with blocking work in flight gets its own piece of each second, also beside an actor's own turn or run, so the tasks'
// blocking adds up to a session's clock or past it. Work that blocks no task is booked to a wait only where nothing in flight blocks one,
// and then apart ([`Ledger::free`]).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::super::events::{get, is, or_s, Event, Lines, Raised, Word, IDLE_CAP_S};

use super::super::where_time::columns::{Agent, Ran, Runs, SLOT_WAIT};
use super::program;

// The time booked to one (key, category, target).
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Cell {
    // Machine seconds.
    pub min: f64,
    // Blocking seconds.
    pub block: f64,
    // The part of the blocking that was a foreground run in its actor, which could have run in the background.
    pub fg: f64,
}

// What the booking found.
#[derive(Debug, Default)]
pub struct Ledger {
    // By (key, category, target), the target empty where there is none.
    pub cells: HashMap<(Key, String, String), Cell>,
    // The number of runs by (key, target).
    pub runs: HashMap<(Key, String), usize>,
    // The category that a target's runs are booked to, their phases left out.
    pub books_to: HashMap<String, String>,
    // Seconds a wait was held by work that blocked no task, by that work's category.
    pub free: HashMap<String, f64>,
    // The seconds of the window in which 0, 1, 2 and 3 or more actors worked at once. The minutes overlap, and this says how much.
    pub at_once: [f64; 4],
    // Each task's builders: their seconds in the window and how many they were. The seconds are those of the spans between a builder's
    // start and stop lines, without the time it was stopped, and never what the builder's own report says, which has been far off. A
    // builder that runs as a session of its own has no such lines; its seconds are its session's, without waits on the GM and idle hours.
    pub builders: HashMap<Key, (f64, usize)>,
    // The builds, tests and other counted steps that each key's runs held.
    pub ran: HashMap<Key, Vec<Ran>>,
    // Seconds of the builders' OWN PATH by (key, category, target): each second of a builder's clock is booked once, to what its next
    // step waited on. Its background work is not on the path, and a builder that runs as a session of its own has none here.
    pub own: HashMap<(Key, String, String), f64>,
    // The same for the stretches in which a builder was stopped, which are not on its path.
    pub stopped: HashMap<(Key, String, String), f64>,
    // By run id, each wait loop that blocked a task, or was still in flight in a wait after its builder had reported ([`loops`]).
    pub loops: HashMap<String, Loop>,
}

impl Ledger {
    fn add(&mut self, key: &Key, cat: &str, target: &str, c: Cell) {
        let e = self
            .cells
            .entry((key.clone(), cat.to_owned(), target.to_owned()))
            .or_default();
        e.min += c.min;
        e.block += c.block;
        e.fg += c.fg;
    }

    // Adds the time of `o`, another stretch of the same window. What is counted is no part of it (`days`).
    fn add_time(&mut self, o: &Self) {
        for ((key, cat, target), c) in &o.cells {
            self.add(key, cat, target, *c);
        }
        for (cat, secs) in &o.free {
            *self.free.entry(cat.clone()).or_default() += secs;
        }
        for (n, secs) in self.at_once.iter_mut().zip(o.at_once) {
            *n += secs;
        }
        for (own, more) in [(&mut self.own, &o.own), (&mut self.stopped, &o.stopped)] {
            for (k, secs) in more {
                *own.entry(k.clone()).or_default() += secs;
            }
        }
        for (id, more) in &o.loops {
            match self.loops.get_mut(id) {
                Some(row) => row.add(more),
                None => drop(self.loops.insert(id.clone(), more.clone())),
            }
        }
    }
}

// A phase of a page session. A detached runner starts it, so no Bash run holds it.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    // Its start.
    pub t0: f64,
    // Its end.
    pub t1: f64,
    // Its feature and task.
    pub key: Key,
    // The session that the runner started. That session's own lines are the page session's, never a main session's.
    pub sid: String,
    // The `Blocks:` clue of its brief, empty where it gave none.
    pub blocks: String,
}

// What the booking reads.
pub struct World<'a> {
    // The lines of every log, each tagged with its log's `feature`, in time order.
    pub stream: Lines<'a>,
    // Every Bash run ([`super::super::where_time::columns::runs`]).
    pub runs: &'a Runs,
    // The command of each call, by the call's id.
    pub commands: &'a HashMap<Word, Word>,
    // Every agent with its spans.
    pub agents: &'a [Agent],
    // The page sessions' phases.
    pub pages: &'a [Page],
    // The window, in seconds since the epoch.
    pub window: (f64, f64),
    // The batches that `make land` landed or tried to ([`tier`]).
    pub batches: &'a [Batch],
    // The task that each `make carry` run carried, by the call's id, written as in a clue (`451 T309`).
    pub carried: &'a HashMap<String, String>,
    // The lane's batch runs, whose gates count as in flight like a landing's own ([`gates`]).
    pub lanes: &'a [lane::LaneRun],
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Cand {
    Run(usize),
    Agent(usize),
    Pages,
}

#[derive(Debug, Clone, PartialEq)]
enum What {
    Own(Word),
    Run(usize),
    // What it waited on, one list for every wait of an actor on all it owns: a session of a week waits a thousand times on thousands
    Wait(Rc<[Cand]>, Word),
}

// How a piece of a run is booked: as minutes of the run's own task, or as blocking a task, or none.
#[derive(Debug, Clone, Copy)]
enum As<'k> {
    Minutes,
    Blocking(Option<&'k Key>),
}

// Its names are shared ([`Names`]): a week holds a million segments, and a copy of its key, actor and category for each was most of them.
#[derive(Debug, Clone, PartialEq)]
struct Seg {
    t0: f64,
    t1: f64,
    key: Rc<Key>,
    // The actor whose time it is. Its background work is in flight beside it.
    who: Word,
    what: What,
}

// Whether nothing on the event's line named its feature, so that the writer fell back to the session's active one. Its task is then taken
// to be only the session's mark's too.
fn fallback(e: &Event) -> bool {
    get(e, "fallback").as_bool() == Some(true)
}

fn key_of(e: &Event) -> Key {
    let task = or_s(e, "task");
    (
        or_s(e, "feature"),
        if task.is_empty() {
            "-".to_owned()
        } else {
            task
        },
    )
}

// The keys that segments name, each held once.
#[derive(Default)]
struct Names {
    keys: RefCell<HashSet<Rc<Key>>>,
}

impl Names {
    fn key(&self, key: Key) -> Rc<Key> {
        let mut held = self.keys.borrow_mut();
        if let Some(k) = held.get(&key) {
            return k.clone();
        }
        let k = Rc::new(key);
        held.insert(k.clone());
        k
    }
}

// What the booking looks up while it walks the time.
struct Ix<'a> {
    w: &'a World<'a>,
    run_of: HashMap<Word, usize>,
    run_key: Vec<Rc<Key>>,
    run_cats: Vec<(Word, Word)>,
    agent_of: HashMap<&'a str, usize>,
    agent_key: Vec<Key>,
    // Each agent's own key, as its lines name it. A task's builder seconds and own path are counted under it, even where the agent's
    // later time is booked to a batch.
    agent_own: Vec<Key>,
    // Each run's and each agent's `Blocks:` clue, empty where none was given.
    run_clue: Vec<Word>,
    agent_clue: Vec<String>,
    // Every feature that a line names, so that a clue's `451` can be read as the feature of that number.
    features: Vec<String>,
    // For each actor, its background runs and the agents it dispatched.
    owned: HashMap<String, Rc<[Cand]>>,
    segs: HashMap<String, Vec<Seg>>,
    names: Names,
    // The batch that each run landed, where the run is a landing.
    tier_run: Vec<Option<usize>>,
    // What each run blocks when it is waited on without a clue.
    run_blocks: Vec<Blocks>,
    // The landings that name a task, by (feature number, task).
    listings: tier::Listings<'a>,
    // Each gate in flight, by its start ([`gates`]), and when each task was first carried into the clone, by (feature number, task).
    gates: Vec<gates::Gate<'a>>,
    carried_at: HashMap<(String, String), f64>,
    // The builders that run as sessions of their own ([`super::headless`]), by their actor's name, with the task their brief named.
    headless: HashMap<String, Key>,
}

fn headless_of(stream: Lines) -> HashMap<String, Key> {
    stream
        .each()
        .filter(|e| {
            get(e, super::headless::MARK).as_bool() == Some(true) && or_s(e, "by").is_empty()
        })
        .map(|e| (actor(&e), key_of(&e)))
        .collect()
}

// An actor's name: `s:<session id>` for a main session, the agent's id for an agent.
pub(super) fn actor(e: &Event) -> String {
    let by = or_s(e, "by");
    if by.is_empty() {
        format!("s:{}", or_s(e, "sid"))
    } else {
        by
    }
}

impl<'a> Ix<'a> {
    fn new(w: &'a World<'a>) -> Self {
        let names = Names::default();
        let run_of: HashMap<Word, usize> = w
            .runs
            .runs
            .iter()
            .enumerate()
            .map(|(i, r)| (r.id, i))
            .collect();
        let mut pre_key: Vec<(Rc<Key>, bool)> =
            vec![(names.key(Key::default()), false); w.runs.runs.len()];
        let mut clue: HashMap<String, String> = HashMap::new();
        let mut features: Vec<String> = Vec::new();
        let mut agent_feature: HashMap<String, String> = HashMap::new();
        let mut owned: HashMap<String, Vec<Cand>> = HashMap::new();
        let agent_of: HashMap<&str, usize> = w
            .agents
            .iter()
            .enumerate()
            .map(|(i, a)| (a.aid.as_str(), i))
            .collect();
        for e in w.stream.each() {
            let e = &*e;
            // every run is a `Bash` call's, and no other call's key is asked
            if is(e, "ev", "PreToolUse") && is(e, "tool", "Bash") {
                if let Some(&i) = run_of.get(&e.word("id")) {
                    pre_key[i] = (names.key(key_of(e)), fallback(e));
                }
            }
            let (f, blocks) = (or_s(e, "feature"), or_s(e, "blocks"));
            if !features.contains(&f) {
                features.push(f);
            }
            let aid = or_s(e, "aid");
            // A clue is filed under its call's id, and under the agent's too for a dispatch, since the line that ends it names the agent.
            for id in [or_s(e, "id"), aid.clone()] {
                if !blocks.is_empty() && !id.is_empty() {
                    clue.insert(id, blocks.clone());
                }
            }
            if !aid.is_empty() {
                agent_feature
                    .entry(aid.clone())
                    .or_insert_with(|| or_s(e, "feature"));
                if is(e, "ev", "PostToolUse") && is(e, "tool", "Agent") {
                    if let Some(&i) = agent_of.get(aid.as_str()) {
                        owned.entry(actor(e)).or_default().push(Cand::Agent(i));
                    }
                }
            }
        }
        for p in w.pages {
            if !features.contains(&p.key.0) {
                features.push(p.key.0.clone());
            }
        }
        for (i, r) in w.runs.runs.iter().enumerate().filter(|(_, r)| r.bg) {
            let who = if r.by.is_empty() {
                format!("s:{}", r.sid)
            } else {
                r.by.to_string()
            };
            owned.entry(who).or_default().push(Cand::Run(i));
        }
        let agent_own: Vec<Key> = w
            .agents
            .iter()
            .map(|a| {
                let task = if a.task.is_empty() { "-" } else { &a.task };
                (
                    agent_feature.get(&a.aid).cloned().unwrap_or_default(),
                    task.to_owned(),
                )
            })
            .collect();
        let mut ix = Ix {
            w,
            gates: gates::in_flight(w),
            carried_at: gates::carried_at(w, &run_of),
            run_clue: w
                .runs
                .runs
                .iter()
                .map(|r| clue.get(r.id.as_str()).map_or("", String::as_str).into())
                .collect(),
            agent_clue: w
                .agents
                .iter()
                .map(|a| clue.get(&a.aid).cloned().unwrap_or_default())
                .collect(),
            features,
            run_of,
            run_cats: w
                .runs
                .runs
                .iter()
                .map(|r| {
                    let (cat, target) = run_cat(r, w.commands);
                    (cat.into(), target.into())
                })
                .collect(),
            run_key: Vec::new(),
            agent_of,
            agent_key: Vec::new(),
            agent_own,
            owned: owned.into_iter().map(|(who, c)| (who, c.into())).collect(),
            segs: HashMap::new(),
            names,
            tier_run: Vec::new(),
            run_blocks: Vec::new(),
            listings: tier::listings(w.batches),
            headless: headless_of(w.stream),
        };
        ix.book_keys(&pre_key);
        ix
    }

    // Whether the actor `who` is a review agent.
    fn reviews(&self, who: &str) -> bool {
        let agent = self.agent_of.get(who);
        agent.is_some_and(|&a| review_cat(&self.w.agents[a].kind).is_some())
    }

    fn span(&self, c: Cand) -> (f64, f64) {
        match c {
            Cand::Run(i) => (self.w.runs.runs[i].t0, self.w.runs.runs[i].t1),
            Cand::Agent(i) => {
                let s = &self.w.agents[i].spans;
                (
                    s.first().map_or(0.0, |x| x.0),
                    s.last().map_or(0.0, |x| x.1),
                )
            }
            Cand::Pages => self
                .w
                .pages
                .iter()
                .fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.t0), b.max(p.t1))),
        }
    }

    // Whether `[x, y]` lies inside a span of `c`. An agent that was resumed has one span for each start.
    #[expect(
        clippy::many_single_char_names,
        reason = "an interval's ends `x`/`y` beside its run, agent or segment, as the module's doc names them"
    )]
    fn inside(&self, c: Cand, x: f64, y: f64) -> bool {
        match c {
            Cand::Run(i) => {
                let r = &self.w.runs.runs[i];
                r.t0 <= x && y <= r.t1
            }
            Cand::Agent(i) => self.w.agents[i].spans.iter().any(|s| s.0 <= x && y <= s.1),
            Cand::Pages => self.w.pages.iter().any(|p| p.t0 <= x && y <= p.t1),
        }
    }

    // Whether `c` is in flight over all of `[x, y]`. A BUILDER is in flight from its first start to its last stop, since between two
    // spans it has stopped but not ended, and its waiter still waits on it. A review agent between two rounds waits on whoever resumes
    // it, and is not in flight.
    fn active(&self, c: Cand, x: f64, y: f64) -> bool {
        let (first, last) = self.span(c);
        let builder = matches!(c, Cand::Agent(i) if review_cat(&self.w.agents[i].kind).is_none());
        self.inside(c, x, y) || (builder && first <= x && y <= last)
    }

    // Whether `c` is a builder that is stopped over `[x, y]` with nothing of its own in flight. A wait is booked to such a builder only
    // where nothing else in flight blocks the task.
    fn stopped(&self, c: Cand, x: f64, y: f64) -> bool {
        let own = |aid: &String| {
            self.owned
                .get(aid)
                .is_some_and(|o| o.iter().any(|o| self.inside(*o, x, y)))
        };
        matches!(c, Cand::Agent(i) if !self.inside(c, x, y) && !own(&self.w.agents[i].aid))
    }

    // The start and the end of each span of `c`.
    fn ends(&self, c: Cand) -> Vec<f64> {
        match c {
            Cand::Agent(i) => self.w.agents[i]
                .spans
                .iter()
                .flat_map(|s| [s.0, s.1])
                .collect(),
            // A builder's wait loop stops blocking at its builder's last stop, before it ends itself.
            Cand::Run(i) => {
                let mut out = <[f64; 2]>::from(self.span(c)).to_vec();
                out.extend(self.loop_reported(i));
                out
            }
            Cand::Pages => <[f64; 2]>::from(self.span(c)).to_vec(),
        }
    }

    // The times at which a wait on `c` can change what it is booked to: the ends of each of its spans, and of what it started, since a
    // wait on a stopped builder is booked to the builder's own work.
    fn edges(&self, c: Cand) -> Vec<f64> {
        let mut out = self.ends(c);
        if let Cand::Agent(i) = c {
            let own = self.owned_by(&self.w.agents[i].aid);
            out.extend(own.iter().flat_map(|o| self.ends(*o)));
        }
        out
    }

    // An actor's background runs and the agents it dispatched.
    fn owned_by(&self, who: &str) -> Rc<[Cand]> {
        self.owned.get(who).cloned().unwrap_or_default()
    }

    // What a `Stop` names as in flight. A line with no such list stands for everything the actor owns.
    fn named(&self, who: &str, stop: &Event) -> Rc<[Cand]> {
        let serde_json::Value::Array(list) = get(stop, "inflight") else {
            return self.owned_by(who);
        };
        let mut out = Vec::new();
        for x in list {
            let id = x
                .get("id")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("");
            if let Some(&i) = self.agent_of.get(id) {
                out.push(Cand::Agent(i));
            } else if let Some(i) = self.w.runs.runs.iter().position(|r| r.bg && r.bg_id == id) {
                out.push(Cand::Run(i));
            } else if x.get("type").and_then(serde_json::Value::as_str) == Some("monitor") {
                out.push(Cand::Pages);
            }
        }
        out.into()
    }

    // What a main session's time from its `Stop` to its next line is: the GM's where he is the one who speaks next, else a wait.
    fn after_stop(&self, who: &str, stop: &Event, next: &Event, gap: f64) -> What {
        if is(next, "ev", "UserPromptSubmit") && get(next, "gm").as_bool() != Some(false) {
            let cat = if gap > IDLE_CAP_S {
                "the GM away"
            } else {
                "the GM"
            };
            return What::Own(cat.into());
        }
        let monitor = get(stop, "inflight").as_array().is_some_and(|l| {
            l.iter()
                .any(|x| x.get("type").and_then(serde_json::Value::as_str) == Some("monitor"))
        });
        let fallback = if monitor {
            MONITOR.to_owned()
        } else {
            match or_s(next, "ev").as_str() {
                "UserPromptSubmit" => NOTHING_WOKEN.to_owned(),
                "SessionStart" => NOTHING_RESTART.to_owned(),
                ev => format!("{NOTHING} - unexplained, then a {ev} line"),
            }
        };
        What::Wait(self.named(who, stop), fallback.into())
    }

    // Books the piece `[x, y]` of a run: each phase to its own category and the rest to the run's.
    #[expect(
        clippy::many_single_char_names,
        reason = "an interval's ends `x`/`y` beside its run, agent or segment, as the module's doc names them"
    )]
    fn book_run(&self, l: &mut Ledger, i: usize, (x, y): (f64, f64), how: As, fg: bool) {
        let r = &self.w.runs.runs[i];
        let (cat, target) = &self.run_cats[i];
        let mut split = 0.0;
        let mut put = |col: &str, s: f64| match how {
            As::Blocking(b) => block(l, b, (col, target), s, fg),
            As::Minutes => l.add(
                &self.run_key[i],
                col,
                target,
                Cell {
                    min: s,
                    ..Cell::default()
                },
            ),
        };
        // A wait for a build slot while a gate was in flight is booked to the gate's batch. No log says who held the slot, so that the
        // gate did is a GUESS.
        let gated = self.slot_gated(i, (x, y));
        let moved: f64 = gated.iter().map(|g| g.1).sum();
        for (col, s) in r.split.booked(x, y) {
            let own = if col == SLOT_WAIT { s - moved } else { s };
            if own > 0.0 {
                put(phase_cat(col), own);
            }
            split += s;
        }
        put(cat, y - x - split);
        for (k, s) in &gated {
            match how {
                // It blocks the batch where the run blocked a task, and nothing where it did not.
                As::Blocking(b) => block(l, b.map(|_| k), (SLOT_WAIT, target), *s, fg),
                As::Minutes => l.add(
                    k,
                    SLOT_WAIT,
                    target,
                    Cell {
                        min: *s,
                        ..Cell::default()
                    },
                ),
            }
        }
    }

    // Books `[x, y]`, a wait on `cands` by a waiter that itself blocks `blocked`, as this file's opening comment says. `fallback` names
    // the wait where nothing is in flight.
    fn descend(
        &self,
        l: &mut Ledger,
        cands: &[Cand],
        (x, y): (f64, f64),
        blocked: Option<&Key>,
        fallback: &str,
        depth: usize,
    ) {
        let mut cuts = vec![x, y];
        // A gap with nothing in flight is also cut where a page session starts or ends, so that the part beside one can be named so.
        let nothing = fallback.starts_with(NOTHING);
        for c in cands {
            cuts.extend(self.edges(*c).into_iter().filter(|t| x < *t && *t < y));
        }
        if nothing || cands.contains(&Cand::Pages) {
            for p in self.w.pages {
                cuts.extend([p.t0, p.t1].into_iter().filter(|t| x < *t && *t < y));
            }
        }
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        for w in cuts.windows(2) {
            let (px, py) = (w[0], w[1]);
            if self.each_task(l, cands, (px, py), blocked, None, depth) {
                continue;
            }
            // Nothing in flight blocks a task, so the piece goes to the work that ends last, as time waited on.
            let rank = |c: Cand| (!self.stopped(c, px, py), self.span(c).1);
            let best = cands
                .iter()
                .copied()
                .filter(|c| self.active(*c, px, py) && !self.leftover(*c, px))
                .map(|c| (self.target(c, (px, py), blocked), c))
                .reduce(|a, b| if rank(a.1) > rank(b.1) { a } else { b });
            let class = if !nothing {
                fallback
            } else if self.w.pages.iter().any(|p| p.t0 <= px && py <= p.t1) {
                NOTHING_PAGES
            } else if cands.is_empty() {
                fallback
            } else {
                NOTHING_ENDED
            };
            match best {
                // The page session was running but the wait did not name it. The piece blocks what the page session blocks: the task of
                // its brief, else nothing.
                None if class == NOTHING_PAGES => {
                    let to = self.target(Cand::Pages, (px, py), blocked);
                    block(l, to.as_ref(), (class, ""), py - px, false);
                }
                None => block(l, blocked, (class, ""), py - px, false),
                Some((to, c)) => self.book_cand(l, c, (px, py), to.as_ref(), depth),
            }
        }
    }

    // Books `[x, y]` once for each task that work in `cands` blocks, except `skip`, and says whether there was any. The piece goes to
    // that task's work that ends last. No candidate may start or end inside `[x, y]`.
    #[expect(
        clippy::many_single_char_names,
        reason = "an interval's ends `x`/`y` beside its run, agent or segment, as the module's doc names them"
    )]
    fn each_task(
        &self,
        l: &mut Ledger,
        cands: &[Cand],
        (x, y): (f64, f64),
        blocked: Option<&Key>,
        skip: Option<&Key>,
        depth: usize,
    ) -> bool {
        let mut by_task: Vec<(Key, Cand)> = Vec::new();
        for c in cands.iter().copied().filter(|c| self.active(*c, x, y)) {
            // A wait loop that outlived its builder's report blocks nothing.
            if let (Cand::Run(i), true) = (c, self.leftover(c, x)) {
                self.note_leftover(l, i, y - x);
                continue;
            }
            let Some(k) = self.target(c, (x, y), blocked) else {
                continue;
            };
            if skip == Some(&k) {
                continue;
            }
            // Two things rank before the end. A batch's own landing comes first, because the wait is on it even if some leftover
            // background loop ends later. A stopped builder with nothing in flight comes last, because it is waited on only where nothing
            // else is.
            let rank = |c: Cand| (self.is_landing(c), !self.stopped(c, x, y), self.span(c).1);
            match by_task.iter_mut().find(|(t, _)| *t == k) {
                Some(e) if rank(c) > rank(e.1) => e.1 = c,
                Some(_) => {}
                None => by_task.push((k, c)),
            }
        }
        // A gate that runs beside a task's own blocking work holds nothing up.
        if by_task.iter().any(|(k, _)| !is_tier(k)) {
            by_task.retain(|(k, _)| !is_tier(k));
        }
        for (k, c) in &by_task {
            self.book_cand(l, *c, (x, y), Some(k), depth);
        }
        !by_task.is_empty()
    }

    // Books a candidate's piece `[x, y]` as blocking `to`.
    #[expect(
        clippy::many_single_char_names,
        reason = "an interval's ends `x`/`y` beside its run, agent or segment, as the module's doc names them"
    )]
    fn book_cand(
        &self,
        l: &mut Ledger,
        c: Cand,
        (x, y): (f64, f64),
        to: Option<&Key>,
        depth: usize,
    ) {
        match c {
            Cand::Pages => block(l, to, (PAGES, ""), y - x, false),
            Cand::Run(i) if is_wait(&self.run_cats[i].0) => {
                self.note_blocked(l, i, to, y - x);
                let next: &[Cand] = if *self.run_cats[i].0 == *program::PAGE_WAIT {
                    &[Cand::Pages]
                } else {
                    &[]
                };
                self.descend(l, next, (x, y), to, program::WAIT, depth + 1);
            }
            Cand::Run(i) => self.book_run(l, i, (x, y), As::Blocking(to), false),
            Cand::Agent(i) => self.agent_piece(l, i, (x, y), to, depth + 1),
        }
    }

    // Books what the actor's background work blocks beside its own turn or run. That turn or run blocks `blocked` already, so only OTHER
    // tasks are booked here.
    #[expect(
        clippy::many_single_char_names,
        reason = "an interval's ends `x`/`y` beside its run, agent or segment, as the module's doc names them"
    )]
    fn beside(
        &self,
        l: &mut Ledger,
        who: &str,
        (x, y): (f64, f64),
        blocked: Option<&Key>,
        depth: usize,
    ) {
        let owned: Vec<Cand> = self
            .owned_by(who)
            .iter()
            .copied()
            .filter(|c| {
                let (a, b) = self.span(*c);
                // A landing is left out: a gate that runs beside the session's own turn holds nothing up.
                a < y && x < b && !self.is_landing(*c)
            })
            .collect();
        if owned.is_empty() || depth >= 8 {
            return;
        }
        let mut cuts = vec![x, y];
        for c in &owned {
            cuts.extend(self.edges(*c).into_iter().filter(|t| x < *t && *t < y));
        }
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        for w in cuts.windows(2) {
            self.each_task(l, &owned, (w[0], w[1]), blocked, blocked, depth);
        }
    }

    // Books an agent's time `[x, y]` as blocking `blocked`: a review agent's to its kind, a builder's by the builder's own segments.
    #[expect(
        clippy::many_single_char_names,
        reason = "an interval's ends `x`/`y` beside its run, agent or segment, as the module's doc names them"
    )]
    fn agent_piece(
        &self,
        l: &mut Ledger,
        i: usize,
        (x, y): (f64, f64),
        blocked: Option<&Key>,
        depth: usize,
    ) {
        let a = &self.w.agents[i];
        if let Some(cat) = review_cat(&a.kind) {
            block(l, blocked, (cat, ""), y - x, false);
            return;
        }
        let mut covered = 0.0;
        for s in self.segs.get(&a.aid).into_iter().flatten() {
            let (sx, sy) = (s.t0.max(x), s.t1.min(y));
            if sy <= sx {
                continue;
            }
            covered += sy - sx;
            self.book_seg(l, s, (sx, sy), blocked, depth);
        }
        if y - x - covered > 0.0 {
            block(l, blocked, (UNLINED, ""), y - x - covered, false);
        }
    }

    // Books a piece of a segment as blocking `blocked`.
    fn book_seg(
        &self,
        l: &mut Ledger,
        s: &Seg,
        piece: (f64, f64),
        blocked: Option<&Key>,
        depth: usize,
    ) {
        match &s.what {
            What::Own(cat) => {
                block(l, blocked, (cat, ""), piece.1 - piece.0, false);
                self.beside(l, &s.who, piece, blocked, depth);
            }
            What::Run(i) => {
                // Some runs block a key of their own: a landing its batch, a carry the task it carried or the batch whose gate held it,
                // and a session's check before a push the batch or the session itself. Any other run blocks what its actor does.
                let blocked = match &self.run_blocks[*i] {
                    Blocks::Task(k) => Some(&**k),
                    _ => blocked,
                };
                self.book_run(l, *i, piece, As::Blocking(blocked), true);
                self.beside(l, &s.who, piece, blocked, depth);
            }
            // No cycle should form, since an agent waits only on what it started. The depth bounds the walk all the same.
            What::Wait(c, fb) if depth < 8 => self.descend(l, c, piece, blocked, fb, depth),
            What::Wait(_, fb) => block(l, blocked, (fb, ""), piece.1 - piece.0, false),
        }
    }
}

// The key a segment is booked under. A session that waits on the GM inside a batch's span is waiting on him and not on the batch, so the
// time is the session's own, under no task.
fn gm_own(key: Key, what: &What) -> Key {
    let gm = matches!(what, What::Own(c) if super::is_gm(c));
    if gm && is_tier(&key) {
        (key.0, "-".to_owned())
    } else {
        key
    }
}

// Books `secs` as blocking `blocked`, or as time waited on where that is none.
fn block(l: &mut Ledger, blocked: Option<&Key>, (cat, target): (&str, &str), secs: f64, fg: bool) {
    match blocked {
        Some(k) => l.add(
            k,
            cat,
            target,
            Cell {
                block: secs,
                fg: if fg { secs } else { 0.0 },
                ..Cell::default()
            },
        ),
        None => *l.free.entry(cat.to_owned()).or_default() += secs,
    }
}

// Books all the time of the world, a day at a time ([`days`]).
//
// # Errors
//
// A line has no time that can be read.
pub fn book(w: &World) -> Result<Ledger, Raised> {
    Ok(book_from(w, w.window.0)?.1)
}

// The actors in the order they first speak, and which of them are page sessions.
type Actors<'o> = (&'o [String], &'o HashSet<String>);

// MINUTES of the runs. A review agent's foreground run is left out, since the agent's whole span is booked, and a page session's too.
fn run_minutes(ix: &Ix, paged: &HashSet<String>, (lo, hi): (f64, f64), l: &mut Ledger) {
    for (i, r) in ix.w.runs.runs.iter().enumerate() {
        let (x, y) = (r.t0.max(lo), r.t1.min(hi));
        if y <= x {
            continue;
        }
        let review_fg = (!r.bg && ix.reviews(r.by.as_str()))
            || (r.by.is_empty() && paged.contains(&format!("s:{}", r.sid)));
        if !review_fg {
            ix.book_run(l, i, (x, y), As::Minutes, false);
        }
    }
}

// MINUTES of the actors' own turns and calls.
fn own_minutes(ix: &Ix, (order, paged): Actors, (lo, hi): (f64, f64), l: &mut Ledger) {
    for who in order
        .iter()
        .filter(|w| !paged.contains(*w) && !ix.reviews(w))
    {
        for s in &ix.segs[who] {
            let What::Own(cat) = &s.what else { continue };
            let (x, y) = (s.t0.max(lo), s.t1.min(hi));
            if y > x && !cat.starts_with("the GM") && !cat.starts_with("idle") {
                let c = Cell {
                    min: y - x,
                    ..Cell::default()
                };
                l.add(&s.key, cat, "", c);
            }
        }
    }
}

// BLOCKING: each main session's own time.
fn block_of(ix: &Ix, (order, paged): Actors, (lo, hi): (f64, f64), l: &mut Ledger) {
    for who in order
        .iter()
        .filter(|w| w.starts_with("s:") && !paged.contains(*w))
    {
        for s in &ix.segs[who] {
            let (x, y) = (s.t0.max(lo), s.t1.min(hi));
            if y > x {
                ix.book_seg(l, s, (x, y), Some(&s.key), 0);
            }
        }
    }
}

// What is counted over the window `(lo, hi)`, and not timed: its runs and what they held, and its builders with their seconds, those of
// the ones that run as sessions of their own in `headless`.
fn counted(ix: &Ix, (lo, hi): (f64, f64), headless: &HashMap<String, f64>, l: &mut Ledger) {
    for (i, r) in ix.w.runs.runs.iter().enumerate() {
        let (cat, target) = &ix.run_cats[i];
        l.books_to.insert(target.to_string(), cat.to_string());
        // A run is counted only where it ran inside the window; an earlier one was read for a landed task's whole time.
        if r.t1 >= lo && r.t0 <= hi {
            let key = &*ix.run_key[i];
            *l.runs.entry((key.clone(), target.to_string())).or_default() += 1;
            let ran = l.ran.entry(key.clone()).or_default();
            ran.extend(r.split.ran.iter().cloned());
        }
    }
    builder_minutes(ix, (lo, hi), headless, l);
}

pub(super) mod capped;
mod clue;
mod days;
pub use days::book_from;
mod gates;
pub mod loops;
pub use loops::Loop;
pub mod lane;
pub mod memheld;
pub mod tier;
pub use super::super::shared::cats::*;
pub use super::super::shared::Key;
mod segments;
mod window;
use tier::Blocks;
pub use tier::{is_tier, Attempt, Batch};
use window::builder_minutes;

#[cfg(test)]
mod blocking_tests;
#[cfg(test)]
mod check_tier_tests;
#[cfg(test)]
mod gates_tests;
#[cfg(test)]
mod lane_tests;
#[cfg(test)]
mod listings_tests;
#[cfg(test)]
mod loops_tests;
#[cfg(test)]
mod memheld_tests;
#[cfg(test)]
mod resumed_tests;
#[cfg(test)]
pub mod tests;
