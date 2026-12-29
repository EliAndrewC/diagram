// A red batch's fix-up. A batch red only in what one pass over the code fixes - lines no test reaches (a file the cover step
// lists), a lint, a format ([`crate::attribute::Red::one_pass`]) - each such red naming a change of the set, ejects nothing: one
// builder mends it all in one commit. Ejecting instead would give each such change a repair builder and a further gate of its own,
// for faults that are small and easy to fix together.
//
// The wait ([`owed`], asked of every red, after `flaky` has run again the suites of a red in the hook suites alone):
//
// - The lane's tree's HEAD, the batch as carried (every change of the set on the base the lane carried them onto), is kept at
//   `refs/karo/batch/<id>` ([`REF`]).
// - One entry of `repairs.jsonl` stands for the whole batch: kind and `why` `fixup`, `tasks` every task of the set, `units` the
//   reds, `attempt` the attempt's file. Its `ejected` is empty, so a resumed batch files it once (`repairs::file`).
// - One `fixup` line (`n`, `repair`, `base`, `ref`, `units`, `carried`) makes the batch read as awaiting its fix-up
//   (`karo_lane::lane_log::BatchState::Fixing`).
// - One `owed` line holds the command that briefs the builder, in the queue's own wording (`karo_queue::builder_queue::repairs`).
//   The runner starts the builder itself where the `lane-dispatch` setting is `runner`, else the line wakes the session. None is
//   written where the lane's own lint fixes are the whole fix-up ([`head`]). The builder's tree is handed out at the ref, and its
//   hand-in moves the ref onto its one commit (the hand-in crate's `hand_in/fixup.rs`).
// - The batch's run ends there with the batch open and no `landed` line. Nothing joins it meanwhile: a step forms no batch beside
//   an open one.
//
// The fix-up's commit is the batch's next attempt, never a hand-in of the queue ([`arrived`]): one commit at that same ref whose
// parent is the `fixup` line's `base`. A live runner's step takes it at its next poll (`lane_snapshot/src/run/fixup_poll.rs`); a
// start's resume passes by a batch still waiting ([`waits`]) and runs one whose commit arrived. The attempt is like any other: the
// tree brought to `origin/main`, each change carried, the fix-up's commit carried on top by the same `make carry COMMIT=`
// ([`Fix::top`], which writes one `fixed` line with the carry's `code`), then `make land` over the batch's own tasks. It is carried
// again, and the tree not simply set at the commit, so that a main that moved meanwhile is met as every other attempt meets it.
//
// A snapshot batch's candidate is the ref itself, the commit already on it. Its run records the arrival as a `fixed` line, `code` 0
// ([`Fix::on_candidate`]), and a candidate formed again, without the changes held out of it, that cannot take the commit records
// its drop, `code` 1 ([`Fix::drop_off`]). A revert or a hold-out moves the ref off the commit, so every read takes the commit from
// the log's `fixed` line first.
//
// One fix-up a batch ([`Fix::spent`], read from the log so that a resumed batch counts it): a red that the fix-up's own gate still
// shows is read as if there were no fix-up - a placed one ejects, an unplaced one halves. The commit rides every later set of the
// batch (the rest after an ejection, a halving's sets), since the changes that stay still need their share of it. Where its carry
// onto such a set stops, it is dropped for the rest of the batch: the `fixed` line's code is not 0 and the tree is put back.
//
// The fix-up's own faults ([`own`]) drop the commit for the rest of the batch too (a `fixed` line, `code` 1, with its `own` units),
// and the set runs again without it ([`Fix::own_red`]). The commit is no change of the set, so its faults would otherwise be
// charged to changes that are sound. There are two kinds:
//
// - A red that names the fix-up's own delta and no change of the set, such as a test file it added with a lint. Placed on no
//   change, it would halve the batch with the commit riding every half, and eject each change for it.
// - A first-pass row that names a file of its commit, even where a change holds the file too. Its hand-in asks none of the
//   landing's first pass, so this is the first place such a row shows: an owed claim of an engine edit, a file past the bar.
//   Read as that change's refusal it would eject the change; naming only the fix-up's files it would stop the runner. A row the
//   fix-up did not cause comes back on the run without it, at the cost of one more first pass.
//
// A carry of the commit that stops on the lane's own tree (a `make` that cannot start, the carry's [`super::CARRY_REFUSED`], no
// conflict) stops the runner with the batch open and the commit kept ([`Fix::top`]), as such a carry of a change does. And the long
// wait's line reads the ref ([`holds`]): where it was moved to anything but the one commit the lane takes, the line says what it
// holds.
//
// A batch red in both kinds has its ejections first, and then the fix-up for what is left; the price is one more gate:
//
// - Where the record places every red on one change each, the changes holding a red of another kind are ejected and a change red
//   only in what one pass fixes stays. The rest runs again, and where that run is red only in one-pass reds the fix-up follows.
// - Where a red is placed on several changes or on none, the reds that no fix-up answers - those of another kind, and a one-pass
//   red placed on no change - are read alone ([`stray`]). Placed on one change each, those changes are ejected directly; else the
//   halving runs over their candidates, the other changes riding, or over every change where there are no candidates.
// - No fix-up is asked inside a halving. There, while the batch's fix-up is not spent, a run red only in one-pass reds that the
//   fix-up can answer ([`held`]) ejects nothing: none of its changes holds the red that the halving seeks, so it is read green.
//   Once the halving ends, what has not landed runs as one and, red in those reds alone, asks the fix-up.

use std::path::Path;

use serde_json::{json, Value};

use super::{
    features, git, in_tree, outcome, short, spec_of, tokens, HandIn, Lane, Redden, CARRY_REFUSED,
};
use crate::attribute::{self, Change, Red, Verdict};
use crate::dispatch::builder;
use crate::log::{self, Batch, BatchState};
use crate::place::Place;
use crate::repairs;

pub mod across;
pub mod fixed;
pub mod fold;
pub mod head;
pub mod late;
pub mod state;
pub mod step;
pub mod stuck;
pub mod unbriefed;

pub use step::owed;

use state::asked;

pub use crate::batch_ref::{holds, REF};
// The fix-up entry's kind and `why`.
pub const KIND: &str = "fixup";
// The fix-up entry's key that holds its first-pass rows whole, as the queue's reader takes it.
const REFUSED: &str = karo_queue::builder_queue::repairs::REFUSED;
// The reds the `owed` line names before "(+k more)", so that the line `make lane-wait` prints stays one line. A GUESS knob, for
// reading alone.
const NAMED: usize = 5;

// The units of `reds` one pass fixes.
#[must_use]
pub fn one_pass(reds: &[Red]) -> Vec<String> {
    let fixed = reds.iter().filter(|r| r.one_pass());
    fixed.map(|r| r.unit.clone()).collect()
}

// Says where the list of reds is not whole: each phase of the red attempt's `output` that failed naming no red
// (`attribute::phases::unread`) is added to its `units` and, where a fix-up can be asked, to its `one_pass`, so a builder sent to
// mend them reads that this phase's reds are missing. Asked after the reds are placed, because such a phase names no change, and a
// red placed on none would bisect the batch. A red naming no unit at all is left with none, as that is how a red the record does
// not hold is known.
pub fn not_whole(units: &mut Vec<String>, one_pass: &mut Vec<String>, reds: &[Red], output: &str) {
    if units.is_empty() {
        return;
    }
    let unread = attribute::phases::unread(output, reds);
    if !one_pass.is_empty() {
        one_pass.extend(unread.iter().cloned());
    }
    units.extend(unread);
}

// The verdict on the reds that no fix-up answers (the module's doc, a batch red in both kinds): `reds` less every one-pass red that
// names a change of `changes`, attributed alone. What is left is a red of another kind, or a one-pass red placed on no change.
#[must_use]
pub fn stray(reds: &[Red], changes: &[Change]) -> Verdict {
    let placed =
        |r: &Red| attribute::attribute(std::slice::from_ref(r), changes) != Verdict::Unplaced;
    // an owed guard message is the fix-up's wherever it is placed (`Red::rides`)
    let left: Vec<Red> = reds
        .iter()
        .filter(|r| !(r.one_pass() && (r.rides() || placed(r))))
        .cloned()
        .collect();
    attribute::attribute(&left, changes)
}

// Whether the red attempt `out` is red only in one-pass reds the fix-up can answer: while the batch's fix-up is not spent, a
// halving's run so red ejects nothing, is read green by the halving, and keeps its changes for the fix-up.
#[must_use]
pub fn held(out: &Redden) -> bool {
    let only = !out.units.is_empty() && out.units.iter().all(|u| out.one_pass.contains(u));
    only && (out.verdict != Verdict::Unplaced || !step::riding(&out.one_pass).is_empty())
}

// Whether a first-pass refusal is one that the fix-up can fix, so that it is read as a red and [`owed`] asks for the fix-up with
// the rows whole in its entry. A row that is cut short in the refusal may lose its path and so name no change; stopping the runner
// for it would leave the lane idle over something a builder can mend.
//
// True where every row `rows` of batch `id`'s refusal that names no change is one a fix-up fixes (`attribute::Red::one_pass`),
// every unit of the red `red` is one-pass, and the batch's one fix-up is not spent. Any other such refusal stops the runner: a row
// no fix-up fixes, a red of another kind beside it (no ejection is read past a refusal, the simpler choice), a spent fix-up, or a
// halving, which the caller rules out because a prefix's refusal is no red it seeks.
#[must_use]
pub fn refused(l: &Lane, id: &str, rows: &[String], red: &Redden) -> bool {
    step::fixes(rows, &red.units, &red.one_pass, Fix::read(l, id).spent)
}

// The whole text, one row a line, of each first-pass row among `units` that the attempt file `attempt` holds: the unit cuts the
// text, and the fix-up's builder needs it all. Empty where there is none.
fn rows_whole(tree: &Path, attempt: &str, units: &[String]) -> String {
    let output = std::fs::read_to_string(attempt).unwrap_or_default();
    let reds = attribute::reds(&[], ("", ""), &Place::read(tree, &[]), &output);
    reds.iter()
        .filter(|r| units.contains(&r.unit))
        .filter_map(attribute::Red::row_text)
        .collect::<Vec<_>>()
        .join("\n")
}

// The fix-up's own reds (the module's doc): the units of `reds` that name the delta of the batch's fix-up, where it has one not
// dropped, and no change of `changes`, read as [`attribute::attribute`] places a red; and every first-pass row naming a file of
// that delta, whatever change holds it too ([`Red::row_naming`]).
pub fn own(l: &Lane, id: &str, tree: &Path, reds: &[Red], changes: &[Change]) -> Vec<String> {
    let Some(commit) = Fix::read(l, id).commit else {
        return Vec::new();
    };
    let args = ["diff-tree", "--no-commit-id", "--name-only", "-r", &commit];
    let files = git(tree, &args).1.lines().map(str::to_owned).collect();
    owned(files, reds, changes)
}

// [`own`] over the files `files` of the fix-up's delta.
fn owned(files: Vec<String>, reds: &[Red], changes: &[Change]) -> Vec<String> {
    let fix = Change {
        files,
        tasks: Vec::new(),
    };
    let mut all = changes.to_vec();
    all.push(fix.clone());
    // a first-pass row over its delta is its own though a change holds the file too, else a red placed on it alone
    let on_it = |r: &&Red| {
        let one = attribute::attribute(std::slice::from_ref(*r), &all);
        r.row_naming(&fix) || one == Verdict::Placed(vec![(changes.len(), vec![r.unit.clone()])])
    };
    reds.iter().filter(on_it).map(|r| r.unit.clone()).collect()
}

// A batch's fix-up, as its run holds it.
#[derive(Debug, Default)]
pub struct Fix {
    // A fix-up was asked for this batch: no second one.
    pub spent: bool,
    // Asked in this run: the run ends, the batch open.
    pub waiting: bool,
    // The fix-up's commit, carried on top of every set from its arrival until a run drops it.
    pub commit: Option<String>,
}

// What the ref of the `fixup` line `line` holds, where it names one ([`state::At`]).
fn at(common: &Path, line: &Value) -> Option<state::At> {
    let name = line["ref"].as_str()?;
    let sha = |rev: &str| {
        let said = git(common, &["rev-parse", "--verify", "-q", rev]).1;
        said.trim().to_owned()
    };
    Some(state::At {
        tip: sha(name),
        parent: sha(&format!("{name}^")),
    })
}

// The fix-up's commit, where it arrived: the commit at the `fixup` line's `ref` whose parent is its `base` (the module's doc).
fn arrived(common: &Path, line: &Value) -> Option<String> {
    state::taken(line, at(common, line)?)
}

// Whether the open batch `b` still waits for its fix-up's commit: a resume passes it by.
#[must_use]
pub fn waits(l: &Lane, b: &Batch) -> bool {
    let line = asked(&b.lines, &b.id).filter(|_| b.state == BatchState::Fixing);
    line.is_some_and(|x| state::commit(&b.lines, &b.id, x, &|x| at(l.common, x)).is_none())
}

// An ended batch's fix-up (`make lane-end`): the commit that arrived, its repair entry, and whether a run of the batch dropped it
// (a `fixed` line, code not 0). Read before the batch's ref is deleted, since an arrival is read at the ref.
#[derive(Debug)]
pub struct Ended {
    pub commit: String,
    pub repair: String,
    pub dropped: bool,
}

// Batch `id`'s fix-up among its `lines`, where one was asked and its commit arrived.
#[must_use]
pub fn of_ended(common: &Path, lines: &[Value], id: &str) -> Option<Ended> {
    let line = asked(lines, id)?;
    let commit = state::commit(lines, id, line, &|x| at(common, x))?;
    Some(Ended {
        commit,
        repair: line["repair"].as_str().unwrap_or("its repair").to_owned(),
        dropped: state::dropped(lines, id),
    })
}

// The batch's end. A fix-up that arrived and whose delta `origin/main` lacks is carried onto `staging` or kept, and said on one
// `owed` line (`crate::fixup_carry::at_end`), since the ref that holds it is then deleted and the work would be lost with it.
pub fn ended(l: &Lane, id: &str) {
    let lines = log::batches(&log::read(l.common))
        .into_iter()
        .rev()
        .find(|b| b.id == id)
        .map_or(Vec::new(), |b| b.lines);
    let words = crate::fixup_carry::at_end(l.common, &lines, id);
    if !words.is_empty() {
        let _ = l.append("owed", &json!({"batch": id, "line": words}));
    }
    let _ = git(l.common, &["update-ref", "-d", &format!("{REF}{id}")]);
    let lint = karo_queue::builder_queue::repairs::linted::KEPT;
    let _ = git(l.common, &["update-ref", "-d", &format!("{lint}{id}")]);
}

impl Fix {
    // Batch `id`'s fix-up as the log and its ref have it: asked or not, and its commit where it arrived and no run dropped it.
    #[must_use]
    pub fn read(l: &Lane, id: &str) -> Self {
        state::fix(&log::read(l.common), id, &|x| at(l.common, x))
    }

    // Records the arrival, for a snapshot batch's run, whose candidate is the ref itself and so already holds the commit: one
    // `fixed` line, `code` 0, where the batch has a commit that no `fixed` line names yet, so that a later run can read it after
    // the ref moved.
    //
    // # Errors
    //
    // The line that could not be written.
    pub fn on_candidate(&self, l: &Lane, id: &str) -> Result<(), String> {
        let Some(commit) = &self.commit else {
            return Ok(());
        };
        let lines = log::read(l.common);
        let named =
            |x: &Value| x["event"] == "fixed" && x["batch"] == id && x["commit"] == commit.as_str();
        if lines.iter().any(named) {
            return Ok(());
        }
        l.append("fixed", &json!({"batch": id, "commit": commit, "code": 0}))
    }

    // Drops the commit for the rest of the batch where a candidate formed again without the changes held out of it could not take
    // it (`hold_out` in `lane_snapshot/src/run/snapshot/out.rs`): one `fixed` line, `code` 1, so that neither this run's later
    // candidates nor a later run take it, nor record a review's findings as fixed by it.
    //
    // # Errors
    //
    // The line that could not be written.
    pub fn drop_off(&mut self, l: &Lane, id: &str) -> Result<(), String> {
        let Some(commit) = self.commit.take() else {
            return Ok(());
        };
        l.append("fixed", &json!({"batch": id, "commit": commit, "code": 1}))
    }

    // Drops the fix-up for a red of its own (the module's doc): where `own` names units ([`own`]) and the batch has its commit, one
    // `fixed` line, `code` 1 and those units as `own`, and the commit dropped for the rest of the batch, whose set runs again
    // without it. Returns the dropped commit, else none.
    //
    // # Errors
    //
    // The line that could not be written.
    pub fn own_red(
        &mut self,
        l: &Lane,
        id: &str,
        own: &[String],
    ) -> Result<Option<String>, String> {
        let Some(commit) = self.commit.clone().filter(|_| !own.is_empty()) else {
            return Ok(None);
        };
        self.commit = None;
        let fields = json!({"batch": id, "commit": commit, "code": 1, "own": own});
        l.append("fixed", &fields).map(|()| Some(commit))
    }

    // Carries the fix-up's commit on top of the set just carried onto `tree`, where the batch has one, and writes one `fixed` line.
    // A carry that stops drops the commit for the rest of the batch, the tree put back where the set's carries left it; but one
    // stopped on the lane's own tree, with no conflict, stops the runner with the batch open and the commit kept.
    //
    // # Errors
    //
    // The line that could not be written; the lane's own stop.
    pub fn top(&mut self, l: &Lane, id: &str, tree: &Path) -> Result<(), String> {
        let Some(commit) = self.commit.clone() else {
            return Ok(());
        };
        let before = git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned();
        let arg = format!("COMMIT={commit}");
        let mut carry = in_tree(tree, &["--no-print-directory", "carry", &arg], &[]);
        let carry = karo_os::spawn::output(&mut carry);
        let (code, out, err) = outcome(carry);
        let conflict = git(tree, &["diff", "--name-only", "--diff-filter=U"]).1;
        let came = state::carried(code, &format!("{out}{err}"), &conflict);
        self.topped(l, (id, tree, &before), &commit, (code, &err, &came))
    }

    // What the carry of `commit` onto `tree` came to (`came`, its exit `code` and stderr `err`), as [`Self::top`] says: the tree
    // put back at `before` where it was dropped.
    fn topped(
        &mut self,
        l: &Lane,
        (id, tree, before): (&str, &Path, &str),
        commit: &str,
        (code, err, came): (i32, &str, &state::Carry),
    ) -> Result<(), String> {
        if *came == state::Carry::Stopped {
            let fields = json!({"batch": id, "code": code, "conflict": [], "fixup": commit});
            l.append("carry", &fields)?;
            return Err(format!(
                "lane: batch {id}: the carry of its fix-up {} stopped (exit {code}) on the lane's own tree, no change named - the batch stays open and the fix-up kept, resumed at the next make lane-start: {}",
                short(commit),
                err.trim()
            ));
        }
        if *came == state::Carry::Dropped {
            let _ = git(tree, &["cherry-pick", "--abort"]);
            let _ = git(tree, &["reset", "-q", "--hard", before]);
            self.commit = None;
        }
        l.append(
            "fixed",
            &json!({"batch": id, "commit": commit, "code": code}),
        )
    }
}

// The reds as the `owed` line names them: the first [`NAMED`], the rest counted.
#[must_use]
pub fn shown(units: &[String]) -> String {
    let first = units[..units.len().min(NAMED)].join(", ");
    if units.len() <= NAMED {
        return first;
    }
    format!("{first} (+{} more)", units.len() - NAMED)
}

// The `fixup` line's field of a fix-up owed while the gate ran (`stream`).
pub const EARLY: &str = "early";
// The early `fixup` line's field holding the words its fold added (`fold::fold`), said again at the gate's end.
pub const FOLDED: &str = "folded";
// The early `fixup` line's field naming its gate's start, that gate's `t0`.
pub const T0: &str = "t0";

// Batch `id`'s `fixup` line owed while its attempt `n`'s gate ran, from the log under the common directory `common`; where the line
// names an `attempt`, only for that attempt's file `attempt`. The gate beside a tier review shares its number with the next
// attempt, which a fix-up owed beside the review must not answer. The line names its repair, as [`ask`] writes every one.
#[must_use]
pub fn early_at(common: &Path, id: &str, n: usize, attempt: &str) -> Option<Value> {
    let own = |x: &&Value| {
        x["event"] == KIND
            && x["batch"] == id
            && x["n"] == n
            && x[EARLY] == true
            && x["repair"].is_string()
            && (x["attempt"].is_null() || x["attempt"] == attempt)
    };
    log::read(common).iter().rev().find(own).cloned()
}

// Asks for the fix-up (the module's doc, the wait): the batch as carried, `tree`'s HEAD, kept at its ref; the one entry filed over
// `todo` with the red `units` of attempt `n` (its file `attempt`); every fix-up ended superseded since the last one asked folded
// into it ([`fold`]); and the `fixup` line written, `early` the start of a gate that is still running. Returns the entry's id, the
// ref's name and its builder's brief with the fold's words after it; none where the ref cannot be kept.
//
// # Errors
//
// The entry or the line that could not be written; a set whose filing feature has no spec directory in the tree (`spec_of`).
fn ask(
    l: &Lane,
    (id, tree): (&str, &Path),
    todo: &[&HandIn],
    (n, units, attempt): (usize, &[String], &str),
    early: Option<&str>,
) -> Result<Option<step::Asked>, String> {
    let base = git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned();
    let name = format!("{REF}{id}");
    if git(l.common, &["update-ref", &name, &base]).0 != Some(0) {
        return Ok(None);
    }
    let features = features(todo);
    let mixed = super::mixed(todo);
    let tasks: Vec<String> = todo.iter().flat_map(|h| tokens(h, mixed)).collect();
    let entry = repairs::Entry {
        feature: spec_of(tree, id, features.first().map_or("", String::as_str))?,
        tasks,
        kind: KIND.to_owned(),
        ejected: Vec::new(),
        batch: id.to_owned(),
        why: KIND.to_owned(),
        units: units.to_vec(),
        attempt: attempt.to_owned(),
    };
    // a first-pass row's whole text, which its unit cuts, for the brief
    let whole = rows_whole(tree, attempt, units);
    let keys: Vec<(&str, &str)> = [(REFUSED, whole.as_str())]
        .into_iter()
        .filter(|(_, v)| !v.is_empty())
        .collect();
    let now = karo_gate_core::record::repo::utc_now();
    let r = repairs::file_with(l.common, &now, &entry, &keys)?;
    // every fix-up ended superseded since the last one asked is folded into this one, before its `fixup` line
    let folded = fold::fold(l, &r, id)?;
    let all = units_of(&entry_of(l, &r));
    // the brief of its builder, as the queue offers the entry: `karo_queue`'s reader, so there is one wording for both
    let brief = karo_queue::builder_queue::repairs::Repair {
        id: r.clone(),
        key: entry
            .feature
            .chars()
            .take_while(char::is_ascii_digit)
            .collect(),
        tasks: entry.tasks.clone(),
        kind: KIND.to_owned(),
        units: all,
        ..Default::default()
    }
    .command();
    let carried: Vec<&str> = todo.iter().map(|h| h.commit.as_str()).collect();
    let mut fields = json!({"batch": id, "n": n, "repair": r, "base": base, "ref": name, "units": units, "carried": carried});
    if let Some(t0) = early {
        fields[EARLY] = json!(true);
        fields["attempt"] = json!(attempt);
        // its gate's start, the `t0` of the `beside` line that gate writes, by which the hand-in tells that this gate has ended
        // (the hand-in crate's `hand_in/fixup/later.rs`): in older logs the gate of the fix-up check wrote to the same file
        fields[T0] = json!(t0);
        // kept for the line said at the gate's end: the early line that says it may be the runner's alone, read by no session
        fields[FOLDED] = json!(folded);
    }
    let brief = format!("{brief}{folded}");
    l.append(KIND, &fields)?;
    Ok(Some(step::Asked {
        repair: r,
        name,
        brief,
    }))
}

// Asks for the fix-up while the gate still runs (`stream`'s doc), so that its builder need not wait for the gate's end: batch
// `id`'s attempt `n` of `todo` in `tree` is red so far in `units`, each one pass fixes and placed on a change. It is asked as
// [`owed`] asks it, with the `fixup` line marked [`EARLY`] and one `owed` line saying the gate still runs. Nothing is done where
// the ref cannot be kept: the attempt's end asks.
//
// `beside`, the lint and format reds so far, is given for a gate beside the owed tier review or fix-up check, and for every gate
// where the runner dispatches builders. The lint head start is then made first, in a tree of its own ([`head::beside`]), since the
// gate holds the lane's tree to its end:
//
// - A head start that would be taken whole is held ([`head::Head::Held`]). No builder starts and the `owed` line is deferred. For a
//   gate beside the review, the poll takes the head start once the gate and the review's reply are in with no other red joined
//   (`head::held`), else it briefs the builder (`unbriefed`). For any other gate, the attempt's end makes the head start again in
//   the lane's tree, and takes it or briefs the builder ([`owed`]).
// - Otherwise the builder is owed now, its line naming the head start: the runner starts it where it dispatches builders, else the
//   line wakes the session. The gate's later reds, and a red review's late reply ([`reply_after`]), are appended to the repair
//   ([`wake`]). They ride the `owed` line of a builder at work, whose hand-in is refused until it mends them; one that ended with
//   nothing handed in is started again on the entry as it then stands. The attempt's end ([`owed`]) makes no second head start for
//   a builder the runner started here.
//
// Where `beside` is `None` the `owed` line wakes the session, and the head start is made at the gate's end.
//
// # Errors
//
// [`ask`]'s.
pub fn early(
    l: &Lane,
    (id, tree): (&str, &Path),
    todo: &[&HandIn],
    n: usize,
    units: &[String],
    (attempt, t0, beside): (&str, &str, Option<&head::Lint>),
) -> Result<(), String> {
    // a ref that cannot be kept owes nothing now: the attempt's end asks as before
    let Some(asked) = ask(l, (id, tree), todo, (n, units, attempt), Some(t0))? else {
        return Ok(());
    };
    let line = early_line(id, (n, units, attempt), todo.len(), &asked);
    owe_early(l, (id, tree), &asked.repair, &line, (attempt, beside))
}

// The `owed` line of batch `id`'s fix-up `asked` while attempt `n`'s gate runs, red so far in `units`, its `count` changes carried.
fn early_line(
    id: &str,
    (n, units, attempt): (usize, &[String], &str),
    count: usize,
    asked: &step::Asked,
) -> String {
    let step::Asked {
        repair: r,
        name,
        brief,
    } = asked;
    format!(
        "lane: batch {id} red at attempt {n} in what one pass fixes ({}), its gate still running - nothing ejected, the batch open with its {count} change(s) carried at {name}: ONE fix-up builder is owed now (repair {r}, kind fixup), its one commit on top of that ref the batch's next attempt, taken once this attempt ends: {attempt} - brief it: {brief}",
        shown(units),
    )
}

// The fix-up asked early as repair `r`, owed by `line` ([`early`]'s doc): its head start made first where `beside` names the reds.
fn owe_early(
    l: &Lane,
    (id, tree): (&str, &Path),
    r: &str,
    line: &str,
    (attempt, beside): (&str, Option<&head::Lint>),
) -> Result<(), String> {
    // the builder is started now for what a head start made in a tree of its own leaves ([`early`]'s doc)
    if let Some(lint) = beside {
        let free = karo_lane::tiers::runner_dispatches(l.common);
        // else held (`free` takes none whole), its line deferred below, as `free` says the knob is `runner`
        if let head::Head::Words(words) = head::beside(l, (id, r), (tree, lint), attempt, free)? {
            let line = format!("{line}{words}");
            return builder::owe(l.common, l.env, (id, r), &brief_of(l, r), &line).map(|_| ());
        }
    }
    let mut fields = json!({"batch": id, "line": line, "repair": r});
    // where the runner briefs its builder once the gate ends, or a head start held whole waits for that gate and the review's
    // reply, no session is woken for it now
    if builder::deferred(l.common, (id, r)) {
        builder::defer(&mut fields);
    }
    l.append("owed", &fields)
}

// Adds later reds to the one fix-up, so that one pass mends them all: batch `id`'s fix-up, asked by the `fixup` line `asked` while
// a gate ran ([`early`]), takes the `units` it lacks into its repair entry in place ([`amend`]), and one `owed` line names the reds
// added ([`wake`]), so that the builder at work hears of them, or one not yet at work is briefed. `how` says where they came from
// (`its gate still running`, `its tier review's reply`). Nothing is written where every unit is in the entry already, so a red is
// said once.
//
// # Errors
//
// The entry or the line that could not be written.
pub fn append(
    l: &Lane,
    id: &str,
    asked: &Value,
    units: &[String],
    how: &str,
) -> Result<Vec<String>, String> {
    let added = amend(l, asked, units)?;
    if let Some(r) = asked["repair"].as_str().filter(|_| !added.is_empty()) {
        wake(l, id, r, (&added, how), None)?;
    }
    Ok(added)
}

// The units of `units` the repair of the `fixup` line `asked` lacked, amended into its entry in place; none where the line names
// no repair.
//
// # Errors
//
// The entry that could not be written.
pub fn amend(l: &Lane, asked: &Value, units: &[String]) -> Result<Vec<String>, String> {
    asked["repair"]
        .as_str()
        .map_or(Ok(Vec::new()), |r| repairs::amend(l.common, r, units))
}

// The wake for reds appended to batch `id`'s repair `r`: one `owed` line naming the reds `added` (`appended`), `how` they came, the
// brief of the entry as it now stands, and, where `root` names one, the red crate that every other red crate of the entry builds on
// (the stream's `root::of`), so that the builder mends that one first.
//
// # Errors
//
// The line that could not be written.
pub fn wake(
    l: &Lane,
    id: &str,
    r: &str,
    (added, how): (&[String], &str),
    root: Option<&str>,
) -> Result<(), String> {
    let brief = brief_of(l, r);
    let hint = root.map_or(String::new(), |c| {
        format!("; likely one root: {c} (every other red crate builds on it - mend it first)")
    });
    let line = format!(
        "lane: batch {id} red again in what one pass fixes ({}), {how}{hint} - appended to its one fix-up (repair {r}), whose builder mends them in the same pass: tell the builder at work on it, or brief it: {brief}",
        shown(added),
    );
    let mut fields = json!({"batch": id, "line": line, "repair": r, "appended": added});
    if let Some(c) = root {
        fields["root"] = json!(c);
    }
    // Reds appended before the runner's builder starts go into its one brief at the gate's end. After it started they ride its
    // line, and its hand-in names them; a builder that has ended is restarted in its tree on the entry as it now stands.
    if builder::deferred(l.common, (id, r)) {
        builder::defer(&mut fields);
        return l.append("owed", &fields);
    }
    match builder::appended(l.common, Path::new("/proc"), (id, r)) {
        builder::Appended::Restart => {
            fields["line"] = json!(format!(
                "lane: batch {id} red again in what one pass fixes ({}), {how}{hint} - appended to its one fix-up (repair {r}) after the runner's builder ended with nothing handed in: restarted in its tree on the entry as it now stands - the tree's uncommitted edits are its earlier run's work on this repair, carried on, not undone; brief it: {brief}",
                shown(added),
            ));
            builder::owe_with(l.common, l.env, (id, r), &brief, fields).map(|_| ())
        }
        builder::Appended::AtWork => {
            let _ = builder::ride(l.common, (id, r), &mut fields);
            fields["line"] = json!(format!(
                "lane: batch {id} red again in what one pass fixes ({}), {how}{hint} - appended to its one fix-up (repair {r}) while the runner's builder works on it: its hand-in is refused until it mends them (468 T228); brief it: {brief}",
                shown(added),
            ));
            l.append("owed", &fields)
        }
        builder::Appended::Rides => {
            let _ = builder::ride(l.common, (id, r), &mut fields);
            fields["line"] = json!(format!(
                "lane: batch {id} red again in what one pass fixes ({}), {how}{hint} - appended to its one fix-up (repair {r}) after the runner's builder handed in or began to: the batch's next attempt shows any it leaves; brief it: {brief}",
                shown(added),
            ));
            l.append("owed", &fields)
        }
        builder::Appended::Unowned => l.append("owed", &fields),
    }
}

// The command that briefs repair `r`'s builder, in the queue's own wording, from its entry as `repairs.jsonl` now holds it.
pub fn brief_of(l: &Lane, r: &str) -> String {
    let entry = entry_of(l, r);
    karo_queue::builder_queue::repairs::Repair {
        id: r.to_owned(),
        key: entry["feature"]
            .as_str()
            .unwrap_or_default()
            .chars()
            .take_while(char::is_ascii_digit)
            .collect(),
        tasks: strings(&entry["tasks"]),
        kind: KIND.to_owned(),
        units: units_of(&entry),
        ..Default::default()
    }
    .command()
}

// Repair `r`'s entry as `repairs.jsonl` now holds it (null where none).
#[must_use]
pub fn entry_of(l: &Lane, r: &str) -> Value {
    repairs::read(l.common)
        .into_iter()
        .find(|e| e["repair"] == r)
        .unwrap_or_default()
}

// The strings of `list`, where it is one.
fn strings(list: &Value) -> Vec<String> {
    let each = list.as_array().into_iter().flatten();
    each.filter_map(Value::as_str).map(str::to_owned).collect()
}

// The units of the repair entry, or of the `linted` line, `entry`.
#[must_use]
pub fn units_of(entry: &Value) -> Vec<String> {
    strings(&entry["units"])
}

// Joins the tier review's reply to a fix-up owed beside the review, so that one fix-up answers both sets of reds: where batch `b`
// awaits its fix-up's commit ([`waits`]), was asked for it while the gate beside its review ran (its last `fixup` line is
// [`EARLY`]), and the reply is now recorded red, the reply's `units` are appended to that repair ([`append`]). It is done at the
// step's poll because the lane is the entry's one writer, and its runner polls such a batch at every step. A reply that comes after
// the commit arrived is not taken here (`late`).
//
// # Errors
//
// [`append`]'s.
pub fn reply_after(l: &Lane, b: &Batch, units: &[String]) -> Result<(), String> {
    let Some(line) = asked(&b.lines, &b.id).filter(|x| x[EARLY] == true) else {
        return Ok(());
    };
    if units.is_empty() || !waits(l, b) {
        return Ok(());
    }
    append(
        l,
        &b.id,
        line,
        units,
        "its tier review's reply recorded red",
    )
    .map(|_| ())
}

#[cfg(test)]
pub mod tests;
