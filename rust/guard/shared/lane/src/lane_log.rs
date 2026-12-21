// THE LANE'S COMPUTED STATES, READ IN ONE PLACE (feature 461 T11's readers, moved here by 461 T63; plan D8, `data-model.md`): the
// states of a hand-in and of a batch, COMPUTED from the pool log's `done` lines, the done refs, `origin/main` and the lane's log
// (`l7r-lane/lane.jsonl` of the git common directory) - never typed into a file (the queue's rule, `l7r_queue::builder_queue`). The lane
// crate (`rust/gate/crates/lane_base/src/log.rs`, which keeps the log's writer and re-exports these) and the Stop rule
// (`crate::lane_wake::holds`, which the guard reaches where it reaches no gate crate) both read here, so a change to a batch's or
// a hand-in's state moves the Stop rule with it. Until T63 the Stop rule held a parallel copy, which disagreed on one point (below).
//
// A HAND-IN is a `done` line of the pool's log with `"handed_in": true`, one a commit (a bundle's tasks share it), that is still
// the lane's: a done ref names its commit, or a line of the lane's log does (data-model.md, "A hand-in"; a done ref deleted by a
// hand carry in phase 1 takes it off the lane). Its state, the first that holds ([`state`]): `landed` (`origin/main` holds its
// author's time and subject - `task`'s `builder_done::held_by`, the carried rule, asked by the caller into [`World::on_main`] - or a
// `landed` line lists it, which holds after the object is pruned), `in batch <b>` (an open batch names it and has not ejected it),
// `superseded` (a later hand-in of its feature shares a task), `ejected -> repair <r>` (the last line of the log naming it is an
// `eject`), `waiting on its closing half` (a build half's, [`HandIn::build_half`], 461 T90), else `waiting`. `in batch` is asked before `superseded`, against data-model.md's list (a deliberate deviation, 461 T53):
// the open batch's `batch` line names this sha and lands it (D14, T52), so the batch carries it whatever later hand-in of its task
// exists, and that later one waits - while the batch runs: a batch RESUMED (its runner stopped or killed) drops such a change first
// (461 T77, the lane crate's `run::resume`, through [`superseded`]), since the hand-in that superseded it is the fix that answers
// the stop; held to the batch, 462-2 ran 0075e5fa37 again after cf6a3887ee replaced it (2026-11-28).
//
// LANDED BY ITS TICKS (461 T79): the lane's callers put into [`World::on_main`] each hand-in whose every task `origin/main` ticks
// (the lane crate's `log::landed_on`), its commit carried or not - a task landed from another commit (462 T278's closing half)
// refuses its first pass `already ticked`, which the lane read as a red and filed as a repair with nothing to repair.
//
// SUPERSEDED BY ANY LATER HAND-IN OF THE POOL'S LOG, the lane's or not ([`World::all`], 461 T63): a done ref is deleted only by a
// carry's end, a landing's or a later hand-in of the task overwriting it, so a later hand-in off the lane has landed or been
// superseded itself, and the earlier one's work rode in it (D14's handout half). The lane crate read the lane's hand-ins alone, so
// an earlier hand-in kept on the lane by a stopped batch's line read as waiting after its successor was carried by hand - and
// would have been batched again; the Stop rule's copy read every hand-in, as data-model.md's "a later hand-in of the same task
// exists" words it. The Stop rule's reading kept, shown red first (`lane`'s `wake::tests`).
//
// A BATCH's state is read from its lines in order ([`state_of`]); every line of a batch carries `batch` (the data model's `run`
// example does). The data model is silent on three points, each read the easier way and labeled here, the mapping kept in that
// one function so T12 and T14 can move it:
// - `forming` has no event before the `batch` line (D5's cut, `LANE_WAIT_S` = 0, takes no time), so a batch in the log is
//   `carrying` from its `batch` line; were T14 to add a wait, it adds the event that shows it (a deliberate deviation, labeled).
// - `stopped` is a `stop` line naming the batch (the arbiter owed, D6 step 4); a runner killed writes no line, and its batch is
//   resumed (data-model.md, "Recovery"), not stopped - the data model's "or the runner killed" read as Recovery reads it.
// - the hand-in scratch refs (`refs/l7r/hand-in/`) mark a hand-in not yet made, which is no lane entry: they add no state.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::path::Path;

use l7r_base::names::own;
use serde_json::Value;

pub mod kept; // GUARD_EDIT_OK: 477 T371 - a slow guard: the logs' lines a reader reads, kept by the logs' growth
pub mod promotion; // GUARD_EDIT_OK: 494 T58 - the repair promotion waits for, read for the critical build slot
pub mod tail; // GUARD_EDIT_OK: 477 T733 - the logs read once, their appended bytes alone after
pub mod write;

// A JSON-lines file's objects: none for a missing file, and a line that does not parse - the torn last line of a killed writer -
// skipped. A file past [`PART_BYTES`] is parsed in parts on threads of their own ([`parse_lines`]).
#[must_use]
pub fn lines_of(file: &Path) -> Vec<Value> {
    #[cfg(any(test, feature = "test-env"))]
    PARSED.with_borrow_mut(|p| p.push(file.to_path_buf())); // GUARD_EDIT_OK: feature 470 T141 - a test build counts the parses
                                                            // GUARD_EDIT_OK: 477 T733 - the runner's logs kept parsed, their appended bytes alone read after
    tail::lines(file)
        .unwrap_or_else(|| parse_lines(&std::fs::read_to_string(file).unwrap_or_default()))
}

// GUARD_EDIT_OK: feature 477 T356 - a slow guard: a JSON-lines file parsed in only the lines its reader can read
// [`lines_of`] over only the lines of `file` whose text holds one of `tokens` (477 T356): the caller names a superset of what it
// reads - a quoted key or value its readers match - so every line it could read is parsed and the rest, never read, cost a
// substring search alone. A token is matched as written; a writer's spacing or escapes cannot hide a quoted key `serde_json`
// writes, and an extra line kept only costs its parse.
#[must_use]
pub fn lines_with(file: &Path, tokens: &[&str]) -> Vec<Value> {
    #[cfg(any(test, feature = "test-env"))]
    PARSED.with_borrow_mut(|p| p.push(file.to_path_buf()));
    if let Some(kept) = tail::lines_holding(file, tokens) {
        return kept; // GUARD_EDIT_OK: 477 T733 - the runner's kept rows, filtered by the same tokens
    }
    parse_lines(&kept_lines(
        &std::fs::read_to_string(file).unwrap_or_default(),
        tokens,
    ))
}

// The lines of `text` holding one of `tokens`, in order: each token searched over the whole text at once (searched a line at a
// time they cost 51M instructions of the lane's 6 MB log; callgrind 2026-12-10), its finds mapped to their lines.
fn kept_lines(text: &str, tokens: &[&str]) -> String {
    let bytes = text.as_bytes();
    // each line's end, one past its `\n` (the last line's the text's end)
    let mut ends: Vec<usize> = memchr::memchr_iter(b'\n', bytes).map(|i| i + 1).collect();
    if ends.last() != Some(&bytes.len()) {
        ends.push(bytes.len());
    }
    let mut keep = vec![false; ends.len()];
    for t in tokens {
        for at in memchr::memmem::find_iter(bytes, t) {
            keep[ends.partition_point(|e| *e <= at)] = true;
        }
    }
    let mut out = String::new();
    let mut start = 0;
    for (end, kept) in ends.into_iter().zip(keep) {
        if kept {
            out.push_str(&text[start..end]);
        }
        start = end;
    }
    out
}

// GUARD_EDIT_OK: feature 470 T142 - the logs' parse split across threads, the same lines in the same order
// The least bytes a part of [`parse_lines`] holds (a GUESS knob, 470 T142): below twice this a text is parsed on the caller's
// thread, where a thread's start (tens of microseconds) is not worth it.
pub const PART_BYTES: usize = 128 * 1024;

// The most parts [`parse_lines`] splits a text into (a GUESS knob, 470 T142): eight parts parsed the logs 4 to 8 times faster
// than one thread (2026-12-05).
const MOST_PARTS: usize = 8;

// [`lines_of`]'s parse of `text`: each line's object, in order. THE PARSE IS SPLIT ACROSS THREADS (470 T142): the pool's log
// (1.6 MB, 9,342 lines) and the lane's (3.0 MB, 9,692) parsed into `serde_json` values were 0.31 of `make builder-next`'s 1.17
// billion instructions (callgrind 2026-12-05); timed in the test build on 2026-12-05, 16.8 to 34.2 ms and 22.7 to 32.5 ms on
// one thread, 3.5 to 4.3 ms and 4.9 to 6.0 ms in eight parts. Each part ends at a line's end ([`parts`]), so the lines and their
// order are the one thread's; a part whose thread cannot start is parsed on the caller's.
#[must_use]
pub fn parse_lines(text: &str) -> Vec<Value> {
    let parts = parts(text, PART_BYTES, MOST_PARTS);
    if parts.len() < 2 {
        return objects(text);
    }
    on_threads(&parts, objects, std::thread::Builder::new)
}

// A part's lines, each line's object in order: [`parse_lines`]' parse of one part.
fn objects(part: &str) -> Vec<Value> {
    part.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(Value::is_object)
        .collect()
}

// GUARD_EDIT_OK: feature 468 T230 - fix-up r264 (lane-220): the threaded parse's two fallbacks reached by a test (`each` and the
// thread's builder handed in), where no test could make a thread fail to start or a part panic
// Each of `parts` through `each` on a thread of its own `builder` makes, their outputs in the parts' order: a part whose thread
// cannot start is run on the caller's, and a part's panic is raised again on the caller's.
fn on_threads(
    parts: &[&str],
    each: fn(&str) -> Vec<Value>,
    builder: fn() -> std::thread::Builder,
) -> Vec<Value> {
    // GUARD_EDIT_OK: feature 468 T230 - fix-up r264: not generic, so the tests reach `parse_lines`' own instantiation
    std::thread::scope(|s| {
        let started: Vec<_> = parts
            .iter()
            .map(|&p| (p, builder().spawn_scoped(s, move || each(p))))
            .collect();
        started
            .into_iter()
            .flat_map(|(p, h)| h.map_or_else(|_| each(p), joined))
            .collect()
    })
}

// GUARD_EDIT_OK: feature 468 T230 - fix-up r264: one instantiation, `Value`'s, so its coverage is the tests' (a generic's other
// instantiation left the fallbacks unreached)
// A part's lines from its thread, its panic raised again on the caller's.
fn joined(h: std::thread::ScopedJoinHandle<'_, Vec<Value>>) -> Vec<Value> {
    h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))
}

// `text` cut into at most `most` parts of at least `least` bytes each, every cut just past a `\n`, so each line lies whole in
// one part and the parts, in order, are `text`.
fn parts(text: &str, least: usize, most: usize) -> Vec<&str> {
    let count = (text.len() / least.max(1)).clamp(1, most.max(1));
    let size = text.len().div_ceil(count);
    let mut out = Vec::with_capacity(count);
    let mut rest = text;
    while rest.len() > size {
        let Some(cut) = memchr::memchr(b'\n', &rest.as_bytes()[size..]) else {
            break;
        };
        let (part, after) = rest.split_at(size + cut + 1);
        out.push(part);
        rest = after;
    }
    if !rest.is_empty() {
        out.push(rest);
    }
    out
}

// GUARD_EDIT_OK: feature 470 T141 - the JSON-lines files parsed on a thread, kept in a test build
#[cfg(any(test, feature = "test-env"))]
thread_local! {
    // The files [`lines_of`] parsed on this thread, in order: a test's count of the log parses a Stop makes (470 T141).
    pub static PARSED: std::cell::RefCell<Vec<std::path::PathBuf>> = const { std::cell::RefCell::new(Vec::new()) };
}

// GUARD_EDIT_OK: feature 477 T265 - the lane's batches formed, counted in a test build
#[cfg(any(test, feature = "test-env"))]
thread_local! {
    // How many times [`batches`] formed a log's batches on this thread: a test's count of a Stop's forms (477 T265).
    // PROCESS: NONE (a test build's counter)
    // GUARD_EDIT_OK: feature 477 T265 - the counter's citation
    pub static FORMED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// A hand-in, as the lane reads it from its `done` line (data-model.md, "A hand-in").
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)] // GUARD_EDIT_OK: 477 T377 - kept in the hand-ins' fold
pub struct HandIn {
    // The feature's key, as the done ref names it (`461`).
    pub feature: String,
    pub tasks: Vec<String>,
    pub commit: String,
    // The `done` line's `utc`.
    pub at: String,
    // The repair entry it answers, where the line names one.
    pub repair_of: Option<String>,
    // A BUILD HALF'S hand-in (461 T90): its tree's builder was briefed as `build-half` ([`kinds`]).
    pub build_half: bool,
}

// The name a ref keeps `task` of `feature`'s hand-in under, `<feature>-<task>` after the ref's prefix, its own feature's ([`own`]):
// `490-489:T80` is no name git takes. Every ref named for one task is named here - the done refs (464 T129), the hand-in's scratch
// refs (490 T69: repair r628's stopped on it, 2026-12-18) and each refusal naming one.
#[must_use]
pub fn ref_name(feature: &str, task: &str) -> String {
    let (f, t) = own(feature, task);
    format!("{f}-{t}")
}

impl HandIn {
    // Each of its tasks with its own feature ([`own`]), in the done line's order.
    #[must_use]
    pub fn owned(&self) -> Vec<(String, String)> {
        self.tasks
            .iter()
            .map(|t| {
                let (f, t) = own(&self.feature, t);
                (f.to_owned(), t.to_owned())
            })
            .collect()
    }

    // Whether `other` shares a task with it, each read by its own feature ([`own`]): `464 T82` and `462 T621,464:T82` share one,
    // `462 T82` and `464 T82` none.
    #[must_use]
    pub fn shares(&self, other: &HandIn) -> bool {
        let mine = self.owned();
        other.owned().iter().any(|p| mine.contains(p))
    }
}

// GUARD_EDIT_OK: 477 T377 - a slow guard: the hand-ins and the briefs' kinds as one fold over the pool's lines, kept by its growth
// THE POOL'S HAND-INS AS A FOLD OVER ITS LINES (477 T377): each `done` line a hand-in's or a repair's ([`hand_ins_and_fix_ups`]),
// with the kind its builder was briefed as, line by line, so a reading folds only the lines appended since the last
// ([`kept::folded`]) and parses no brief line. WHY: the pool-idle Stop read the hand-ins twice over its kept lines (`done_lines`
// 55M of a 1.93G-instruction Stop, callgrind 2026-12-10), and the `take`, `make`, `adopt` and `brief` lines it parsed for their
// kinds alone were two thirds of the pool's lines it parsed (4,900 of 7,291).
//
// THE KIND (461 T90): the last `brief` line's `kind` for the same tree and holder (`detail`) since that tree was last taken, made
// or adopted - the reading `task`'s `builder_done::kind_of` makes for the hand-in's milder mode (461 T44). Why the brief's line
// and not a field of the done line: `make builder-brief` writes it and the builder never names it, and it is on the log for every
// build half handed in before T90 (462 T321's, 461 T36's), so no done line needs a new field or a migration.
#[derive(Debug, Default, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DoneLines {
    // The kind briefed for each tree's holder, by tree and then holder; a tree's briefs dropped at each hold.
    briefed: BTreeMap<String, BTreeMap<String, String>>,
    // The repair each tree's last brief since its hold names (499 T81): set by a `brief` line naming one, dropped by one naming
    // none and at each hold.
    #[serde(default)]
    repairs: BTreeMap<String, String>,
    // Each `done` line a hand-in's or a repair's, in the log's order, every line of a commit (one a commit is chosen at a read).
    lines: Vec<(HandIn, bool)>,
}

// The pool's lines [`DoneLines::fold`] reads: a superset by quoted text of the `done` lines and the lines that settle a kind.
pub const DONE_LINES_READ: [&str; 5] =
    ["\"done\"", "\"take\"", "\"make\"", "\"adopt\"", "\"brief\""];

impl DoneLines {
    // The pool's line `l` folded in, after every line before it.
    pub fn fold(&mut self, l: &Value) {
        let tree = l["tree"].as_str().unwrap_or_default();
        let detail = l["detail"].as_str().unwrap_or_default();
        match (l["event"].as_str().unwrap_or_default(), l["kind"].as_str()) {
            ("take" | "make" | "adopt", _) => {
                self.briefed.remove(tree);
                self.repairs.remove(tree);
            }
            ("brief", Some(k)) => {
                match l["repair"].as_str().filter(|r| !r.is_empty()) {
                    Some(r) => self.repairs.insert(tree.to_owned(), r.to_owned()),
                    None => self.repairs.remove(tree),
                };
                self.briefed
                    .entry(tree.to_owned())
                    .or_default()
                    .insert(detail.to_owned(), k.to_owned());
            }
            ("done", _) => self.done(l, tree, detail),
            _ => {}
        }
    }

    // A `done` line kept where it is a hand-in's, or names the repair it answers.
    fn done(&mut self, l: &Value, tree: &str, detail: &str) {
        let handed_in = l["handed_in"] == true;
        if !(handed_in || l["repair_of"].is_string()) {
            return;
        }
        let (Some((feature, tasks)), Some(commit)) = (detail.split_once(' '), l["commit"].as_str())
        else {
            return;
        };
        let kind = self.briefed.get(tree).and_then(|b| b.get(detail));
        let h = HandIn {
            feature: feature.to_owned(),
            tasks: if handed_in {
                tasks.split(',').map(str::to_owned).collect()
            } else {
                Vec::new()
            },
            commit: commit.to_owned(),
            at: l["utc"].as_str().unwrap_or_default().to_owned(),
            repair_of: l["repair_of"].as_str().map(str::to_owned),
            build_half: kind.is_some_and(|k| k == "build-half"),
        };
        self.lines.push((h, handed_in));
    }

    // The `done` lines folded with a commit, one a commit (the first kept): each hand-in's, and where `fix_ups` each repair's that
    // is none, owning no task.
    #[must_use]
    pub fn hand_ins(&self, fix_ups: bool) -> Vec<HandIn> {
        let mut seen = BTreeSet::new();
        self.lines
            .iter()
            .filter(|(_, handed_in)| *handed_in || fix_ups)
            .filter(|(h, _)| seen.insert(h.commit.as_str()))
            .map(|(h, _)| h.clone())
            .collect()
    }

    // The repair the last brief of the tree `tree` since its hold names (499 T81): a repair or fix-up briefed by hand or by the
    // lane's runner alike; none where that brief named none, or no brief followed the hold.
    #[must_use]
    pub fn repair_briefed(&self, tree: &str) -> Option<&str> {
        self.repairs.get(tree).map(String::as_str)
    }

    // Every repair a tree's last brief names ([`DoneLines::repair_briefed`]), each once.
    #[must_use]
    pub fn repairs_briefed(&self) -> BTreeSet<&str> {
        self.repairs.values().map(String::as_str).collect()
    }

    // The fold of every line of `pool`.
    #[must_use]
    pub fn of(pool: &[Value]) -> Self {
        let mut out = Self::default();
        pool.iter().for_each(|l| out.fold(l));
        out
    }
}

// Every hand-in of the pool's log, in its order, one a commit (the first line of a commit kept).
#[must_use]
pub fn hand_ins(pool: &[Value]) -> Vec<HandIn> {
    DoneLines::of(pool).hand_ins(false) // GUARD_EDIT_OK: 477 T377 - the fold's reading
}

// GUARD_EDIT_OK: feature 477 T161 - a fix-up's done line read for its message's Built here: lines
// [`hand_ins`] and, in the log's order among them, each REPAIR'S `done` line that is no hand-in (477 T161): a batch's fix-up or
// an integrate repair (`repair_of` named, no `handed_in`, the task crate's `builder_done/answered.rs`), as a hand-in owning no
// task (`tasks` empty) - its done line's tasks are the batch's, handed in already. The owed tick reads it for its message's
// `Built here:` lines alone (`builder_queue::policy::on_main`). WHY: lane-283's fix-up r342 (beed8e9b3e) was no hand-in to
// [`hand_ins`], so a task built inside a fix-up was never read built.
#[must_use]
pub fn hand_ins_and_fix_ups(pool: &[Value]) -> Vec<HandIn> {
    DoneLines::of(pool).hand_ins(true) // GUARD_EDIT_OK: 477 T377 - the fold's reading
}

// Those of `all` still the lane's: a done ref names the commit (`refs` holds the refs' commits), or a line of `log` does.
#[must_use]
pub fn on_lane(all: Vec<HandIn>, refs: &BTreeSet<String>, log: &[Value]) -> Vec<HandIn> {
    on_lane_by(all, refs, log, &Mentions::new(log))
}

// GUARD_EDIT_OK: feature 477 T356 - a slow guard: the waiting hand-ins read through one index of the log's mentions
// [`on_lane`] read through `index`, the [`Mentions`] of `log`.
fn on_lane_by(
    all: Vec<HandIn>,
    refs: &BTreeSet<String>,
    log: &[Value],
    index: &Mentions,
) -> Vec<HandIn> {
    all.into_iter()
        .filter(|h| {
            refs.contains(&h.commit) || index.lines(&h.commit, log).any(|l| mentions(l, &h.commit))
        })
        .collect()
}

// THE LOG'S LINES BY THE COMMITS THEY NAME (470 T95): each line's index under the first seven bytes of every commit it
// [`mentions`], so a question about one commit reads only the lines that could name it ([`names`] needs those seven to agree), in
// the log's order - never the whole log once a hand-in. WHY: `make lane` asked [`mentions`] and [`ejected`] once a hand-in over
// every line - 1,044 hand-ins by 7,355 lines, in `on_lane`, `repaired_on`, `landed_on`'s [`less_ejected`] and [`state`] - about
// 2.2 s of its 4.2 s on 2026-12-04 (`l7r-gate lane status` timed by phase). Every line that names a commit is among its lines here.
pub struct Mentions {
    by: HashMap<[u8; 7], Vec<usize>>,
}

impl Mentions {
    // One pass over `log`.
    #[must_use]
    pub fn new(log: &[Value]) -> Self {
        let mut by: HashMap<[u8; 7], Vec<usize>> = HashMap::new();
        for (i, line) in log.iter().enumerate() {
            let named = MENTIONS
                .into_iter()
                .flat_map(|k| listed(line, k))
                .chain(line["change"].as_str());
            for key in named.filter_map(key_of) {
                let at = by.entry(key).or_default();
                if at.last() != Some(&i) {
                    at.push(i);
                }
            }
        }
        Self { by }
    }

    // The lines of `log` - the log this was built from - that may name `commit`, in its order: every line that does is among them.
    pub fn lines<'l>(
        &self,
        commit: &str,
        log: &'l [Value],
    ) -> impl DoubleEndedIterator<Item = &'l Value> + use<'l, '_> {
        key_of(commit)
            .and_then(|k| self.by.get(&k))
            .map_or(&[][..], Vec::as_slice)
            .iter()
            .map(move |&i| &log[i])
    }

    // [`ejected`] read through the index: `log` is the log this was built from.
    #[must_use]
    pub fn ejected(&self, commit: &str, log: &[Value]) -> bool {
        ejected_in(commit, self.lines(commit, log))
    }

    // GUARD_EDIT_OK: feature 477 T257 - a task's newest hand-in, found by the caller, asked its ejection through the index (the
    // index's ejected_task, which searched every hand-in of the pool once a task a hand-in, removed with its one caller's move)
    // [`ejected_task`]'s reading of a task whose newest hand-in commit the caller found, `commit` (477 T257: a board finds it once a
    // task from its own hand-ins, where each task searched every hand-in of the pool, 173M of a 2.42G-instruction pool-idle Stop):
    // the repair its last `eject` line names, where it is ejected. `log` is the log this was built from.
    #[must_use]
    pub fn ejected_repair(&self, commit: &str, log: &[Value]) -> Option<String> {
        ejected_repair(commit, |c| self.lines(c, log))
    }
}

// A commit's first seven bytes, the key [`Mentions`] files it under; none for one shorter, which [`names`] matches to nothing.
fn key_of(sha: &str) -> Option<[u8; 7]> {
    sha.as_bytes().get(..7)?.try_into().ok()
}

// Whether `named`, a commit as a line writes it (whole, or the short sha of a `run`'s `set`), is `sha`: the shorter a prefix of
// the longer, at least seven characters.
#[must_use]
pub fn names(sha: &str, named: &str) -> bool {
    let short = sha.len().min(named.len());
    short >= 7 && sha.get(..short) == named.get(..short)
}

// The commits a line lists under `key`.
fn listed<'a>(line: &'a Value, key: &str) -> impl Iterator<Item = &'a str> {
    line[key]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

// The list keys [`mentions`] reads, beside the one commit under `change`.
const MENTIONS: [&str; 4] = ["changes", "set", "landed", "ejected"];

// Whether a line of the log names `commit`:a batch's `changes`, a run's or a push's `set`, an ejection's `change`, a `landed`
// line's `landed` or `ejected`.
fn mentions(line: &Value, commit: &str) -> bool {
    let mut all = MENTIONS
        .into_iter()
        .flat_map(|k| listed(line, k))
        .chain(line["change"].as_str());
    all.any(|s| names(commit, s))
}

// The `owed` line's field that names the bundle of the tier review a snapshot batch waits for (464 T09, the lane crate's
// `lane_snapshot::run::snapshot::review`): such a line holds the batch [`BatchState::Reviewing`].
pub const REVIEW_FIELD: &str = "review";

// The `stop` line's field, `true`, marking a stop that holds a change and not its batch (477 T244): a snapshot batch's change the
// round arbiter holds (the lane crate's `lane_snapshot::run::snapshot::red`) leaves the batch and the rest runs again, its revert on the
// candidate made or held out (468 T176) - such a stop reads [`BatchState::Gating`], never [`BatchState::Stopped`].
pub const OPEN_FIELD: &str = "open";

// A batch's state (data-model.md, "A batch").
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BatchState {
    Carrying,
    // The gate's attempt under way, from 1.
    Gating(usize),
    Halving,
    // Red only in what one pass fixes, nothing ejected: open, its changes carried, waiting for its fix-up builder's commit (461
    // T120).
    Fixing,
    // Held before its gate for its tier review (464 T09): an `owed` line carrying [`REVIEW_FIELD`], until the attempt's `run` line
    // (464 T19; before it `make lane` read such a batch `carrying`).
    Reviewing,
    Pushing,
    Landed,
    Stopped,
}

impl fmt::Display for BatchState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Carrying => f.write_str("carrying"),
            Self::Gating(n) => write!(f, "gating {n}"),
            Self::Halving => f.write_str("halving"),
            Self::Fixing => f.write_str("awaiting its fix-up"),
            Self::Reviewing => f.write_str("awaiting its tier review"),
            Self::Pushing => f.write_str("pushing"),
            Self::Landed => f.write_str("landed"),
            Self::Stopped => f.write_str("stopped"),
        }
    }
}

// A batch: its id, the changes its `batch` line named, its lines from that one on, and its state.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    pub id: String,
    pub changes: Vec<String>,
    pub lines: Vec<Value>,
    pub state: BatchState,
}

impl Batch {
    // Neither landed nor stopped: what Recovery resumes.
    #[must_use]
    pub fn open(&self) -> bool {
        !matches!(self.state, BatchState::Landed | BatchState::Stopped)
    }
}

// THE ONE MAPPING of a batch's lines, in order, to its state (the module's doc): `batch` carrying; `carry` (its carries ended),
// `eject` and a snapshot batch's `revert` (the rest runs again), a `flaky` line whose set runs again (461 T127) and an `again` line (461 T117) gating the next attempt; a green `run` pushing, a red one halving, as an `attribute`;
// `push` pushing; a `fixup` line awaiting its fix-up (461 T120: until the `carry` of the attempt that takes the fix-up's commit);
// an `owed` line carrying [`REVIEW_FIELD`] awaiting its tier review (464 T19: until the attempt's `run` line, the snapshot batch's
// next line once the reply is recorded); `landed` and `stop` end it, but a `stop` marked [`OPEN_FIELD`] gates (477 T244); any other `owed` line and the runner's own change nothing.
#[must_use]
pub fn state_of(lines: &[Value]) -> BatchState {
    let mut runs = 0;
    let mut state = BatchState::Carrying;
    for l in lines {
        state = match l["event"].as_str().unwrap_or_default() {
            // 461 T117: `again`, refused before the push on the ledger row, the set run again on main taken anew (`lane_batch::run::again`)
            // 464 T82: `taken`, a step took the batch the session held (its reply recorded, its fix-up arrived) - the attempt under
            // way, not still awaiting the session (lane-26 read `awaiting its tier review` through its attempt's gate, and its runner
            // was killed as idle)
            // 477 T242: `revert`, a snapshot batch's ejected change reverted on its candidate and the rest run again - after the round
            // arbiter's `stop` line too (`lane_snapshot::run::snapshot::red`), which held the change, not the batch: read stopped, its next
            // attempt's ledger ask was no longer the lane's (`left/lane.rs`) and refused it on the session's passes (lane-266,
            // lane-309, lane-354)
            "carry" | "eject" | "again" | "taken" | "revert" => BatchState::Gating(runs + 1),
            // 461 T127: the set runs again whole as its next attempt (the lane crate's `lane_batch::run::flaky`)
            "flaky" if l["again"] == true => BatchState::Gating(runs + 1),
            "run" if l["code"] == 0 => {
                runs += 1;
                BatchState::Pushing
            }
            "run" => {
                runs += 1;
                BatchState::Halving
            }
            "attribute" => BatchState::Halving,
            "fixup" => BatchState::Fixing,
            "owed" if l[REVIEW_FIELD].is_string() => BatchState::Reviewing,
            "push" => BatchState::Pushing,
            "landed" => BatchState::Landed,
            // 477 T244: a snapshot hold's stop marked [`OPEN_FIELD`] held its change, and the rest runs again - its revert on the
            // candidate may never be written (468 T176's `held_out`, an `owed` line alone), so the stop itself gates
            "stop" if l[OPEN_FIELD] == true => BatchState::Gating(runs + 1),
            "stop" => BatchState::Stopped,
            _ => state,
        };
    }
    state
}

// Every batch of the log in the order formed, each with its lines (those carrying its id, from its `batch` line on) and state.
#[must_use]
pub fn batches(log: &[Value]) -> Vec<Batch> {
    #[cfg(any(test, feature = "test-env"))]
    FORMED.set(FORMED.get() + 1); // GUARD_EDIT_OK: feature 477 T265 - a test build counts the batches formed
    let mut out: Vec<Batch> = Vec::new();
    for line in log {
        let Some(id) = line["batch"].as_str() else {
            continue;
        };
        if line["event"] == "batch" {
            out.push(Batch {
                id: id.to_owned(),
                changes: listed(line, "changes").map(str::to_owned).collect(),
                lines: Vec::new(),
                state: BatchState::Carrying,
            });
        }
        if let Some(b) = out.iter_mut().rev().find(|b| b.id == id) {
            b.lines.push(line.clone());
        }
    }
    // GUARD_EDIT_OK: feature 477 T257 - each batch's state read once from its whole lines, not again a line (the same state)
    // 477 T257: `state_of` is of the lines alone, so a batch's state from its last line's push is its state from all its lines -
    // asked once a batch, not once a line (70M of a 2.42G-instruction pool-idle Stop, callgrind 2026-12-09)
    for b in &mut out {
        b.state = state_of(&b.lines);
    }
    out
}

// A hand-in's state (data-model.md, "A hand-in").
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandInState {
    Landed,
    Superseded,
    // Its repair entry.
    Ejected(String),
    // The open batch naming it.
    InBatch(String),
    // A build half's hand-in no later one supersedes yet (461 T90): it waits on its closing half, whose hand-in carries both
    // halves' work (D14's handout half, T09), and is formed into no batch.
    OnClosingHalf,
    Waiting,
}

impl fmt::Display for HandInState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Landed => f.write_str("landed"),
            Self::Superseded => f.write_str("superseded"),
            Self::Ejected(r) if r.starts_with("ask:") => {
                write!(f, "ejected -> the round arbiter {r}")
            }
            Self::Ejected(r) => write!(f, "ejected -> repair {r}"),
            Self::InBatch(b) => write!(f, "in batch {b}"),
            Self::OnClosingHalf => f.write_str("waiting on its closing half"),
            Self::Waiting => f.write_str("waiting"),
        }
    }
}

// What a hand-in's state is computed from.
pub struct World<'a> {
    // The lane's hand-ins, in the pool log's order.
    pub hand_ins: &'a [HandIn],
    // Every hand-in of the pool's log, the lane's or not, in its order: what a later hand-in supersedes over (the module's doc).
    pub all: &'a [HandIn],
    // The commits of them `origin/main` holds (`builder_done::held_by`), and those whose every task it ticks (461 T79).
    pub on_main: &'a BTreeSet<String>,
    pub log: &'a [Value],
    pub batches: &'a [Batch],
}

// A hand-in's state, the first of the module doc's order that holds (data-model.md's, `in batch` moved before `superseded`).
#[must_use]
pub fn state(h: &HandIn, w: &World) -> HandInState {
    state_by(h, w, |_| Box::new(w.log.iter()), superseded(h, w.all))
}

// [`state`] of each of `w.hand_ins`, in its order, the log read through one [`Mentions`] and [`superseded`] through one pass of
// `w.all` (470 T95): `make lane`, the batch's forming and the Stop rule ask every hand-in's state, and each [`state`] read the
// whole log three times and `w.all` once with two allocations a pair - O(hand-ins x lines), 0.9 s of `make lane` at 1,044
// hand-ins and 7,355 lines (2026-12-04).
#[must_use]
pub fn states(w: &World) -> Vec<HandInState> {
    states_by(w, &Mentions::new(w.log))
}

// GUARD_EDIT_OK: feature 477 T356 - a slow guard: the states read through the caller's mentions index
// [`states`] read through `index`, the [`Mentions`] of `w.log`.
fn states_by(w: &World, index: &Mentions) -> Vec<HandInState> {
    let later = superseded_all(w.all);
    w.hand_ins
        .iter()
        .map(|h| {
            state_by(
                h,
                w,
                |c| Box::new(index.lines(c, w.log)),
                later.contains(h.commit.as_str()),
            )
        })
        .collect()
}

// The lines of the log that may name a commit, in its order (the whole log, or a [`Mentions`]' lines of it).
type Lines<'l> = Box<dyn DoubleEndedIterator<Item = &'l Value> + 'l>;

// [`state`]'s rule, the log's lines naming `h` read through `lines` and whether a later hand-in supersedes it given.
fn state_by<'l>(
    h: &HandIn,
    w: &World<'l>,
    lines: impl Fn(&str) -> Lines<'l>,
    superseded: bool,
) -> HandInState {
    let landed_line = lines(&h.commit)
        .any(|l| l["event"] == "landed" && listed(l, "landed").any(|s| names(&h.commit, s)));
    // [`ejected`], read through `lines`
    let ejected = ejected_in(&h.commit, lines(&h.commit));
    // EJECTED IS ASKED BEFORE LANDED (461 T136, plan D21's table): a change reverted on a shared branch stays in its ancestry
    // ([`held_and_not_ejected`]'s reading)
    if (w.on_main.contains(&h.commit) || landed_line) && !ejected {
        return HandInState::Landed;
    }
    // the last line settling it an `eject`, or the `landed` line that ended its batch listing it as ejected (461 T15: read as
    // `waiting` there, an ejected hand-in formed a batch again) - [`ejected`], whose later batch or snapshot line listing the chain
    // undoes nothing (461 T136: the last line merely NAMING it was asked until then)
    let open = w
        .batches
        .iter()
        .find(|b| b.open() && b.changes.iter().any(|c| names(&h.commit, c)));
    if let (Some(b), false) = (open, ejected) {
        return HandInState::InBatch(b.id.clone());
    }
    if superseded {
        return HandInState::Superseded;
    }
    // 461 T90: a build half batched alone was refused at its tick for the plan section its closing half writes, and the refusal,
    // naming no change, stopped the runner with every later batch behind it (462-4, 2026-11-28)
    if !ejected {
        return if h.build_half {
            HandInState::OnClosingHalf
        } else {
            HandInState::Waiting
        };
    }
    // to the repair its last `eject` line names, or the round arbiter's trigger it waits on (461 T18: the tripwire files no repair)
    let ejection = lines(&h.commit)
        .rev()
        .find(|l| l["event"] == "eject" && mentions(l, &h.commit));
    HandInState::Ejected(
        ejection
            .and_then(|l| l["repair"].as_str().or_else(|| l["arbiter"].as_str()))
            .unwrap_or_default()
            .to_owned(),
    )
}

// WHETHER `commit` IS EJECTED (461 T136, plan D21): the last line of `log` that settles its fate - an `eject` line naming it as its
// `change`, or a `landed` line listing it under `ejected` or `landed` - is an ejection. A `batch`, `run`, `carry`, `push` or
// `revert` line settles nothing: under the staged setting a change reverted on `staging` stays in the first-parent chain a later
// snapshot's or batch's line lists (D21, "the failing commit staying in the ancestry"), and stays ejected there; a `landed` line
// listing it as landed (the origin lane's batch that took it again) ends the ejection. A decision where the plan is silent on a
// commit ejected and then landed whole by its own sha: the later line wins.
#[must_use]
pub fn ejected(commit: &str, log: &[Value]) -> bool {
    ejected_in(commit, log.iter())
}

// GUARD_EDIT_OK: feature 470 T135 - the lane-log lines a ranking reads, counted in a test build
#[cfg(any(test, feature = "test-env"))]
thread_local! {
    // The log lines [`ejected_in`] read on this thread: a test's count of the lane-log scans a ranking makes (470 T135).
    pub static READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// One line read by [`ejected_in`], counted in a test build ([`READ`]); nothing otherwise.
fn read_one() {
    #[cfg(any(test, feature = "test-env"))]
    READ.set(READ.get() + 1);
}

// [`ejected`]'s rule over `lines`, in the log's order: the whole log, or a [`Mentions`]' lines of `commit`.
fn ejected_in<'l>(commit: &str, lines: impl DoubleEndedIterator<Item = &'l Value>) -> bool {
    lines
        .rev()
        .inspect(|_| read_one()) // GUARD_EDIT_OK: feature 470 T135 - a test build counts the lines read
        .find_map(|l| match l["event"].as_str().unwrap_or_default() {
            "eject" if l["change"].as_str().is_some_and(|c| names(commit, c)) => Some(true),
            "landed" if listed(l, "ejected").any(|s| names(commit, s)) => Some(true),
            "landed" if listed(l, "landed").any(|s| names(commit, s)) => Some(false),
            _ => None,
        })
        .unwrap_or(false)
}

// THE ONE QUESTION "DOES THE BRANCH HOLD THIS HAND-IN" (461 T136, plan D21's table of readers): `held` - the reader's own reading of
// the ref (`builder_done::held_by`'s author time and subject, which ancestry implies, or a `landed` line) - AND not [`ejected`].
// Every reader of D21's table asks it: [`state`], the lane's `landed_on` (its `on_main`, and so the step's deletion of a landed
// change's done ref), the runner's `on_origin` and its batch-end deletion, `builder_done::uncarried` and the queue's `carried`.
// Under the staged setting the failing commit and its revert are both in `develop`'s and main's ancestry (D21 step 3), so a
// reader asking the ref alone would read an ejected change as landed.
#[must_use]
pub fn held_and_not_ejected(commit: &str, held: bool, log: &[Value]) -> bool {
    held && !ejected(commit, log)
}

// [`held_and_not_ejected`] over a set the reader read held: those of `held` not [`ejected`].
#[must_use]
pub fn less_ejected(held: BTreeSet<String>, log: &[Value]) -> BTreeSet<String> {
    let index = Mentions::new(log);
    held.into_iter()
        .filter(|c| !index.ejected(c, log))
        .collect()
}

// THE EJECTED HAND-IN OF A TASK (461 T136, D21 step 3's rules (i), (ii) and (iii)): the newest hand-in of `all` (the pool log's, in
// its order) of `feature`'s `task`, where it is [`ejected`] - with the repair its last `eject` line names (empty where none does).
// A later hand-in of the task (its repair's, or any other) answers it: then none. Each hand-in's tasks are read by their own
// feature ([`own`], 464 T129 f71): a repair spanning features (`462 T621,464:T82`) is 464 T82's hand-in and answers its ejection;
// matched by the done line's feature, the ejected 464 T82 stayed the newest and the repair's tick of it was refused.
#[must_use]
pub fn ejected_task<'a>(
    all: &'a [HandIn],
    log: &[Value],
    feature: &str,
    task: &str,
) -> Option<(&'a HandIn, String)> {
    ejected_task_by(all, feature, task, |_| log.iter())
}

// GUARD_EDIT_OK: feature 470 T135 - the ejected task read through the lane log's index, its rule unchanged
// [`ejected_task`]'s rule, the lines that may name a commit read by `lines`: the whole log, or a [`Mentions`]' lines of it.
fn ejected_task_by<'a, 'l, I: DoubleEndedIterator<Item = &'l Value>>(
    all: &'a [HandIn],
    feature: &str,
    task: &str,
    lines: impl Fn(&str) -> I,
) -> Option<(&'a HandIn, String)> {
    let newest = all.iter().rev().find(|h| {
        h.tasks
            .iter()
            .any(|t| own(&h.feature, t) == (feature, task))
    })?;
    Some((newest, ejected_repair(&newest.commit, lines)?))
}

// GUARD_EDIT_OK: feature 477 T257 - the ejection of a task's newest hand-in asked of the hand-in itself, its rule unchanged
// Where the hand-in commit `commit` is [`ejected`], the repair its last `eject` line names (empty where none does): [`ejected_task`]'s
// reading of a task's newest hand-in, the lines that may name it read by `lines`.
fn ejected_repair<'l, I: DoubleEndedIterator<Item = &'l Value>>(
    commit: &str,
    lines: impl Fn(&str) -> I,
) -> Option<String> {
    if !ejected_in(commit, lines(commit)) {
        return None;
    }
    let repair = lines(commit)
        .rev()
        .find(|l| l["event"] == "eject" && mentions(l, commit))
        .and_then(|l| l["repair"].as_str())
        .unwrap_or_default()
        .to_owned();
    Some(repair)
}

// The event of a pool-log line that answers a repair entry MOOT (464 T97, `make repair-moot`).
pub const MOOT: &str = "moot";

// THE REPAIR ANSWERED MOOT (464 T97): the reason of the `moot` line of `pool` (the pool's log) that answers `repair`, where one does.
#[must_use]
pub fn mooted<'a>(pool: &'a [Value], repair: &str) -> Option<&'a str> {
    pool.iter()
        .filter(|l| !repair.is_empty() && l["event"] == MOOT && l["repair_of"] == repair)
        .find_map(|l| l["moot"].as_str().filter(|m| !m.trim().is_empty()))
}

// GUARD_EDIT_OK: feature 470 T135 - the moots and the repairs' done commits gathered in one pass of the pool's log
// Every repair a `moot` line of `pool` answers ([`mooted`]'s rule), gathered in one pass (470 T135: a ranking asked [`mooted`]
// once an ejected hand-in or eject line, a pass of the pool's log each).
#[must_use]
pub fn moots(pool: &[Value]) -> BTreeSet<&str> {
    pool.iter()
        .filter(|l| l["event"] == MOOT)
        .filter(|l| l["moot"].as_str().is_some_and(|m| !m.trim().is_empty()))
        .filter_map(|l| l["repair_of"].as_str())
        .filter(|r| !r.is_empty())
        .collect()
}

// The commits of the `done` lines of `pool` answering each repair (their `repair_of`), in one pass: [`answered_on_main`]'s lines
// by repair (470 T135).
#[must_use]
pub fn answers(pool: &[Value]) -> BTreeMap<&str, Vec<&str>> {
    let mut by: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for l in pool.iter().filter(|l| l["event"] == "done") {
        if let (Some(r), Some(c)) = (l["repair_of"].as_str(), l["commit"].as_str()) {
            by.entry(r).or_default().push(c);
        }
    }
    by
}

// THE REPAIR ANSWERED ON MAIN (465 T04): whether a `done` line of `pool` answering `repair` (its `repair_of`) names a commit
// `on_main` holds. An `integrate` repair's builder commits its fix onto the base and hands nothing in to the lane (no
// `"handed_in": true`, so [`ejected_task`] finds no later hand-in of its tasks): 464 T71 and T130's repair r75, whose commit
// 7a4c2848d7 reached `origin/main` while the tick still refused both. The caller asks `on_main` (a git call a commit) only of the
// lines that answer `repair`.
pub fn answered_on_main(pool: &[Value], repair: &str, on_main: impl Fn(&str) -> bool) -> bool {
    !repair.is_empty()
        && pool
            .iter()
            .filter(|l| l["event"] == "done" && l["repair_of"] == repair)
            .filter_map(|l| l["commit"].as_str())
            .any(on_main)
}

// Whether a hand-in of `all` (the pool log's, in its order) later than `h` shares a task of its feature: [`state`]'s `superseded`,
// which a resumed batch asks of its own changes too (461 T77, the module's doc).
#[must_use]
pub fn superseded(h: &HandIn, all: &[HandIn]) -> bool {
    all.iter()
        .skip_while(|o| o.commit != h.commit)
        .skip(1)
        .any(|o| o.shares(h))
}

// The commits of `all` [`superseded`] reads superseded, in one pass from its end (470 T95): a commit's first hand-in is, where a
// later one shares a task.
fn superseded_all(all: &[HandIn]) -> BTreeSet<&str> {
    let mut later: BTreeSet<(String, String)> = BTreeSet::new();
    let mut first: BTreeMap<&str, bool> = BTreeMap::new();
    for o in all.iter().rev() {
        let owned = o.owned();
        first.insert(&o.commit, owned.iter().any(|p| later.contains(p)));
        later.extend(owned);
    }
    first
        .into_iter()
        .filter(|(_, s)| *s)
        .map(|(c, _)| c)
        .collect()
}

// The hand-ins of `all` (the pool log's, [`hand_ins`]) on the lane (`refs`, the done refs' commits; `lane`, its log) whose state is
// `waiting` with `origin/main` NOT ASKED: the caller asks it of these alone, or not at all (the Stop rule, which pays no git walk
// a turn). One assembly the Stop rule's [`crate::lane_wake::holds`] and the lane crate's `wake::waiting_on` share (461 T63).
#[must_use]
pub fn waiting_unasked(all: &[HandIn], refs: &BTreeSet<String>, lane: &[Value]) -> Vec<HandIn> {
    waiting_over(all, refs, lane, &batches(lane))
}

// GUARD_EDIT_OK: feature 477 T356 - a slow guard: the Stop's waiting hand-ins over its own batches and one mentions index
// [`waiting_unasked`] over `batches`, the caller's [`batches`] of `lane` (477 T356: the Stop's reading formed them already), the
// log's [`Mentions`] made once for the lane's hand-ins and their states, where each made its own.
#[must_use]
pub fn waiting_over(
    all: &[HandIn],
    refs: &BTreeSet<String>,
    lane: &[Value],
    batches: &[Batch],
) -> Vec<HandIn> {
    let index = Mentions::new(lane);
    let hand_ins = on_lane_by(all.to_vec(), refs, lane, &index);
    let none = BTreeSet::new();
    let world = World {
        hand_ins: &hand_ins,
        all,
        on_main: &none,
        log: lane,
        batches,
    };
    hand_ins
        .iter()
        .zip(states_by(&world, &index))
        .filter(|(_, s)| *s == HandInState::Waiting)
        .map(|(h, _)| h.clone())
        .collect()
}

#[cfg(test)]
mod tests;
