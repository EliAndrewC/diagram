// A RED BATCH'S FIX-UP (feature 461 T120; US4, FR-004 and FR-005 as amended 2026-11-28, the GM: "6 tasks landed, so let's fix all
// the coverage issues all at once"): a batch red ONLY in what one pass fixes - lines no test reaches (a file the cover step lists),
// a lint, a format ([`crate::attribute::Red::one_pass`]) - every such red naming a change of the set, ejects NOTHING. WHY: before
// it each placed coverage red ejected its change to a repair builder and a further gate of its own (batch 461-6, 2026-11-28: one
// coverage gap ejected 461 T82/T94 as repair r12).
//
// THE WAIT ([`owed`], called once a hooks-only red has had its re-run, `flaky`): the lane's tree's HEAD - the batch AS CARRIED,
// every change of the set on the base the lane carried them onto - is kept at `refs/l7r/batch/<id>` ([`REF`]; plan D22's candidate
// ref, so the staged setting re-points one name); ONE entry of `repairs.jsonl` for the whole batch (kind and `why` `fixup`,
// `ejected` empty - so a resumed batch files it once, `repairs::file` - `tasks` every task of the set, `units` the reds, `attempt`
// the attempt's file); one `fixup` line (`n`, `repair`, `base`, `ref`, `units`, `carried`), from which the batch reads `awaiting
// its fix-up` (`l7r_shared::lane_log::BatchState::Fixing`); ONE `owed` line, FR-005's fix-up wake; and the batch's run ends there,
// the batch OPEN, no `landed` line. The `owed` line ends with the command that briefs that builder (461 T155: `make builder-brief
// ... KIND=fixup REPAIR=r<n>`, the queue's own wording of it, `l7r_shared::builder_queue::repairs`), whose tree is handed out at
// the ref and whose hand-in moves the ref onto its one commit (`land/hand_in/fixup.rs`). Nothing joins it meanwhile (the freeze, 461 T101: a step forms no batch beside an open one).
//
// THE FIX-UP'S COMMIT IS THE BATCH'S NEXT ATTEMPT, never a hand-in of the queue ([`arrived`]): ONE commit whose parent is the
// `fixup` line's `base`, at that same ref. A live runner's step takes it at its next poll ([`poll`]); a start's resume passes a
// batch still waiting by ([`waits`]) and runs one whose commit arrived. The attempt is every attempt's: the tree brought to
// `origin/main`, each change carried, then the fix-up's commit carried on top by the same `make carry COMMIT=` ([`Fix::top`]; one
// `fixed` line, its `code`), then `make land` over the batch's own tasks. WHY re-carried and not the tree set at the commit: a
// main that moved meanwhile is met as every other attempt meets it (the easier route, one road for the tree). A SNAPSHOT batch's
// candidate is the ref itself, the commit already on it: its run records the arrival as a `fixed` line, `code` 0
// ([`Fix::on_candidate`]), and a cut that cannot take the commit again records its drop, `code` 1 ([`Fix::drop_off`]) - since a
// revert or a cut moves the ref off the commit, every read takes the commit from the log's `fixed` line first (464 T21).
//
// ONE FIX-UP A BATCH ([`Fix::spent`], read from the log so a resumed batch counts it): a red the fix-up's own gate shows again is
// read by today's rules - placed ejects, unplaced halves. The commit RIDES every later set of the batch (the rest after an
// ejection, a halving's sets), since the changes that stay still need their share of it (US4: "only what one such pass cannot fix
// leaves the batch"); where its carry onto such a set stops, it is dropped for the rest of the batch (the `fixed` line's code not
// 0, the tree put back), and what is then red is read by today's rules.
//
// THE FIX-UP'S OWN FAULTS (461 T156): a red attempt whose reds name the fix-up's own delta and no change of the set ([`own`]: a
// test file it added with a lint, a file it added with lines no test reaches) DROPS the commit for the rest of the batch (a `fixed`
// line, `code` 1, its `own` units) and runs the set again by the rules before it ([`Fix::own_red`]) - WHY: the commit is no change
// of the set, so the red was placed on none and halved with the commit riding every half, each change ejected for the fix-up's
// fault. A carry of the commit that stops on the lane's own tree (a `make` that cannot start, the carry's [`super::CARRY_REFUSED`],
// no conflict) stops the runner with the batch open, the commit kept ([`Fix::top`]), as a change's carry so stopped does. And the
// long wait's line reads the ref ([`holds`]): a ref moved to anything but the one commit the lane takes says what it holds.
//
// A FIRST-PASS ROW OVER THE FIX-UP'S OWN DELTA IS THE FIX-UP'S (461 T168, with T156's first): a fix-up that edits engine code can
// leave the batch's landing a row its hand-in's own first pass did not refuse - an owed claim (`path::qualname#label`) whose round
// was in flight at the hand-in, a review-gate declaration - naming a file its commit holds. Such a row ([`own`]) drops the commit
// and the set runs again, as a red of its own does, though a change holds the file too: WHY, the row was routed to that change as
// its refusal, ejecting it for the fix-up's fault, and a row naming only the fix-up's files stopped the runner. A row the fix-up
// did not cause comes back on the run without it, read by the rules before it - one more first pass, its cost.
//
// A BATCH RED IN BOTH KINDS (the plan is silent on the order; the brief's: eject first, then fix up what is left): where the
// record places every red on one change each, the changes holding a red of another kind are ejected as today and a change red
// only in what one pass fixes STAYS - the rest runs again, and where that run is red only in one-pass reds the fix-up follows.
// Label: the easier route, at one more gate. Where a red is placed on several changes or on none (461 T165), the reds no fix-up
// answers - another kind's, and a one-pass red placed on no change - are read ALONE ([`stray`]): placed on one change each, those
// changes are ejected directly (c); else the halving runs over their candidates alone, the others riding (a), or over every change
// (b, e). Inside a halving, before the batch's one fix-up, a run red only in one-pass reds placed on its changes ([`held`]) ejects
// nothing: the halving reads it green (none of its changes holds the red it seeks) and its changes stay, so once the halving ends
// what is still unlanded runs as one and, red in those reds alone, asks the fix-up (d). No fix-up is asked inside a halving.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{json, Value};

use super::{
    features, git, in_tree, outcome, short, spec_of, tokens, HandIn, Lane, Redden, CARRY_REFUSED,
};
use crate::attribute::{self, Change, Red, Verdict};
use crate::dispatch::builder;
use crate::log::{self, Batch, BatchState};
use crate::repairs;

pub(super) mod across;
pub(super) mod fixed;
mod fold;
pub(super) mod head;
pub(super) mod late;
pub(super) mod stuck;
mod unbriefed;

// Where a batch as carried is kept, its id after it (plan D22's candidate ref).
pub const REF: &str = "refs/l7r/batch/";
// The fix-up entry's kind and `why`.
pub const KIND: &str = "fixup";
// The fix-up entry's key holding its first-pass rows whole (462 T627), as the queue's reader takes it.
const REFUSED: &str = l7r_shared::builder_queue::repairs::REFUSED;
// The reds the `owed` line names before "(+k more)": the line `make lane-wait` prints stays one line (a GUESS knob, a reading aid).
const NAMED: usize = 5;

// The units of `reds` one pass fixes.
pub(super) fn one_pass(reds: &[Red]) -> Vec<String> {
    let fixed = reds.iter().filter(|r| r.one_pass());
    fixed.map(|r| r.unit.clone()).collect()
}

// THE VERDICT ON THE REDS NO FIX-UP ANSWERS (the module's doc, both kinds; 461 T165): `reds` less every one-pass red that names a change
// of `changes`, attributed alone - a red of another kind, or a one-pass red placed on no change.
pub(super) fn stray(reds: &[Red], changes: &[Change]) -> Verdict {
    let placed =
        |r: &Red| attribute::attribute(std::slice::from_ref(r), changes) != Verdict::Unplaced;
    // an owed guard message is the fix-up's wherever it is placed (464 T142, `Red::rides`)
    let left: Vec<Red> = reds
        .iter()
        .filter(|r| !(r.one_pass() && (r.rides() || placed(r))))
        .cloned()
        .collect();
    attribute::attribute(&left, changes)
}

// Whether the red attempt `out` is red only in one-pass reds each placed on a change of its set: a halving's run so red ejects
// nothing - read green by the halving, its changes kept for the fix-up (461 T165 (d)).
pub(super) fn held(out: &Redden) -> bool {
    let only = !out.units.is_empty() && out.units.iter().all(|u| out.one_pass.contains(u));
    only && (out.verdict != Verdict::Unplaced || !riding(out).is_empty())
}

// The one-pass units of `out` the fix-up answers wherever the record places them, read by their unit's form: the owed guard
// messages (464 T142, `Red::rides`) and the first-pass rows a fix-up fixes (462 T627, only those of the rows are one-pass).
fn riding(out: &Redden) -> Vec<&String> {
    let rides =
        |u: &&String| u.starts_with(attribute::MESSAGE_UNIT) || u.starts_with(attribute::ROW_UNIT);
    out.one_pass.iter().filter(rides).collect()
}

// A FIRST-PASS REFUSAL A FIX-UP CAN FIX OWES IT (462 T627; batch lane-63, 2026-12-01: its first pass refused on spec-lint in
// 358 T05's own research.md beside the open finding f99, a row naming no change - its path lost to the refusal's cut - so the
// runner stopped, no fix-up owed, `make builder-next` offering no repair, 89 minutes until the session's direct route): true
// where every row `rows` of batch `id`'s refusal naming no change is one a fix-up fixes (`attribute::Red::one_pass`), every
// unit of the red `red` is one-pass, and the batch's one fix-up is not spent - the red is then read as a red, and [`owed`] asks
// the fix-up with the rows whole in its entry. Any other such refusal stops the runner as before: a row no fix-up fixes, a red
// of another kind beside it (the algorithmically easier route: no ejection is read past a refusal), a spent fix-up, a halving
// (the caller's: a prefix's refusal is no red it seeks).
pub(super) fn refused(l: &Lane, id: &str, rows: &[String], red: &Redden) -> bool {
    let one = |u: &String| red.one_pass.contains(u);
    !rows.is_empty() && rows.iter().all(one) && red.units.iter().all(one) && !Fix::read(l, id).spent
}

// The whole text of each first-pass row among `units` that the attempt file `attempt` holds (the unit cuts it): what the fix-up's
// entry carries for its brief (462 T627), one row a line; empty where none.
fn rows_whole(tree: &Path, attempt: &str, units: &[String]) -> String {
    let output = std::fs::read_to_string(attempt).unwrap_or_default();
    let reds = attribute::reds(&[], ("", ""), tree, &output);
    reds.iter()
        .filter(|r| units.contains(&r.unit))
        .filter_map(attribute::Red::row_text)
        .collect::<Vec<_>>()
        .join("\n")
}

// The owed guard messages of `out` the record places on no one change: none the run's ejection answers.
fn unplaced_messages(out: &Redden) -> Vec<String> {
    let on_one = |u: &String| match &out.verdict {
        Verdict::Placed(placed) => placed.iter().any(|(_, units)| units.contains(u)),
        _ => false,
    };
    riding(out)
        .into_iter()
        .filter(|u| u.starts_with(attribute::MESSAGE_UNIT) && !on_one(u))
        .cloned()
        .collect()
}

// THE FIX-UP'S OWN RED (the module's doc, 461 T156): the units of `reds` that the batch's fix-up's delta - its commit's files, where
// the batch has one not dropped - names and no change of `changes` does, read as [`attribute::attribute`] places a red; and every
// first-pass row naming a file of that delta, whatever change holds it too (461 T168, [`Red::row_naming`]).
pub(super) fn own(
    l: &Lane,
    id: &str,
    tree: &Path,
    reds: &[Red],
    changes: &[Change],
) -> Vec<String> {
    let Some(commit) = Fix::read(l, id).commit else {
        return Vec::new();
    };
    let args = ["diff-tree", "--no-commit-id", "--name-only", "-r", &commit];
    let files = git(tree, &args).1.lines().map(str::to_owned).collect();
    let fix = Change {
        files,
        tasks: Vec::new(),
    };
    let mut all = changes.to_vec();
    all.push(fix.clone());
    // a first-pass row over its delta is its own though a change holds the file too (461 T168), else a red placed on it alone
    let on_it = |r: &&Red| {
        let one = attribute::attribute(std::slice::from_ref(*r), &all);
        r.row_naming(&fix) || one == Verdict::Placed(vec![(changes.len(), vec![r.unit.clone()])])
    };
    reds.iter().filter(on_it).map(|r| r.unit.clone()).collect()
}

// WHAT BATCH `id`'S REF HOLDS while it awaits its fix-up (the module's doc, 461 T156), read from its `fixup` line `line` in the
// clone's `common` directory: nothing yet, no ref, the one commit the lane takes, or what it holds and why that is not taken.
pub(crate) fn holds(common: &Path, line: &Value, id: &str) -> String {
    let name = line["ref"]
        .as_str()
        .map_or_else(|| format!("{REF}{id}"), str::to_owned);
    let base = line["base"].as_str().unwrap_or_default();
    let tip = git(common, &["rev-parse", "--verify", "-q", &name]).1;
    let tip = tip.trim();
    let alive = "is its builder briefed and alive?";
    if base.is_empty() || tip == base {
        return format!("none on {name} yet - {alive}");
    }
    if tip.is_empty() {
        return format!("no ref {name} - {alive}");
    }
    let parents = git(common, &["rev-list", "--parents", "-n", "1", tip]).1;
    let parents: Vec<&str> = parents.split_whitespace().skip(1).collect();
    if parents.first() == Some(&base) {
        return format!("{name} holds {}, ONE commit on the batch as carried: taken at the runner's next step (make lane-start where none runs).", short(tip));
    }
    let on_base = git(common, &["merge-base", "--is-ancestor", base, tip]).0 == Some(0);
    let why = if parents.len() > 1 {
        "a merge whose first parent is not".to_owned()
    } else if on_base {
        let count = git(common, &["rev-list", "--count", &format!("{base}..{tip}")]).1;
        format!("{} commits on", count.trim())
    } else {
        "a commit not built on".to_owned()
    };
    let (tip, base) = (short(tip), short(base));
    format!("{name} holds {tip}, not taken: {why} the batch as carried ({base}), where the lane takes ONE whose parent is that commit - make it one commit on {base} and move the ref there.")
}

// A batch's fix-up, as its run holds it.
#[derive(Debug, Default)]
pub(super) struct Fix {
    // A fix-up was asked for this batch: no second one.
    pub spent: bool,
    // Asked in this run: the run ends, the batch open.
    pub waiting: bool,
    // The fix-up's commit, carried on top of every set from its arrival until a carry of it stops.
    pub commit: Option<String>,
}

// The last `fixup` line of batch `id` among `lines`.
fn asked<'a>(lines: &'a [Value], id: &str) -> Option<&'a Value> {
    let own = |l: &&Value| l["event"] == KIND && l["batch"] == id;
    lines.iter().rev().find(own)
}

// The fix-up's commit, where it arrived: the commit at the `fixup` line's `ref` whose parent is its `base` (the module's doc).
fn arrived(common: &Path, line: &Value) -> Option<String> {
    let name = line["ref"].as_str()?;
    let tip = git(common, &["rev-parse", "--verify", "-q", name]).1;
    let parent = git(
        common,
        &["rev-parse", "--verify", "-q", &format!("{name}^")],
    )
    .1;
    (parent.trim() == line["base"].as_str()? && !tip.trim().is_empty())
        .then(|| tip.trim().to_owned())
}

// Whether the open batch `b` still waits for its fix-up's commit: a resume passes it by.
pub(super) fn waits(l: &Lane, b: &Batch) -> bool {
    let line = asked(&b.lines, &b.id).filter(|_| b.state == BatchState::Fixing);
    line.is_some_and(|x| commit_of(l.common, &b.lines, &b.id, x).is_none())
}

// Batch `id`'s fix-up commit asked by `line`: the last `fixed` line's among `lines` where one records it (464 T21: a snapshot
// batch's ref moves once a revert or a cut re-forms its candidate, so a later run of the batch reads the commit from here), else
// the commit at the ref as it [`arrived`].
fn commit_of(common: &Path, lines: &[Value], id: &str, line: &Value) -> Option<String> {
    let own = |x: &&Value| x["event"] == "fixed" && x["batch"] == id;
    let logged = lines
        .iter()
        .rev()
        .find(own)
        .and_then(|x| x["commit"].as_str());
    logged.map(str::to_owned).or_else(|| arrived(common, line))
}

// An ENDED batch's fix-up (464 T69 (4), `make lane-end`): the commit that arrived, its repair entry, and whether a run of the batch
// dropped it (a `fixed` line, code not 0) - read before the batch's ref is deleted, since an arrival is read at the ref.
#[derive(Debug)]
pub(crate) struct Ended {
    pub commit: String,
    pub repair: String,
    pub dropped: bool,
}

// Batch `id`'s fix-up among its `lines`, where one was asked and its commit arrived.
pub(crate) fn of_ended(common: &Path, lines: &[Value], id: &str) -> Option<Ended> {
    let line = asked(lines, id)?;
    let commit = commit_of(common, lines, id, line)?;
    let dropped = lines
        .iter()
        .any(|l| l["event"] == "fixed" && l["batch"] == id && l["code"] != 0);
    Some(Ended {
        commit,
        repair: line["repair"].as_str().unwrap_or("its repair").to_owned(),
        dropped,
    })
}

// THE STEP'S ASK of the open batch `b` (the lane's tree's lock the step's): where it awaits its fix-up and the commit arrived, its
// changes run as its next attempt, the commit on top; true where it ran - or where, still waiting, every change is on `origin/main`
// and it ended as superseded ([`stuck`], 464 T158; a wait past the ceiling said again there).
//
// # Errors
//
// The run's own.
pub(super) fn poll(l: &Lane, b: &Batch) -> Result<bool, String> {
    if b.state != BatchState::Fixing {
        return Ok(false);
    }
    // an attempt a killed runner left, its end written first (477 T646, `orphan`): the next poll reads the batch as it then stands
    if super::orphan::adopt(l, b, std::process::id())? {
        return Ok(true);
    }
    // a red reply recorded after the fix-up's commit arrived owes it again on that commit, and the second is squashed (468 T40)
    // a batch `settle` has just written is read again; were none read (a log `lane_log::lines_of` cannot read gives no line), stop:
    // the batch as it was lacks the lines settle wrote, and would run the attempt the re-owed fix-up must wait for (lane-77 f125)
    let fresh;
    let b = if late::settle(l, b)? {
        let Some(x) = late::reread(l, &b.id) else {
            return Ok(false);
        };
        fresh = x;
        &fresh
    } else {
        b
    };
    // a red reply recorded after a fix-up owed beside the review joins that one repair (468 T30, [`reply_after`])
    reply_after(l, b, &super::snapshot::review::reply_units(l.common, b))?;
    // a head start made beside the review and whole, taken once that gate and the reply are in (468 T207, f262, `head::held`);
    // else a fix-up the runner held for its brief at a gate's end that never briefed it (468 T97, [`unbriefed`]): briefed now
    if !head::held(l, b)? {
        unbriefed::brief(l, b)?;
    }
    // still waiting: ended where main holds every change, else said again past the ceiling (464 T158, [`stuck`])
    if waits(l, b) {
        if stuck::superseded(l, b)? {
            return Ok(true);
        }
        stuck::reowe(l, b)?;
        return Ok(false);
    }
    // ... and one owed beside the tier review waits for its reply too (468 T25), so the attempt reads both
    if super::snapshot::review::waits(l.common, b) {
        return Ok(false);
    }
    // the batch reads `gating` from here, its attempt under way (464 T82)
    l.append("taken", &json!({"batch": b.id, "why": KIND}))?;
    let left = super::super::remaining(b, &BTreeSet::new());
    super::again(l, b, &left).map(|()| true)
}

// The batch's end: its fix-up, where one arrived and `origin/main` lacks its delta, carried onto `staging` or kept, said on one
// `owed` line (464 T175, `crate::end::carry::at_end`: lane-45's r84 dropped with the ref) - then its ref deleted, where it had one.
pub(super) fn ended(l: &Lane, id: &str) {
    let lines = log::batches(&log::read(l.common))
        .into_iter()
        .rev()
        .find(|b| b.id == id)
        .map_or(Vec::new(), |b| b.lines);
    let words = crate::end::carry::at_end(l.common, &lines, id);
    if !words.is_empty() {
        let _ = l.append("owed", &json!({"batch": id, "line": words}));
    }
    let _ = git(l.common, &["update-ref", "-d", &format!("{REF}{id}")]);
    let lint = l7r_shared::builder_queue::repairs::linted::KEPT;
    let _ = git(l.common, &["update-ref", "-d", &format!("{lint}{id}")]);
}

impl Fix {
    // Batch `id`'s fix-up as the log and its ref have it: asked or not, and its commit where it arrived and no carry of it stopped.
    pub(super) fn read(l: &Lane, id: &str) -> Self {
        let lines = log::read(l.common);
        let line = asked(&lines, id);
        let dropped = |l: &Value| l["event"] == "fixed" && l["batch"] == id && l["code"] != 0;
        let commit = line
            .filter(|_| !lines.iter().any(dropped))
            .and_then(|x| commit_of(l.common, &lines, id, x));
        Self {
            spent: line.is_some(),
            waiting: false,
            commit,
        }
    }

    // THE ARRIVAL RECORDED (464 T21) by a snapshot batch's run, whose candidate is the ref itself and so already holds the commit: one
    // `fixed` line, `code` 0, where the batch has a commit no `fixed` line names yet - so a later run reads it after the ref moved.
    //
    // # Errors
    //
    // The line that could not be written.
    pub(super) fn on_candidate(&self, l: &Lane, id: &str) -> Result<(), String> {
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

    // The commit dropped for the rest of the batch where a cut's candidate could not take it again (464 T21, `red::reform`): one
    // `fixed` line, `code` 1, so neither this run's later cuts nor a later run take it, nor record a review's findings fixed by it.
    //
    // # Errors
    //
    // The line that could not be written.
    pub(super) fn drop_off(&mut self, l: &Lane, id: &str) -> Result<(), String> {
        let Some(commit) = self.commit.take() else {
            return Ok(());
        };
        l.append("fixed", &json!({"batch": id, "commit": commit, "code": 1}))
    }

    // THE FIX-UP'S OWN RED DROPS IT (the module's doc, 461 T156): where `own` names units ([`own`]) and the batch has its commit,
    // one `fixed` line, `code` 1 and those units as `own`, and the commit dropped for the rest of the batch: the set runs again by
    // the rules before it. The dropped commit, else none.
    //
    // # Errors
    //
    // The line that could not be written.
    pub(super) fn own_red(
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

    // The fix-up's commit carried on top of the set just carried onto `tree`, where the batch has one: one `fixed` line. A carry
    // that stops drops the commit for the rest of the batch, the tree put back where the set's carries left it (the module's doc) -
    // but one stopped on the lane's own tree, no conflict, stops the runner with the batch open and the commit kept (461 T156).
    //
    // # Errors
    //
    // The line that could not be written; the lane's own stop.
    pub(super) fn top(&mut self, l: &Lane, id: &str, tree: &Path) -> Result<(), String> {
        let Some(commit) = self.commit.clone() else {
            return Ok(());
        };
        let before = git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned();
        let arg = format!("COMMIT={commit}");
        let carry = in_tree(tree, &["--no-print-directory", "carry", &arg], &[]).output();
        let (code, out, err) = outcome(carry);
        let conflict = git(tree, &["diff", "--name-only", "--diff-filter=U"]).1;
        let refused = code == -1 || format!("{out}{err}").contains(CARRY_REFUSED);
        if code != 0 && conflict.trim().is_empty() && refused {
            let fields = json!({"batch": id, "code": code, "conflict": [], "fixup": commit});
            l.append("carry", &fields)?;
            return Err(format!(
                "lane: batch {id}: the carry of its fix-up {} stopped (exit {code}) on the lane's own tree, no change named - the batch stays open and the fix-up kept, resumed at the next make lane-start: {}",
                short(&commit),
                err.trim()
            ));
        }
        if code != 0 {
            let _ = git(tree, &["cherry-pick", "--abort"]);
            let _ = git(tree, &["reset", "-q", "--hard", &before]);
            self.commit = None;
        }
        l.append(
            "fixed",
            &json!({"batch": id, "commit": commit, "code": code}),
        )
    }
}

// The runner's line where batch `id`'s red `out` holds owed guard `messages` no ejection answers and its one fix-up is spent (464
// T142): nothing ejected - a bisection would eject a change for the base's wording - and the review named whole, run where its
// renderings are: the lane's `tree`. Its verdicts reach the candidate only through `origin/main` (the lane's tree is brought there
// at every attempt), so the line says so.
fn spent_on_messages(id: &str, out: &Redden, messages: &[String], tree: &Path) -> String {
    format!(
        "lane: batch {id} red at attempt {} in guard message(s) owed a review that no change of the set carries ({}), its one fix-up spent - the runner stopped, the batch open, nothing ejected: in {} run make guard-messages BUNDLE=1, dispatch ONE message-check on its bundle, record each verdict (make guard-messages KEY=<key> VERDICT=PASS|FAIL BY=\"<the agent's id>\"), land that record on main, then make lane-start: {}",
        out.n,
        shown(messages),
        tree.display(),
        out.attempt
    )
}

// The reds as the `owed` line names them: the first [`NAMED`], the rest counted.
pub(super) fn shown(units: &[String]) -> String {
    let first = units[..units.len().min(NAMED)].join(", ");
    if units.len() <= NAMED {
        return first;
    }
    format!("{first} (+{} more)", units.len() - NAMED)
}

// THE FIX-UP ASKED (the module's doc): true where the red attempt `out` of `todo` in `tree` is red only in what one pass fixes,
// each red naming a change - the batch as carried kept at its ref, the one entry filed, the `fixup` line and the one `owed` line
// written, the fix told to end the run with the batch open (`halving`: a halving under way; 464 T02 asks it of a snapshot batch too). False where the red goes on by today's rules: a halving under way, a fix-up
// already asked, a red the record places on no change (but one a red tier review rides, 464 T20), a ref that cannot be kept, or a red of another kind - where the record
// places every red on one change, `out`'s verdict narrowed to the changes holding one (the module's doc, both kinds).
//
// # Errors
//
// The entry or a line that could not be written; a set whose filing feature has no spec directory in the tree (`spec_of`).
pub(super) fn owed(
    l: &Lane,
    id: &str,
    tree: &Path,
    todo: &[&HandIn],
    out: &mut Redden,
    halving: bool,
    fix: &mut Fix,
) -> Result<bool, String> {
    // THE FIX-UP OWED WHILE THE GATE RAN (468 T18, `stream`): it answers the attempt whatever else it shows - its `fixup` line
    // written again, the attempt's whole red on it, so the batch reads `awaiting its fix-up` past the attempt's `run` line; no second
    // entry and no second wake
    if let Some(mut line) = early_at(l.common, id, out.n, &out.attempt) {
        if let Some(fields) = line.as_object_mut() {
            fields.remove("utc");
            fields.remove("event");
            fields.remove(EARLY);
            fields.insert("units".to_owned(), json!(out.units));
            fields.insert("ended".to_owned(), json!(true));
        }
        l.append(KIND, &line)?;
        fix.spent = true;
        fix.waiting = true;
        // the attempt has ended, so the lane's lint head start is made now (468 T73, `head`); an early line names its repair
        // (`early_at` takes no other)
        let r = line["repair"].as_str().unwrap_or_default();
        // no builder can be at work only where the runner holds its brief: the early `owed` line woke no session (468 T93)
        let free = builder::deferred(l.common, (id, r));
        // 468 T227: the runner's builder started at the early red, its head start made then in a tree of its own - none again
        // here, where its cherry-pick would meet the builder's own fixes
        if !free && builder::started(&log::read(l.common), id, r).is_some() {
            return Ok(true);
        }
        let head::Head::Words(words) =
            head::start(l, (id, r), (tree, &out.lint), &out.attempt, free)?
        else {
            // 468 T93: the head start taken whole as the fix-up's commit, no builder owed
            return Ok(true);
        };
        // 468 T87: the runner's builder, its brief held to the gate's end (`dispatch::builder`, BEFORE THE GATE ENDS), started now
        if free {
            // the one line a session may read where the runner's brief or start fails (f168): the early line's brief and fold
            // words, deferred and so never read, said again here with the head start's
            let said = format!(
                "lane: batch {id}'s fix-up (repair {r}), its gate ended ({}): {} - ONE fix-up builder is owed (repair {r}, kind fixup), its one commit on top of {} the batch's next attempt - brief it: {}{}{words}",
                shown(&out.units),
                out.attempt,
                line["ref"].as_str().unwrap_or_default(),
                brief_of(l, r),
                line[FOLDED].as_str().unwrap_or_default(),
            );
            builder::owe(l.common, l.env, (id, r), &brief_of(l, r), &said)?;
        } else if let Some(words) = words.strip_prefix("; ") {
            let said = format!("lane: batch {id}'s fix-up (repair {r}), its gate ended: {words}");
            l.append("owed", &json!({"batch": id, "line": said}))?;
        }
        return Ok(true);
    }
    let one = out.one_pass.clone();
    // a red review's units ride the red (464 T20): the fix-up answers them and every one-pass red, placed or not, since a
    // bisection, the road an unplaced red takes, pushes its prefixes with the review's findings open (batch lane-15, 2026-11-29);
    // and so does an owed guard message (464 T142): one the base holds is red in every prefix, so a bisection ejects a change of
    // the set for it - lane-42's nine no-branch-hooks wordings, none of its seven changes' (2026-11-30)
    let messages = unplaced_messages(out);
    let unplaced =
        out.verdict == Verdict::Unplaced && out.review.is_empty() && riding(out).is_empty();
    if fix.spent && !halving && !messages.is_empty() {
        return super::stopped(l, id, spent_on_messages(id, out, &messages, tree));
    }
    if halving || fix.spent || one.is_empty() || unplaced {
        return Ok(false);
    }
    if out.units.iter().any(|u| !one.contains(u)) {
        match &mut out.verdict {
            Verdict::Placed(placed) => {
                placed.retain(|(_, units)| units.iter().any(|u| !one.contains(u)));
            }
            // on several changes or none: the reds no fix-up answers read alone (461 T165 (a), (c)) - placed on one change each,
            // ejected directly; else their candidates or every change halved, a change red only in its one-pass reds held
            verdict => *verdict = out.stray.clone(),
        }
        return Ok(false);
    }
    let Some((r, name, brief)) = ask(l, (id, tree), todo, (out.n, &out.units, &out.attempt), None)?
    else {
        return Ok(false);
    };
    // the lane's lint head start, made before the builder is asked (468 T73, `head`); taken whole, no builder is (468 T93)
    fix.spent = true;
    fix.waiting = true;
    let head::Head::Words(head) = head::start(l, (id, &r), (tree, &out.lint), &out.attempt, true)?
    else {
        return Ok(true);
    };
    let line = format!(
        "lane: batch {id} red at attempt {} only in what one pass fixes ({}) - nothing ejected, the batch open with its {} change(s) carried at {name}: ONE fix-up builder is owed (repair {r}, kind fixup), its one commit on top of that ref the batch's next attempt: {} - brief it: {brief}{head}",
        out.n,
        shown(&out.units),
        todo.len(),
        out.attempt
    );
    // 468 T87: started by the runner where the knob says so, its lint head start made above
    builder::owe(l.common, l.env, (id, &r), &brief_of(l, &r), &line)?;
    Ok(true)
}

// The `fixup` line's field of a fix-up owed while the gate ran (468 T18, `stream`).
pub(super) const EARLY: &str = "early";
// The early `fixup` line's field holding the words its fold added (`fold::fold`), said again at the gate's end (468 T87, f168).
pub(super) const FOLDED: &str = "folded";
// The early `fixup` line's field naming its gate's start, that gate's `t0` (472 T39).
pub(super) const T0: &str = "t0";

// Batch `id`'s `fixup` line owed while its attempt `n`'s gate ran, among the log of the clone's `common` directory: the line's
// `attempt`, where it names one, that attempt's file `attempt` (468 T25: the gate beside a tier review shares its number with the
// next attempt, which a fix-up owed beside it must not answer). The line names its repair, as [`ask`] writes every one.
pub(super) fn early_at(common: &Path, id: &str, n: usize, attempt: &str) -> Option<Value> {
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

// THE FIX-UP ASKED (the module's doc, its filing): the batch as carried - `tree`'s HEAD - kept at its ref, the one entry filed over
// `todo` with the red `units` of attempt `n` (its file `attempt`) and the `fixup` line written (`early`: owed while the gate ran,
// 468 T18), every fix-up ended superseded since the last one asked folded into it (468 T58, [`fold`]). The entry's id, the ref's
// name and its builder's brief, the fold's words after it; none where the ref cannot be kept.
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
) -> Result<Option<(String, String, String)>, String> {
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
    // a first-pass row's whole text, which its unit cuts, for the brief (462 T627)
    let whole = rows_whole(tree, attempt, units);
    let keys: Vec<(&str, &str)> = [(REFUSED, whole.as_str())]
        .into_iter()
        .filter(|(_, v)| !v.is_empty())
        .collect();
    let now = l7r_gate_core::record::repo::utc_now();
    let r = repairs::file_with(l.common, &now, &entry, &keys)?;
    // 468 T58: every fix-up ended superseded since the last one asked is folded into this one, before its `fixup` line
    let folded = fold::fold(l, &r, id)?;
    let all: Vec<String> = entry_of(l, &r)["units"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
        .collect();
    // the brief of its builder, as the queue offers the entry (461 T155: `l7r_shared`'s reader, one wording for both)
    let brief = l7r_shared::builder_queue::repairs::Repair {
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
        // its gate's start, the `t0` of the `beside` line that gate writes: a beside file is reused by the fix-up check's gate, so
        // the hand-in reads which gate ended by it (472 T39, `land`'s `hand_in/fixup/later.rs`)
        fields[T0] = json!(t0);
        // kept for the line said at the gate's end (468 T87, f168): the early line that said it is the runner's, read by no session
        fields[FOLDED] = json!(folded);
    }
    let brief = format!("{brief}{folded}");
    l.append(KIND, &fields)?;
    Ok(Some((r, name, brief)))
}

// THE FIX-UP OWED WHILE THE GATE RUNS (468 T18, `stream`'s doc): batch `id`'s attempt `n` of `todo` in `tree` red so far in `units`,
// each one pass fixes and placed on a change - asked as [`owed`] asks it, the `fixup` line marked [`EARLY`], and one `owed` line
// saying the gate still runs. Nothing where the ref cannot be kept: the attempt's end asks as before.
//
// `beside`, a gate beside the owed tier review or fix-up check (its reds so far as [`head::Lint`]), STARTS THE RUNNER'S BUILDER AT
// THIS LINE (468 T206; lane-213's r254, 2026-12-05: its lint owed at 18:33:08Z, the builder started at 18:39:19Z once hooks-test and
// the rest ended) - but first makes the lint head start in a tree of its own ([`head::beside`], 468 T207, review finding f262 of
// lane-215: that gate holds the lane's tree to its end, whose end makes none, so until then the tools never ran before a beside
// gate's builder started). A head start it would take whole is held ([`head::Head::Held`]): no builder, the `owed` line deferred
// as below, and the poll takes it once the gate and the review's reply are in with no other red joined (`head::held`), else
// briefs the builder (`unbriefed`). Else the builder starts now, its line naming the head start. The gate's later reds join the
// builder at work as a red review's late reply does (468 T30, [`reply_after`]): [`wake`] restarts it on the entry as it then
// stands, or they ride its hand-in. SINCE 468 T227 every gate's line does the same where the runner starts the builder (the stream
// passes `beside` then; T220: 66.1 of 426.6 fix-up minutes of 2026-12-05 were the wait to the builder's launch), and the attempt's
// end ([`owed`]) makes no second head start for a builder so started; a head start held whole there is made again at the attempt's
// end in the lane's tree and taken (468 T93), as before T227. At the knob's `session` a gate not beside the review passes `None`:
// its line wakes the session, and the head start comes at its end.
//
// # Errors
//
// [`ask`]'s.
pub(super) fn early(
    l: &Lane,
    (id, tree): (&str, &Path),
    todo: &[&HandIn],
    n: usize,
    units: &[String],
    (attempt, t0, beside): (&str, &str, Option<&head::Lint>),
) -> Result<(), String> {
    // a ref that cannot be kept owes nothing now: the attempt's end asks as before
    ask(l, (id, tree), todo, (n, units, attempt), Some(t0))?.map_or(Ok(()), |(r, name, brief)| {
        let line = format!(
            "lane: batch {id} red at attempt {n} in what one pass fixes ({}), its gate still running - nothing ejected, the batch open with its {} change(s) carried at {name}: ONE fix-up builder is owed now (repair {r}, kind fixup), its one commit on top of that ref the batch's next attempt, taken once this attempt ends: {attempt} - brief it: {brief}",
            shown(units),
            todo.len(),
        );
        // 468 T206, T207, T227: the head start made now in a tree of its own and the builder started for what it leaves (the doc
        // above) - beside the review, whose gate makes none at its end, and wherever the runner starts the builder
        if let Some(lint) = beside {
            let free = l7r_shared::tiers::runner_dispatches(l.common);
            // else held (`free` takes none whole), its line deferred below, as `free` says the knob is `runner`
            if let head::Head::Words(words) = head::beside(l, (id, &r), (tree, lint), attempt, free)? {
                let line = format!("{line}{words}");
                return builder::owe(l.common, l.env, (id, &r), &brief_of(l, &r), &line).map(|_| ());
            }
        }
        let mut fields = json!({"batch": id, "line": line, "repair": r});
        // 468 T87: the runner briefs its builder once the gate ends, so no session is woken for it now (468 T207: nor while a head
        // start held whole beside the review waits for that gate and its reply)
        if builder::deferred(l.common, (id, &r)) {
            builder::defer(&mut fields);
        }
        l.append("owed", &fields)
    })
}

// THE ONE FIX-UP'S LATER REDS (468 T20, T30; 461 FR-004, "fix all the coverage issues all at once"): batch `id`'s fix-up asked by
// the `fixup` line `asked` - owed while a gate ran ([`early`]) - takes `units` it lacks into its repair entry
// (`repairs::amend`, in place, [`amend`]), and ONE `owed` line names the reds added ([`wake`]), so the session tells the builder
// already at work, or briefs one that is not yet, and it mends them in the same pass. `how` says where they came from (`its gate
// still running`, `its tier review's reply`). Nothing where every unit is in the entry already: the wake is said once a red.
//
// # Errors
//
// The entry or the line that could not be written.
pub(super) fn append(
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
pub(super) fn amend(l: &Lane, asked: &Value, units: &[String]) -> Result<Vec<String>, String> {
    asked["repair"]
        .as_str()
        .map_or(Ok(Vec::new()), |r| repairs::amend(l.common, r, units))
}

// THE WAKE FOR REDS APPENDED TO BATCH `id`'s REPAIR `r` (468 T20; coalesced by the stream, 468 T37): ONE `owed` line naming the
// reds `added` (`appended`), `how` they came, the brief of the entry as it now stands, and - where `root` names one - the red crate
// every other red crate of the entry builds on (`root`; the stream's `root::of`), so the builder mends that one first.
//
// # Errors
//
// The line that could not be written.
pub(super) fn wake(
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
    // 468 T87: reds appended before the runner's builder starts go into its one brief at the gate's end; 468 T228: after it
    // started, they ride its line and its hand-in names them; 468 T100: a builder that ended is restarted in its tree on the entry
    // as it now stands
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

// The command that briefs repair `r`'s builder, from its entry as `repairs.jsonl` now holds it (461 T155: the queue's own wording).
pub(super) fn brief_of(l: &Lane, r: &str) -> String {
    let entry = entry_of(l, r);
    let strings = |k: &str| -> Vec<String> {
        entry[k]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    };
    l7r_shared::builder_queue::repairs::Repair {
        id: r.to_owned(),
        key: entry["feature"]
            .as_str()
            .unwrap_or_default()
            .chars()
            .take_while(char::is_ascii_digit)
            .collect(),
        tasks: strings("tasks"),
        kind: KIND.to_owned(),
        units: strings("units"),
        ..Default::default()
    }
    .command()
}

// Repair `r`'s entry as `repairs.jsonl` now holds it (null where none).
pub(super) fn entry_of(l: &Lane, r: &str) -> Value {
    repairs::read(l.common)
        .into_iter()
        .find(|e| e["repair"] == r)
        .unwrap_or_default()
}

// THE REPLY AFTER A FIX-UP OWED BESIDE THE REVIEW (468 T30, with T25 and T20): batch `b` awaiting its fix-up, its commit not yet
// arrived ([`waits`]), the fix-up owed while the gate beside its owed tier review ran (its last `fixup` line [`EARLY`]) and the
// review's reply now recorded RED - the reply's units appended to that repair ([`append`]), so the one fix-up answers both sets of
// reds as 464 T66 asks. WHY at the step's poll: the lane is the entry's one writer, and its runner polls a batch awaiting its
// fix-up at every step; a commit that arrived first takes the reply through its check as before (the builder has handed in).
//
// # Errors
//
// [`append`]'s.
pub(super) fn reply_after(l: &Lane, b: &Batch, units: &[String]) -> Result<(), String> {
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
