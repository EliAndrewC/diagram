// A red of a snapshot batch: what the batch's run ([`super::run`]) does with an attempt that is not green.
//
// - A red that lies only in what one pass can fix (coverage, lint, format) goes to one fix-up builder (`fixup::owed`). The
//   candidate's ref is the batch's ref, so the builder's tree starts at the candidate, and its hand-in is one commit on
//   `refs/karo/batch/<id>`. The next attempt is that ref's tip, nothing carried. A batch gets one fix-up: a red that the fix-up's
//   own gate repeats is placed and ejected (`Fix::spent`).
// - Any other placed red is asked of `origin/main` alone first ([`base`]), and a red the base has too files main's repair and
//   blames no change. Then the prefix just before the change is asked, and a red that stands there is an earlier change's: a gate's red is
//   bisected for it (`bisect::ahead`), a refusal's row traced to it (`bisect::rows`). What is left of it, a
//   first-pass row naming a change (`why` `refusal`) and the change a bisection finds are ejected ([`eject_twice`]). The change is held out of the candidate with those built on it (`out::hold_out`), and the rest run again, so
//   an ejection never ends the batch. Nothing is reverted (`eject_revert::eject`): `develop` holds every change of a landing batch,
//   and a revert on `staging` of what `develop` holds would turn the correctness tier's every snapshot red until a repair put it
//   back. Instead one `integrate` repair, `why` `on-top`, fixes the change at `staging`'s tip. Its `eject` line keeps the `why`, by
//   which the tripwire counts a `red` and not a `refusal`. A change that the tripwire holds is put to the round arbiter and gets no
//   repair.
// - A red placed on no change, or on several, is bisected by prefix over the candidate's first-parent chain less what `origin/main`
//   holds ([`bisect`]). Each prefix is brought onto `origin/main` as the candidate is, and landed: a green prefix is pushed at
//   once, having been gated. A prefix that lies between an ejected commit and its revert is gated alone (`make done`) with that
//   revert applied uncommitted, and one that holds no change still to land is gated alone too; neither is pushed. The last commit
//   of the first red prefix is the failing one, but where that prefix ends a chain of repairs, it is the change of the chain that
//   the red is read on (`bisect::step`). A change is ejected as above; a merge that took main files one `integrate` repair, `why`
//   `main`; a commit that cannot be ejected (an earlier ejection, a revert) is said on the batch's line and ends it. Where the
//   first change's prefix is red, or the red's crates and suites run afresh answer it whole, `origin/main` is asked alone before
//   anything is blamed (`bisect::base_red`).
// - A red that names no unit is never bisected ([`whole`]): cargo could not load the workspace, or a preflight refused, so no
//   change is named, and halving the batch cannot find a fault that no change holds alone. It files one `integrate` repair, `why`
//   `develop`, on the whole candidate, nothing ejected. The batch ends with nothing landed, and no snapshot batch forms until that
//   repair is on `develop` (its [`WHOLE`] line, read by `spent::waits`).
// - A push that fails twice files one `integrate` repair, `why` `push`, and ends the batch. It has no `eject` line, which would
//   keep its changes out of the next snapshots as ejected, though they failed nothing.
//
// The pool's log also tells what was built on code that a later tier refused, in [`BUILT_ON_REFUSED`] lines: `at` `eject` for a
// held tree whose start base held an ejected commit, and `at` `hand-in` once that tree is handed in, which the lane's next snapshot
// step writes ([`hand_ins_built_on`]). Only older logs hold lines of the first kind; nothing writes them now.

use std::path::Path;

use karo_gate_land_base::branches::{short, STAGING};
use karo_gate_land_carry::eject_revert::{eject, of_record, stop_list, Ejected, Ejection};
use karo_lane_facts::runner::OPEN_FIELD;
use serde_json::{json, Value};

use super::super::{git, spec_of, HandIn, Lane, Redden};
use super::out::HeldOut;
use crate::dispatch::builder::Built;
use crate::log;
use crate::tripwire;

mod base;
pub(in crate::run) mod bisect;
pub(in crate::run) mod candidate;
pub(in crate::run) mod step;
// the candidate's ref, the end words of a red merge, the tree's git reads, a fix-up's hunks and the bringing of a candidate onto
// main are `karo_gate_lane_batch`'s, whose run reads them too
pub(in crate::run) use crate::run::snapshot_base::{
    clean, head, holds, hunks, onto, ref_of, APART, STARTED,
};

pub(in crate::run) use bisect::bisect;
pub(in crate::run) use candidate::{reform, revert_alone};
pub(in crate::run) use onto::onto_main;

// The pool log's event of a tree that started on code a later tier ejected.
pub const BUILT_ON_REFUSED: &str = "built-on-refused";

// A red attempt of a snapshot batch, as its reading needs it.
pub(in crate::run) struct Snap<'a> {
    pub id: &'a str,
    // The snapshot `develop`'s tip the batch froze.
    pub d: &'a str,
    pub tree: &'a Path,
}

// What the reading of a red came to: the changes ejected, which are held out of the candidate; those a green prefix landed; and the
// batch's end line where the red ends it.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::run) struct Out {
    pub gone: Vec<String>,
    pub landed: Vec<String>,
    pub end: Option<String>,
    // The candidate formed again could not take the batch's fix-up. The run then writes that on the log and voids the fix-up's
    // review.
    pub dropped: bool,
}

// A placed red: each change ejected ([`eject_twice`]).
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

// [`placed`] of a red read in `attempt`, which is the ruling's trigger where a change was asked ejected by hand. `spent` says that
// an earlier ejection of the same step dropped the fix-up already.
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

// Each of `placed` ejected by `eject`, unless one before it took it out of the candidate with itself, being built on it. `eject` is
// told whether the fix-up is dropped, because the log says so only once `placed` has returned: without it a later rebuild of the
// same call would pick the dropped fix-up again.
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
        // `end` is not read: an ejection never ends the batch
        out.dropped |= one.dropped;
    }
    Ok(out)
}

// The record's files of `sha` that a refusal's rows name. A revert takes these out with the code and leaves the rest of the record;
// for a change that `develop` holds nothing is reverted, and they are not used.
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

// The ejection of `h`: its repair filed by `eject_revert::eject`, which reverts nothing of a change `develop` holds, as it holds
// every landing batch's; and the change held out of the candidate ([`held_out`]). `spent` says that an earlier ejection of the same
// reading dropped the fix-up already.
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
    // a change asked ejected on the round arbiter's ruling carries that ruling out, so it is not put to the arbiter again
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
        hold: (!trips.is_empty()).then_some(trigger),
        repair: None,
    };
    let stamp = karo_gate_core::record::repo::utc_now();
    let what = eject(tree, &stamp, &ejection)?;
    let hold = |held: &[String]| hold_out(l, s, held, spent);
    let ask = |subject: &str, why: &str, files: &str| {
        crate::ask::ask_in(tree, &ejection.feature, subject, why, files, attempt)
    };
    let acts = Acts {
        hold: &hold,
        ask: &ask,
    };
    ejected_as(l, s, h, &ejection, &trips, what, &acts)
}

// What an ejection's reading acts by: each the caller's, so [`ejected_as`] runs on a bare directory. `hold` takes the changes
// it is given out of the candidate ([`hold_out`]), and `ask` asks the round arbiter (`make arbiter-ask`) by its subject, why and files,
// saying what its owed line says of it.
struct Acts<'a> {
    hold: &'a dyn Fn(&[String]) -> Result<HeldOut, String>,
    ask: &'a dyn Fn(&str, &str, &str) -> String,
}

// What `h`'s `ejection` came to, by `what`: the change held out of the candidate with its `owed` line, and the round arbiter asked
// where the tripwire (`trips`) holds it, each by `acts`. An ejection that did revert on `staging` is an error and stops the runner.
fn ejected_as(
    l: &Lane,
    s: &Snap,
    h: &HandIn,
    ejection: &Ejection,
    trips: &[tripwire::Trip],
    what: Ejected,
    acts: &Acts,
) -> Result<Out, String> {
    let (feature, attempt) = (ejection.feature.as_str(), ejection.attempt.as_str());
    let cause = cause(&ejection.why, &ejection.units, attempt);
    let whose = format!("{feature} {} ({})", h.tasks.join(" "), short(&h.commit));
    match what {
        // the change is fixed on top by its `integrate` repair and held out of the candidate; the rest runs again
        Ejected::Cannot { repair, stops } => {
            // a few of the stops, how many more there are, and the file that holds them all
            let stops = stop_list(l.common, ejection, &stops)?;
            held_out(l, s, vec![h.commit.clone()], acts.hold, |named| {
                format!("lane: batch {} (develop's snapshot {}) {cause} on {whose}, nothing reverted ({stops}) - filed as integrate repair {repair}, fixed on top of staging; {named} held out of the candidate, left on develop, and the rest runs again: {attempt}", s.id, short(s.d))
            })
        }
        // a change the tripwire holds: the round arbiter is asked, the `stop` line marked open and naming the change, and it is
        // held out
        Ejected::Held {
            revert, trigger, ..
        } if revert.is_empty() => {
            let subject = tripwire::subject(&h.feature, trips);
            let files = tripwire::files(trips, attempt).join(" ");
            let ask = format!("{whose} was ejected red again at the develop-to-main tier, batch {}. Rule: continue, accept, or a process fault.", s.id);
            let asked = (acts.ask)(&subject, &ask, &files);
            l.append(
                "stop",
                &json!({"batch": s.id, "why": "arbiter", "trigger": trigger, "spec": feature, "tasks": h.tasks,
                        "held": [h.commit], "attempts": files, OPEN_FIELD: true}),
            )?;
            held_out(l, s, vec![h.commit.clone()], acts.hold, |named| {
                format!("lane: batch {} (develop's snapshot {}) {cause} on {whose}, nothing reverted - no repair filed: the round arbiter is owed {trigger} - {asked}; {named} held out of the candidate, left on develop, and the rest runs again: {attempt}", s.id, short(s.d))
            })
        }
        other => Err(format!(
            "lane: batch {} ejected {whose} from staging as {other:?} - a landing batch's change is develop's, never reverted on staging (477 T644)",
            s.id
        )),
    }
}

// The `why` of a change asked ejected by hand on the round arbiter's ruling. Its repair is the ruling's, and the tripwire does not
// count it (`tripwire::PINS`).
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

// What a red attempt is said to be red in: its `units`, or where none was read, the preflight's failing check and first refusal
// from the `attempt` file's output.
fn red_in(units: &[String], attempt: &str) -> String {
    let output = if units.is_empty() {
        std::fs::read_to_string(attempt).unwrap_or_default()
    } else {
        String::new()
    };
    crate::attribute::preflight::red_in(units, &output)
}

// The changes `held` and those built on them held out of the candidate by `hold`: nothing is reverted there, and one `owed` line is
// written, which `line` makes from the names of the changes.
fn held_out(
    l: &Lane,
    s: &Snap,
    held: Vec<String>,
    hold: &dyn Fn(&[String]) -> Result<HeldOut, String>,
    line: impl FnOnce(&str) -> String,
) -> Result<Out, String> {
    let made = hold(&held)?;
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

// [`held_out`]'s hold: the candidate made again without `held` (`out::hold_out`), the fix-up taken hunk by hunk unless `spent`.
fn hold_out(l: &Lane, s: &Snap, held: &[String], spent: bool) -> Result<HeldOut, String> {
    let fix = (!spent)
        .then(|| super::super::fixup::Fix::read(l, s.id).commit)
        .flatten();
    super::out::hold_out(l, s.id, s.tree, held, fix.as_deref())
}

// The pool log's line `line`, stamped now, appended.
fn pool_line(common: &Path, line: &Value) -> Result<(), String> {
    use std::io::Write as _;
    let path = common.join(karo_text::names::POOL_LOG);
    let mut line = line.clone();
    line["utc"] = json!(karo_gate_core::record::repo::utc_now());
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut f| f.write_all(format!("{line}\n").as_bytes()))
        .map_err(|e| format!("lane: {}: {e}", path.display()))
}

// The lines owed at a tree's hand-in. Each `at` `eject` line of the pool's log that is followed by a handed-in `done` line of its
// tree, and by no `at` `hand-in` line of that tree and change, gets one, naming the hand-in's commit.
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

// What a filed repair asks beyond its entry, each the caller's, so that [`main_repair`] and [`whole`] run on a bare directory: the
// earlier open repair of the same red, read from git's branches, and the start of its builder, which runs `make builder-brief`.
pub(in crate::run) struct Asks {
    same_red: fn(&Path, &str, &str) -> Result<Option<String>, String>,
    owe: fn(&Path, &dyn Fn(&str) -> Option<String>, &Value) -> Result<Option<Built>, String>,
}

// The lane's own.
pub(in crate::run) const ASKS: Asks = Asks {
    same_red: crate::moot::duplicate::same_red,
    owe: crate::dispatch::builder::tier::owe,
};

// A merge that took main found red: one `integrate` repair, `why` `main`, and the batch's end line.
fn main_red(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    merge: &str,
    r: &Redden,
    asks: &Asks,
) -> Result<String, String> {
    let what = format!(
        "turns red at {}, the merge that took main, in {}",
        short(merge),
        red_in(&r.units, &r.attempt)
    );
    main_repair(l, s, todo, merge, (r, &what), asks)
}

// The one `integrate` repair, `why` `main`, keyed `main-<merge>`, of a red merge ([`main_red`]) or of a red base ([`base_red`]);
// returns the batch's end line, in which `what` says the red.
//
// Where the runner dispatches builders (`lane-dispatch` `runner`), it starts this repair's builder itself, as the correctness tier
// starts that of its own red merge ([`crate::dispatch::builder::tier::owe`]); otherwise nobody would. The end line then says
// [`STARTED`], or [`APART`] where the builder did not start and the tier's own line asks the session for it.
fn main_repair(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    merge: &str,
    (r, what): (&Redden, &str),
    asks: &Asks,
) -> Result<String, String> {
    let first = todo.first().map_or("", |h| h.feature.as_str());
    let entry = crate::repairs::Entry {
        feature: spec_named(s.tree, s.id, first)?,
        tasks: Vec::new(),
        kind: karo_queue::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: format!("main-{merge}"),
        why: "main".to_owned(),
        units: r.units.clone(),
        attempt: r.attempt.clone(),
    };
    let now = karo_gate_core::record::repo::utc_now();
    let repair = crate::repairs::file(l.common, &now, &entry)?;
    // the same red as that of an earlier repair still open: this repair is withdrawn, and the batch's end line asks for nothing
    if let Some(first) = (asks.same_red)(l.common, &repair, &now)? {
        return Ok(format!("lane: batch {} (develop's snapshot {}) {what} - the same red as open repair {first}: repair {repair} {}; the batch ends with what landed: {}", s.id, short(s.d), crate::moot::duplicate::SAID, r.attempt));
    }
    let said = |how: &str| {
        format!("lane: batch {} (develop's snapshot {}) {what} - filed as integrate repair {repair}{how}; the batch ends with what landed: {}", s.id, short(s.d), r.attempt)
    };
    // where the session dispatches the builders, the end line alone asks for one
    if !karo_lane::tiers::runner_dispatches(l.common) {
        return Ok(said(""));
    }
    let fields =
        json!({"id": s.id, "snapshot": s.d, "why": "main", "repair": repair, "line": said("")});
    let built = (asks.owe)(l.common, l.env, &fields)?;
    Ok(said(&format!(
        ", {}",
        if built.is_some() { STARTED } else { APART }
    )))
}

// The feature's spec directory's name in `tree`, or, where the tree stands at an `origin/main` that has none, as for a feature whose
// first work is in batch `id`, its name in the batch's candidate: a base's run and main's repair are filed under it all the same.
fn spec_named(tree: &Path, id: &str, feature: &str) -> Result<String, String> {
    let of = ["ls-tree", "-r", "-d", "--name-only", &ref_of(id)];
    spec_of(tree, id, feature).or_else(|e| named_in(&git(tree, &of).1, feature).ok_or(e))
}

// The one spec directory of `feature`, its number or its whole name, among a tree's directories `dirs`, open or closed
// (`F461`, `F461`): its name.
fn named_in(dirs: &str, feature: &str) -> Option<String> {
    let name = |path: &str| {
        let parts: Vec<&str> = path.split('/').collect();
        let (["specs", n] | ["specs", _, _, n]) = parts[..] else {
            return None;
        };
        let slug = n.strip_prefix(feature)?;
        (slug.is_empty() || slug.starts_with('-')).then(|| n.to_owned())
    };
    let mut found = dirs.lines().filter_map(name);
    found.next().filter(|_| found.next().is_none())
}

// The lane log's event of a batch ended by [`whole`]: `batch`, `snapshot` (the tip it froze) and `repair`, which the next snapshot
// waits for.
// PROCESS: RED_BATCH_SEARCH.unnamed_red_not_split
pub(in crate::run) const WHOLE: &str = "whole";

// A red that names no unit: one `integrate` repair, `why` `develop`, on the whole candidate (its `batch` `whole-<id>`, no task,
// nothing ejected), its [`WHOLE`] line, and its builder started as a red merge's is ([`main_repair`]). Returns the batch's end
// line.
// PROCESS: RED_BATCH_SEARCH.unnamed_red_not_split
pub(in crate::run) fn whole(
    l: &Lane,
    s: &Snap,
    todo: &[&HandIn],
    r: &Redden,
    asks: &Asks,
) -> Result<String, String> {
    let first = todo.first().map_or("", |h| h.feature.as_str());
    let entry = crate::repairs::Entry {
        feature: spec_of(s.tree, s.id, first)?,
        tasks: Vec::new(),
        kind: karo_queue::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: format!("{WHOLE}-{}", s.id),
        why: karo_queue::builder_queue::repairs::staged::WHY_DEVELOP.to_owned(),
        units: r.units.clone(),
        attempt: r.attempt.clone(),
    };
    let repair = crate::repairs::file(l.common, &karo_gate_core::record::repo::utc_now(), &entry)?;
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
    if !karo_lane::tiers::runner_dispatches(l.common) {
        return Ok(said(""));
    }
    let why = karo_queue::builder_queue::repairs::staged::WHY_DEVELOP;
    let fields =
        json!({"id": s.id, "snapshot": s.d, "why": why, "repair": repair, "line": said("")});
    let built = (asks.owe)(l.common, l.env, &fields)?;
    Ok(said(&format!(
        ", {}",
        if built.is_some() { STARTED } else { APART }
    )))
}

// A green snapshot whose push failed twice: one `integrate` repair, `why` `push`, and no `eject` line, since its changes failed
// nothing and are to be in the next snapshot. Returns the batch's end line.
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
        kind: karo_queue::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch: s.id.to_owned(),
        why: "push".to_owned(),
        units: vec![line.to_owned()],
        attempt: attempt.to_owned(),
    };
    let repair = crate::repairs::file(l.common, &karo_gate_core::record::repo::utc_now(), &entry)?;
    Ok(format!("lane: batch {} (develop's snapshot {}) green but its push failed twice ({line}) - filed as integrate repair {repair}, nothing ejected: the changes stay on develop for the next snapshot: {attempt}", s.id, short(s.d)))
}

// The `batch` of [`unmerged`]'s repair for the snapshot `d` and `origin/main` at `main`, by which `main_waits` finds it.
pub(in crate::run) fn unmerged_key(d: &str, main: &str) -> String {
    format!("main-{d}-{main}")
}

// The candidate's merge of `origin/main` that does not end clean: one `integrate` repair, `why` `main`, filed once for the two
// tips. Returns the batch's end line. The repair names both ends (`snapshot`, `main`), and the queue closes it once `staging` holds
// them (`builder_queue::repairs::staged`). Its units are the files that `git merge-tree` finds in conflict and its attempt is the
// merge, because the merge is aborted and leaves no output to read.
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
        kind: karo_queue::builder_queue::repairs::INTEGRATE.to_owned(),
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
    let now = karo_gate_core::record::repo::utc_now();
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
