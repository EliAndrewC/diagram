// A RED AT THE DEVELOP-TO-MAIN TIER UNDER A SNAPSHOT (feature 464 T02; FR-012 "A red", FR-004; 461 plan D22's reds, D21 steps 2 to
// 5), in place of T01's stops: what the snapshot batch's run ([`super::run`]) does with an attempt that is not green.
//
// - A RED ONLY IN WHAT ONE PASS FIXES (coverage, lint, format) goes to T120's ONE fix-up builder, unchanged (`fixup::owed`): the
//   candidate's ref is the batch's ref, so the builder's tree starts at the candidate and its hand-in is one commit on
//   `refs/l7r/batch/<id>`; the next attempt is that ref's tip, nothing carried. A red the fix-up's own gate repeats is placed and
//   ejected (one fix-up a batch, `Fix::spent`).
// - ANY OTHER PLACED RED, a first-pass row naming a change (`why` `refusal`) and the change a bisection finds are EJECTED
//   ([`eject_twice`]) by `eject_revert::eject` on `staging`'s tip - which since 477 T644 reverts nothing of a change `develop` holds,
//   every landing batch's change, but files ONE `integrate` repair `why` `on-top` to fix it at `staging`'s tip (its `eject` line
//   keeping the red's `why`, a pin; a change the tripwire holds asked of the round arbiter instead, no repair) - and the change is
//   HELD OUT of the candidate (468 T175, `out::hold_out`) with those built on it, the rest run again. WHY: a revert on `staging` of
//   what `develop` holds held every correctness-tier snapshot red in `reverts-develop` (477 T481) until a repair put it back -
//   lane-537's of 485 T141 and lane-554's of 477 T620 on 2026-12-16. A `revert` line of the candidate's ref is an older batch's,
//   taken again at a cut (`candidate::reform`).
// - A RED PLACED ON NO CHANGE (or on several) is BISECTED BY PREFIX over the candidate's first-parent chain less what `origin/main`
//   holds (`red/bisect.rs`, `crate::bisect`): each prefix brought onto `origin/main` as the candidate is, and landed - a GREEN PREFIX IS
//   PUSHED AT ONCE, as gated. A prefix INSIDE A SPAN (between an ejected commit and its revert, on `staging` or the candidate) is
//   gated alone (`make done`) with that revert applied uncommitted, and never pushed; so is a prefix holding no change not yet
//   landed. The first red prefix's last commit is the failing change: ejected as above; a merge that took main is ONE `integrate`
//   entry `why` `main`; a commit the tier cannot eject (an earlier ejection, a revert) owes its line and ends the batch. Where the
//   first change's prefix is red, `origin/main` is gated alone first (477 T30, `bisect::base_red`): red there, the red is the base's, one
//   `integrate` entry `why` `main` and nothing blamed. A copy a
//   hold-out picked onto the candidate is read as the change it was picked from (468 T170, `out::origin_of`).
// - A RED THAT NAMES NO UNIT IS NEVER BISECTED (499 T34, [`whole`]): cargo's workspace load failed, or a preflight refused, and no
//   unit was read, so no change is named and a halving cannot find a fault no change holds alone - lane-628 (2026-12-20) ran 15
//   attempts over two hours, its full set red at cargo's load of a directory a hold-out left with no Cargo.toml, its half refused
//   on a row naming no change, round and round. It files ONE `integrate` entry `why` `develop` (the queue's
//   `staged::WHY_DEVELOP`: develop's own red, held under `main` and mended on `staging`'s tip, which holds develop) on the whole
//   candidate, no change ejected; the batch ends, nothing landed, and no snapshot batch forms until that repair is on `develop`
//   (its [`WHOLE`] line, read by `spent::waits` as a spent fix-up's repair is).
// - A PUSH THAT FAILS TWICE is ONE `integrate` entry `why` `push` and the batch's end - with no `eject` line: under the staged setting
//   an `eject` line reads a change reverted, and nothing was.
// - An ejection is never the batch's end (468 T175, T176): its change and those built on it held out, the rest run again.
//
// BUILT-ON-REFUSED LINES (461 plan D23's "what broke on work a later tier refused"): at each ejection, one line on the pool's log for
// each held tree whose start base (the registry's `base`, 461 T134) holds the ejected commit, `at` `eject`; and at that tree's
// hand-in (its next `done` line), one more, `at` `hand-in`, written by the lane's next snapshot step ([`hand_ins_built_on`]).

use std::path::Path;

use l7r_gate_land_base::branches::{short, STAGING};
use l7r_gate_land_carry::eject_revert::{eject, of_record, stop_list, Ejected, Ejection};
use l7r_gate_land_carry::take_main::base::{merge_onto, Based};
use l7r_gate_land_carry::take_main::copies;
use l7r_lane::lane_log::OPEN_FIELD;
use serde_json::{json, Value};

use super::super::{git, spec_of, HandIn, Lane, Redden};
use crate::batch_ref::REF as BATCH_REF;
use crate::log;
use crate::tripwire;

mod bisect;
mod candidate;
pub(crate) mod hunks;
pub(in crate::run) mod step;

pub(in crate::run) use bisect::bisect;
pub(in crate::run) use candidate::{reform, revert_alone};

// The pool log's event of a tree that started on code a later tier ejected.
pub const BUILT_ON_REFUSED: &str = "built-on-refused";

// A red attempt of a snapshot batch, as its reading needs it.
pub(in crate::run) struct Snap<'a> {
    pub id: &'a str,
    // The snapshot `develop`'s tip the batch froze.
    pub d: &'a str,
    pub tree: &'a Path,
}

// What a red's reading came to: the changes ejected (held out of the candidate, never reverted since 477 T644, so none is carried
// back onto `staging` with its done refs moved, 464 T12's case gone), those a green prefix landed, and the batch's end line where it
// ends the batch.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::run) struct Out {
    pub gone: Vec<String>,
    pub landed: Vec<String>,
    pub end: Option<String>,
    // The fix-up the rebuilt candidate could not take again (lane-127's review f187): the run writes its code-1 `fixed` line and
    // voids its review.
    pub dropped: bool,
}

fn holds(dir: &Path, tip: &str, sha: &str) -> bool {
    git(dir, &["merge-base", "--is-ancestor", sha, tip]).0 == Some(0)
}

fn head(tree: &Path) -> String {
    git(tree, &["rev-parse", "HEAD"]).1.trim().to_owned()
}

pub(super) fn clean(tree: &Path) {
    let _ = git(tree, &["cherry-pick", "--abort"]);
    let _ = git(tree, &["revert", "--abort"]);
    let _ = git(tree, &["merge", "--abort"]);
    let _ = git(tree, &["reset", "-q", "--hard"]);
    let _ = git(tree, &["clean", "-fdq"]);
}

// The batch's candidate ref.
pub(in crate::run) fn ref_of(id: &str) -> String {
    format!("{BATCH_REF}{id}")
}

// A placed red, a refusal's named changes: each change ejected twice ([`eject_twice`]), held out where its revert cannot be made.
pub(in crate::run) fn placed(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    r: &Redden,
    placed: &[(usize, Vec<String>)],
    why: &str,
) -> Result<Out, String> {
    placed_at(l, s, todo, &r.attempt, placed, why, false)
}

// [`placed`] of a red read in `attempt` (a change asked ejected by hand: its ruling's trigger, 477 T146), `spent` the fix-up an
// earlier ejection of the same step already dropped.
pub(in crate::run) fn placed_at(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    attempt: &str,
    placed: &[(usize, Vec<String>)],
    why: &str,
    spent: bool,
) -> Result<Out, String> {
    each_placed(todo, placed, spent, |h, units, dropped| {
        let record_red = if why == super::super::REFUSAL {
            record_named(s.tree, &h.commit, units)
        } else {
            Vec::new()
        };
        eject_twice(l, s, h, why, units, attempt, record_red, dropped)
    })
}

// Each of `placed` ejected by `eject` unless one before it took it out of the candidate with itself (built on it). `eject` is given
// whether the fix-up is dropped: one an earlier ejection of this call dropped is not picked again by a later rebuild, its code-1 `fixed`
// line written only once `placed` returns (review f193).
fn each_placed(
    todo: &[&HandIn],
    placed: &[(usize, Vec<String>)],
    spent: bool,
    mut eject: impl FnMut(&HandIn, &[String], bool) -> Result<Out, String>,
) -> Result<Out, String> {
    let mut out = Out {
        dropped: spent,
        ..Out::default()
    };
    for (i, units) in placed {
        let h = todo[*i];
        if out.gone.contains(&h.commit) {
            continue;
        }
        let one = eject(h, units, out.dropped)?;
        out.gone.extend(one.gone);
        // an ejection never ends the batch since 468 T175, T176: a revert that cannot be made holds its change out
        out.dropped |= one.dropped;
    }
    Ok(out)
}

// The record's files of `sha` a refusal's rows name (D22: such a row's file is reverted too, not put back).
fn record_named(tree: &Path, sha: &str, rows: &[String]) -> Vec<String> {
    let args = ["diff-tree", "--no-commit-id", "--name-only", "-r", sha];
    record_files(&git(tree, &args).1, rows)
}

// Those of the files `names`, one a line, that are the record's and named in one of `rows`.
fn record_files(names: &str, rows: &[String]) -> Vec<String> {
    names
        .lines()
        .filter(|p| of_record(p) && rows.iter().any(|r| r.contains(p)))
        .map(str::to_owned)
        .collect()
}

// THE EJECTION (the module's doc): `h` taken out by `eject_revert::eject` on `staging`, which since 477 T644 reverts nothing of a
// change `develop` holds - every landing batch's - and files its integrate repair to fix it on top; the change held out of the
// candidate ([`held_out`]). `spent`: the fix-up already dropped by an earlier ejection of the same reading.
#[expect(
    clippy::too_many_arguments,
    reason = "an ejection reads the batch, its tree, the change, its why, units, attempt and record rows, and whether the fix-up is already dropped (review f193), each its caller's own"
)]
fn eject_twice(
    l: &Lane,
    s: &Snap,
    h: &HandIn,
    why: &str,
    units: &[String],
    attempt: &str,
    record_red: Vec<String>,
    spent: bool,
) -> Result<Out, String> {
    let tree = s.tree;
    clean(tree);
    let log_lines = log::read(l.common);
    let hand_ins = super::super::all_hand_ins(l.common);
    // a change asked ejected on the round arbiter's ruling (477 T146, [`ARBITER`]) carries a ruling out: it pins nothing, and asks none
    let trips = if why == ARBITER {
        Vec::new()
    } else {
        tripwire::trips(
            &log_lines,
            &crate::repairs::read(l.common),
            &hand_ins,
            &h.feature,
            &h.tasks,
            s.id,
        )
    };
    let trigger = format!("ask:{}", tripwire::subject(&h.feature, &trips));
    let feature = spec_of(tree, s.id, &h.feature)?;
    let ejection = Ejection {
        branch: STAGING.to_owned(),
        change: h.commit.clone(),
        feature,
        tasks: h.tasks.clone(),
        snapshot: s.d.to_owned(),
        batch: s.id.to_owned(),
        why: why.to_owned(),
        units: units.to_vec(),
        attempt: attempt.to_owned(),
        record_red,
        owners: Vec::new(),
        hold: (!trips.is_empty()).then_some(trigger),
        repair: None,
    };
    let stamp = l7r_gate_core::record::repo::utc_now();
    let what = eject(tree, &stamp, &ejection)?;
    ejected_as(l, s, h, &ejection, &trips, spent, what)
}

// What `h`'s `ejection` came to, `what` (the tripwire's `trips` read for it): its change held out of the candidate with the line owed, and
// the round arbiter asked where it is held; an ejection that reverted on `staging` is the runner's error.
fn ejected_as(
    l: &Lane,
    s: &Snap,
    h: &HandIn,
    ejection: &Ejection,
    trips: &[tripwire::Trip],
    spent: bool,
    what: Ejected,
) -> Result<Out, String> {
    let (feature, attempt) = (ejection.feature.as_str(), ejection.attempt.as_str());
    let cause = cause(&ejection.why, &ejection.units, attempt);
    let whose = format!("{feature} {} ({})", h.tasks.join(" "), short(&h.commit));
    match what {
        // AN EJECT NEVER REVERTS ON STAGING WHAT DEVELOP HOLDS (477 T644): a landing batch is develop's snapshot, so its change is
        // fixed on top by its integrate repair and held out of the candidate (468 T175, `out::hold_out`), and the rest runs again
        Ejected::Cannot { repair, stops } => {
            // 477 T586: a few, how many more and the file of them all, as its entry's attempt names them
            let stops = stop_list(l.common, ejection, &stops)?;
            held_out(l, s, vec![h.commit.clone()], spent, |named| {
                format!("lane: batch {} (develop's snapshot {}) {cause} on {whose}, nothing reverted ({stops}) - filed as integrate repair {repair}, fixed on top of staging; {named} held out of the candidate, left on develop, and the rest runs again: {attempt}", s.id, short(s.d))
            })
        }
        // A HELD CHANGE (461 T180): the round arbiter asked, its stop the change's (marked open, 477 T244), and held out
        Ejected::Held {
            revert, trigger, ..
        } if revert.is_empty() => {
            let subject = tripwire::subject(&h.feature, trips);
            let files = tripwire::files(trips, attempt).join(" ");
            let ask = format!("{whose} was ejected red again at the develop-to-main tier, batch {}. Rule: continue, accept, or a process fault.", s.id);
            let asked = crate::ask::ask_in(s.tree, feature, &subject, &ask, &files, attempt);
            l.append(
                "stop",
                &json!({"batch": s.id, "why": "arbiter", "trigger": trigger, "spec": feature, "tasks": h.tasks,
                        "held": [h.commit], "attempts": files, OPEN_FIELD: true}),
            )?;
            held_out(l, s, vec![h.commit.clone()], spent, |named| {
                format!("lane: batch {} (develop's snapshot {}) {cause} on {whose}, nothing reverted - no repair filed: the round arbiter is owed {trigger} - {asked}; {named} held out of the candidate, left on develop, and the rest runs again: {attempt}", s.id, short(s.d))
            })
        }
        other => Err(format!(
            "lane: batch {} ejected {whose} from staging as {other:?} - a landing batch's change is develop's, never reverted on staging (477 T644)",
            s.id
        )),
    }
}

// The `why` of a change asked ejected by hand on the round arbiter's ruling (477 T146, `asked`): its repair is the ruling's, as the
// tripwire's hold files one (`eject::file_ruled`), and it pins nothing (`tripwire::PINS`).
pub(in crate::run) const ARBITER: &str = "arbiter";

// What an ejection's line says brought it: `red in <units>`, or for [`ARBITER`] the ruling (`attempt` its trigger) and its words.
fn cause(why: &str, units: &[String], attempt: &str) -> String {
    if why == ARBITER {
        format!(
            "asked ejected on the round arbiter's ruling {attempt} ({})",
            units.join(", ")
        )
    } else {
        format!("red in {}", red_in(units, attempt))
    }
}

// What a red attempt is said red in (477 T606, `attribute::preflight`): its `units`, or where none was read, the preflight's failing
// check and first refusal from the `attempt` file's output.
fn red_in(units: &[String], attempt: &str) -> String {
    let output = if units.is_empty() {
        std::fs::read_to_string(attempt).unwrap_or_default()
    } else {
        String::new()
    };
    crate::attribute::preflight::red_in(units, &output)
}

// THE EJECTED CHANGE HELD OUT OF THE CANDIDATE (468 T175, T176; `out::hold_out`): `held` and those built on them leave the candidate,
// nothing reverted there, the fix-up taken hunk by hunk unless `spent`, and one `owed` line, `line` given the changes named.
fn held_out(
    l: &Lane,
    s: &Snap,
    held: Vec<String>,
    spent: bool,
    line: impl FnOnce(&str) -> String,
) -> Result<Out, String> {
    let fix = (!spent)
        .then(|| super::super::fixup::Fix::read(l, s.id).commit)
        .flatten();
    let made = super::out::hold_out(l, s.id, s.tree, &held, fix.as_deref())?;
    let mut gone = held;
    gone.extend(made.built_on);
    let all = super::super::all_hand_ins(l.common);
    let set: Vec<&HandIn> = all.iter().filter(|x| gone.contains(&x.commit)).collect();
    l.append(
        "owed",
        &json!({"batch": s.id, "line": line(&super::super::named(&set))}),
    )?;
    Ok(Out {
        gone,
        dropped: made.dropped,
        ..Out::default()
    })
}

// The pool log's line `line`, stamped now, appended.
fn pool_line(common: &Path, line: &Value) -> Result<(), String> {
    use std::io::Write as _;
    let path = common.join(l7r_base::names::POOL_LOG);
    let mut line = line.clone();
    line["utc"] = json!(l7r_gate_core::record::repo::utc_now());
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut f| writeln!(f, "{line}"))
        .map_err(|e| format!("lane: {}: {e}", path.display()))
}

// AT THAT TREE'S HAND-IN (the module's doc): each `at` `eject` line of the pool's log followed by a `done` line of its tree, handed
// in, and by no `at` `hand-in` line of that tree and change - one written, naming the hand-in's commit.
//
// # Errors
//
// The pool's log unwritable.
pub(in crate::run) fn hand_ins_built_on(common: &Path) -> Result<(), String> {
    let lines = crate::log::pool(common);
    let mut owed = Vec::new();
    for (i, x) in lines.iter().enumerate() {
        if x["event"] != BUILT_ON_REFUSED || x["at"] != "eject" {
            continue;
        }
        let later = &lines[i + 1..];
        let said = later.iter().any(|y| {
            y["event"] == BUILT_ON_REFUSED
                && y["at"] == "hand-in"
                && y["tree"] == x["tree"]
                && y["change"] == x["change"]
        });
        let done = later
            .iter()
            .find(|y| y["event"] == "done" && y["handed_in"] == true && y["tree"] == x["tree"]);
        if let (false, Some(done)) = (said, done) {
            owed.push(json!({"event": BUILT_ON_REFUSED, "at": "hand-in", "tree": x["tree"], "detail": done["detail"],
                             "change": x["change"], "batch": x["batch"], "commit": done["commit"]}));
        }
    }
    owed.iter().try_for_each(|x| pool_line(common, x))
}

// `tree` brought onto `origin/main` at `tip`: a checkout where `tip` holds it, else main merged into `tip` (its first parent `tip`).
// False where that merge does not end clean (the tree put back).
pub(in crate::run) fn onto_main(tree: &Path, tip: &str) -> bool {
    let main = head(tree);
    if git(tree, &["checkout", "-q", "--detach", tip]).0 != Some(0) {
        return false;
    }
    if holds(tree, "HEAD", &main) {
        return true;
    }
    // main's copies of `tip`'s own changes taken by their steps (489 T84): git's one merge stops on them, or lays a task twice
    if copies::any(tree, &main, "HEAD")
        && matches!(merge_onto(tree, &main, tip), Ok(Based::Merged { .. }))
    {
        return true;
    }
    let msg = format!(
        "lane: origin/main {} merged into {}",
        short(&main),
        short(tip)
    );
    if git(
        tree,
        &["merge", "-q", "--no-ff", "--no-edit", "-m", &msg, &main],
    )
    .0 == Some(0)
    {
        return true;
    }
    // a merge stopped on a feature's archive alone (two ticks' parts numbered alike) finished by the archive's rule (464 T133)
    if l7r_gate_land_carry::pull_archive::finish(tree).is_ok() {
        return true;
    }
    clean(tree);
    // a file git cannot merge settled by the rules main is taken into `staging` by, where a batch meets main first (495 T29)
    if matches!(merge_onto(tree, &main, tip), Ok(Based::Merged { .. })) {
        return true;
    }
    clean(tree);
    false
}

// The words a red merge's end line says where the runner started its repair's builder (468 T144): the batch's end line is written
// moved ([`super::super::landed`]), the tier's own `owed` line, moved, naming the builder.
pub(in crate::run) const STARTED: &str = "its builder started by the lane's runner (468 T144)";

// The words a red merge's end line says where the runner asked its repair's builder and none started (468 T144): the tier's own
// `owed` line, unmoved, is the session's; the batch's end line owes nothing beside it.
pub(in crate::run) const APART: &str =
    "its builder not started: the repair's own owed line asks it (468 T144)";

// A merge that took main found red: ONE `integrate` entry `why` `main` (its `batch` `main-<the merge>`), the batch's end line.
//
// STARTED BY THE RUNNER (468 T144; lane-147's r198, 2026-12-03 15:56:49Z, which no runner started): at `lane-dispatch=runner` the
// repair's builder is started through the tier's [`crate::dispatch::builder::tier::owe`], as the tier's own red merge starts it -
// its `owed` line moved, its wake when it hands in nothing the tier's `wake`, swept by both runners - and the end line says
// [`STARTED`], written moved; a builder that did not start leaves the tier's line the session's and the end line says [`APART`].
fn main_red(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    merge: &str,
    r: &Redden,
) -> Result<String, String> {
    let what = format!(
        "turns red at {}, the merge that took main, in {}",
        short(merge),
        red_in(&r.units, &r.attempt)
    );
    main_repair(l, s, todo, merge, r, &what)
}

// The ONE `integrate` entry `why` `main` keyed `main-<at>` - a red merge's ([`main_red`]) or a red base's ([`base_red`]) - its
// builder started at `lane-dispatch=runner`, and the batch's end line, `what` the red said after the snapshot.
fn main_repair(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    merge: &str,
    r: &Redden,
    what: &str,
) -> Result<String, String> {
    let first = todo.first().map_or("", |h| h.feature.as_str());
    let entry = crate::repairs::Entry {
        feature: spec_of(s.tree, s.id, first)?,
        tasks: Vec::new(),
        kind: l7r_queue::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: format!("main-{merge}"),
        why: "main".to_owned(),
        units: r.units.clone(),
        attempt: r.attempt.clone(),
    };
    let now = l7r_gate_core::record::repo::utc_now();
    let repair = crate::repairs::file(l.common, &now, &entry)?;
    // 468 T141: the same red as an earlier red merge's repair still open - this one mooted; the batch's end line owes nothing
    if let Some(first) = crate::moot::duplicate::same_red(l.common, &repair, &now)? {
        return Ok(format!("lane: batch {} (develop's snapshot {}) {what} - the same red as open repair {first}: repair {repair} {}; the batch ends with what landed: {}", s.id, short(s.d), crate::moot::duplicate::SAID, r.attempt));
    }
    let said = |how: &str| {
        format!("lane: batch {} (develop's snapshot {}) {what} - filed as integrate repair {repair}{how}; the batch ends with what landed: {}", s.id, short(s.d), r.attempt)
    };
    // at the session's dispatch the end line alone is its line, as before the knob
    if !l7r_lane::tiers::runner_dispatches(l.common) {
        return Ok(said(""));
    }
    let fields =
        json!({"id": s.id, "snapshot": s.d, "why": "main", "repair": repair, "line": said("")});
    let built = crate::dispatch::builder::tier::owe(l.common, l.env, &fields)?;
    Ok(said(&format!(
        ", {}",
        if built.is_some() { STARTED } else { APART }
    )))
}

// The lane log's event of a batch ended by [`whole`]: `batch`, `snapshot` (the tip it froze), `repair` - the next snapshot waits on it.
pub(in crate::run) const WHOLE: &str = "whole";

// A RED THAT NAMES NO UNIT (the module's doc, 499 T34): ONE `integrate` entry `why` `develop` on the whole candidate (its `batch`
// `whole-<id>`, no task, nothing ejected), its [`WHOLE`] line, its builder started at `lane-dispatch=runner` as a red
// merge's is; the batch's end line.
pub(in crate::run) fn whole(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    r: &Redden,
) -> Result<String, String> {
    let first = todo.first().map_or("", |h| h.feature.as_str());
    let entry = crate::repairs::Entry {
        feature: spec_of(s.tree, s.id, first)?,
        tasks: Vec::new(),
        kind: l7r_queue::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: format!("{WHOLE}-{}", s.id),
        why: l7r_queue::builder_queue::repairs::staged::WHY_DEVELOP.to_owned(),
        units: r.units.clone(),
        attempt: r.attempt.clone(),
    };
    let repair = crate::repairs::file(l.common, &l7r_gate_core::record::repo::utc_now(), &entry)?;
    l.append(
        WHOLE,
        &json!({"batch": s.id, "snapshot": s.d, "repair": repair}),
    )?;
    let red = match red_in(&r.units, &r.attempt) {
        said if said.is_empty() => "no unit".to_owned(),
        said => said,
    };
    let said = |how: &str| {
        format!("lane: batch {} (develop's snapshot {}) is red in {red}, a red that names no unit and so no change: not bisected (499 T34) - filed as ONE integrate repair {repair} on the whole candidate{how}, nothing ejected; the batch ends, nothing landed, and no snapshot batch forms until its commit is on develop: {}", s.id, short(s.d), r.attempt)
    };
    if !l7r_lane::tiers::runner_dispatches(l.common) {
        return Ok(said(""));
    }
    let why = l7r_queue::builder_queue::repairs::staged::WHY_DEVELOP;
    let fields =
        json!({"id": s.id, "snapshot": s.d, "why": why, "repair": repair, "line": said("")});
    let built = crate::dispatch::builder::tier::owe(l.common, l.env, &fields)?;
    Ok(said(&format!(
        ", {}",
        if built.is_some() { STARTED } else { APART }
    )))
}

// A green snapshot whose push failed twice: ONE `integrate` entry `why` `push`, no `eject` line (nothing was reverted); the batch's
// end line.
pub(in crate::run) fn push_failed(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    line: &str,
    attempt: &str,
) -> Result<String, String> {
    let first = todo.first().map_or("", |h| h.feature.as_str());
    let tasks: Vec<String> = todo.iter().flat_map(|h| h.tasks.clone()).collect();
    let entry = crate::repairs::Entry {
        feature: spec_of(s.tree, s.id, first)?,
        tasks,
        kind: l7r_queue::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: s.id.to_owned(),
        why: "push".to_owned(),
        units: vec![line.to_owned()],
        attempt: attempt.to_owned(),
    };
    let repair = crate::repairs::file(l.common, &l7r_gate_core::record::repo::utc_now(), &entry)?;
    Ok(format!("lane: batch {} (develop's snapshot {}) green but its push failed twice ({line}) - filed as integrate repair {repair}, nothing ejected: the changes stay on develop for the next snapshot: {attempt}", s.id, short(s.d)))
}

// The `batch` of [`unmerged`]'s entry for the snapshot `d` and `origin/main` at `main`: the quiet rule reads it (464 T11).
pub(in crate::run) fn unmerged_key(d: &str, main: &str) -> String {
    format!("main-{d}-{main}")
}

// The candidate's merge of `origin/main` that does not end clean: ONE `integrate` entry `why` `main` (its `batch`
// `main-<snapshot>-<main>`, filed once), the batch's end line. 464 T51: the entry names both ends (`snapshot`, `main`), which the
// queue closes once `staging` holds them (`builder_queue::repairs::staged`), and is a conflict's - its units the files `git
// merge-tree` finds in conflict, its attempt the merge - since the tree keeps none: r39 read as a red merge with no gate output.
pub(in crate::run) fn unmerged(
    l: &Lane,
    id: &str,
    tree: &Path,
    d: &str,
    todo: &[HandIn],
) -> Result<String, String> {
    let main = head(tree);
    let files = git(
        tree,
        &[
            "merge-tree",
            "--write-tree",
            "--name-only",
            "--no-messages",
            d,
            &main,
        ],
    )
    .1;
    let first = todo.first().map_or("", |h| h.feature.as_str());
    let entry = crate::repairs::Entry {
        feature: spec_of(tree, id, first)?,
        tasks: Vec::new(),
        kind: l7r_queue::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: unmerged_key(d, &main),
        why: "main".to_owned(),
        units: conflicting(&files),
        attempt: format!(
            "git merge of origin/main {} into develop's snapshot {}, aborted",
            short(&main),
            short(d)
        ),
    };
    let now = l7r_gate_core::record::repo::utc_now();
    let ends = [("snapshot", d), ("main", main.as_str())];
    let repair = crate::repairs::file_with(l.common, &now, &entry, &ends)?;
    Ok(format!("lane: batch {id}: develop's snapshot {} does not merge clean with origin/main {} - filed as integrate repair {repair}; the batch ends, nothing landed", short(d), short(&main)))
}

// The conflicting paths `git merge-tree --name-only` printed: its first line is the tree written, the rest the paths.
fn conflicting(out: &str) -> Vec<String> {
    out.lines().skip(1).map(str::to_owned).collect()
}

#[cfg(test)]
mod tests;
