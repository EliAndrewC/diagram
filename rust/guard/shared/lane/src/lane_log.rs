// The states of a hand-in and of a batch, read in one place. They are computed from the pool log's `done` lines, the done refs,
// `origin/main` and the lane's log (`l7r-lane/lane.jsonl` of the git common directory), and never typed into a file. The lane's crates
// (`rust/gate/crates/lane_base/src/log.rs`, which re-exports these) and the Stop rule (`crate::lane_wake::holds`, in the guard, which
// reaches no gate crate) both read here, so a change to a state moves both; two copies of these rules would drift apart.
//
// A hand-in is a `done` line of the pool's log with `"handed_in": true`, one a commit (a bundle's tasks share it), that is still the
// lane's: a done ref names its commit, or a line of the lane's log does. A done ref deleted by a carry made by hand takes it off the lane.
// Its state is the first of these that holds ([`state`]):
// - `landed`: `origin/main` holds it, by its author's time and subject or by having every one of its tasks ticked (the caller asks both,
//   into [`World::on_main`]), or a `landed` line lists it, which holds after the object is pruned; and it is not ejected.
// - `in batch <b>`: an open batch names it and has not ejected it.
// - `superseded`: a later hand-in of the pool's log shares a task with it.
// - `ejected -> repair <r>`: the last line that settles its fate ejects it ([`ejected`]).
// - `waiting on its closing half`: it is a build half's ([`HandIn::build_half`]).
// - `waiting`: none of these.
//
// `in batch` is asked before `superseded` because the open batch's `batch` line names this commit and lands it, whatever later hand-in of
// its task exists; that later one waits while the batch runs. A batch that is resumed, its runner stopped or killed, first drops a
// superseded change (`run::resume` of the lane's crates, through [`superseded`]), since the later hand-in is often the fix that answers the
// stop.
//
// A hand-in counts as landed by its ticks, its commit carried or not, because a task landed from another commit would otherwise be refused
// as already ticked, and the lane would file a repair with nothing to repair.
//
// Any later hand-in of the pool's log supersedes, the lane's or not ([`World::all`]). A done ref is deleted only when a carry or a landing
// ends, or when a later hand-in of the task overwrites it, so a later hand-in off the lane has landed or been superseded itself, and the
// earlier one's work rode in it. Read from the lane's hand-ins alone, the earlier one would look as if it were waiting, and be batched
// again.
//
// A batch's state is read from its lines in order ([`state_of`]); every line of a batch carries `batch`. Two things are no state of it:
// - A runner killed writes no line, so its batch reads as open and is resumed. `stopped` comes only of a `stop` line that names the batch
//   and is not marked [`OPEN_FIELD`].
// - A hand-in's scratch refs (`refs/l7r/hand-in/`) mark one not yet made, which is not on the lane.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::path::Path;

use l7r_base::names::own;
use l7r_lane_facts::runner::OPEN_FIELD;
use serde_json::Value;

pub mod built;
pub mod follow;
pub mod kept;
pub mod promotion;
pub mod tail;
pub mod write;

// The objects of a JSON-lines file: none for a missing file. A line that does not parse is skipped, since a killed writer can leave its
// last line torn. A file past [`PART_BYTES`] is parsed in parts on threads of their own ([`parse_lines`]).
#[must_use]
pub fn lines_of(file: &Path) -> Vec<Value> {
    #[cfg(any(test, feature = "test-env"))]
    PARSED.with_borrow_mut(|p| p.push(file.to_path_buf()));
    tail::lines(file)
        .unwrap_or_else(|| parse_lines(&std::fs::read_to_string(file).unwrap_or_default()))
}

// [`lines_of`] over only the lines of `file` whose text holds one of `tokens`. The caller names a superset of what it reads, a quoted key
// or value its readers match, so every line it could read is parsed, and the rest cost a substring search alone. A token is matched as
// written; no spacing or escape can hide a quoted key that `serde_json` writes, and an extra line kept costs only its parse.
#[must_use]
pub fn lines_with(file: &Path, tokens: &[&str]) -> Vec<Value> {
    #[cfg(any(test, feature = "test-env"))]
    PARSED.with_borrow_mut(|p| p.push(file.to_path_buf()));
    if let Some(kept) = tail::lines_holding(file, tokens) {
        return kept;
    }
    parse_lines(&kept_lines(
        &std::fs::read_to_string(file).unwrap_or_default(),
        tokens,
    ))
}

// The lines of `text` holding one of `tokens`, in order. For speed each token is searched over the whole text at once, and not a line at a
// time, and its finds are mapped to their lines.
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

// The least bytes a part of [`parse_lines`] holds. GUESS: a knob; a text below twice this is parsed on the caller's thread, since the start
// of a thread (tens of microseconds) is not worth it.
pub const PART_BYTES: usize = 128 * 1024;

// The most parts [`parse_lines`] splits a text into. GUESS: a knob; eight parts parsed the logs 4 to 8 times faster than one thread.
const MOST_PARTS: usize = 8;

// [`lines_of`]'s parse of `text`: each line's object, in order. The parse is split across threads because the pool's and the lane's logs,
// megabytes each, were over a quarter of the work of `make builder-next`. Each part ends at a line's end ([`parts`]), so the lines and
// their order are those of one thread; a part whose thread cannot start is parsed on the caller's.
#[must_use]
pub fn parse_lines(text: &str) -> Vec<Value> {
    parse_by(text, objects)
}

// [`parse_lines`] by the parse `each` of a part.
fn parse_by(text: &str, each: fn(&str) -> Vec<Value>) -> Vec<Value> {
    let parts = parts(text, PART_BYTES, MOST_PARTS);
    if parts.len() < 2 {
        return each(text);
    }
    on_threads(&parts, each, std::thread::Builder::new)
}

// A part's lines, each line's object in order and at its own size ([`tail::exact`]): [`parse_lines`]' parse of one part.
fn objects(part: &str) -> Vec<Value> {
    part.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(Value::is_object)
        .map(tail::exact)
        .collect()
}

// Runs each of `parts` through `each` on a thread of its own that `builder` makes, and returns their outputs in the parts' order. A part
// whose thread cannot start is run on the caller's, and a part's panic is raised again there. `each` and `builder` are handed in so that a
// test can reach both cases.
fn on_threads(
    parts: &[&str],
    each: fn(&str) -> Vec<Value>,
    builder: fn() -> std::thread::Builder,
) -> Vec<Value> {
    // not generic: line coverage counts each instantiation of a generic by itself, and the tests would reach only their own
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

#[cfg(any(test, feature = "test-env"))]
thread_local! {
    // The files [`lines_of`] parsed on this thread, in order, by which a test counts the log parses a Stop makes.
    pub static PARSED: std::cell::RefCell<Vec<std::path::PathBuf>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[cfg(any(test, feature = "test-env"))]
thread_local! {
    // How many times [`batches`] formed a log's batches on this thread, by which a test counts a Stop's.
    // PROCESS: NONE (a test build's counter)
    pub static FORMED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// A hand-in, as the lane reads it from its `done` line.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HandIn {
    // The feature's key, as the done ref names it (`461`).
    pub feature: String,
    pub tasks: Vec<String>,
    pub commit: String,
    // The `done` line's `utc`.
    pub at: String,
    // The repair entry it answers, where the line names one.
    pub repair_of: Option<String>,
    // Whether it is a build half's: its tree's builder was briefed as `build-half` ([`DoneLines`]).
    pub build_half: bool,
}

// The name under which a ref keeps the hand-in of `task` of `feature`: `<feature>-<task>` after the ref's prefix, with the task's own
// feature ([`own`]). A bundle's task may name its feature itself, and `490-489:T80` is no name git takes. Every ref named for one task gets
// its name here (the done refs, the hand-in's scratch refs), as does each refusal that names one.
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

// The pool's hand-ins as a fold over its lines: each `done` line of a hand-in or a repair ([`hand_ins_and_fix_ups`]), with the kind its
// builder was briefed as, taken line by line, so that a reading can fold only the lines appended since the last. The Stop guard for an idle
// pool asks for the hand-ins at every Stop, and to parse the whole log again for them was a large part of its cost.
//
// The kind is that of the last `brief` line for the same tree and holder (`detail`) since that tree was last taken, made or adopted. It is
// read from the brief's line, and not from a field of the `done` line, because `make builder-brief` writes it and the builder never names
// it.
#[derive(Debug, Default, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DoneLines {
    // The kind briefed for each tree's holder, by tree and then holder; a tree's briefs dropped at each hold.
    briefed: BTreeMap<String, BTreeMap<String, String>>,
    // The repair that each tree's last brief since its hold names: set by a `brief` line naming one, dropped by one naming none and at each
    // hold.
    #[serde(default)]
    repairs: BTreeMap<String, String>,
    // Each `done` line of a hand-in or a repair, in the log's order, every line of a commit (a read chooses one a commit).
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

    // The `done` lines folded, one a commit (the first kept): each hand-in's, and where `fix_ups` also each repair's that is no hand-in and
    // owns no task.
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

    // The repair that the last brief of the tree `tree` since its hold names, a repair or fix-up briefed by hand or by the lane's runner
    // alike; none where that brief named none, or no brief followed the hold.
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
    DoneLines::of(pool).hand_ins(false)
}

// [`hand_ins`] and, among them in the log's order, each repair's `done` line that is no hand-in: a batch's fix-up or an integrate repair
// (`repair_of` named, no `handed_in`), as a hand-in owning no task (`tasks` empty), since its line's tasks are the batch's and handed in
// already. The owed tick reads it for the `Built here:` lines of its message alone (`builder_queue::policy::on_main`); without it a task
// built inside a fix-up would never read as built.
#[must_use]
pub fn hand_ins_and_fix_ups(pool: &[Value]) -> Vec<HandIn> {
    DoneLines::of(pool).hand_ins(true)
}

// Those of `all` still the lane's: a done ref names the commit (`refs` holds the refs' commits), or a line of `log` does.
#[must_use]
pub fn on_lane(all: Vec<HandIn>, refs: &BTreeSet<String>, log: &[Value]) -> Vec<HandIn> {
    on_lane_by(all, refs, log, &Mentions::new(log))
}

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

// The log's lines by the commits they name: each line's index under the first seven bytes of every commit it [`mentions`], since [`names`]
// needs those seven to agree. A question about one commit then reads only the lines that could name it, in the log's order. To search the
// whole log once a hand-in took about half of the time of `make lane`.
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

    // [`ejected_task`]'s reading of a task whose newest hand-in commit, `commit`, the caller has found: the repair its last `eject` line
    // names, where it is ejected. A caller with many tasks finds each one's newest hand-in from its own list, where [`ejected_task`]
    // searches every hand-in of the pool for each. `log` is the log this was built from.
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

// Whether a line of the log names `commit`: a batch's `changes`, a run's or a push's `set`, an ejection's `change`, a `landed` line's
// `landed` or `ejected`.
fn mentions(line: &Value, commit: &str) -> bool {
    let mut all = MENTIONS
        .into_iter()
        .flat_map(|k| listed(line, k))
        .chain(line["change"].as_str());
    all.any(|s| names(commit, s))
}

// The `owed` line's field that names the bundle of the tier review a snapshot batch waits for (`lane_snapshot::run::snapshot::review`): a
// batch with such a line reads [`BatchState::Reviewing`].
pub const REVIEW_FIELD: &str = "review";

// A batch's state.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum BatchState {
    Carrying,
    // The gate's attempt under way, from 1.
    Gating(usize),
    Halving,
    // Red only in what one pass fixes, nothing ejected: open, its changes carried, waiting for its fix-up builder's commit.
    Fixing,
    // Held before its gate for its tier review: from an `owed` line carrying [`REVIEW_FIELD`] until a `taken` or `run` line, or another
    // that [`state_of`] reads, moves it on.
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
    // Neither landed nor stopped: what a runner started again resumes.
    #[must_use]
    pub fn open(&self) -> bool {
        !matches!(self.state, BatchState::Landed | BatchState::Stopped)
    }
}

// The one mapping of a batch's lines, in order, to its state:
// - `batch` is carrying.
// - `carry` (its carries ended), `eject`, `again`, `taken`, a snapshot batch's `revert`, a `flaky` line whose set runs again and a `stop`
//   marked [`OPEN_FIELD`] are gating the next attempt.
// - A green `run` and a `push` are pushing; a red `run` and an `attribute` are halving.
// - `fixup` awaits its fix-up, and an `owed` line carrying [`REVIEW_FIELD`] its tier review, each until another line of this list moves the
//   batch on.
// - `landed` and any other `stop` end it.
// - Every other line changes nothing: a plain `owed`, `beside`, `fixed`, `recheck`, the runner's own.
#[must_use]
pub fn state_of(lines: &[Value]) -> BatchState {
    let mut runs = 0;
    let mut state = BatchState::Carrying;
    for l in lines {
        state = match l["event"].as_str().unwrap_or_default() {
            // `again`: the lane answers a refusal itself (the ledger's row, a held gate lock, the disk floor) and runs the set again.
            // `taken`: a step took up the batch the session held, its reply recorded or its fix-up arrived, so the attempt is under way.
            // Read as still awaiting the session, its runner would look idle and be killed. `revert`: a snapshot batch's ejected change is
            // reverted on its candidate and the rest runs again, after the round arbiter's `stop` line too, since that stop held the change
            // and not the batch. Read as stopped, the batch would no longer be the lane's, and its next attempt would be refused.
            "carry" | "eject" | "again" | "taken" | "revert" => BatchState::Gating(runs + 1),
            // the set runs again whole as its next attempt (`lane_batch::run::flaky`)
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
            // the revert of a change held out may never be written on the candidate, so this stop itself starts the next attempt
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
    let mut out = gathered(log);
    for (b, lines) in &mut out {
        b.lines = lines.iter().map(|l| (*l).clone()).collect();
        // The state is read once a batch from all its lines, not once a line: it depends on the lines alone, so the result is the same,
        // and the logs are long.
        b.state = state_of(&b.lines);
    }
    out.into_iter().map(|(b, _)| b).collect()
}

// [`batches`] with no batch's lines: for a reader that asks only what each holds and its state, since the lines are copies of half the
// log.
#[must_use]
pub fn batch_states(log: &[Value]) -> Vec<Batch> {
    let mut out = gathered(log);
    for (b, lines) in &mut out {
        let own: Vec<Value> = lines.iter().map(|l| (*l).clone()).collect();
        b.state = state_of(&own);
    }
    out.into_iter().map(|(b, _)| b).collect()
}

// Each batch of `log` in the order formed, with its lines, its state not read yet.
fn gathered(log: &[Value]) -> Vec<(Batch, Vec<&Value>)> {
    #[cfg(any(test, feature = "test-env"))]
    FORMED.set(FORMED.get() + 1);
    let mut out: Vec<(Batch, Vec<&Value>)> = Vec::new();
    for line in log {
        let Some(id) = line["batch"].as_str() else {
            continue;
        };
        if line["event"] == "batch" {
            let batch = Batch {
                id: id.to_owned(),
                changes: listed(line, "changes").map(str::to_owned).collect(),
                lines: Vec::new(),
                state: BatchState::Carrying,
            };
            out.push((batch, Vec::new()));
        }
        if let Some((_, lines)) = out.iter_mut().rev().find(|(b, _)| b.id == id) {
            lines.push(line);
        }
    }
    out
}

// A hand-in's state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandInState {
    Landed,
    Superseded,
    // Its repair entry.
    Ejected(String),
    // The open batch naming it.
    InBatch(String),
    // A build half's hand-in that no later one supersedes yet. It is formed into no batch: it waits on its closing half, whose hand-in
    // carries both halves' work.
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
    // Every hand-in of the pool's log, the lane's or not, in its order: a later one of these supersedes.
    pub all: &'a [HandIn],
    // The commits of `hand_ins` that `origin/main` holds, and those whose every task it ticks.
    pub on_main: &'a BTreeSet<String>,
    pub log: &'a [Value],
    pub batches: &'a [Batch],
}

// A hand-in's state, the first that holds in the order of the file's opening comment.
#[must_use]
pub fn state(h: &HandIn, w: &World) -> HandInState {
    state_by(h, w, |_| Box::new(w.log.iter()), superseded(h, w.all))
}

// [`state`] of each of `w.hand_ins`, in its order, the log read through one [`Mentions`] and [`superseded`] through one pass of `w.all`.
// `make lane`, the batch's forming and the Stop rule ask every hand-in's state, and one [`state`] a hand-in would read the whole log and
// `w.all` each time.
#[must_use]
pub fn states(w: &World) -> Vec<HandInState> {
    states_by(w, &Mentions::new(w.log))
}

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
    // Ejected is asked before landed: a change reverted on a shared branch stays in its ancestry, so the branch still seems to hold it
    // ([`held_and_not_ejected`]).
    if (w.on_main.contains(&h.commit) || landed_line) && !ejected {
        return HandInState::Landed;
    }
    // An ejected hand-in is in no batch, though an open batch's line may list it: that line lists the whole chain of commits and undoes no
    // ejection ([`ejected`]).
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
    // A build half batched alone would be refused at its tick, since its closing half writes the plan section the tick asks for, and that
    // refusal, naming no change, would stop the runner with every later batch behind it.
    if !ejected {
        return if h.build_half {
            HandInState::OnClosingHalf
        } else {
            HandInState::Waiting
        };
    }
    // the repair its last `eject` line names, or the round arbiter's trigger it waits on, where no repair is filed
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

// Whether `commit` is ejected: the last line of `log` that settles its fate is an ejection, an `eject` line naming it as its `change` or a
// `landed` line listing it under `ejected`. A `landed` line listing it under `landed` ends the ejection, so a commit ejected and later
// landed whole by its own sha counts as landed. A `batch`, `run`, `carry`, `push` or `revert` line settles nothing: a change reverted on
// `staging` stays in the chain of commits that a later batch's or snapshot's line lists, and stays ejected there.
#[must_use]
pub fn ejected(commit: &str, log: &[Value]) -> bool {
    ejected_in(commit, log.iter())
}

#[cfg(any(test, feature = "test-env"))]
thread_local! {
    // The log lines [`ejected_in`] read on this thread, by which a test counts how often a ranking scans the lane's log.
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
        .inspect(|_| read_one())
        .find_map(|l| match l["event"].as_str().unwrap_or_default() {
            "eject" if l["change"].as_str().is_some_and(|c| names(commit, c)) => Some(true),
            "landed" if listed(l, "ejected").any(|s| names(commit, s)) => Some(true),
            "landed" if listed(l, "landed").any(|s| names(commit, s)) => Some(false),
            _ => None,
        })
        .unwrap_or(false)
}

// The one question whether a branch holds this hand-in: `held`, the caller's own reading of the ref (its author's time and subject, or a
// `landed` line), and not [`ejected`]. A change that failed and its revert are both in the ancestry of `develop` and main, so a caller that
// asked the ref alone would read an ejected change as landed.
#[must_use]
pub fn held_and_not_ejected(commit: &str, held: bool, log: &[Value]) -> bool {
    held && !ejected(commit, log)
}

// [`held_and_not_ejected`] over a set that the caller read as held: those of `held` not [`ejected`].
#[must_use]
pub fn less_ejected(held: BTreeSet<String>, log: &[Value]) -> BTreeSet<String> {
    let index = Mentions::new(log);
    held.into_iter()
        .filter(|c| !index.ejected(c, log))
        .collect()
}

// The ejected hand-in of a task: the newest hand-in of `all` (the pool log's, in its order) of `feature`'s `task`, where it is [`ejected`],
// with the repair its last `eject` line names (empty where none does). A later hand-in of the task, its repair's or any other, answers the
// ejection: then none. Each hand-in's tasks are read by their own feature ([`own`]), since a repair can span features (`462 T621,464:T82`
// is a hand-in of 464 T82 too); matched by the line's feature alone, the ejected hand-in would stay the newest and the repair's tick would
// be refused.
#[must_use]
pub fn ejected_task<'a>(
    all: &'a [HandIn],
    log: &[Value],
    feature: &str,
    task: &str,
) -> Option<(&'a HandIn, String)> {
    ejected_task_by(all, feature, task, |_| log.iter())
}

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

// Where the hand-in commit `commit` is [`ejected`], the repair its last `eject` line names (empty where none does), the lines that may name
// it read by `lines`.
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

// The event of a pool-log line that answers a repair entry as moot (`make repair-moot`).
pub const MOOT: &str = "moot";

// The reason of the `moot` line of `pool` (the pool's log) that answers `repair`, where one does.
#[must_use]
pub fn mooted<'a>(pool: &'a [Value], repair: &str) -> Option<&'a str> {
    pool.iter()
        .filter(|l| !repair.is_empty() && l["event"] == MOOT && l["repair_of"] == repair)
        .find_map(|l| l["moot"].as_str().filter(|m| !m.trim().is_empty()))
}

// Every repair a `moot` line of `pool` answers ([`mooted`]'s rule), gathered in one pass: a ranking asks it of every ejected hand-in, and
// [`mooted`] reads the whole log each time.
#[must_use]
pub fn moots(pool: &[Value]) -> BTreeSet<&str> {
    pool.iter()
        .filter(|l| l["event"] == MOOT)
        .filter(|l| l["moot"].as_str().is_some_and(|m| !m.trim().is_empty()))
        .filter_map(|l| l["repair_of"].as_str())
        .filter(|r| !r.is_empty())
        .collect()
}

// The commits of the `done` lines of `pool` answering each repair (their `repair_of`), in one pass: [`answered_on_main`]'s lines by repair.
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

// Whether a repair is answered on main: a `done` line of `pool` answering `repair` (its `repair_of`) names a commit `on_main` holds. An
// `integrate` repair's builder commits its fix onto the base and hands nothing in to the lane, so [`ejected_task`] finds no later hand-in
// of its tasks, and their ticks would stay refused after the fix reached main. `on_main`, a git call a commit, is asked only of the lines
// that answer `repair`.
pub fn answered_on_main(pool: &[Value], repair: &str, on_main: impl Fn(&str) -> bool) -> bool {
    !repair.is_empty()
        && pool
            .iter()
            .filter(|l| l["event"] == "done" && l["repair_of"] == repair)
            .filter_map(|l| l["commit"].as_str())
            .any(on_main)
}

// Whether a hand-in of `all` (the pool log's, in its order) later than `h` shares a task with it: [`state`]'s `superseded`, which a resumed
// batch asks of its own changes too.
#[must_use]
pub fn superseded(h: &HandIn, all: &[HandIn]) -> bool {
    all.iter()
        .skip_while(|o| o.commit != h.commit)
        .skip(1)
        .any(|o| o.shares(h))
}

// The commits of `all` that [`superseded`] reads superseded, in one pass from its end: a commit's first hand-in counts, where a later one
// shares a task.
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
// `waiting` with `origin/main` not asked. The caller asks it of these alone, or not at all: the Stop rule walks no git history at a turn's
// end. The Stop rule ([`crate::lane_wake::holds`]) and the lane's own reader (`rust/gate/crates/lane_base/src/waiting.rs`) share this one
// assembly.
#[must_use]
pub fn waiting_unasked(all: &[HandIn], refs: &BTreeSet<String>, lane: &[Value]) -> Vec<HandIn> {
    waiting_over(all, refs, lane, &batches(lane))
}

// [`waiting_unasked`] over `batches`, the caller's [`batches`] of `lane`, for a Stop whose reading has formed them already. The log's
// [`Mentions`] is made once, for the lane's hand-ins and for their states.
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
