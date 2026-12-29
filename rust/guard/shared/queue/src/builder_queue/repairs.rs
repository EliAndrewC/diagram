// THE LANE'S REPAIR ENTRIES, OFFERED AS WORK: a change the lane ejects is a line of `karo-lane/repairs.jsonl` in the git common
// directory (the lane's `repairs.rs` is its one writer), and here it becomes the next dispatch. `make builder-next`, `make queue`,
// `make builder-done`'s next-dispatch line and the pool-idle Stop guard name an open entry where the scheduling policy ranks it
// (`policy::ranked`), with the command whose brief a FRESH builder needs: `make builder-brief ... REPAIR=<id>`. That brief names
// the gate's output (the attempt file) and the change to repair - for an arbiter's repair (`why` `arbiter`), whose `attempt` is its
// trigger, the ruling's row and the red attempts ([`Repair::read`]). The gate's lane crates build on this one, so nothing of theirs
// can be called from here: the three files are read by their names, through `karo_lane`, which stands below both.
//
// OPEN, the first that holds decides (each the entry's id `r<n>`):
// 1. NOT YET EJECTED - no `eject` line of `karo-lane/lane.jsonl` carries the id: the runner files the entry before its `eject`
//    lines, and a runner killed between them resumes what the log has not ejected, which may land a change the entry lists. So an
//    entry is offered only once an `eject` line names it, and ITS CHANGES ARE THOSE LINES' `change`s, never the entry's `ejected`
//    alone; its tasks are those changes' done lines' tasks (the entry's `tasks` where no done line names one).
// 2. ANSWERED - a `done` line of the pool's log names it in `repair_of` (`make builder-done` copies it from the `brief` line that
//    `make builder-brief REPAIR=` wrote): built; or a `moot` line does (`make repair-moot`): its change already on main. An entry a
//    later ejection JOINED ([`unanswered`]) is answered task by task: a done line answers the tasks it names, and the entry stays
//    open, its tasks the ones left.
// 3. SUPERSEDED - a hand-in (a `done` line with `"handed_in": true`) of its feature sharing one of its tasks, later than its
//    changes' own hand-ins (their done lines; the last `eject` line where none names them): the work handed in again by a builder
//    briefed without `REPAIR=`. One made while the batch was still open, before the eject, counts too: it waits for the open batch,
//    then supersedes the ejected one, and asked against the eject alone the entry would be offered to a fresh builder beside the
//    work that replaced it.
// 4. LANDED - every one of its tasks ticked on `develop` (`karo_os::work_base`): a task landed by another road while its
//    hand-in's batch ran leaves an entry with nothing to repair. Never asked of an arbiter's entry (`why` `arbiter`), whose ruling
//    may ask a repair of the process, which a tick does not answer; nor of one whose eject found its tasks ticked already
//    (`ticked`, on the entry or on any of its `eject` lines), since the box ticked at its promotion onto develop and the later
//    revert left the tick standing. Asked last, of the entries 1-3 leave open alone, so a Stop that reads no open entry runs no
//    git.
//
// A BATCH'S FIX-UP ENTRY (kind `fixup`; [`fixup`]) is never ejected - its batch waits whole - so rules 1, 3 and 4 do not read it
// (rule 3 would close it at once: with no `eject` line every hand-in of the batch's own tasks is "later"). It is open while no done
// line answers it (rule 2), its batch reads `awaiting its fix-up` (`lane_log::BatchState::Fixing`) and the batch's ref still stands
// at its `fixup` line's `base` - no fix-up commit moved onto it yet. Its tasks are the entry's, as the lane filed them
// (`<feature>:<task>` in a batch of several features), and they hold its builder's tree, as every repair's do. Whether it is
// open takes one git read, asked only of a batch in that state.
//
// A RED ALONE BATCH'S ENTRY ([`alone`]) - `why` `review`, `red` or `push` of a batch of develop's own commits - is filed with no
// `eject` line too, and is open by its own rule there.
//
// THE STAGED SETTING'S `why` `main` AND `why` `hold` ENTRIES ([`staged`]) are filed with no `eject` line - nothing is ejected - so
// rule 1 does not read them: each is open by its own rule there.
//
// The lane's own `log::repairs_open` (`make lane`'s status) lists these same entries by id; this offers.
//
// Of the open ones, [`offer`] passes over these with a line, and the rest are READY:
// - IN FLIGHT - a pool tree is held for one of its tasks: a handout would hand that tree back to whoever holds it, and a repair is
//   a fresh builder's. Not so a tree its run-list builder left, briefed on the task itself and ended ([`idle::left::left_by_run_list`]): the
//   repair's brief takes that tree up with its work, and without it the repair would wait until someone freed the tree by hand;
// - THE LANE'S RUNNER'S - a runner has started, or will start, its builder ([`runner`]);
// - HELD, SET ASIDE OR WAITING ON A TOOLING FIX - `make pool-hold TASKS=r<n>`, a remembered `SCHED_OK` while the entry is
//   unchanged, or a round-arbiter tooling fix open on `staging` in its feature ([`set_aside`]);
// - NOT A BRIEF'S KIND - a kind `make builder-brief` does not take: never offered as a command that refuses. An `integrate` entry
//   (a push failed twice, a carry stopped in conflict or failed) is briefed as a `fix` ([`Repair::brief_kind`]), read first from
//   its push's output or its carry's log with its conflicting files ([`Repair::read`]), its handout leaving the conflict in the
//   tree for its builder (`builder_brief.rs`);
// - WAITING - a `with` entry whose revert is not on `develop` yet, an unmerged snapshot behind an open taking ([`staged::waits`]);
// - ITS APPLY EMPTY - every ejected change already on `staging`, so its handout would apply nothing
//   ([`staged::empty_apply`]): named with the `make repair-moot` that closes it.
//
// A missing file is no entry, read for nothing: the Stop guard asks this on every turn's end.

use std::path::{Path, PathBuf};

use crate::handout::idle;

use serde_json::Value;

pub use karo_lane::repair_type::{Repair, FILE, FIXUP, INTEGRATE, REFUSED};
use karo_text::builder_pool::Tree;

// One line of an integrate repair's REST (the task tree crate's `dones/rest.rs` writes them): the change `sha` applied onto the builder's tree
// uncommitted and stacked, through `make carry-stacked`. Through make, because the make-only guard refuses a builder's Bash call of
// the gate binary itself as `bare-binary`; here, so that guard's suite pins the very line written (`make_only_hooks/tests.rs`).
#[must_use]
pub fn rest_line(sha: &str) -> String {
    format!("make carry-stacked COMMIT={sha}")
}

// What the repair entries offer.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Offer {
    // The open entries a fresh builder can take now, in the order filed.
    pub ready: Vec<Repair>,
    // Each open entry passed over, with why.
    pub passed: Vec<(Repair, String)>,
}

fn lines(file: &Path) -> Vec<Value> {
    karo_lane::lane_log::lines_of(file)
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect()
}

// A done line's feature key and tasks.
fn done_of(l: &Value) -> Option<(&str, Vec<String>)> {
    let (feature, tasks) = l["detail"].as_str()?.split_once(' ')?;
    Some((feature, tasks.split(',').map(str::to_owned).collect()))
}

// A done or moot line of the pool's log with the fields every entry asks of every line, looked up once: a ranking asked them of each line
// again for each of some hundred entries, a twentieth of its work (S1810).
struct Answer<'a> {
    line: &'a Value,
    commit: Option<&'a str>,
    utc: Option<&'a str>,
    handed_in: bool,
}

// The pool's [`Answer`]s in the log's order, and the first of them that names each commit.
struct Answers<'a> {
    lines: Vec<Answer<'a>>,
    first: std::collections::HashMap<&'a str, usize>,
}

impl<'a> Answers<'a> {
    fn of(dones: &[&'a Value]) -> Self {
        let answer = |line: &'a Value| Answer {
            line,
            commit: line["commit"].as_str(),
            utc: line["utc"].as_str(),
            handed_in: line["handed_in"] == true,
        };
        let lines: Vec<Answer> = dones.iter().map(|d| answer(d)).collect();
        let mut first = std::collections::HashMap::new();
        for (i, l) in lines.iter().enumerate() {
            if let Some(c) = l.commit {
                first.entry(c).or_insert(i);
            }
        }
        Self { lines, first }
    }

    // The first line naming the commit `c`.
    fn first(&self, c: &str) -> Option<&Answer<'a>> {
        self.first.get(c).map(|i| &self.lines[*i])
    }
}

// Sets on `r`, an arbiter's repair, what its builder reads: its ruling's row in the clone, and the
// attempt files of the batch's `stop` line for that trigger (space-joined there). The row is the last one holding `trigger`, as
// `checks::arbiter::rulings_of` reads it, named by its file and line - the feature's directory where none holds it.
fn ruled(r: &mut Repair, common: &Path, lane: &[Value], feature: &str) {
    // the coordinator's tree, where the ruling is recorded
    let clone = karo_text::layout::Layout::from_common(common).coordinator();
    // the asked feature's file first (`checks::arbiter::asked_feature`), where the arbiter files the ruling, then the change's own
    // feature's
    let asked = karo_check_rounds::checks::arbiter::asked_feature(&clone, &r.attempt);
    let named = asked
        .iter()
        .filter_map(|d| d.file_name()?.to_str().map(str::to_owned));
    let dir = |f: &str| karo_records::features::spec_dir::dir(&clone, f);
    let row_in = |d: PathBuf| {
        let (file, line) = karo_records::features::rulings::found(&d, &r.attempt)?;
        Some(format!("{file} line {line}"))
    };
    let mut homes = named.chain([feature.to_owned()]).map(|f| dir(&f));
    let none = || karo_records::features::spec_dir::rel(&clone, feature);
    r.ruling = homes.find_map(row_in).unwrap_or_else(none);
    r.clone = clone.display().to_string();
    r.attempts = lane
        .iter()
        .find(|l| {
            l["event"] == "stop"
                && l["why"] == "arbiter"
                && l["batch"] == r.batch.as_str()
                && l["trigger"] == r.attempt.as_str()
        })
        .and_then(|l| l["attempts"].as_str())
        .unwrap_or_default()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
}

// A BATCH'S FIX-UP ENTRY `e`, where it is open (the module's doc): unanswered, its batch awaiting its fix-up, the batch's ref still
// at the `fixup` line's base. Its changes are the batch's as carried. `batches` are the lane's lines by their batch, in the log's
// order ([`by_batch`]).
fn fixup(
    common: &Path,
    e: &Value,
    lane: &[Value],
    batches: &std::collections::BTreeMap<&str, Vec<&Value>>,
    dones: &[&Value],
) -> Option<Repair> {
    let id = e["repair"].as_str().filter(|i| !i.is_empty())?;
    let batch = e["batch"].as_str()?;
    let own: Vec<Value> = batches
        .get(batch)
        .into_iter()
        .flatten()
        .map(|l| (*l).clone())
        .collect();
    if karo_lane::lane_log::state_of(&own) != karo_lane::lane_log::BatchState::Fixing {
        return None;
    }
    let asking = |l: &&Value| l["event"] == FIXUP && l["repair"] == id;
    let ask = own.iter().rev().find(asking)?;
    let (base, at) = (ask["base"].as_str()?, ask["ref"].as_str()?);
    // a done line answers the ask whose base its commit is not: a fix-up owed again on its own commit (the lane's `fixup/late.rs`)
    // stays open though that commit's done line names the entry
    if dones
        .iter()
        .any(|d| d["repair_of"] == id && d["commit"] != base)
    {
        return None;
    }
    // `karo_os::spawn` tries a failed start again
    let tip = karo_os::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(common)
            .args(["rev-parse", "-q", "--verify", at]),
    )
    .ok()?;
    if String::from_utf8_lossy(&tip.stdout).trim() != base {
        return None;
    }
    let feature = e["feature"].as_str().unwrap_or_default();
    let text = |k: &str| e[k].as_str().unwrap_or_default().to_owned();
    Some(Repair {
        id: id.to_owned(),
        key: karo_text::names::key_of(feature),
        tasks: strings(&e["tasks"]),
        kind: FIXUP.to_owned(),
        batch: batch.to_owned(),
        why: text("why"),
        units: strings(&e["units"]),
        attempt: text("attempt"),
        changes: strings(&ask["carried"]),
        base: base.to_owned(),
        at: at.to_owned(),
        refused: text(REFUSED),
        folded: folded::into(common, lane, id),
        linted: linted::of(common, lane, id),
        ..Repair::default()
    })
}

// The tasks an entry's ejected `changes` hand in, by their done lines, once each in order; the entry's own `tasks` where no done
// line names them. A change whose done line is of a feature other than the entry's, `key`, names its tasks `<feature>:<task>`: the
// entry is filed under its first change's feature, and a bare id there would name this feature's task of the same number. A change
// that is a lane repair's hand-in (`main r<n>`) gives r<n>'s own entry's tasks, read from `own` ([`members`]).
fn tasks_of(changes: &[String], dones: &Answers, e: &Value, key: &str, own: &Own) -> Vec<String> {
    let mut tasks: Vec<String> = Vec::new();
    for c in changes {
        let Some((feature, named)) = dones.first(c).and_then(|d| done_of(d.line)) else {
            continue;
        };
        for (feature, t) in members(&key_of(feature), named, own) {
            let t = if feature == key {
                t
            } else {
                format!("{feature}:{t}")
            };
            if !tasks.contains(&t) {
                tasks.push(t);
            }
        }
    }
    if tasks.is_empty() {
        tasks = strings(&e["tasks"]);
    }
    tasks
}

// Each entry's own tasks by its id: its feature's key and its `tasks`.
type Own = std::collections::BTreeMap<String, (String, Vec<String>)>;

// The entries' own tasks by id, read once for [`tasks_of`].
fn own_of(entries: &[Value]) -> Own {
    entries
        .iter()
        .filter_map(|e| {
            let id = e["repair"].as_str()?;
            let key = key_of(e["feature"].as_str().unwrap_or_default());
            Some((id.to_owned(), (key, strings(&e["tasks"]))))
        })
        .collect()
}

// The (feature key, task) members that a done line's `named` tasks of the feature keyed `f` give an entry: each its own, but a lane
// repair's hand-in (`main r<n>`, `f` empty) gives r<n>'s own entry's tasks (a `<feature>:<task>` of it in its own feature) - none
// where that entry names none or no entry is r<n>. Named by its id instead, `:r<n>` would name no feature or task, and `make
// builder-brief` would refuse the entry whenever it was offered.
fn members(f: &str, named: Vec<String>, own: &Own) -> Vec<(String, String)> {
    if !f.is_empty() {
        return named.into_iter().map(|t| (f.to_owned(), t)).collect();
    }
    named
        .iter()
        .filter_map(|r| own.get(r))
        .flat_map(|(k, ts)| {
            ts.iter().map(move |t| match t.split_once(':') {
                Some((other, id)) => (other.to_owned(), id.to_owned()),
                None => (k.clone(), t.clone()),
            })
        })
        .filter(|(k, _)| !k.is_empty())
        .collect()
}

// ONE HAND-IN A TASK: those of an entry's `tasks` (under its feature's `key`) that no hand-in answers - none where it is answered
// whole. A done line naming the entry in `repair_of` answers the tasks its own detail names; a `moot` line, a done line naming no
// task, or one naming none of the entry's tasks answers it whole. The correctness tier's later ejection JOINS the open repair (the
// lane's `snapshot/red.rs`), so an entry's tasks can grow after its builder was briefed: that builder's hand-in answers what it was
// briefed for, and the entry stays open for the rest, never closed over a change no one repaired. `answers` are the done and moot
// lines naming the entry in `repair_of`, in the log's order ([`by_repair`]).
fn unanswered(tasks: Vec<String>, answers: &[&Value], key: &str) -> Option<Vec<String>> {
    if answers.is_empty() {
        return Some(tasks);
    }
    let named: Vec<(&str, Vec<String>)> = answers
        .iter()
        .filter(|d| d["event"] == "done")
        .filter_map(|d| done_of(d))
        .collect();
    let hits = |(f, ts): &(&str, Vec<String>)| ts.iter().any(|x| names(&tasks, key, f, x));
    // a hand-in naming none of the entry's tasks (built under another id) answers it whole, or the entry would stay open for good
    if named.len() < answers.len() || !named.iter().all(hits) {
        return None;
    }
    let left: Vec<String> = tasks
        .iter()
        .filter(|t| {
            !named
                .iter()
                .any(|(f, ts)| ts.iter().any(|x| names(std::slice::from_ref(t), key, f, x)))
        })
        .cloned()
        .collect();
    (!left.is_empty()).then_some(left)
}

// The lines of `dones` answering each repair (their `repair_of`), in the log's order, gathered in one pass for speed.
fn by_repair<'a>(dones: &[&'a Value]) -> std::collections::BTreeMap<&'a str, Vec<&'a Value>> {
    let mut by: std::collections::BTreeMap<&str, Vec<&Value>> = std::collections::BTreeMap::new();
    for d in dones {
        if let Some(r) = d["repair_of"].as_str() {
            by.entry(r).or_default().push(d);
        }
    }
    by
}

// The lane's lines by their `batch`, in the log's order, gathered in one pass for speed.
fn by_batch(lane: &[Value]) -> std::collections::BTreeMap<&str, Vec<&Value>> {
    let mut by: std::collections::BTreeMap<&str, Vec<&Value>> = std::collections::BTreeMap::new();
    for l in lane {
        if let Some(b) = l["batch"].as_str() {
            by.entry(b).or_default().push(l);
        }
    }
    by
}

// A feature's key, the digits its spec directory or `F=` opens with: `464` of `464-develop-to-main-tier`.
fn key_of(feature: &str) -> String {
    karo_text::names::key_of(feature)
}

// Whether task `t` of the feature `feature` is one of an entry's `tasks` under the entry's `key`: a bare id of the entry's feature,
// `<feature>:<task>` of another.
fn names(tasks: &[String], key: &str, feature: &str, t: &str) -> bool {
    let feature = key_of(feature);
    if feature == key {
        tasks.iter().any(|x| x == t)
    } else {
        tasks.iter().any(|x| *x == format!("{feature}:{t}"))
    }
}

// Each repair's `eject` lines of the lane's log `lane`, in the log's order, gathered in one pass, not a scan of the log an entry.
fn ejects_by_repair(lane: &[Value]) -> std::collections::BTreeMap<&str, Vec<&Value>> {
    let mut ejects_of: std::collections::BTreeMap<&str, Vec<&Value>> =
        std::collections::BTreeMap::new();
    for l in lane.iter().filter(|l| l["event"] == "eject") {
        if let Some(r) = l["repair"].as_str() {
            ejects_of.entry(r).or_default().push(l);
        }
    }
    ejects_of
}

// The open repair entries under the git common directory `common`, every one (the module's OPEN), in the order filed.
#[must_use]
pub fn open(common: &Path) -> Vec<Repair> {
    let _tips = karo_os::ref_tips::Reading::begin(); // each entry asks the same of the two branches
    open_with(
        common,
        &mut karo_records::features::tasks::TextsAt::new(common, karo_os::work_base::of(common)),
    )
}

// [`open`], rule 4 reading `develop`'s tasks from `ticks`, a reader of that rev under the same repository.
#[must_use]
pub fn open_with(common: &Path, ticks: &mut karo_records::features::tasks::TextsAt) -> Vec<Repair> {
    let dir = common.join(karo_text::names::LANE_DIR);
    let entries = lines(&dir.join(FILE));
    if entries.is_empty() {
        return Vec::new();
    }
    // the logs shared, as the offer's own reading shares them: a runner asks this at every sweep, and a copy of both was 200 MB
    let read = super::memo::reading(common);
    open_in(common, ticks, entries, read.lane(), read.pool())
}

#[cfg(test)]
thread_local! {
    // How many repair entries [`open_in`] asked on this thread: a test's count of what a Stop's runners' count reads.
    // PROCESS: NONE (a test build's counter)
    pub(crate) static OPENED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// [`open_with`] over the repair `entries`, the lane's log `lane` and the pool's log `pool` as the caller parsed them, so that a
// ranking parses neither twice. `entries` is never empty: each caller answers none before it reads a log.
fn open_in(
    common: &Path,
    ticks: &mut karo_records::features::tasks::TextsAt,
    entries: Vec<Value>,
    lane: &[Value],
    pool: &[Value],
) -> Vec<Repair> {
    #[cfg(test)]
    OPENED.set(OPENED.get() + entries.len());
    // a `moot` line answers its entry as a done line's `repair_of` does, every kind alike (rule 2)
    let dones: Vec<&Value> = pool
        .iter()
        .filter(|l| l["event"] == "done" || l["event"] == karo_lane::lane_log::MOOT)
        .collect();
    let answers_of = by_repair(&dones);
    // every commit the entries below ask of a branch, answered in one read a branch
    let mut asks = Vec::new();
    let took = staged::take_mains(lane);
    for e in &entries {
        staged::asks(e, &took, &|id| answers_of.contains_key(id), &mut asks);
        // answered first: whether it is a red alone batch's reads the lane's log
        let answered = answers_of.contains_key(e["repair"].as_str().unwrap_or_default());
        if !answered && alone::is(e, lane) {
            asks.extend(alone::ask(e, lane));
        }
    }
    let known = staged::Ancestry::of(common, &asks);
    let mut out = Vec::new();
    let ejects_of = ejects_by_repair(lane);
    let batches = by_batch(lane);
    let own = own_of(&entries);
    let at = Reading {
        common,
        lane,
        dones: &Answers::of(&dones),
        answers_of: &answers_of,
        ejects_of: &ejects_of,
        own: &own,
    };
    for e in entries {
        if e["kind"] == FIXUP {
            out.extend(fixup(common, &e, lane, &batches, &dones));
            continue;
        }
        // a `why` `main` entry is filed with no eject line and no task (`staged.rs`). It and the next two kinds ask for their
        // answer by repair, for speed, not by a pass over the done lines for each entry
        let answered = |id: &str| answers_of.contains_key(id);
        if staged::is_main(&e) {
            out.extend(staged::main_open(&known, &e, &took, &answered));
            continue;
        }
        // a red alone batch's entry is filed with no eject line: nothing is ejected (`alone.rs`)
        if alone::is(&e, lane) {
            out.extend(alone::open(&known, &e, lane, &answered));
            continue;
        }
        // a `why` `hold` entry is filed with no eject line by design (`staged.rs`)
        if staged::is_hold(&e) {
            out.extend(staged::hold_open(&known, &e, &answered));
            continue;
        }
        out.extend(ejected_open(&at, ticks, &e));
    }
    // a taking of main that a later open taking covers is closed
    staged::uncovered(out)
}

// What every ejected entry of one reading of the logs asks ([`ejected_open`]).
struct Reading<'a> {
    common: &'a Path,
    lane: &'a [Value],
    dones: &'a Answers<'a>,
    answers_of: &'a std::collections::BTreeMap<&'a str, Vec<&'a Value>>,
    ejects_of: &'a std::collections::BTreeMap<&'a str, Vec<&'a Value>>,
    own: &'a Own,
}

// An ejected entry `e`, open by the module's rules 1-4, as the queue offers it; none where a rule closes it.
fn ejected_open(
    at: &Reading,
    ticks: &mut karo_records::features::tasks::TextsAt,
    e: &Value,
) -> Option<Repair> {
    let id = e["repair"].as_str().unwrap_or_default();
    let ejects: Vec<&Value> = at.ejects_of.get(id).cloned().unwrap_or_default();
    let changes: Vec<String> = ejects
        .iter()
        .filter_map(|l| l["change"].as_str().map(str::to_owned))
        .collect();
    if id.is_empty() || changes.is_empty() {
        return None;
    }
    let feature = e["feature"].as_str().unwrap_or_default();
    let key = key_of(feature);
    // a joined entry is answered task by task: its tasks now are the ones its hand-ins left
    let answers = at.answers_of.get(id).map_or(&[][..], Vec::as_slice);
    let tasks = unanswered(tasks_of(&changes, at.dones, e, &key, at.own), answers, &key)?;
    if superseded(at.dones, &changes, &ejects, &tasks, &key) {
        return None;
    }
    // 4. LANDED: asked only of an entry rules 1-3 left open, and never of an arbiter's or of one whose eject found its tasks
    //    ticked. A later eject that JOINED the entry writes its `ticked` to its own line alone, so the lines are asked too
    let some = |v: &Value| v["ticked"].as_str().is_some_and(|t| !t.is_empty());
    let ticked_first = some(e) || ejects.iter().any(|l| some(l));
    if e["why"] != "arbiter"
        && !ticked_first
        && karo_records::features::tasks::all_ticked(ticks, &tasks, &key)
    {
        return None;
    }
    // an entry with no feature - its change a session's hand carry that no done line names, or a `main` repair's hand-in - is held
    // as a `why` `main` entry is (`staged.rs`), its id its task and `main` its feature: a command with an empty `F=` cannot run
    let (key, tasks) = if key.is_empty() {
        (staged::MAIN_KEY.to_owned(), vec![id.to_owned()])
    } else {
        (key, tasks)
    };
    let text = |k: &str| e[k].as_str().unwrap_or_default().to_owned();
    let mut r = Repair {
        id: id.to_owned(),
        tasks,
        kind: e["kind"].as_str().unwrap_or("fix").to_owned(),
        batch: text("batch"),
        why: text("why"),
        units: strings(&e["units"]),
        attempt: text("attempt"),
        changes,
        key,
        ..Repair::default()
    };
    if r.why == "arbiter" {
        ruled(&mut r, at.common, at.lane, feature);
    }
    r.revert = staged::revert_of(&r, at.lane);
    Some(r)
}

// Rule 3: a later hand-in of one of `tasks` supersedes the entry - later than the ejected `changes`' own hand-ins, else than the
// last of its `ejects` lines where no done line names them, so that a hand-in made while the batch was still open, before the
// eject, supersedes it as one made after does.
fn superseded(
    dones: &Answers,
    changes: &[String],
    ejects: &[&Value],
    tasks: &[String],
    key: &str,
) -> bool {
    let own = changes.iter().filter_map(|c| dones.first(c)?.utc).max();
    let last = own.or_else(|| ejects.iter().filter_map(|l| l["utc"].as_str()).max());
    dones.lines.iter().any(|d| {
        d.handed_in
            && d.utc > last
            && !d.commit.is_some_and(|c| changes.iter().any(|x| x == c))
            && done_of(d.line).is_some_and(|(f, ts)| ts.iter().any(|t| names(tasks, key, f, t)))
    })
}

// The open entries sorted into what a fresh builder can take and what is passed over (the module's last list), `held` the pool's
// held trees.
#[must_use]
pub fn offer(common: &Path, held: &[Tree]) -> Offer {
    let _tips = karo_os::ref_tips::Reading::begin(); // as [`open`]'s
    offer_in(held, &super::memo::reading(common))
}

// [`offer`] over the reading `read` a ranking shares ([`super::facts::Reads`]): its logs and its open repairs ([`open_read`]),
// which the Stop's count of the runners' trees may have built already.
#[must_use]
pub(crate) fn offer_in(held: &[Tree], read: &karo_lane::lane_wake::Reading) -> Offer {
    let mut o = Offer::default();
    let common = read.common();
    let open = open_read(read).to_vec();
    // each `with` entry's revert asked of `develop` in one read
    let asks: Vec<_> = open.iter().filter_map(staged::waits_ask).collect();
    let known = staged::Ancestry::of(common, &asks);
    // a repair the lane's runner owns is passed over: handed to the session, it would get two builders
    let owned = runner_owned_read(read);
    let mut aside = set_aside::Reader::new(common);
    for r in open {
        let owns = owned.iter().find(|(o, _)| *o == r.id).map(|(_, w)| *w);
        let holds = |t: &&Tree| t.feature == r.key && t.tasks.iter().any(|x| r.tasks.contains(x));
        let taken = |t: &&Tree| !idle::left::left_by_run_list(common, Path::new(idle::PROC), t);
        let why = if let Some(t) = held.iter().find(holds).filter(taken) {
            Some(format!(
                "in flight ({} holds {})",
                t.holder(),
                t.tree.display()
            ))
        } else if let Some(w) = owns {
            Some(w.to_owned())
        } else if let Some(w) = aside.why(&r) {
            Some(w)
        } else if karo_lane_facts::builder_brief::KINDS.contains(&r.brief_kind()) {
            // a `with` entry waits on its revert on `develop`, an unmerged snapshot on an open taking; one whose handout would
            // apply nothing is passed over naming `make repair-moot`
            staged::waits(&known, &r, open_read(read)).or_else(|| staged::empty_apply(common, &r))
        } else {
            Some(format!(
                "kind {} is no kind make builder-brief takes: brief its builder by hand",
                r.kind
            ))
        };
        match why {
            Some(w) => o.passed.push((r, w)),
            None => o.ready.push(r),
        }
    }
    o
}

mod runner;
pub use runner::open_read;
pub(crate) use runner::runner_owned_read;
pub use runner::{
    runner_held, runner_held_for, runner_held_in, runner_owned, runner_owned_why, FIXUP_UNBUILT,
    RUNNER_DUE, RUNNER_OWNS,
};
pub mod alone;
pub mod folded;
pub mod linted;
mod set_aside;
pub(super) use set_aside::Reader as Aside;

// Whether one of `tasks` of feature `key` builds a round-arbiter tooling fix open on `origin/main`, its line citing the fix's
// trigger ([`set_aside`]): other hand-ins of the feature wait on it, so its handout passes the builder count as an owed repair's
// does.
#[must_use]
pub fn builds_fix(common: &Path, key: &str, tasks: &[String]) -> bool {
    set_aside::Reader::new(common).builds_fix(key, tasks)
}
pub mod staged;

#[cfg(test)]
mod tests;
