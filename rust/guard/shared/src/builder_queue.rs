// PROCESS: `POOL_TREES_KEPT_BUSY.queue_file`
// PROCESS: `POOL_TREES_KEPT_BUSY.ready_entry`
// THE BUILDERS' QUEUE, AS A FILE CODE READS (feature 451 T313, with T395 and the first half of T297; the GM, 2026-11-26: "what you
// are doing sounds like something that we want our tooling to actually enforce. Because otherwise you just have to remember to keep
// our tasks in flight"). Measured 2026-11-27 (`docs/records/measurements/2026-11-27/tree-idle/results.md`): the three warm pool trees stood
// idle 336 of 1,440 tree-minutes (23%) with the queue never short - the queue was prose (`queue.md`), so no code could name the
// next task. Here: the file's one format ([`parse`]), each entry's state computed and never typed ([`states`]), the overlap of two
// entries' files ([`overlap`], T297), the next entry to hand out ([`next`]) and the one rule the Stop guard asks ([`idle`]). The
// gate lists and writes it (`rust/gate/crates/task/src/builder_queue.rs`: `make queue`, `make queue-add`, `make builder-next`,
// `make builder-done`'s last block); the guard reads it (`rust/guard/src/guards/pool_idle_hooks.rs`).
//
// THE FILE is `specs/<feature>/queue.txt`, ONE ENTRY A LINE IN THE ORDER TO HAND OUT, a `#` line a comment:
//
// ```text
// <task[,task]> <kind> [jobs=<1-3>] [measures=<n>] [load=1] crates=<dir,dir|-> files=<path,prefix|-> [procedure=<name>] [waits=<T<n>,<feature>:T<n>,GM[:<f>#<row>],lane:<batch|repair>,alone,session>] [note=<the rest of the line>]
// ```
//
// WHY THIS FORM AND NOT TAB-SEPARATED COLUMNS OR A FENCED BLOCK OF `queue.md`: a tab is the hand edit's hazard - it cannot be seen,
// an editor may write spaces for it, and a row of nine columns one cell short reads as another row. Here only the two words every
// entry has are placed by position (what `make builder-brief` takes as `T=` and `KIND=`); every other field is named, in any order,
// split on any whitespace, so a missing or misspelled field is refused by its name and line. A file of its own, because a fence in
// prose can be broken by an edit of the prose, and the prose queue went stale beside its own entries (2026-11-26, 20:10 UTC).
//
// AN ENTRY IS ONE DISPATCH, and READY means `make builder-brief` will take it. Its state, the first that holds:
//
// 1. `landed` - each of its tasks' boxes is ticked in the clone's `tasks.md` or archived in its `tasks-done.md`;
// 2. `built` - a `done` line of the pool's log (`make builder-done`) NAMES this entry or a later one of its tasks (`"entry": k`,
//    the entry's ordinal among its first task's lines, which `make builder-next` prints as `ENTRY=k` and `make builder-brief` logs
//    beside the take; 451 T313's review, round 1): so two runs for one entry end it once, and a kept tree's one run ends the halves
//    through the one it names. A done line naming none (written before this, or a tree briefed without `ENTRY=`) counts, as it
//    did: each task's first entry is ended by its first such line, its second by its second. So a line STAYS IN THE FILE UNTIL ITS
//    TASK IS LANDED - removing a line renames the entries after it - and a task that needs another builder gets another line;
// 3. `waiting` on an earlier entry of one of its tasks that is not yet built (a closing half behind its build half);
// 4. `in flight` - a pool tree is held for one of its tasks;
// 5. `waiting` on a task its `waits=` names that is neither ticked (its box read on `develop` at `staged`, 486 T04) nor carried, or whose last done commit is not yet on origin/main
//    (named with it; 470 T19 - the carry onto `staging` is no landing; at `start-base` `develop` a commit `develop` holds is met,
//    being in the tree a builder starts from, 477 T61, and one `staging` holds for an entry whose handout starts at `staging`'s tip,
//    [`staging_start`], lane-259 f329), or on the GM (`waits=GM`, ended by editing the
//    word out - and only while an open GM question names it, 468 T90, [`gm`]), or on a lane batch not yet landed (`waits=lane:<batch|repair>`,
//    468 T94, [`lane`]: ended on its own when the batch, or the repair entry's batch, lands), or on the coordinating session (`waits=session`, 470 T72: a task the session runs itself - 463 T139's pause and
//    drain and T140's cutover, plan D7, every pool tree free - never READY to `make builder-next` whatever lands, listed by
//    `make queue` as the session's, ended by editing the word out), or on a task its own feature has no box for, named so (470 T37: a bare id is the line's feature's) - never on the carry of a done commit of one of its own tasks: `make builder-tree` applies that commit onto the
//    handout uncommitted and the entry's done supersedes its ref (461 T09, T48; 451 T398 made it wait);
// 6. `READY`.
//
// "Carried" is read from the refs alone: a task's done commit waits while `refs/l7r/done/<feature>-<task>` stands, which `make
// carry` deletes at its verified end. A carry finished by hand leaves the ref until the next `make builder-done` clears it, so
// such an entry waits a little longer than `make builder-trees` says it must - the safe side.
//
// THE OVERLAP RULE (T297): two entries overlap where a crate or a path of one is a crate or a path of the other, or lies under it
// by whole path components (`rust/guard` holds `rust/guard/src/lib.rs`, not `rust/guardian`). An entry with no crates and no files
// (a measurement) overlaps nothing. The next entry is, among the READY ones that overlap no entry in flight, an open performance
// task's first (FR-013 under SC-006: its `[perf]` tag or its `PERF=1` checklist, [`perf_of`]), then the queue's order; `waits=alone` is
// skipped while any pool tree is held, and while an `alone` entry is in flight nothing else is offered. A held tree whose task
// the queue does not list is named here (`unchecked`); the ranking checks every piece of work against every held tree by the paths
// its entry or box line names (470 T27, [`policy::held`]).
//
// FIRST OF ALL (451 T313's round-3 ruling, T421): an open performance task of an active feature that no queue line names
// ([`unlisted`]) is named before any entry, with the `make queue-add` that writes its line. Across queues the pick is the
// scheduling policy's ([`policy::ranked`], 461 T82; `offer`, the rule of its own it replaced, is deleted) - the Stop guard's rule
// and every gate command's that hands work out alike.
// GUARD_EDIT_OK: feature 461 T82 - offer deleted, every handout path reads policy::ranked (FR-011)
// GUARD_EDIT_OK: feature 451 T313 - a new operation, the builders' queue, which the gate lists and the pool-idle guard reads

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use crate::builder_pool::Tree;

// GUARD_EDIT_OK: feature 461 T16 - the lane's repair entries, offered before the queue's (D7)
pub mod repairs;
// GUARD_EDIT_OK: feature 461 T81 - the scheduling policy record and its one reader (FR-011)
mod facts;
pub mod policy;
// GUARD_EDIT_OK: feature 470 T16 - the open FAITHFUL features no queue or start names, walked by the policy
pub mod unqueued;
// GUARD_EDIT_OK: feature 470 T135 - one ranking's repeated reads kept for its length
pub mod memo;
// GUARD_EDIT_OK: feature 468 T90 - a GM wait held only by an open GM question
pub mod gm;
// GUARD_EDIT_OK: feature 468 T94 - a lane-condition wait the tool checks
pub mod lane;
// GUARD_EDIT_OK: feature 468 T94 - the entry flags moved out under the file-scale bar
mod elsewhere;
mod flags; // a qualified wait, read through the task map (489 T04, plan D6)
           // GUARD_EDIT_OK: feature 477 T526 - a queue line's waits add to its task line's own
mod lined;
// GUARD_EDIT_OK: feature 463 T148 - the hand-in refs (done refs and task branches) read in one place (step 9, unit B2a)
pub mod task_refs;
// GUARD_EDIT_OK: feature 468 T186 - 468 T49's staging start, moved here so the ranking asks it as the handout does
pub mod staging_start;
// GUARD_EDIT_OK: feature 477 T356 - the GM's queryable task index (477#1): a feature's spec facts kept by its generation
pub mod task_index;
pub use facts::{facts, filed_in, Reads};
use facts::{key_of, perf_of};
pub use flags::{flag, flagged};

// The queue's file, in a feature's directory.
pub const FILE: &str = "queue.txt";
// The pool's log, in the git common directory, where `make builder-done` writes a `done` line.
pub const LOG: &str = "builder-pool.log";
// Where a done commit is kept until it is carried: `refs/l7r/done/<feature>-<task>`.
pub const DONE_REFS: &str = "refs/l7r/done/";
// The settled count of builders at once, which the pool is kept at unless `L7R_BUILDERS` says otherwise. GUESS, a knob, an interim
// 4 (2026-11-28): the four trees the session ran all of 2026-11-27 and 28 by `L7R_BUILDERS=4`, which fit (the night's sampler, 02:00Z
// to 15:00Z: memory peak 59% of 10 GiB at four against 31% at three, no OOM, CPU stall 1.04 s a sample against 0.69 s) - a reading of
// resources only, not of throughput, which integration bounded that night; 461 T35 measures 3, 4 and 5 through the lane over like
// windows and sets it (the GM, 2026-11-27: "do those measurements and then settle on something for now"). Was 3, the warm trees run
// by hand on 2026-11-26 (451 T313).
// PROCESS: `MEASURED_MAX_BUILDERS`
pub const BUILDERS: usize = 4;
// A builder's kinds, as `make builder-brief` takes them.
pub const KINDS: [&str; 4] = ["fix", "measurement", "build-half", "closing-half"];
// What a `waits=session` entry waits on, as `make queue` lists it (470 T72).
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
    // The tasks that must be landed or carried first.
    pub waits: Vec<String>,
    // It waits on a decision of the GM's: the open question `gm_row` names (`<feature>#<row>`), or with none one naming its task.
    pub gm: bool,
    pub gm_row: String,
    // It waits on the lane (468 T94): each batch or repair id whose batch must land first ([`lane`]).
    pub lane: Vec<String>,
    // It runs with no other task in flight.
    pub alone: bool,
    // The coordinating session runs it itself, never a builder (470 T72): it waits on [`SESSION`] until the word is edited out.
    pub session: bool,
    // GUARD_EDIT_OK: feature 485 T02 - the procedure a task's line names, copied onto its entry (plan D1)
    // The procedure its task's line names (`[procedure: <name>]`, [`crate::procedure`]), copied by `make queue-add`; empty for the
    // default (485 T02).
    #[serde(default)]
    pub procedure: String,
    pub note: String,
    // ITS NAME AMONG ITS FIRST TASK'S LINES, from 1 (451 T313's review, round 1): `make builder-brief ENTRY=` records it and
    // `make builder-done` writes it on its `done` line, so an entry is built when a done line names it. Stable while lines stay
    // until their task lands; a bundle is named by its first task, as `make builder-done`'s `T=` names it first.
    pub ordinal: usize,
}

// GUARD_EDIT_OK: feature 477 T161 - a late note's lettered box is a task id to every reader
// A TASK ID: `T` and digits, one lowercase letter after them allowed - a late note's own box (`T07a`, the task crate's
// `tick/late.rs`). The one reading of an id: the queue's entries and boxes, `Built here:` and `Completes:` lines, and `ALSO=`. WHY
// (477 T161): each read `T` and digits alone, so 481 T07a was never ranked, `ALSO=T07a` was refused and a `Built here: T07a` line
// named nothing.
#[must_use]
pub fn is_task(word: &str) -> bool {
    word.strip_prefix('T').is_some_and(|n| {
        let digits = n
            .strip_suffix(|c: char| c.is_ascii_lowercase())
            .unwrap_or(n);
        !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
    })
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
            "procedure" if crate::procedure::is_name(value) => value.clone_into(&mut e.procedure),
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
            Err(why) => errors.push(format!("{FILE} line {}: {why}: {line}", i + 1)),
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
    // GUARD_EDIT_OK: feature 486 T04 - a wait's box read on develop (plan D6)
    // PROCESS: TASK_TICK_BRANCH.waits_read_develop
    // THE BOXES A WAIT READS (486 T04, plan D6): the tasks ticked on `develop` at `hand-in-base` `staged`, `ticked` elsewhere - a
    // `waits=` on a task ticked on `staging` alone (handed in, not promoted) is not met. Filled by [`board`] where an entry waits
    // ([`facts::promoted`]).
    #[serde(default)]
    pub promoted: BTreeSet<String>,
    // Every held tree of the clone's pool, whatever feature holds it.
    pub held: Vec<Tree>,
    // The done lines of the pool's log that name no entry (written before entries were named), counted for each task.
    pub dones: BTreeMap<String, usize>,
    // GUARD_EDIT_OK: feature 477 T538 - a build half's unentried done line ends no closing-half entry
    // THE DONE LINES OF A BUILD HALF NAMING NO ENTRY (477 T538), counted for each task, a part of `dones`: a build half run with no
    // queue line (the run list's unlisted work) ends only build-half entries ([`through`]), never its closing half's.
    #[serde(default)]
    pub halves: BTreeMap<String, usize>,
    // The done lines that name an entry: their tasks, as `make builder-done`'s `T=` named them, and the entry's ordinal.
    pub named: Vec<(Vec<String>, usize)>,
    // The tasks with a done commit not yet carried.
    pub uncarried: BTreeSet<String>,
    // The tasks whose newest hand-in the lane's log reads EJECTED (461 T136, D21 step 3's rule (ii)), with the repair it names:
    // never "carried" for a `waits=` on it, whatever its refs say.
    pub ejected: BTreeMap<String, String>,
    // THE BOXES AN EJECTED CHANGE FILED (461 T136, D21 step 3's rule (iii)): each task an ejected hand-in's commit added to
    // `tasks.md`, with the ejected task it waits on as if its line said `waits=`, until that task's repair is on `develop`.
    pub filed: BTreeMap<String, String>,
    // Each open box of `tasks.md`: its id and the rest of its line.
    pub open: BTreeMap<String, String>,
    // THE WAITED-ON TASKS HANDED IN, NOT LANDED (470 T19): each unticked task some entry's `waits=` names whose last done commit is
    // not on origin/main (nor on `develop` at `start-base` `develop`, 477 T61), with that commit - filled by [`board`] before the states ([`facts::unlanded`]).
    pub unlanded: BTreeMap<String, String>,
    // A BUILDER'S TREE STARTS AT `develop`'s TIP (`start-base` `develop`, [`facts::develop_start`]; 477 T61): a waited-on hand-in
    // `develop` holds meets its wait, and an unmet one is named "not yet on develop or origin/main" - filled by [`board`].
    pub develop: bool,
    // THE WAITS MET ON `staging` (477 T61, lane-259 f329): by each entry's line, its waited-on tasks whose unlanded done commit `staging`
    // holds, where the entry's handout starts at `staging`'s tip ([`staging_start::staging_start`] gives a reason) - the tree it starts
    // from holds them, the test `make builder-brief` applies. Every other entry's staging-only commit still waits (470 T19). Filled
    // by [`board`] ([`facts::staging_met`]).
    pub staged: BTreeMap<usize, BTreeSet<String>>,
    // THE WAITED-ON TASKS THE FEATURE LACKS (470 T37): each task some entry's `waits=` names with no box, open or ticked, in the
    // feature's `tasks.md` or `tasks-done.md` - waited on, named so, never met: a bare `waits=` id is the line's own feature's.
    pub unboxed: BTreeSet<String>,
    // The open tasks of READY entries that are performance work (FR-013), filled by [`board`] before [`next`].
    pub perf: BTreeSet<String>,
    // Each GM wait's open question by its entry's line, none where none holds it ([`gm::all`], 468 T90).
    pub gm_asked: BTreeMap<usize, Option<String>>,
    // Each lane wait's batch and its state by its id, none where the lane's log forms no such batch ([`lane::all`], 468 T94).
    pub lane: BTreeMap<String, lane::Resolved>,
    // GUARD_EDIT_OK: feature 477 T526 - a task line's day-after clause
    // EACH ENTRY HELD BY A TASK LINE'S DAY-AFTER CLAUSE STILL WITHIN ITS DAY, by its line ([`lined::days`], 477 T526).
    #[serde(default)]
    pub days: BTreeMap<usize, Vec<String>>,
    // GUARD_EDIT_OK: feature 489 T04 - a qualified wait on another feature's task (plan D6)
    // EACH QUALIFIED WAIT ON ANOTHER FEATURE'S TASK NOT MET, with why ([`elsewhere::all`], 489 T04): one resolving to this feature is
    // read as its bare id.
    #[serde(default)]
    pub elsewhere: BTreeMap<String, String>,
}

// HOW FAR EACH TASK'S ENTRIES ARE ENDED (451 T313's review, round 1, the T416 case): a done line naming its entry ends that
// entry and every earlier entry of its tasks - the entry's ordinal among each task's lines, the larger of that and the count -
// so two runs for one entry end it once, and a kept tree's one run ends the halves through the one it names. A done line naming
// none, or an entry the queue no longer holds, counts one entry, as before. The larger, not the sum: a successor briefed with no
// `ENTRY=` after one that named it ends no further entry, so the queue offers an entry again (seen) rather than skip one (unseen).
//
// A BUILD HALF'S DONE LINE NAMING NONE (477 T538) ends no more of a task's entries than the queue holds build halves of it: found
// 2026-12-14, 486 T06's and T12's build halves ran from the run list with no queue line, and each one's done line ended the closing
// half queued after it - read `built`, never READY, so the runner never briefed it and T10, T13, T14 and T17 sat behind T06.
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
    // its own tasks' uncarried done commits hold it no longer: its handout builds on them (461 T09, T48); a `waits=` task's do
    let waits = |t: &&String| {
        if elsewhere::qualified(t).is_some() {
            return f.elsewhere.contains_key(*t); // another feature's task (489 T04)
        }
        !f.promoted.contains(*t) // GUARD_EDIT_OK: feature 486 T04 - read on develop (plan D6)
            && (done(t) == 0
                || f.uncarried.contains(*t)
                || f.ejected.contains_key(*t)
                || (f.unlanded.contains_key(*t)
                    && !f.staged.get(&e.line).is_some_and(|s| s.contains(*t)))
                || f.unboxed.contains(*t))
    };
    // handed in but not on origin/main (470 T19): named with its done commit
    let named = |t: &String| {
        match f.unlanded.get(t) {
        _ if f.elsewhere.contains_key(t) => f.elsewhere[t].clone(),
        // no box of its feature's (470 T37): never met, never read as another feature's task of that number
        _ if f.unboxed.contains(t) => format!(
            "{t} (no box of {k}'s: a waits= task is its own feature's - file it with make task-add F={k}, or name the task meant)",
            k = f.key
        ),
        // GUARD_EDIT_OK: feature 486 T04 - ticked on staging alone: handed in, its promotion owed (plan D6)
        _ if f.ticked.contains(t) => format!("{t} (ticked on staging, not yet promoted to develop)"),
        Some(c) => format!(
            "{t} (its done commit {} not yet on {})",
            c.get(..10).unwrap_or(c),
            if f.develop { "develop or origin/main" } else { "origin/main" }
        ),
        None => t.clone(),
    }
    };
    let mut on: Vec<String> = e.waits.iter().filter(waits).map(named).collect();
    // a box an ejected change filed waits on the ejected task (461 T136, rule (iii)), named with why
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
    on.extend(lined::day_waits(e, f)); // GUARD_EDIT_OK: feature 477 T526 - a task line's day-after clause within its day
    on.extend(e.session.then(|| SESSION.to_owned()));
    if on.is_empty() {
        State::Ready
    } else {
        State::Waiting(on.join(", "))
    }
}

// Each entry's state, in the queue's order.
#[must_use]
pub fn states(entries: &[Entry], f: &Facts) -> Vec<State> {
    // how many entries so far name a task, and the line of a task's earlier entry that is not yet built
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
    // The READY entry that overlaps nothing in flight, an open performance task's first (FR-013), by its index.
    pub pick: Option<usize>,
    // Each READY entry passed over before it, with why.
    pub skipped: Vec<(usize, String)>,
    // The holders of the trees held for a task the queue does not list: their files are unknown, and they hold nothing back.
    pub unchecked: Vec<String>,
    // Why there is no pick; empty where there is one.
    pub none: String,
    // The pick is an open performance task's entry (FR-013).
    pub perf: bool,
    // GUARD_EDIT_OK: feature 461 T81 - every READY entry free to hand out, which the policy's reader ranks (FR-011)
    // Every READY entry that overlaps nothing in flight (`alone` kept), in the queue's order: what [`policy::ranked`] ranks.
    pub free: Vec<usize>,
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
    // FR-013 under SC-006 (the GM 2026-11-20): an open performance task's entry first, then the queue's order - the GM's of
    // 2026-11-26 within each class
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
        free, // GUARD_EDIT_OK: feature 461 T81 - the free list the policy's reader ranks
    }
}

// The feature directories of `clone` that hold a queue, in name order.
#[must_use]
pub fn queues(clone: &Path) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(clone.join("specs"))
        .map(|d| d.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default();
    dirs.retain(|d| d.join(FILE).is_file());
    dirs.sort();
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

// [`board`] over a ranking's shared reads (472 T12, [`facts::Reads`]).
//
// # Errors
// [`board`]'s.
pub fn board_in(
    clone: &Path,
    dir: &Path,
    trees: &[Tree],
    reads: &facts::Reads,
) -> Result<Board, String> {
    let path = dir.join(FILE);
    let at = path
        .strip_prefix(clone)
        .unwrap_or(&path)
        .display()
        .to_string();
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{at}: {e}"))?;
    let entries =
        parse(&text).map_err(|e| e.replace(&format!("{FILE} line "), &format!("{at} line ")))?;
    let mut facts = facts::facts_in(clone, dir, trees, reads);
    // GUARD_EDIT_OK: feature 477 T526 - each entry waits on its tasks' own lines too, its `waits=` added to them
    let waiting = lined::joined(&entries, &facts);
    // a qualified wait resolved through the task map (489 T04): its own feature's read as its bare id, another's by that box
    let waiting = elsewhere::resolved(clone, &facts.key, waiting);
    facts.elsewhere = elsewhere::all(clone, &waiting);
    // GUARD_EDIT_OK: feature 486 T04 - a wait reads its task's box on develop (plan D6); "no box" where staging holds none either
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
    facts.staged = facts::staging_met(clone, &facts.key, &waiting, &facts.unlanded, facts.develop);
    facts.unboxed = waited
        .into_iter()
        .filter(|t| !facts.open.contains_key(t) && !facts.ticked.contains(t)) // GUARD_EDIT_OK: feature 486 T04 - a staging box is a box
        .collect();
    facts.gm_asked = gm::all(clone, &facts.key, &entries);
    facts.lane = lane::all(reads, &entries); // GUARD_EDIT_OK: feature 477 T265 - the ranking's batches, formed once
    facts.days = lined::days(clone, dir, &facts, &entries); // GUARD_EDIT_OK: feature 477 T526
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

// AN OPEN PERFORMANCE TASK NO QUEUE LINE NAMES (451 T313's round-3 ruling, `ask:451-T313-plan-round3`; built here as T421): named
// FIRST by the Stop block, `make builder-done`'s step 1, `make builder-next` and `make queue`, with the command that writes its line,
// rather than a non-performance entry offered silently - an entry needs its crates and files, which only its author can write, so the
// tooling names the line owed instead of guessing one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unlisted {
    // The task as a reader names it: `451 T341`.
    pub tasks: String,
    // The kind its line is written with: `build-half` where [`crate::builder_brief::mechanism`] reads a new command or guard in its
    // task line - the test by which `make builder-brief` refuses `KIND=fix` - and `fix` otherwise; the author changes it where the
    // line is a measurement.
    pub kind: String,
    // `make queue-add F=<key> T=<task> KIND=<kind>`, which runs as printed (crates=- files=-); CRATE=, FILES= and WAITS= are added
    // where the task line names them, and a line with `waits=` is what quiets a task that waits.
    pub command: String,
}

// The tasks some line of the queue at `dir` names, any state; none where it holds no file, and `None` where its file cannot be
// parsed (another feature's file of that name - a page session's - says nothing of the tasks it lists, so its tasks are not named).
fn listed_in(dir: &Path) -> Option<BTreeSet<String>> {
    let Ok(text) = std::fs::read_to_string(dir.join(FILE)) else {
        return Some(BTreeSet::new());
    };
    let entries = parse(&text).ok()?;
    Some(entries.into_iter().flat_map(|e| e.tasks).collect())
}

// Every open performance task of every active feature ([`crate::guards::set_down_hooks::open_performance`], FR-013's own test and
// walk, the feature keyed `prefer` first) that no line of its feature's queue names. A log that cannot be read names none: the
// Stop guard is never held on it.
#[must_use]
pub fn unlisted(clone: &Path, common: &Path, prefer: &str) -> Vec<Unlisted> {
    let specs = clone.join("specs");
    let mut dirs: Vec<String> = std::fs::read_dir(&specs)
        .map(|d| {
            d.filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    dirs.sort();
    let first = dirs
        .into_iter()
        .find(|d| !prefer.is_empty() && key_of(Path::new(d)) == prefer);
    let open =
        crate::guards::set_down_hooks::open_performance(clone, common, &first.unwrap_or_default());
    let known = policy::unpromoted::known_here(clone); // 477 T155: a target handed in is no new mechanism
    let mut lines: BTreeMap<String, Option<BTreeSet<String>>> = BTreeMap::new();
    let mut out = Vec::new();
    for t in open.unwrap_or_default() {
        let listed = lines
            .entry(t.feature.clone())
            .or_insert_with(|| listed_in(&specs.join(&t.feature)));
        if listed.as_ref().is_none_or(|l| l.contains(&t.id)) {
            continue;
        }
        let key = key_of(Path::new(&t.feature));
        let line = format!("- [ ] {} {}", t.id, t.title);
        // GUARD_EDIT_OK: feature 461 T237 - a line that implies a measurement is queued KIND=measurement with its MEASURES=, as the
        // policy's brief names it (builder_brief::measurement)
        let (kind, measures) = match crate::builder_brief::measurement(&line) {
            Some(n) => ("measurement", format!(" MEASURES={n}")),
            None if crate::builder_brief::mechanism(&line, &known).is_some() => {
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
// [`BUILDERS`] - the recorded one lowered to the count the clone's sampler stepped to while another container is busy
// (`crate::builder_auto`, 461 T231), never raised past it; the pool's cap and the sweep's warm trees read [`recorded`] unlowered.
// GUARD_EDIT_OK: feature 461 T231 - the queue's count lowered to the sampler's stepped count
#[must_use]
pub fn builders(at: Option<&Path>) -> usize {
    if let Ok(n) = crate::env::var("L7R_BUILDERS").parse() {
        return n;
    }
    let stepped = at
        // GUARD_EDIT_OK: feature 463 T006 - the walk is the layout resolver's (tiers::common_of repeats it, G1's to retire)
        .and_then(crate::layout::common_dir)
        .and_then(|c| crate::builder_auto::read(&c));
    crate::builder_auto::within(recorded(at, BUILDERS), stepped)
}

// A BUILDER COUNT, AS EVERY READER TAKES IT (461 T161): `var`, an environment knob's value, where it names a number - the
// environment still over the record - else [`recorded`].
#[must_use]
pub fn count(var: &str, at: Option<&Path>, default: usize) -> usize {
    var.parse().unwrap_or_else(|_| recorded(at, default))
}

// The count recorded in the clone holding `at` (`make builders-set`, `crate::tiers::builders_at`), else `default`: before 461
// T161 the count was two environment knobs, which a running session cannot raise for its hooks.
#[must_use]
pub fn recorded(at: Option<&Path>, default: usize) -> usize {
    at.and_then(crate::tiers::builders_at).unwrap_or(default)
}

// A pool tree standing idle: the free tree, the entry that would fill it and its command (both empty where no queue has one), and
// the open performance tasks no queue line names, which the block names first (451 T313's round 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Idle {
    pub tree: PathBuf,
    // The entry as a reader names it: `451 T313`.
    pub tasks: String,
    pub command: String,
    // [`flagged`]'s lines under the command, two spaces before each: the command is a fix `make builder-brief` refuses (451 T481);
    // empty where it is not.
    pub flag: String,
    // GUARD_EDIT_OK: feature 461 T82 - the block names the policy's pick and why it ranks first (FR-011)
    // Why the policy ranks the entry where it stands, its feature left to [`Idle::tasks`] ([`policy::Ranked::short`]).
    pub why: String,
    // The tasks no queue line names that the policy ranks above every entry, best first, the first the pick itself (461 T178), each
    // with the `make builder-brief` that hands it out.
    pub unlisted: Vec<Unlisted>,
    // GUARD_EDIT_OK: feature 468 T130 - the next picks, by which pool-idle's standing escape tells a freed tree's decision new or not
    // The work the policy ranks after the pick, by name, at most the builder count: what the next free trees would be offered, which
    // the pool-idle Stop's standing escape compares (468 T130) - a tree freed over the same pick and the same next is no new decision.
    pub next: Vec<String>,
    // GUARD_EDIT_OK: feature 470 T157 - the named pick as the handout reads it, so the pool-idle Stop asks the handout's own refusal
    // The pick the Stop names (the first unlisted task, else the entry or repair) as the handout reads it - its feature, tasks, a
    // measurement or a lane repair - so the pool-idle Stop asks `crate::handout::refusal` of it (470 T157). Until then a `blocking`
    // flag (a repair, or work ranking blocking) stood in for the handout's start, which reads `staging_start` (468 T49).
    pub pick: crate::handout::Pick,
    // GUARD_EDIT_OK: feature 470 T160 - the picks ranked above the one named, each refused by the handout, with its refusal
    // The work the policy ranks above the pick that the handout refuses (470 T160, [`idle_walk_in`]), best first, by name with the
    // refusal as its caller says it; empty where the pick is the ranking's first.
    pub passed: Vec<(String, String)>,
    // GUARD_EDIT_OK: feature 477 T19 - the owed repairs holding no tree, so the held Stop offers the SCHED_OK line naming their ids
    // The repairs the lane owes a tree now that the pick is not (`crate::handout::owed`, as `Repair::name` says each: `451 T9 (repair
    // r266)`), set by the pool-idle Stop (477 T19) so its block offers the `SCHED_OK` line naming their ids; empty elsewhere.
    pub owed: Vec<String>,
}

// What [`idle`] finds.
#[derive(Debug, Clone, PartialEq, Eq)]
// GUARD_EDIT_OK: feature 468 T248 - lane-225's fix-up: the verdict's size kept, one made a Stop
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

// GUARD_EDIT_OK: feature 470 T143 - the idle rule its own module (the file-scale bar)
// GUARD_EDIT_OK: feature 463 T006 - the queue's common directory read through the layout resolver (FR-008, both shapes)
// GUARD_EDIT_OK: feature 476 T06 - the doc names the checkout for the clone (step 11 unit R-G4)
// THE GIT COMMON DIRECTORY OF THE TREE `clone`, where the pool's registry, its log and the lane's log are (463 T006): the checkout
// (`/diagram`) holds it as its own `.git` directory; the coordinator's tree
// (`/diagram/.worktrees/coordinator`) holds a `.git` FILE, resolved by [`crate::layout::common_dir`] to `/diagram/.git`. A tree
// with no `.git` of its own is never resolved upward (a scratch directory would reach the mirror's, as 463 T004 found): `<clone>/.git`.
pub(crate) fn common_of(clone: &Path) -> PathBuf {
    let own = clone.join(".git");
    if own.is_file() {
        crate::layout::common_dir(clone).unwrap_or(own)
    } else {
        own
    }
}

mod idle;
// GUARD_EDIT_OK: feature 470 T160 - the idle rule's walk to the first pick the handout serves exported
// GUARD_EDIT_OK: 477 T323 - the count asked only where it can be reached, the pool-idle Stop's full rule's too
pub use idle::{
    held_at, idle, idle_past, idle_past_in, idle_walk_in, runner_walk_in, served, Served, Walk,
}; // GUARD_EDIT_OK: feature 477 T419 - the runner's own walk

// GUARD_EDIT_OK: feature 470 T158 - the SCHED_OK's pass kept until its pick changes, its own module, in sched-pass.json
mod remember;
use remember::{named, remember};

#[cfg(test)]
mod tests;
