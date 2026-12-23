// PROCESS: `POOL_TREES_KEPT_BUSY.queue_file`
// PROCESS: `POOL_TREES_KEPT_BUSY.ready_entry`
// THE BUILDERS' QUEUE, AS A FILE CODE READS: with the queue only in prose, no code could name the next task, and warm pool trees
// stood idle while work was waiting. Here: the file's one format ([`parse`]), each entry's state, computed and never typed
// ([`states`]), the overlap of two entries' files ([`overlap`]), the next entry to hand out ([`next`]) and the one rule the Stop
// guard asks ([`idle`]). The gate lists and writes the file (`rust/gate/crates/task_brief/src/builder_queue.rs`: `make queue`, `make
// queue-add`, `make builder-next`, `make builder-done`'s last block); the guard reads it
// (`rust/guard/builders/src/guards/pool_idle_hooks.rs`).
//
// THE FILE is `specs/<feature>/queue.txt`, ONE ENTRY A LINE IN THE ORDER TO HAND OUT, a `#` line a comment:
//
// ```text
// <task[,task]> <kind> [jobs=<1-3>] [measures=<n>] [load=1] crates=<dir,dir|-> files=<path,prefix|-> [procedure=<name>] [waits=<T<n>,<feature>:T<n>,GM[:<f>#<row>],lane:<batch|repair>,alone,session>] [note=<the rest of the line>]
// ```
//
// WHY THIS FORM AND NOT TAB-SEPARATED COLUMNS: a tab is the hand edit's hazard - it cannot be seen, an editor may write spaces for
// it, and a row one cell short reads as another row. Here only the two words every entry has are placed by position (what `make
// builder-brief` takes as `T=` and `KIND=`); every other field is named, in any order, split on any whitespace, so a missing or
// misspelled field is refused by its name and line. WHY A FILE OF ITS OWN: a fenced block in a document can be broken by an edit
// of the prose around it, and that prose goes stale beside the entries.
//
// AN ENTRY IS ONE DISPATCH, and READY means `make builder-brief` will take it. Its state, the first that holds:
//
// 1. `landed` - each of its tasks' boxes is ticked in the feature's `tasks.md` or archived in its `tasks-done.md`;
// 2. `built` - a `done` line of the pool's log (`make builder-done`) NAMES this entry or a later one of its tasks (`"entry": k`,
//    the entry's ordinal among its first task's lines, which `make builder-next` prints as `ENTRY=k` and `make builder-brief` logs
//    beside the take): so two runs for one entry end it once, and one run that names a later half ends the halves before it. Done
//    lines naming none (a tree briefed without `ENTRY=`) are counted for each task, and end that many of its first entries, or as
//    many as the named lines end where that is more ([`through`]). So a line STAYS IN THE FILE UNTIL ITS TASK IS LANDED - removing a
//    line renames the entries after it - and a task that needs another builder gets another line;
// 3. `waiting` on an earlier entry of one of its tasks that is not yet built (a closing half behind its build half);
// 4. `in flight` - a pool tree is held for one of its tasks;
// 5. `waiting` on what its `waits=`, or its tasks' own lines ([`lined`]), name:
//    - a task whose box is not ticked (read on `develop` where hand-ins go to `staging`, [`facts::promoted`]), until it is handed in,
//      carried, not ejected, and its last done commit is in the tree a builder would start from ([`facts::unlanded`],
//      [`facts::staging_met`]) - an unmet commit is named;
//    - a task its feature has no box for, named so: a bare id is always the line's own feature's;
//    - the GM (`waits=GM`), only while an open GM question names it ([`gm`]);
//    - a lane batch (`waits=lane:<batch|repair>`, [`lane`]), until the batch, or the repair entry's batch, lands;
//    - a full day after a landing, by its task line's own clause ([`lined::days`]);
//    - the coordinating session (`waits=session`), for a task it runs itself: never READY to `make builder-next`, listed by `make
//      queue` as the session's, and ended only by editing the word out.
//
//    A box that an ejected change filed waits on the ejected task as well. An entry never waits on the carry of a done commit of one
//    of its OWN tasks: `make builder-tree` applies that commit onto the handout uncommitted, and the entry's done supersedes its ref;
// 6. `READY`.
//
// "Carried" is read from the refs alone: a task's done commit waits while a hand-in ref (`refs/l7r/done/<feature>-<task>`, or its
// task branch) stands, which `make carry` deletes at its verified end. A carry finished by hand leaves the ref until the next `make
// builder-done` clears it, so such an entry waits a little longer than `make builder-trees` says it must - the safe side.
//
// THE OVERLAP RULE: two entries overlap where a crate or a path of one is a crate or a path of the other, or lies under it by whole
// path components (`rust/guard` holds `rust/guard/src/lib.rs`, not `rust/guardian`). An entry with no crates and no files (a
// measurement) overlaps nothing. The next entry is, among the READY ones that overlap no entry in flight, an open performance
// task's first (its `[perf]` tag or its `PERF=1` checklist, [`perf_of`]), then the queue's order; a `waits=alone` entry is skipped
// while any pool tree is held, and while one is in flight nothing else is offered. A held tree whose task the queue does not list is
// named here (`unchecked`); the ranking checks every piece of work against every held tree by the paths its entry or box line names
// ([`policy::held`]).
//
// An open performance task of an active feature that no queue line names ([`unlisted`]) is ranked with the entries. Across
// queues the pick is the scheduling policy's ([`policy::ranked`]), one rule for the Stop guard and for every gate command that hands
// work out.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_base::builder_pool::Tree;
use l7r_base::names::QUEUE_FILE;
use l7r_base::py_text::is_task;

// the lane's repair entries, offered before the queue's
pub mod repairs;
// the facts a board is computed from, and the scheduling policy that ranks every board's work
mod facts;
pub mod policy;
// the set-down hook's readings, here because its guard stands above the queue
pub mod readings;
// the performance tag, below the facts and the readings
pub mod perf;
// the branch refs, below the facts, the repairs and the policy
pub mod branches;
// the open features no queue or start names, walked by the policy
pub mod unqueued;
// one ranking's repeated reads, kept for its length
pub mod memo;
// a GM wait, held only by an open GM question
pub mod gm;
// a wait on a lane condition, which the tool checks
pub mod lane;
// a wait on another feature's task, and the flags on an entry
mod elsewhere;
mod flags;
// a task line's own waits, added to its queue line's
mod lined;
// the start at `staging`'s tip, asked by the ranking as by the handout
pub mod staging_start;
// the queryable task index: a feature's spec facts, kept by its generation
pub mod task_index;
pub use facts::{facts, filed_in, Reads};
use facts::{key_of, perf_of};
pub use flags::{flag, flagged};

// The settled count of builders at once, which the pool is kept at unless `L7R_BUILDERS` or a recorded count says otherwise. A GUESS
// and a knob: four trees at once were seen to fit the machine's memory and CPU, and nothing yet says that they finish work faster
// than three or five.
// PROCESS: `MEASURED_MAX_BUILDERS`
pub const BUILDERS: usize = 4;
// The kinds a queue line may name, as `make builder-brief` takes them.
pub const KINDS: [&str; 4] = ["fix", "measurement", "build-half", "closing-half"];
// What a `waits=session` entry waits on, as `make queue` lists it.
pub const SESSION: &str =
    "the coordinating session (waits=session: it runs this itself, never a builder)";

const SHAPE: &str = "<task[,task]> <kind> [jobs=<1-3>] [measures=<n>] [load=1] crates=<dir,dir|-> files=<path,prefix|-> [procedure=<name>] [waits=<T<n>,<feature>:T<n>,GM[:<f>#<row>],lane:<batch|repair>,alone,session>] [note=<the rest of the line>]";
const EMPTY: &str = "the queue is empty: each entry is landed, built or in flight";

// One entry: a dispatch of `tasks` as `kind`.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "load, gm, alone and session are four independent words of a queue line, each read alone; 470 T72's session made the fourth"
)]
pub struct Entry {
    // Its line in the file, from 1.
    pub line: usize,
    pub tasks: Vec<String>,
    pub kind: String,
    // `JOBS=`, `MEASURES=` and `LOAD=1` of its brief; empty and false where the line names none.
    pub jobs: String,
    pub measures: String,
    pub load: bool,
    // The crate directories and the files or path prefixes it is expected to change, no trailing slash.
    pub crates: Vec<String>,
    pub files: Vec<String>,
    // The tasks that must be done first: `T<n>` of the line's own feature, or `<feature>:T<n>`.
    pub waits: Vec<String>,
    // It waits on a decision of the GM's: the open question `gm_row` names (`<feature>#<row>`), or with none one naming its task.
    pub gm: bool,
    pub gm_row: String,
    // It waits on the lane: each batch or repair id whose batch must land first ([`lane`]).
    pub lane: Vec<String>,
    // It runs with no other task in flight.
    pub alone: bool,
    // The coordinating session runs it itself, never a builder: it waits on [`SESSION`] until the word is edited out.
    pub session: bool,
    // The procedure its task's line names (`[procedure: <name>]`, [`l7r_records::procedure`]), copied by `make queue-add`; empty for the
    // default.
    #[serde(default)]
    pub procedure: String,
    pub note: String,
    // ITS NAME AMONG ITS FIRST TASK'S LINES, from 1: `make builder-brief ENTRY=` records it and `make builder-done` writes it on its
    // `done` line, so an entry is built when a done line names it. Stable while lines stay until their task lands; a bundle is named
    // by its first task, as `make builder-done`'s `T=` names it first.
    pub ordinal: usize,
}

// A field's comma-separated list, `-` and nothing both none, a path's trailing slash dropped.
fn list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(|p| p.trim_end_matches('/'))
        .filter(|p| !p.is_empty() && *p != "-")
        .map(str::to_owned)
        .collect()
}

fn or_none(items: &[String]) -> String {
    if items.is_empty() {
        "-".to_owned()
    } else {
        items.join(",")
    }
}

impl Entry {
    // Its tasks as a command names them: `T313`, a bundle `T313,T395`.
    #[must_use]
    pub fn name(&self) -> String {
        self.tasks.join(",")
    }

    // The entry as its line of the file.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = format!("{} {}", self.name(), self.kind);
        for (key, value) in [("jobs", &self.jobs), ("measures", &self.measures)] {
            if !value.is_empty() {
                let _ = write!(out, " {key}={value}");
            }
        }
        if self.load {
            out.push_str(" load=1");
        }
        let _ = write!(
            out,
            " crates={} files={}",
            or_none(&self.crates),
            or_none(&self.files)
        );
        if !self.procedure.is_empty() {
            let _ = write!(out, " procedure={}", self.procedure);
        }
        let mut waits = self.waits.clone();
        waits.extend(gm::word(self));
        waits.extend(lane::words(self));
        waits.extend(self.alone.then(|| "alone".to_owned()));
        waits.extend(self.session.then(|| "session".to_owned()));
        if !waits.is_empty() {
            let _ = write!(out, " waits={}", waits.join(","));
        }
        if !self.note.is_empty() {
            let _ = write!(out, " note={}", self.note);
        }
        out
    }

    // The command that hands it out, for the feature keyed `key`.
    #[must_use]
    pub fn command(&self, key: &str) -> String {
        let mut out = format!(
            "make builder-brief T={} F={key} KIND={}",
            self.name(),
            self.kind
        );
        for (name, value) in [("JOBS", &self.jobs), ("MEASURES", &self.measures)] {
            if !value.is_empty() {
                let _ = write!(out, " {name}={value}");
            }
        }
        if !self.crates.is_empty() {
            let _ = write!(out, " CRATE=\"{}\"", self.crates.join(" "));
        }
        if self.load {
            out.push_str(" LOAD=1");
        }
        let _ = write!(out, " ENTRY={}", self.ordinal);
        out
    }

    fn paths(&self) -> impl Iterator<Item = &String> {
        self.crates.iter().chain(&self.files)
    }
}

// One line as an entry, or why it is none.
fn entry(line: usize, raw: &str) -> Result<Entry, String> {
    let flat = raw.replace('\t', " ");
    let (head, note) = flat.split_once(" note=").unwrap_or((&flat, ""));
    let words: Vec<&str> = head.split_whitespace().collect();
    if words.len() < 3 {
        return Err(format!(
            "{} field(s) found, at least 3 expected ({SHAPE})",
            words.len()
        ));
    }
    let tasks = list(words[0]);
    if tasks.is_empty() || !tasks.iter().all(|t| is_task(t)) {
        return Err(format!(
            "`{}` is no task or bundle (T<n>, or T<n>,T<m>)",
            words[0]
        ));
    }
    if !KINDS.contains(&words[1]) {
        return Err(format!("`{}` is no kind ({})", words[1], KINDS.join(", ")));
    }
    let mut e = Entry {
        line,
        tasks,
        kind: words[1].to_owned(),
        note: note.trim().to_owned(),
        ..Entry::default()
    };
    let mut seen = BTreeSet::new();
    for word in &words[2..] {
        let Some((key, value)) = word.split_once('=') else {
            return Err(format!("`{word}` is no key=value field ({SHAPE})"));
        };
        if !seen.insert(key) {
            return Err(format!("`{key}=` is given twice"));
        }
        let waits = list(value);
        match key {
            "jobs" if matches!(value, "1" | "2" | "3") => value.clone_into(&mut e.jobs),
            "measures" if value.parse::<usize>().is_ok() => value.clone_into(&mut e.measures),
            "load" if value == "1" => e.load = true,
            "crates" => e.crates = waits,
            "files" => e.files = waits,
            "procedure" if l7r_records::procedure::is_name(value) => {
                value.clone_into(&mut e.procedure);
            }
            "waits"
                if waits.iter().all(|t| {
                    is_task(t)
                        || elsewhere::qualified(t).is_some()
                        || gm::is_word(t)
                        || lane::is_word(t)
                        || matches!(t.as_str(), "alone" | "session")
                }) =>
            {
                (e.gm, e.gm_row) = gm::of(&waits);
                e.lane = lane::of(&waits);
                e.alone = waits.iter().any(|t| t == "alone");
                e.session = waits.iter().any(|t| t == "session");
                e.waits = waits
                    .into_iter()
                    .filter(|t| is_task(t) || elsewhere::qualified(t).is_some())
                    .collect();
            }
            _ => return Err(format!("`{word}` is no field of an entry ({SHAPE})")),
        }
    }
    if !seen.contains("crates") && !seen.contains("files") {
        return Err("it names neither crates= nor files= (`-` says none)".to_owned());
    }
    if e.kind == "measurement" && e.measures.is_empty() {
        return Err("a measurement names measures=<the things measured>, which make builder-brief sizes it by".to_owned());
    }
    Ok(e)
}

// The queue's entries in order.
//
// # Errors
// Every malformed line, one line each: `queue.txt line <n>: <why>: <the line>`.
pub fn parse(text: &str) -> Result<Vec<Entry>, String> {
    let (mut entries, mut errors) = (Vec::new(), Vec::new());
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match entry(i + 1, line) {
            Ok(mut e) => {
                let first = &e.tasks[0];
                e.ordinal = 1 + entries
                    .iter()
                    .filter(|o: &&Entry| o.tasks.contains(first))
                    .count();
                entries.push(e);
            }
            Err(why) => errors.push(format!("{QUEUE_FILE} line {}: {why}: {line}", i + 1)),
        }
    }
    if errors.is_empty() {
        Ok(entries)
    } else {
        Err(errors.join("\n"))
    }
}

// The path two entries share (the module's overlap rule), the shorter of the pair; none where they share none.
#[must_use]
pub fn overlap(a: &Entry, b: &Entry) -> Option<String> {
    let under = |p: &str, q: &str| p == q || q.strip_prefix(p).is_some_and(|r| r.starts_with('/'));
    a.paths().find_map(|p| {
        let q = b.paths().find(|q| under(p, q) || under(q, p))?;
        Some(if q.len() < p.len() { q } else { p }.clone())
    })
}

// An entry's state (the module's doc).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum State {
    Landed,
    // Its done commit is made; the words say whether the carry or the landing is owed.
    Built(String),
    // The pool tree held for it.
    InFlight(PathBuf),
    // What it waits on.
    Waiting(String),
    Ready,
}

// What the states are computed from, for the feature keyed `key`.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Facts {
    pub key: String,
    // The tasks whose boxes are ticked.
    pub ticked: BTreeSet<String>,
    // PROCESS: TASK_TICK_BRANCH.waits_read_develop
    // THE BOXES A WAIT READS: the tasks ticked on `develop` where hand-ins go to `staging` (the knob `hand-in-base` at `staged`),
    // `ticked` elsewhere - a `waits=` on a task ticked on `staging` alone (handed in, not promoted) is not met by its box. Filled by
    // [`board`] where an entry waits ([`facts::promoted`]).
    #[serde(default)]
    pub promoted: BTreeSet<String>,
    // Every held tree of the clone's pool, whatever feature holds it.
    pub held: Vec<Tree>,
    // The done lines of the pool's log that name no entry, counted for each task.
    pub dones: BTreeMap<String, usize>,
    // THE DONE LINES OF A BUILD HALF NAMING NO ENTRY, counted for each task, a part of `dones`: a build half run with no queue line
    // (the run list's unlisted work) ends only build-half entries ([`through`]), never its closing half's.
    #[serde(default)]
    pub halves: BTreeMap<String, usize>,
    // The done lines that name an entry: their tasks, as `make builder-done`'s `T=` named them, and the entry's ordinal.
    pub named: Vec<(Vec<String>, usize)>,
    // The tasks with a done commit not yet carried.
    pub uncarried: BTreeSet<String>,
    // The tasks whose newest hand-in the lane's log reads EJECTED, with the repair it names: never "carried" for a `waits=` on it,
    // whatever its refs say.
    pub ejected: BTreeMap<String, String>,
    // THE BOXES AN EJECTED CHANGE FILED: each task an ejected hand-in's commit added to `tasks.md`, with the ejected task it waits on
    // as if its line said `waits=`, until that task's repair is on `develop`.
    pub filed: BTreeMap<String, String>,
    // Each open box of `tasks.md`: its id and the rest of its line.
    pub open: BTreeMap<String, String>,
    // THE WAITED-ON TASKS HANDED IN, NOT LANDED: each task some entry's `waits=` names, not in `promoted`, whose last done commit is
    // not on the start base (`develop` or origin/main, by [`Facts::develop`]), with that commit - filled by [`board`] before the states
    // ([`facts::unlanded`]).
    pub unlanded: BTreeMap<String, String>,
    // A BUILDER'S TREE STARTS AT `develop`'s TIP (the knob `start-base` at `develop`, [`facts::develop_start`]): a waited-on hand-in
    // `develop` holds meets its wait, and an unmet one is named "not yet on develop" - filled by [`board`].
    pub develop: bool,
    // THE WAITS MET ON `staging`: by each entry's line, its waited-on tasks whose unlanded done commit `staging` holds, where the
    // entry's handout starts at `staging`'s tip ([`staging_start::staging_start`] gives a reason) - the tree it starts from holds them,
    // the test `make builder-brief` applies. Every other entry's staging-only commit still waits. Filled by [`board`]
    // ([`facts::staging_met`]).
    pub staged: BTreeMap<usize, BTreeSet<String>>,
    // THE WAITED-ON TASKS THE FEATURE LACKS: each task some entry's `waits=` names with no box, open or ticked, in the feature's
    // `tasks.md` or `tasks-done.md` - waited on, named so, never met: a bare `waits=` id is the line's own feature's.
    pub unboxed: BTreeSet<String>,
    // The open tasks of READY entries that are performance work, filled by [`board`] before [`next`].
    pub perf: BTreeSet<String>,
    // Each GM wait's open question by its entry's line, none where none holds it ([`gm::all`]).
    pub gm_asked: BTreeMap<usize, Option<String>>,
    // Each lane wait's batch and its state by its id, none where the lane's log forms no such batch ([`lane::all`]).
    pub lane: BTreeMap<String, lane::Resolved>,
    // EACH ENTRY HELD BY A TASK LINE'S DAY-AFTER CLAUSE STILL WITHIN ITS DAY, by its line ([`lined::days`]).
    #[serde(default)]
    pub days: BTreeMap<usize, Vec<String>>,
    // EACH QUALIFIED WAIT ON ANOTHER FEATURE'S TASK NOT MET, with why ([`elsewhere::all`]): one resolving to this feature is read as its
    // bare id.
    #[serde(default)]
    pub elsewhere: BTreeMap<String, String>,
}

// HOW FAR EACH TASK'S ENTRIES ARE ENDED: a done line naming its entry ends that entry and every earlier entry of its tasks - the
// entry's ordinal among each task's lines, the larger of that and the count - so two runs for one entry end it once, and one run
// that names a later half ends the halves before it. A done line naming none, or an entry the queue no longer holds, counts one
// entry. The larger, not the sum: a successor briefed with no `ENTRY=` after one that named it ends no further entry, so the queue
// offers an entry again, which is seen, rather than skip one, which is not.
//
// A BUILD HALF'S DONE LINE NAMING NONE ends no more of a task's entries than the queue holds build halves of it. A build half can
// run from the run list with no queue line; counted plainly, its done line would end the closing half queued after it, which would
// then read `built` and never be briefed, and every task waiting on it would stand still.
fn through(entries: &[Entry], f: &Facts) -> BTreeMap<String, usize> {
    let mut count = f.dones.clone();
    for (t, h) in &f.halves {
        let builds = entries
            .iter()
            .filter(|e| e.kind == "build-half" && e.tasks.contains(t))
            .count();
        if let Some(c) = count.get_mut(t) {
            *c -= h - (*h).min(builds);
        }
    }
    let mut named: BTreeMap<String, usize> = BTreeMap::new();
    for (tasks, k) in &f.named {
        let first = &tasks[0];
        let found = entries
            .iter()
            .enumerate()
            .filter(|(_, e)| e.tasks.contains(first))
            .nth(k.saturating_sub(1));
        let Some((i, e)) = found else {
            for t in tasks {
                *count.entry(t.clone()).or_default() += 1;
            }
            continue;
        };
        for t in &e.tasks {
            let ord = entries[..=i].iter().filter(|o| o.tasks.contains(t)).count();
            let at = named.entry(t.clone()).or_default();
            *at = (*at).max(ord);
        }
    }
    for (t, k) in named {
        let at = count.entry(t).or_default();
        *at = (*at).max(k);
    }
    count
}

fn state(
    e: &Entry,
    f: &Facts,
    ended: &BTreeMap<String, usize>,
    seen: &BTreeMap<&str, usize>,
    open: &BTreeMap<&str, usize>,
) -> State {
    let done = |t: &String| ended.get(t).copied().unwrap_or(0);
    if e.tasks.iter().all(|t| f.ticked.contains(t)) {
        return State::Landed;
    }
    let owed = e.tasks.iter().find(|t| f.uncarried.contains(*t));
    if e.tasks.iter().all(|t| done(t) >= seen[t.as_str()]) {
        return State::Built(owed.map_or_else(
            || "carried, its landing owed".to_owned(),
            |t| format!("the carry of {t}'s done commit owed"),
        ));
    }
    let earlier = e
        .tasks
        .iter()
        .find_map(|t| Some((t, open.get(t.as_str())?)));
    if let Some((t, line)) = earlier {
        return State::Waiting(format!("{t}'s earlier entry, line {line}"));
    }
    let holds = |h: &&Tree| h.feature == f.key && h.tasks.iter().any(|t| e.tasks.contains(t));
    if let Some(tree) = f.held.iter().find(holds) {
        return State::InFlight(tree.tree.clone());
    }
    // its own tasks' uncarried done commits do not hold it: its handout builds on them; a `waits=` task's do
    let staged = |t: &String| f.staged.get(&e.line).is_some_and(|s| s.contains(t));
    let waits = |t: &&String| {
        if elsewhere::qualified(t).is_some() {
            return f.elsewhere.contains_key(*t) && !staged(t); // another feature's task
        }
        !f.promoted.contains(*t)
            && (done(t) == 0
                || f.uncarried.contains(*t)
                || f.ejected.contains_key(*t)
                || (f.unlanded.contains_key(*t) && !staged(t))
                || f.unboxed.contains(*t))
    };
    // the words a wait is named by; one handed in and not yet on the start base is named with its done commit
    let named = |t: &String| {
        match f.unlanded.get(t) {
        _ if f.elsewhere.contains_key(t) => f.elsewhere[t].clone(),
        // no box of its feature's: never met, never read as another feature's task of that number
        _ if f.unboxed.contains(t) => format!(
            "{t} (no box of {k}'s: a waits= task is its own feature's - file it with make task-add F={k}, or name the task meant)",
            k = f.key
        ),
        // ticked on staging alone: handed in, its promotion owed
        _ if f.ticked.contains(t) => format!("{t} (ticked on staging, not yet promoted to develop)"),
        Some(c) => not_on(t, c, f.develop),
        None => t.clone(),
    }
    };
    let mut on: Vec<String> = e.waits.iter().filter(waits).map(named).collect();
    // a box an ejected change filed waits on the ejected task, named with why
    let filed = e.tasks.iter().filter_map(|t| f.filed.get(t)).filter(|x| {
        !on.iter()
            .any(|o| o == *x || o.starts_with(&format!("{x} (")))
    });
    let filed: Vec<String> = filed
        .map(|x| {
            format!("{x} (ejected; its change filed this box - until its repair is on develop)")
        })
        .collect();
    on.extend(filed);
    on.extend(gm::waits(e, f));
    on.extend(lane::waits(e, f));
    on.extend(lined::day_waits(e, f));
    on.extend(e.session.then(|| SESSION.to_owned()));
    if on.is_empty() {
        State::Ready
    } else {
        State::Waiting(on.join(", "))
    }
}

// The wait on `t`, handed in as `commit`, which the start base does not hold yet.
fn not_on(t: &str, commit: &str, develop: bool) -> String {
    let base = if develop { "develop" } else { "origin/main" };
    let short = commit.get(..10).unwrap_or(commit);
    format!("{t} (its done commit {short} not yet on {base})")
}

// Each entry's state, in the queue's order.
#[must_use]
pub fn states(entries: &[Entry], f: &Facts) -> Vec<State> {
    // how many entries so far name a task, and the line of a task's first entry that is not yet built
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    let mut open: BTreeMap<&str, usize> = BTreeMap::new();
    let ended = through(entries, f);
    let mut out = Vec::new();
    for e in entries {
        for t in &e.tasks {
            *seen.entry(t).or_default() += 1;
        }
        let state = state(e, f, &ended, &seen, &open);
        if !matches!(state, State::Landed | State::Built(_)) {
            for t in &e.tasks {
                open.entry(t).or_insert(e.line);
            }
        }
        out.push(state);
    }
    out
}

// The entry to hand out next.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Next {
    // The READY entry that overlaps nothing in flight, an open performance task's first, by its index.
    pub pick: Option<usize>,
    // Each READY entry passed over before it, with why.
    pub skipped: Vec<(usize, String)>,
    // The holders of the trees held for a task the queue does not list: their files are unknown, and they hold nothing back.
    pub unchecked: Vec<String>,
    // Why there is no pick; empty where there is one.
    pub none: String,
    // The pick is an open performance task's entry.
    pub perf: bool,
    // Every READY entry that overlaps nothing in flight (`alone` kept), in the queue's order: what [`policy::ranked`] ranks.
    pub free: Vec<usize>,
    // Every READY entry a task in flight holds back, with why, those after the pick too: the run list says why it passed one over.
    #[serde(default)]
    pub clashing: Vec<(usize, String)>,
}

// The next entry of `entries`, whose states are `states` (the module's overlap rule).
#[must_use]
pub fn next(entries: &[Entry], states: &[State], f: &Facts) -> Next {
    let flying: Vec<&Entry> = entries
        .iter()
        .zip(states)
        .filter(|(_, s)| matches!(s, State::InFlight(_)))
        .map(|(e, _)| e)
        .collect();
    let listed = |h: &&Tree| {
        let names = |e: &&Entry| h.tasks.iter().any(|t| e.tasks.contains(t));
        h.feature == f.key && flying.iter().any(names)
    };
    let unchecked = f
        .held
        .iter()
        .filter(|h| !listed(h))
        .map(Tree::holder)
        .collect();
    let lone = flying.iter().find(|e| e.alone);
    let (mut free, mut skipped) = (Vec::new(), Vec::new());
    for (i, e) in entries.iter().enumerate() {
        if states[i] != State::Ready {
            continue;
        }
        let why = if let Some(l) = lone {
            Some(format!("{} runs alone", l.name()))
        } else if e.alone && !f.held.is_empty() {
            Some(format!(
                "it runs alone, and {} tree(s) are held",
                f.held.len()
            ))
        } else {
            let clash = |o: &&Entry| {
                Some(format!(
                    "it overlaps {} in flight at {}",
                    o.name(),
                    overlap(e, o)?
                ))
            };
            flying.iter().find_map(clash)
        };
        match why {
            Some(w) => skipped.push((i, w)),
            None => free.push(i),
        }
    }
    // kept whole, before the cut at the pick
    let clashing = skipped.clone();
    // an open performance task's entry first, then the queue's order within each class
    let is_perf = |i: &&usize| entries[**i].tasks.iter().any(|t| f.perf.contains(t));
    let perf = free.iter().find(is_perf).copied();
    let pick = perf.or_else(|| free.first().copied());
    if let Some(p) = perf {
        let e = &entries[p];
        let why = format!(
            "{} (line {}) is performance work, offered first (FR-013)",
            e.name(),
            e.line
        );
        skipped.extend(
            free.iter()
                .take_while(|i| **i != p)
                .map(|i| (*i, why.clone())),
        );
        skipped.sort_by_key(|(i, _)| *i);
    }
    // what follows the pick is never passed over: it is only later in the queue
    skipped.retain(|(i, _)| pick.is_none_or(|p| *i < p));
    let waiting: Vec<String> = entries
        .iter()
        .zip(states)
        .filter_map(|(e, s)| match s {
            State::Waiting(on) => Some(format!("{} on {on}", e.name())),
            _ => None,
        })
        .collect();
    let none = if pick.is_some() {
        String::new()
    } else if !skipped.is_empty() {
        "every READY entry is held back by a task in flight".to_owned()
    } else if waiting.is_empty() {
        EMPTY.to_owned()
    } else {
        format!("every open entry waits: {}", waiting.join("; "))
    };
    Next {
        pick,
        perf: perf.is_some(),
        skipped,
        unchecked,
        none,
        free,
        clashing,
    }
}

// The feature directories of `clone` that hold a queue, in number order.
#[must_use]
pub fn queues(clone: &Path) -> Vec<PathBuf> {
    let mut dirs = l7r_records::features::spec_dir::all(clone);
    dirs.retain(|d| d.join(QUEUE_FILE).is_file());
    dirs
}

// A feature's queue as it stands: its entries, each one's state, the facts they were computed from and the next entry.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Board {
    pub key: String,
    pub entries: Vec<Entry>,
    pub states: Vec<State>,
    pub facts: Facts,
    pub next: Next,
}

// The queue of the feature at `dir`, read and computed.
//
// # Errors
// The file cannot be read, or holds a malformed line ([`parse`]'s error, each line under the file's path).
pub fn board(clone: &Path, common: &Path, dir: &Path, trees: &[Tree]) -> Result<Board, String> {
    board_in(clone, dir, trees, &facts::Reads::of(clone, common))
}

// [`board`] over a ranking's shared reads ([`facts::Reads`]).
//
// # Errors
// [`board`]'s.
pub fn board_in(
    clone: &Path,
    dir: &Path,
    trees: &[Tree],
    reads: &facts::Reads,
) -> Result<Board, String> {
    let path = dir.join(QUEUE_FILE);
    let at = path
        .strip_prefix(clone)
        .unwrap_or(&path)
        .display()
        .to_string();
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{at}: {e}"))?;
    let entries = parse(&text)
        .map_err(|e| e.replace(&format!("{QUEUE_FILE} line "), &format!("{at} line ")))?;
    let mut facts = facts::facts_in(clone, dir, trees, reads);
    // each entry waits on its tasks' own lines too, added to its `waits=`
    let waiting = lined::joined(&entries, &facts);
    // a qualified wait resolved through the task map: its own feature's read as its bare id, another's by that feature's own box
    let waiting = elsewhere::resolved(clone, &facts.key, waiting);
    // a wait reads its task's box on develop; "no box" is said only where staging holds none either
    let any = waiting.iter().any(|e| !e.waits.is_empty());
    facts.promoted = facts::promoted(clone, dir, &facts.ticked, any);
    let waited: BTreeSet<String> = waiting
        .iter()
        .flat_map(|e| &e.waits)
        .filter(|t| !facts.promoted.contains(*t) && elsewhere::qualified(t).is_none())
        .cloned()
        .collect();
    facts.develop = facts::develop_start(clone);
    facts.unlanded = facts::unlanded(clone, reads, &facts.key, &waited, facts.develop);
    let others = elsewhere::all(clone, trees, reads, &waiting, facts.develop);
    facts.elsewhere = others.why;
    facts.unlanded.extend(others.unlanded);
    facts.staged = facts::staging_met(clone, &facts.key, &waiting, &facts.unlanded, facts.develop);
    facts.unboxed = waited
        .into_iter()
        .filter(|t| !facts.open.contains_key(t) && !facts.ticked.contains(t))
        .collect();
    facts.gm_asked = gm::all(clone, &facts.key, &entries);
    facts.lane = lane::all(reads, &entries);
    facts.days = lined::days(clone, dir, &facts, &entries);
    let states = states(&waiting, &facts);
    facts.perf = perf_of(dir, &entries, &states, &facts);
    let next = next(&entries, &states, &facts);
    Ok(Board {
        key: facts.key.clone(),
        entries,
        states,
        facts,
        next,
    })
}

// AN OPEN TASK NO QUEUE LINE NAMES, with a command: from [`unlisted`] the one that writes its line, since an entry needs its crates
// and files, which only its author can write; in [`Idle::unlisted`] the one that hands it out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unlisted {
    // The task as a reader names it: `451 T341`.
    pub tasks: String,
    // The kind its line is written with: `measurement` where its task line implies one, `build-half` where
    // [`l7r_lane::builder_brief::mechanism`] reads a new command or guard in it - the test by which `make builder-brief` refuses
    // `KIND=fix` - and `fix` otherwise; in [`Idle::unlisted`] also `tick`.
    pub kind: String,
    // As [`unlisted`] writes it, `make queue-add F=<key> T=<task> KIND=<kind>`, a measurement's
    // `MEASURES=<n>` after it, which runs as printed (crates=- files=-); CRATE=,
    // FILES= and WAITS= are added where the task line names them, and a line with `waits=` is what quiets a task that waits.
    pub command: String,
}

// The tasks some line of the queue at `dir` names, any state; none where it holds no file, and `None` where its file cannot be
// parsed (another feature's file of that name - a page session's - says nothing of the tasks it lists, so its tasks are not named).
fn listed_in(dir: &Path) -> Option<BTreeSet<String>> {
    let Ok(text) = std::fs::read_to_string(dir.join(QUEUE_FILE)) else {
        return Some(BTreeSet::new());
    };
    let entries = parse(&text).ok()?;
    Some(entries.into_iter().flat_map(|e| e.tasks).collect())
}

// Every open performance task of every active feature ([`crate::builder_queue::readings::open_performance`], the feature keyed
// `prefer` first) that no line of its feature's queue names. A log that cannot be read names none: the Stop guard is never held on
// it.
#[must_use]
pub fn unlisted(clone: &Path, common: &Path, prefer: &str) -> Vec<Unlisted> {
    let first = Some(prefer).filter(|p| !p.is_empty()).and_then(|p| {
        l7r_records::features::spec_dir::matching(clone, p)
            .first()
            .map(|d| l7r_records::features::spec_dir::name(d))
    });
    let open =
        crate::builder_queue::readings::open_performance(clone, common, &first.unwrap_or_default());
    let known = policy::unpromoted::known_here(clone); // a make target already handed in is no new mechanism
    let mut lines: BTreeMap<String, Option<BTreeSet<String>>> = BTreeMap::new();
    let mut out = Vec::new();
    for t in open.unwrap_or_default() {
        let listed = lines
            .entry(t.feature.clone())
            .or_insert_with(|| listed_in(&l7r_records::features::spec_dir::dir(clone, &t.feature)));
        if listed.as_ref().is_none_or(|l| l.contains(&t.id)) {
            continue;
        }
        let key = key_of(Path::new(&t.feature));
        let line = format!("- [ ] {} {}", t.id, t.title);
        // a line that implies a measurement is queued KIND=measurement with its MEASURES=, as the policy's brief names it
        let (kind, measures) = match l7r_lane::builder_brief::measurement(&line) {
            Some(n) => ("measurement", format!(" MEASURES={n}")),
            // PROCESS: BUILDER_BRIEF_FROM_TOOLING.mechanism_split
            None if l7r_lane::builder_brief::mechanism(&line, &known).is_some() => {
                ("build-half", String::new())
            }
            None => ("fix", String::new()),
        };
        out.push(Unlisted {
            tasks: format!("{key} {}", t.id),
            kind: kind.to_owned(),
            command: format!("make queue-add F={key} T={} KIND={kind}{measures}", t.id),
        });
    }
    out
}

// The settled builder count of the clone holding `at`: `L7R_BUILDERS`, else the count recorded there ([`recorded`]), else
// [`BUILDERS`] - the last two lowered to the count the clone's sampler stepped to while another container is busy
// (`l7r_lane::builder_auto`), never raised past it; the pool's cap and the sweep's warm trees read [`recorded`] unlowered.
#[must_use]
pub fn builders(at: Option<&Path>) -> usize {
    if let Ok(n) = l7r_base::env::var("L7R_BUILDERS").parse() {
        return n;
    }
    let stepped = at
        .and_then(l7r_base::layout::common_dir)
        .and_then(|c| l7r_lane::builder_auto::read(&c));
    l7r_lane::builder_auto::within(recorded(at, BUILDERS), stepped)
}

// The count recorded in the clone holding `at` (`make builders-set`, `l7r_lane::tiers::builders_at`), else `default`: a record, not
// an environment knob, because a running session cannot change its hooks' environment.
#[must_use]
pub fn recorded(at: Option<&Path>, default: usize) -> usize {
    at.and_then(l7r_lane::tiers::builders_at).unwrap_or(default)
}

// A pool tree standing idle: the tree (an empty path where the pool would make a new one), the entry or repair that would fill it and
// its command (both empty where the pick is a task no queue line names), and in that case the task, with the unlisted ones after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Idle {
    pub tree: PathBuf,
    // The entry as a reader names it: `451 T313`.
    pub tasks: String,
    pub command: String,
    // [`flagged`]'s lines under the command, two spaces before each: the command is a fix `make builder-brief` refuses, or its wait
    // is misnamed; empty where neither is so.
    pub flag: String,
    // Why the policy ranks the entry where it stands, its feature left to [`Idle::tasks`] ([`policy::Ranked::short`]).
    pub why: String,
    // Where the pick is a task no queue line names: it, then the other unlisted tasks the policy ranks above every entry, best first,
    // each with the command that hands it out.
    pub unlisted: Vec<Unlisted>,
    // The work the policy ranks after the pick, by name, at most the builder count: what the next free trees would be offered, which
    // the pool-idle Stop's standing escape compares - a tree freed over the same pick and the same next is no new decision.
    pub next: Vec<String>,
    // The pick the Stop names (the first unlisted task, else the entry or repair) as the handout reads it - its feature, tasks, a
    // measurement or a lane repair - so the pool-idle Stop asks the handout's own refusal of it (`crate::handout::refusal`).
    pub pick: crate::handout::Pick,
    // The work the policy ranks above the pick that the handout refuses ([`idle_walk_in`]), best first, by name with the refusal as its
    // caller says it; empty where the pick is the ranking's first.
    pub passed: Vec<(String, String)>,
    // The repairs the lane owes a tree now that the pick is not (`crate::handout::owed`, each said as `Repair::name` says it, `451 T9
    // (repair r266)`), set by the pool-idle Stop so its block offers the `SCHED_OK` line naming their ids; empty elsewhere.
    pub owed: Vec<String>,
}

// What [`idle`] finds.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::large_enum_variant,
    reason = "one verdict a Stop or a command, never stored in bulk; boxing would change every caller's pattern"
)]
pub enum Verdict {
    Quiet,
    // A queue that cannot be read: said, never held.
    Unread(String),
    Idle(Idle),
}

// THE GIT COMMON DIRECTORY OF THE TREE `clone`, where the pool's registry, its log and the lane's log are: the main checkout holds
// it as its own `.git` directory; a worktree holds a `.git` FILE, resolved by [`l7r_base::layout::common_dir`]. A tree with no
// `.git` of its own is never resolved upward, where a scratch directory would reach whatever repository holds it: `<clone>/.git`.
pub(crate) fn common_of(clone: &Path) -> PathBuf {
    memo::kept("common", clone, || {
        let own = clone.join(".git");
        if own.is_file() {
            l7r_base::layout::common_dir(clone).unwrap_or(own)
        } else {
            own
        }
    })
}

mod idle;
pub mod light;
pub use idle::{
    fix_room, held_at, idle, idle_past, idle_past_in, idle_walk_in, runner_walk_in, served, Served,
    Walk,
};

mod remember;
use remember::named;

#[cfg(test)]
mod tests;
