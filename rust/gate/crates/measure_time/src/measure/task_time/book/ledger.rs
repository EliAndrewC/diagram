// What the booking adds to: each key's cells, by category and target, and what is counted beside them.

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use super::super::super::where_time::columns::Ran;
use super::loops::Loop;
use super::Key;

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

// Values by (key, category, target), in that order: a key's rows stand together, so a landed task's are found without a walk of the rest. The
// walks were 21 of a week's 255 s of processor time (S1806).
pub type Rows<V> = BTreeMap<(Key, String, String), V>;

// Which keys a table is of.
#[derive(Clone, Copy)]
pub enum Pick<'a> {
    // The one key.
    Key(&'a Key),
    // Every key it takes, each row asked.
    Where(&'a dyn Fn(&Key) -> bool),
}

impl Pick<'_> {
    // Where the keys it takes begin.
    fn start(self) -> Key {
        match self {
            Self::Key(k) => k.clone(),
            Self::Where(_) => Key::default(),
        }
    }

    // Whether the walk goes on at `k`.
    fn reaches(self, k: &Key) -> bool {
        match self {
            Self::Key(key) => k == key,
            Self::Where(_) => true,
        }
    }

    fn takes(self, k: &Key) -> bool {
        match self {
            Self::Key(key) => k == key,
            Self::Where(pick) => pick(k),
        }
    }
}

// The rows of `rows` whose key `pick` takes: category, target and value.
pub fn picked<'a, V>(
    rows: &'a Rows<V>,
    pick: Pick<'a>,
) -> impl Iterator<Item = (&'a str, &'a str, &'a V)> {
    rows.range((pick.start(), String::new(), String::new())..)
        .take_while(move |((k, _, _), _)| pick.reaches(k))
        .filter(move |((k, _, _), _)| pick.takes(k))
        .map(|((_, cat, target), v)| (cat.as_str(), target.as_str(), v))
}

// What the booking found.
#[derive(Debug, Default)]
pub struct Ledger {
    // By (key, category, target), the target empty where there is none.
    pub cells: Rows<Cell>,
    // The number of runs by (key, target).
    pub runs: BTreeMap<(Key, String), usize>,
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
    pub ran: HashMap<Key, Vec<Rc<Ran>>>,
    // Seconds of the builders' OWN PATH by (key, category, target): each second of a builder's clock is booked once, to what its next
    // step waited on. Its background work is not on the path, and a builder that runs as a session of its own has none here.
    pub own: Rows<f64>,
    // The same for the stretches in which a builder was stopped, which are not on its path.
    pub stopped: Rows<f64>,
    // By run id, each wait loop that blocked a task, or was still in flight in a wait after its builder had reported ([`loops`]).
    pub loops: HashMap<String, Loop>,
}

impl Ledger {
    // The number of runs by target, of the keys that `pick` takes.
    pub fn runs_of<'a>(&'a self, pick: Pick<'a>) -> impl Iterator<Item = (&'a str, usize)> {
        self.runs
            .range((pick.start(), String::new())..)
            .take_while(move |((k, _), _)| pick.reaches(k))
            .filter(move |((k, _), _)| pick.takes(k))
            .map(|((_, target), n)| (target.as_str(), *n))
    }

    pub(super) fn add(&mut self, key: &Key, cat: &str, target: &str, c: Cell) {
        let e = self
            .cells
            .entry((key.clone(), cat.to_owned(), target.to_owned()))
            .or_default();
        e.min += c.min;
        e.block += c.block;
        e.fg += c.fg;
    }

    // Adds the time of `o`, another stretch of the same window. What is counted is no part of it (`days`).
    pub(super) fn add_time(&mut self, o: &Self) {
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
