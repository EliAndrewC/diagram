// The snapshot batch, which carries `develop` to main. Under the staged setting (`hand-in-base` `staged`), once no hand-in made at
// `origin` still waits, the lane's batch step freezes `develop`'s tip D as a batch and lands it.
//
// 1. Form. The `batch` line carries `"mode": "snapshot"`, `snapshot` D and `changes`: the hand-ins of the pool's log whose commits
//    lie between `origin/main` and D, in chain order (`git rev-list --topo-order --reverse origin/main..D`). Left out are those
//    `origin/main` holds already, those the lane's log reads as ejected, each of which has a repair of its own, and those a later
//    hand-in of their task superseded (its commit is in the snapshot too, and ticks the task). This is read once: a hand-in that
//    reaches `develop` while the batch is open is in the next snapshot, so that nothing joins a batch after its review and its gate
//    have begun. A resume runs the snapshot the batch froze ([`again`]), however far `develop` has moved since: formed anew, it
//    would void the review and the fix-up the batch waited for. An old snapshot does no harm, because a change main holds by then
//    is passed over, and an ejection holds its change out of the candidate and reverts nothing that `develop` holds. The `batch`
//    line's `review_only` lists the commits of integrate repairs in the same span ([`review_only`]), such as a merge of main or a
//    revert made by hand. The batch lands them with its changes though no hand-in names them; the tier review reads them, and they
//    tick nothing. The candidate is the lane's tree with D and `origin/main` in it: D itself where it holds main (the usual case,
//    `staging` having taken main before D was frozen), else a merge of the two. It is kept at `refs/l7r/batch/<id>`
//    ([`super::BATCH_REF`]) while the batch is open and deleted when it ends.
// 2. Gate and push. `make land` runs in the candidate over the batch's features and every change's tasks: the first pass, `make
//    done` and the push. No change is carried onto the tree, since the candidate holds them all, and the landing's own carry
//    (`carry_done`) finds each done commit already held.
// 3. After the push, main is taken into `staging` in the lane's tree (`take_main`), so that the batch's own commits flow back. The
//    done refs of the landed changes are deleted, and the `landed` line and its one `owed` line are written (`ended_batch`).
//
// A hold in the first pass is handled in this order:
//
// - (a) The hold is asked against the candidate. The landing is given every task of the snapshot, and the first pass exempts a
//   started task that the landing itself ticks (`l7r_records::features::holding_for`). So a task the row waits for that is in the
//   snapshot satisfies it, wherever it stands in the chain.
// - (b) A hold that still stands holds out only the changes it names and those built on them ([`out`]), so that one hold does not
//   keep every change after it off main. The candidate is formed again without them, a later change whose pick stops without them
//   being one built on them, and the batch's own fix-up, and its reverts where an older log gave it any, are taken again. The rest
//   run on in the same batch (a `held-out` line). The held changes stay on `staging` for the next snapshot, and the batch's end
//   names them once.
// - (c) Where every change is held or built on a held one, the batch ends with nothing landed. Its `landed` line carries the `hold`
//   (`rows`, `held`, `snapshot`, `since`, `at`), and the first batch that a hold ends writes the hold's one `owed` line; a later
//   one that the same hold ends writes none. The next snapshot forms as soon as `develop` moves or, while it stands, after
//   [`HOLD_RECHECK_S`], because only the first pass can say whether the row still refuses. A hold that has ended batches for longer
//   than [`HOLD_WAIT_S`] files one `integrate` repair, `why` `hold`, naming the held change, the rows and the commands they name;
//   its `batch` is `hold-<the first batch it ended>`, by which it is filed once. There is no `eject` line: the held change failed
//   nothing and stays in the chain.
//
// A `develop` ahead of main with no hand-in still reaches main, or the runner would go idle with main left behind. One that holds
// only filings (`make file-staged` commits, takings of main, session entries) is fast-forwarded with no gate and no review
// ([`filings`]). One that holds engine code or an integrate repair is a batch of its own, reviewed and gated ([`alone`]).
//
// Hand-ins made at `origin` come first: one whose `done` line names a base other than `staged`, or none, is landed by the `origin`
// setting's batch, which the step forms before any snapshot ([`at_origin`]). An older build half's (`start`, kept off
// `staging`) is landed by neither, as its closing half's hand-in supersedes it.
//
// A fix-up already spent whose own commit the review finds at fault ([`spent`]) ends the batch, nothing landed or ejected: the
// fix-up is carried onto `staging`, the findings are filed as one integrate repair, `why` `spent`, and no snapshot batch forms
// until that repair's commit is on `develop`.
//
// A red ([`red`]) that lies only in what one pass can fix waits for one fix-up builder on the candidate's ref. Any other placed
// red, a first-pass row that names a change, and the change that a bisection by prefix finds are ejected: held out of the
// candidate, nothing reverted, with a repair filed that fixes them on top of `staging`. A push that fails twice, and a candidate
// whose merge of main does not end clean, are one `integrate` repair each and the batch's end; after the second of these no batch
// forms until `develop` or `origin/main` moves.

use std::collections::BTreeMap;
use std::ops::ControlFlow;
use std::path::Path;

use l7r_gate_land_base::branches::{self, short, DEVELOP};
use l7r_gate_land_carry::take_main::take_main;
use l7r_text::builder_pool::Base;
use serde_json::{json, Value};

use super::{bring, ended_batch, fixup, git, land, named, outrun, spec_of, Asked, Attempt, Lane};

mod alone;
mod asked;
mod claims_owed;
mod filings;
mod out;
pub use claims_owed::held as claims_held;
// `l7r_gate_lane_batch`'s, whose run reads it too
pub(crate) use crate::run::snapshot_base::HOLD_RECHECK_S;
pub use out::{hold_out, HeldOut};
mod pending;
mod recheck;
pub(crate) mod red;
pub(crate) mod review;
mod rows_again;
pub(crate) mod spent;
mod stalled;
use crate::lines::{MODE, REVIEW_ONLY};
use crate::log::{self, Batch, HandIn};
use crate::{batch, repairs};

// The seconds a hold may go on ending batches before it is filed as one `integrate` repair, `why` `hold`, so that a held chain is
// never silent. The value is a guess.
pub const HOLD_WAIT_S: f64 = 3600.0;
// The `batch` line's field of a filings batch: how many commits it fast-forwards onto main.
pub const FILINGS: &str = "filings";
// The `batch` line's field of a batch formed from develop's own commits, with no hand-in ([`alone`]).
pub const ALONE: &str = "alone";
// The `why` of a hold's `integrate` entry.
pub const WHY_HOLD: &str = "hold";

// Whether the switch record, read in the coordinator's tree (`Layout::switch_home`), sets the staged hand-in base: the lane then
// carries `develop` to main. A record that cannot be read stops the step. It is never read as `origin`, which would land staged
// hand-ins one at a time.
pub(super) fn staged(common: &Path) -> Result<bool, String> {
    l7r_lane_facts::knobs::hand_in_base(common).map(|b| b == Base::Staged)
}

// Each hand-in's base, by commit, as its `done` line names it; empty where the line names none.
pub(super) fn bases(common: &Path) -> BTreeMap<String, String> {
    crate::log::pool(common)
        .iter()
        .filter(|l| l["event"] == "done" && l["handed_in"] == true)
        .filter_map(|l| {
            let base = l["base"].as_str().unwrap_or_default();
            Some((l["commit"].as_str()?.to_owned(), base.to_owned()))
        })
        .collect()
}

// Those of `hand_ins` that the lane lands as `origin` batches, by each one's base in `bases` ([`bases`]). Under the staged setting
// these are the ones made at `origin` or `clone`, or with no base written; the rest wait for develop's snapshot. Under the `origin`
// setting it is every one, since a hand-in made onto `staging` before the switch back has no snapshot to wait for.
pub(super) fn at_origin(
    staged: bool,
    hand_ins: &[HandIn],
    bases: &BTreeMap<String, String>,
) -> Vec<HandIn> {
    if !staged {
        return hand_ins.to_vec();
    }
    hand_ins
        .iter()
        .filter(|h| {
            !matches!(
                bases.get(&h.commit).map(String::as_str),
                Some("staged" | "start")
            )
        })
        .cloned()
        .collect()
}

// Whether `b` is a snapshot batch: its `batch` line's `mode`.
pub(super) fn is_snapshot(b: &Batch) -> bool {
    b.lines.first().is_some_and(|x| x["mode"] == MODE)
}

// `git rev-list <args>` in `dir`, one commit a line.
fn rev_list(dir: &Path, args: &[&str]) -> Vec<String> {
    let mut all = vec!["rev-list"];
    all.extend(args);
    git(dir, &all).1.lines().map(str::to_owned).collect()
}

fn holds(dir: &Path, tip: &str, sha: &str) -> bool {
    git(dir, &["merge-base", "--is-ancestor", sha, tip]).0 == Some(0)
}

// The snapshot's changes (step 1 of the opening comment): `hand_ins` between `origin/main` and `d` in chain order, less those
// `on_main`, ejected by `lane` or superseded among `all`.
fn of_snapshot(
    dir: &Path,
    d: &str,
    hand_ins: &[HandIn],
    all: &[HandIn],
    on_main: &std::collections::BTreeSet<String>,
    lane: &[Value],
) -> Vec<HandIn> {
    let chain = rev_list(
        dir,
        &["--topo-order", "--reverse", &format!("origin/main..{d}")],
    );
    let commits = hand_ins.iter().map(|h| h.commit.clone()).collect();
    let kept = l7r_lane::lane_log::less_ejected(commits, lane);
    let mut out: Vec<(usize, HandIn)> = hand_ins
        .iter()
        .filter(|h| kept.contains(&h.commit) && !on_main.contains(&h.commit))
        .filter(|h| !log::superseded(h, all))
        .filter_map(|h| Some((chain.iter().position(|c| *c == h.commit)?, h.clone())))
        .collect();
    out.sort_by_key(|(i, _)| *i);
    out.into_iter().map(|(_, h)| h).collect()
}

// The commits between `origin/main` and `d`, in chain order, that an integrate repair's hand-in kept: a `done` line with
// `repair_of`, `base` `staged` and no `handed_in`. With no `handed_in` such a commit is no change of the batch, and its hand-in
// asked no first pass (`hand_in::integrate`) because this review reads its list of decisions. So the review has to be told of it
// here.
fn review_only(common: &Path, dir: &Path, d: &str) -> Vec<String> {
    repairs_in(&crate::log::pool(common), || {
        let span = format!("origin/main..{d}");
        rev_list(dir, &["--topo-order", "--reverse", &span])
    })
}

// [`review_only`] over the pool's log `pool`, the span's commits given by `chain`, which is asked only where the log holds such a
// repair.
fn repairs_in(pool: &[Value], chain: impl FnOnce() -> Vec<String>) -> Vec<String> {
    let integrated: Vec<String> = pool
        .iter()
        .filter(|l| l["event"] == "done" && l["handed_in"] != true && l["base"] == "staged")
        .filter(|l| l["repair_of"].is_string())
        .filter_map(|l| l["commit"].as_str().map(str::to_owned))
        .collect();
    if integrated.is_empty() {
        return Vec::new();
    }
    chain()
        .into_iter()
        .filter(|c| integrated.contains(c))
        .collect()
}

// The `hold` of the last snapshot batch's `landed` line, where a hold ended it.
fn last_hold(lane: &[Value]) -> Option<&Value> {
    let last = lane
        .iter()
        .rev()
        .find(|l| l["event"] == "landed" && l["batch"].is_string())?;
    last.get("hold").filter(|h| h.is_object())
}

// Why no batch is formed on `d` for now, said as the step's decline; none where nothing holds it. In the order asked:
//
// - The last batch was ended by a hold, froze `d` and asked its row under [`HOLD_RECHECK_S`] ago.
// - A batch frozen at `d` was ended by a red that `staging`'s tip no longer has ([`recheck::waits`]): `develop` will move on to the
//   fix.
// - A batch frozen at `d` was ended by a first-pass row on files no change holds (`unowned`): `develop` will move on to its answer.
// - The repair of a spent fix-up's findings, or of a red that named no unit, is not yet on `develop` ([`spent::waits`]).
// - A repair over `origin/main`'s tip stands ([`main_waits`]).
fn quiet(l: &Lane, lane: &[Value], d: &str) -> Option<String> {
    let at = short(d);
    let held = last_hold(lane).is_some_and(|h| {
        h["snapshot"] == d && (l.now)() - h["at"].as_f64().unwrap_or(0.0) < HOLD_RECHECK_S
    });
    if held {
        return Some(format!("a hold ended the last snapshot, develop {at}; its row is asked again {HOLD_RECHECK_S} s on, or once develop moves (464 T07)"));
    }
    if recheck::waits(lane, d) {
        return Some(format!("a re-check ended the batch frozen at develop {at}: develop moves on to the fix (465 T20)"));
    }
    if super::unowned::waits(lane, d) {
        return Some(format!("a first-pass row on files no change holds ended the batch frozen at develop {at}: develop moves on to its answer (468 T11)"));
    }
    if spent::waits(l.common, &l.coordinator_tree(), (lane, spent::EVENT), d) {
        return Some(format!(
            "a spent fix-up's findings' repair is not yet on develop {at} (468 T157)"
        ));
    }
    // the one repair of a red on the whole candidate that named no unit
    if spent::waits(l.common, &l.coordinator_tree(), (lane, red::WHOLE), d) {
        return Some(format!("the repair of a red that named no unit is not yet on develop {at}: its batch was not bisected (499 T34)"));
    }
    let main = git(
        &l.coordinator_tree(),
        &["rev-parse", "-q", "--verify", "origin/main"],
    )
    .1;
    main_waits(l.common, d, main.trim())
}

// [`quiet`]'s waits on `origin/main`'s tip `main`. Where `d` was found not to merge clean with it, no recheck is due until either
// tip moves, since a merge reads nothing but the two tips.
fn main_waits(common: &Path, d: &str, main: &str) -> Option<String> {
    let at = short(d);
    let key = red::unmerged_key(d, main);
    if repairs::read(common)
        .iter()
        .any(|e| e["batch"] == key.as_str())
    {
        return Some(format!("develop {at} does not merge clean with origin/main {}: its integrate entry waits until either tip moves (464 T11)", short(main)));
    }
    // A red that main brought alone (`red::base_red`) waits while its repair, keyed by main's tip, is open. A taking of main that
    // stopped in conflict files its repair under the same key and is told apart by the `main` it names, which a red's leaves empty.
    // It holds nothing here: [`main_in_flight`] holds a `d` that does not merge clean with main, and one that does may form its
    // batch at once.
    let base = format!("main-{main}");
    l7r_queue::builder_queue::repairs::open(common)
        .iter()
        .find(|r| r.batch == base && r.main.is_empty())
        .map(|r| format!("repair {} on origin/main {} is open: no batch forms over that tip of main until it is answered or main moves (477 T30)", r.id, short(main)))
}

// Whether a taking of main is under way that `d` has to wait for, and the words to say so. `origin/main` is not in `develop`'s tip
// `d` and does not merge clean with it, and either `staging` holds it already (step 3 took it there, and the correctness tier has
// not moved `develop` yet) or a taking that stopped in conflict has its repair open. A batch formed now would meet the conflict
// that the taking has settled or is settling, die of it and file a second repair for it. The batch forms once `develop` moves past
// the taken main; a `d` that merges clean is not held.
//
// It is read from the tips and the open repairs, not from the log's `take-main` lines: where a taking could not be made, `staging`
// is without main, no batch is held for it, and the merge files its own repair.
// PROCESS: MAIN_COPIES_TAKEN_BY_STEPS.one_conflict_one_repair
fn main_in_flight(common: &Path, coordinator: &Path, d: &str) -> Option<String> {
    let main = git(
        coordinator,
        &["rev-parse", "-q", "--verify", branches::MAIN],
    )
    .1;
    let main = main.trim();
    let clean = || {
        let args = ["merge-tree", "--write-tree", "--no-messages", d, main];
        git(coordinator, &args).0 == Some(0)
    };
    let staged = || holds(coordinator, branches::STAGING, main);
    let held = main.is_empty() || holds(coordinator, d, main);
    // the reason is said, or the runner would stand still with nothing in the log to explain it
    in_flight(held, clean, staged, || taking(common)).then(|| format!("a taking of origin/main {} is in flight: develop {} does not hold it and does not merge clean with it - the batch forms once the correctness tier moves develop past it (468 T136, T150)", short(main), short(d)))
}

// [`main_in_flight`]'s rule, each reading asked only where those before it leave it open: `held` whether develop holds main,
// `clean` whether it merges clean with it, `staged` whether `staging` holds it, `taking` whether a taking of main has its repair
// open.
fn in_flight(
    held: bool,
    clean: impl FnOnce() -> bool,
    staged: impl FnOnce() -> bool,
    taking: impl FnOnce() -> bool,
) -> bool {
    !held && !clean() && (staged() || taking())
}

// Whether the taking of any tip of main has its repair open. An earlier tip's counts too: main has moved on since, and the
// correctness tier takes the new tip next, so a batch formed between the two would file a repair for the same conflict.
fn taking(common: &Path) -> bool {
    l7r_queue::builder_queue::repairs::open(common)
        .iter()
        .any(|r| !r.main.is_empty() && r.snapshot.is_empty())
}

// The step where there is no `develop` tip to snapshot: no batch ran, and the decline is said where hand-ins wait.
fn no_tip(hand_ins: &[HandIn], asked: &mut Asked) -> bool {
    if !hand_ins.is_empty() {
        asked.decline("develop has no tip to snapshot (464 T01)");
    }
    false
}

// The step under the staged setting, under the caller's lock of the lane's tree (`super::step`): `develop`'s snapshot formed and
// run where it holds a change for main; true where a batch ran.
//
// # Errors
//
// `develop` unreadable, the run's own, or a line that could not be written.
pub(super) fn step(
    l: &Lane,
    (hand_ins, all, on_main): (&[HandIn], &[HandIn], &std::collections::BTreeSet<String>),
    asked: &mut Asked,
) -> Result<bool, String> {
    red::hand_ins_built_on(l.common)?;
    let coordinator = l.coordinator_tree();
    let Some(d) = branches::tip(&coordinator, DEVELOP)? else {
        return Ok(no_tip(hand_ins, asked));
    };
    let read = log::read(l.common);
    let lane: &[Value] = &read;
    let changes = of_snapshot(&coordinator, &d, hand_ins, all, on_main, lane);
    // no change for main: a develop ahead of it by its own commits alone still has to reach it
    if changes.is_empty() {
        return filings::step(l, &d, lane, asked.current);
    }
    if let Some(why) = quiet(l, lane, &d) {
        asked.decline(why);
        return Ok(false);
    }
    // a taking of main that has held the step past its bound is said, and a repair is filed where none was ([`stalled`])
    if let Some(why) = main_in_flight(l.common, &coordinator, &d) {
        stalled::step(l, &coordinator, &d, &why)?;
        asked.decline(why);
        return Ok(false);
    }
    let id = batch::next_id(lane);
    if outrun(l, &id, asked.current)? {
        asked.decline(super::MOVED);
        return Ok(false);
    }
    // the check that ended the last batch on files no change holds is asked of this tip first, or the new batch would end on it too
    if let Some(why) = super::unowned::answered::waits(l, lane, &d, &changes)? {
        asked.decline(why);
        return Ok(false);
    }
    let shas: Vec<&str> = changes.iter().map(|h| h.commit.as_str()).collect();
    let mut entry = json!({"batch": id, "mode": MODE, "snapshot": d, "changes": shas});
    let review = review_only(l.common, &coordinator, &d);
    if !review.is_empty() {
        entry[REVIEW_ONLY] = json!(review);
    }
    l.append("batch", &entry)?;
    // no log is held through the batch (`super::form`)
    drop(read);
    run(l, &id, &d, &changes)?;
    Ok(true)
}

// The run of an open snapshot batch `b` taken up again (`super::again`): those of its `remaining` changes that the tip it last
// froze holds, run as a new attempt. That tip is the one its `batch` line names, or, in an older log, a later `snapshot` line of
// its own.
//
// # Errors
//
// The run's own. A remaining change that no hand-in of the pool's log names, or that the tip does not hold, is passed over.
pub fn again(l: &Lane, b: &Batch, remaining: &[String]) -> Result<(), String> {
    // a batch formed from develop's own commits has no changes, and runs its own steps over the tip it froze
    if b.lines.first().is_some_and(|x| x[ALONE] == true) {
        let d = b.lines[0]["snapshot"]
            .as_str()
            .unwrap_or_default()
            .to_owned();
        return alone::run(l, &b.id, &d);
    }
    let all = super::all_hand_ins(l.common);
    let coordinator = l.coordinator_tree();
    let (d, changes) = taken_up(b, remaining, &all, |d, c| holds(&coordinator, d, c));
    run(l, &b.id, &d, &changes)
}

// What [`again`] runs of `b`: the tip it last froze and those of its `remaining` changes, each a hand-in of `all`, that this tip
// holds (`holds`, asked of the tip and a commit).
fn taken_up(
    b: &Batch,
    remaining: &[String],
    all: &[HandIn],
    holds: impl Fn(&str, &str) -> bool,
) -> (String, Vec<HandIn>) {
    let d = b
        .lines
        .iter()
        .rev()
        .find(|x| x["event"] == "snapshot" || x["event"] == "batch")
        .and_then(|x| x["snapshot"].as_str())
        .unwrap_or_default();
    let changes = remaining
        .iter()
        .filter_map(|c| all.iter().find(|h| log::names(&h.commit, c)).cloned())
        .filter(|h| holds(d, &h.commit))
        .collect();
    (d.to_owned(), changes)
}

// The hold that held changes out of a batch or ended it: its rows, the commands they name, the changes it held and its attempt file.
#[derive(Debug, PartialEq)]
struct Held {
    rows: Vec<String>,
    commands: Vec<String>,
    changes: Vec<HandIn>,
    attempt: String,
}

// A fix-up that the candidate formed anew could not take again (`dropped`) is dropped on the log and its review voided, since that
// review read a fix-up the batch no longer holds.
fn drop_fixup(l: &Lane, id: &str, fix: &mut fixup::Fix, dropped: bool) -> Result<(), String> {
    if dropped {
        review::dropped(l, id, fix.commit.as_deref())?;
        fix.drop_off(l, id)?;
    }
    Ok(())
}

// What `todo` comes to before an attempt, `on_main` the changes of it that `origin/main` holds by now, main having moved by another
// route while the batch was open. Those are moved to `landed` with no gate. A batch whose every change is so ends at once, its
// `candidate` never formed and never gated, so that it ejects nothing; else `candidate` is formed over the rest, and the batch ends
// with its line where it gives one.
fn readied(
    (todo, landed): (&mut Vec<HandIn>, &mut Vec<String>),
    on_main: &std::collections::BTreeSet<String>,
    candidate: impl FnOnce(&[HandIn]) -> Result<Option<String>, String>,
) -> Result<ControlFlow<Option<String>>, String> {
    let (held, rest): (Vec<HandIn>, Vec<HandIn>) =
        todo.drain(..).partition(|h| on_main.contains(&h.commit));
    *todo = rest;
    landed.extend(held.into_iter().map(|h| h.commit));
    if todo.is_empty() {
        return Ok(ControlFlow::Break(None));
    }
    let line = candidate(todo)?;
    Ok(line.map_or(ControlFlow::Continue(()), |x| ControlFlow::Break(Some(x))))
}

// Steps 1 to 3 over the snapshot `d` of batch `id`'s `changes`, each attempt on the candidate as its ref stands (formed at `d`
// where it has none). A hold holds its changes out (b) or ends the batch (c); a red is read by [`red`].
#[expect(
    clippy::too_many_lines,
    reason = "the batch's one loop: each attempt's outcome read in place, its state carried round (464 T02, T10, T12)"
)]
fn run(l: &Lane, id: &str, d: &str, changes: &[HandIn]) -> Result<(), String> {
    let earlier = log::batches(&log::read(l.common))
        .into_iter()
        .rev()
        .find(|x| x.id == id)
        .map_or(Vec::new(), |x| x.lines);
    let mut runs = earlier.iter().filter(|x| x["event"] == "run").count();
    let mut push_failures = earlier
        .iter()
        .filter(|x| x["event"] == "push" && x["failed"] == true)
        .count();
    let mut fix = fixup::Fix::read(l, id);
    // the commit is recorded as it arrives, while the candidate holds it, since a revert or a hold-out may move the ref before a
    // later run reads it
    fix.on_candidate(l, id)?;
    let (mut todo, d, mut hold) = (changes.to_vec(), d.to_owned(), None::<Held>);
    let mut landed: Vec<String> = Vec::new();
    let (mut said, mut unowned): (Option<String>, bool) = (None, false);
    // the findings a spent fix-up left that no ejection takes out ([`spent`]): the batch's end files them
    let mut stuck: Option<Vec<(String, l7r_gate_reviews::reviews::tier_review::Class)>> = None;
    let mut tree = l.coordinator_tree();
    // the last attempt was refused, its changes ejected or held out: its rows are asked again before the next attempt
    let mut refused = false;
    while !todo.is_empty() && said.is_none() {
        tree = bring(l, id)?;
        let on_main = log::landed_on(&tree, "HEAD", &todo, &log::read(l.common));
        let form = |rest: &[HandIn]| candidate(l, id, &tree, &d, rest);
        if let ControlFlow::Break(line) = readied((&mut todo, &mut landed), &on_main, form)? {
            said = line;
            break;
        }
        let set: Vec<&HandIn> = todo.iter().collect();
        let s = red::Snap {
            id,
            d: &d,
            tree: &tree,
        };
        // a change asked ejected by hand goes before the gate, and the candidate is formed again without it
        if let Some(out) = asked::eject(l, &s, &set)? {
            drop_fixup(l, id, &mut fix, out.dropped)?;
            todo.retain(|h| !out.gone.contains(&h.commit));
            continue;
        }
        // a change whose tick waits for a fix pending elsewhere, or that still owes a claims check, is held out before an attempt
        // is spent on it
        if let Some((waiting, new)) = before_gate(l, id, &tree, &set)? {
            held_out(
                l,
                id,
                &tree,
                (&mut todo, &mut fix, &mut hold),
                &waiting,
                new,
            )?;
            continue;
        }
        // once the first changes are out, the refusal's rows may name more: they are asked again here until they name none, so that
        // an attempt is not spent on each
        if std::mem::take(&mut refused) {
            match rows_again::eject(l, &s, &set, (runs, fix.commit.as_deref()))? {
                rows_again::Again::Clear => {}
                rows_again::Again::Ejected(out) => {
                    drop_fixup(l, id, &mut fix, out.dropped)?;
                    todo.retain(|h| !out.gone.contains(&h.commit));
                    said = out.end;
                    refused = true;
                    continue;
                }
                rows_again::Again::Waits(waiting, new) => {
                    let batch = (&mut todo, &mut fix, &mut hold);
                    held_out(l, id, &tree, batch, &waiting, new)?;
                    refused = true;
                    continue;
                }
            }
        }
        // a review still owed holds the batch open before its gate; a red one is handled as a red of the gate
        let attempt = match review::ask(l, &s, &set, &fix, runs + 1)? {
            review::Ask::Owed => return Ok(()),
            review::Ask::Spent(found) => {
                stuck = Some(found);
                break;
            }
            review::Ask::Land(took) => {
                runs += 1;
                land(l, id, &tree, &set, (runs, false), took)?
            }
            review::Ask::Red(r) => {
                runs += 1;
                *r
            }
        };
        let out = match attempt {
            // `Again`: the ledger's row refused before the push. `Waited`: the tree's lock refused the gate, and its holder has
            // been waited out. Either way the candidate is formed again, on main taken anew.
            Attempt::Again | Attempt::Waited => continue,
            Attempt::Pushed => red::Out {
                landed: todo.iter().map(|h| h.commit.clone()).collect(),
                ..red::Out::default()
            },
            Attempt::PushFailed { line, attempt } => {
                push_failures += 1;
                if push_failures < 2 {
                    continue;
                }
                red::Out {
                    end: Some(red::push_failed(l, &s, &set, &line, &attempt)?),
                    ..red::Out::default()
                }
            }
            // only the changes the hold names and those built on them go out; the rest run again in this batch
            Attempt::Held {
                waiting,
                rows,
                commands,
                attempt,
            } => {
                let new = Held {
                    rows,
                    commands,
                    changes: Vec::new(),
                    attempt,
                };
                refused = true;
                held_out(
                    l,
                    id,
                    &tree,
                    (&mut todo, &mut fix, &mut hold),
                    &waiting,
                    new,
                )?;
                continue;
            }
            Attempt::Refused(r, named) => {
                refused = true;
                red::bisect::rows::refused(l, &s, &set, &r, &named, fix.commit.as_deref())?
            }
            // a row on files no change holds: the batch ends, to form again on develop's next snapshot
            Attempt::Unowned(line) => {
                (said, unowned) = (line, true);
                break;
            }
            Attempt::Red(r) => {
                let run = red::step::Run {
                    fix: &mut fix,
                    runs: &mut runs,
                };
                match red::step::red(l, &s, &set, r, run)? {
                    red::step::Fin::Again => continue,
                    red::step::Fin::Wait => return Ok(()),
                    red::step::Fin::Said(line) => {
                        said = Some(line);
                        break;
                    }
                    red::step::Fin::Out(out) => out,
                }
            }
        };
        drop_fixup(l, id, &mut fix, out.dropped)?;
        landed.extend(out.landed.iter().cloned());
        todo.retain(|h| !out.landed.contains(&h.commit) && !out.gone.contains(&h.commit));
        if out.end.is_some() {
            said = out.end;
            break;
        }
    }
    if !landed.is_empty() {
        let _ = git(&tree, &["reset", "-q", "--hard"]);
        after_push(l, id, &tree)?;
    }
    fixup::ended(l, id);
    if let Some(found) = &stuck {
        said = Some(spent::filed(l, id, (&d, &tree), changes, found)?);
    }
    match hold {
        Some(h) if landed.is_empty() && said.is_none() && !unowned => {
            ended_by_hold(l, id, &d, &tree, &h, runs)
        }
        // the same files refused again: only the `landed` line, since the first refusal was already said
        _ if unowned && said.is_none() && landed.is_empty() => {
            super::unowned::quiet_end(l, id, runs)
        }
        _ => {
            ended_batch(l, id, changes, &landed, said, runs, None)?;
            // the changes a hold-out left are said once
            hold.map_or(Ok(()), |h| {
                let line = out::said(
                    (id, !landed.is_empty()),
                    &h.changes,
                    &h.rows,
                    &land_said(&h.commands),
                    &h.attempt,
                );
                l.append("owed", &json!({"batch": id, "line": line}))
            })
        }
    }
}

// The changes of `todo` at `waiting` held out of batch `id`'s candidate in `tree` with those built on them ([`out`]). `new` holds
// the hold's rows, commands and attempt, folded into `hold` with the held changes first, so that a hold that ends the batch names a
// change it holds and not one built on it.
fn held_out(
    l: &Lane,
    id: &str,
    tree: &Path,
    (todo, fix, hold): (&mut Vec<HandIn>, &mut fixup::Fix, &mut Option<Held>),
    waiting: &[usize],
    new: Held,
) -> Result<(), String> {
    let stopped: Vec<String> = waiting.iter().map(|&i| todo[i].commit.clone()).collect();
    let made = out::hold_out(l, id, tree, &stopped, fix.commit.as_deref())?;
    drop_fixup(l, id, fix, made.dropped)?;
    left_out(todo, hold, &stopped, &made.built_on, new);
    Ok(())
}

// The changes at `stopped` and those `built_on` them moved from `todo` to `hold`, the `stopped` ones first; its rows, commands and
// attempt are `new`'s.
fn left_out(
    todo: &mut Vec<HandIn>,
    hold: &mut Option<Held>,
    stopped: &[String],
    built_on: &[String],
    new: Held,
) {
    let (waits, rest): (Vec<HandIn>, Vec<HandIn>) =
        todo.drain(..).partition(|h| stopped.contains(&h.commit));
    let (built, kept): (Vec<HandIn>, Vec<HandIn>) =
        rest.into_iter().partition(|h| built_on.contains(&h.commit));
    *todo = kept;
    let mut changes = hold.take().map_or(Vec::new(), |h| h.changes);
    changes.extend(waits.into_iter().chain(built));
    *hold = Some(Held { changes, ..new });
}

// The changes of batch `id`'s `set` held out before its gate, by their indices, and their hold: those whose tick waits for a fix
// pending elsewhere ([`pending::held`]), or where there are none, those that still owe a claims check ([`claims_owed::held`]). None
// where neither holds one.
// PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.owing_change_held_out
fn before_gate(
    l: &Lane,
    id: &str,
    tree: &Path,
    set: &[&HandIn],
) -> Result<Option<(Vec<usize>, Held)>, String> {
    let (waits, kind, commands) = match pending::held(tree, set) {
        w if !w.is_empty() => (w, "pending", Vec::new()),
        _ => (
            claims_owed::held(tree, set),
            "claims",
            claims_owed::COMMANDS.map(str::to_owned).to_vec(),
        ),
    };
    if waits.is_empty() {
        return Ok(None);
    }
    let new = pre_gate_hold(l, id, &waits, kind, commands)?;
    Ok(Some((waits.iter().map(|(i, _)| *i).collect(), new)))
}

// The hold that `waits` make before batch `id`'s gate: their rows, the `commands` that clear them (none for a pending fix, which
// lands with its task's batch; the claims round's for an owed claim), and an attempt file of its own holding the rows. That file is
// `<id>.<kind>-<k>.log`, the k-th of its kind in the batch.
fn pre_gate_hold(
    l: &Lane,
    id: &str,
    waits: &[(usize, String)],
    kind: &str,
    commands: Vec<String>,
) -> Result<Held, String> {
    let rows: Vec<String> = waits.iter().map(|(_, r)| r.clone()).collect();
    let dir = l.common.join(log::DIR).join(super::ATTEMPTS);
    let k = (1..=usize::MAX)
        .find(|k| !dir.join(format!("{id}.{kind}-{k}.log")).exists())
        .unwrap_or(1);
    let attempt = dir.join(format!("{id}.{kind}-{k}.log"));
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&attempt, rows.join("\n") + "\n"))
        .map_err(|e| format!("lane: {}: {e}", attempt.display()))?;
    Ok(Held {
        rows,
        commands,
        changes: Vec::new(),
        attempt: attempt.to_string_lossy().into_owned(),
    })
}

// A hold's commands as an owed line carries them: ` (<each>; ...)`, nothing where it has none.
fn land_said(commands: &[String]) -> String {
    if commands.is_empty() {
        String::new()
    } else {
        format!(" ({})", commands.join("; "))
    }
}

// The candidate (step 1): the lane's `tree`, at `origin/main`, brought to the batch's ref where that stands, else to `d`, and the
// ref moved there. Where the tip holds main it is checked out; else main is merged into it with the tip as first parent, so that
// the batch's chain stays the first-parent line that a bisection reads. A merge that does not end clean files one `integrate`
// repair, `why` `main`, and the batch's end line is returned.
fn candidate(
    l: &Lane,
    id: &str,
    tree: &Path,
    d: &str,
    todo: &[HandIn],
) -> Result<Option<String>, String> {
    let name = red::ref_of(id);
    let at = git(l.common, &["rev-parse", "--verify", "-q", &name]).1;
    let tip = if at.trim().is_empty() { d } else { at.trim() };
    if !red::onto_main(tree, tip) {
        let _ = git(tree, &["checkout", "-q", "--detach", "origin/main"]);
        return red::unmerged(l, id, tree, d, todo).map(Some);
    }
    let head = git(tree, &["rev-parse", "HEAD"]).1;
    let _ = git(l.common, &["update-ref", &name, head.trim()]);
    Ok(None)
}

// Step 3's taking of main into `staging`, in the lane's `tree` after its push. One that cannot be made is said on an `owed` line of
// its own and does not fail the batch, which has landed: the correctness tier's next step takes main again, and files a repair
// where that ends in conflict.
fn after_push(l: &Lane, id: &str, tree: &Path) -> Result<(), String> {
    let _ = git(tree, &["fetch", "-q", "origin", "main"]);
    owed_untaken(
        l,
        id,
        take_main(tree, &l7r_gate_core::record::repo::utc_now()).map(|_| ()),
    )
}

// What `taken`, the taking of main after batch `id`'s push, came to: nothing said where it was made, else its own `owed` line.
fn owed_untaken(l: &Lane, id: &str, taken: Result<(), String>) -> Result<(), String> {
    match taken {
        Ok(()) => Ok(()),
        Err(e) => l.append(
            "owed",
            &json!({"batch": id, "line": format!("lane: batch {id} pushed, and main could not be taken into staging: {e} - the correctness tier's next step takes it again")}),
        ),
    }
}

// The batch that a hold ended (c): its `landed` line, nothing landed, carrying the hold; the hold's one `owed` line where no
// earlier batch it ended wrote it; and past [`HOLD_WAIT_S`] its one `integrate` repair and the line that says so.
fn ended_by_hold(
    l: &Lane,
    id: &str,
    d: &str,
    tree: &Path,
    h: &Held,
    runs: usize,
) -> Result<(), String> {
    let log_lines = log::read(l.common);
    let shas: Vec<&str> = h.changes.iter().map(|x| x.commit.as_str()).collect();
    let same = |x: &&Value| x["rows"] == json!(h.rows) && x["held"].get(0) == Some(&json!(shas[0]));
    let earlier: Vec<(&Value, &Value)> = log_lines
        .iter()
        .filter(|x| x["event"] == "landed")
        .filter_map(|x| Some((x, x.get("hold")?)))
        .filter(|(_, x)| same(x))
        .collect();
    let now = (l.now)();
    let since = earlier
        .first()
        .and_then(|(_, x)| x["since"].as_f64())
        .unwrap_or(now);
    let lines = log::batches(&log_lines)
        .into_iter()
        .rev()
        .find(|b| b.id == id)
        .map_or(Vec::new(), |b| b.lines);
    let runs = crate::lines::counted(&lines, runs);
    let minutes = crate::lines::batch_minutes(&lines);
    let hold = json!({"rows": h.rows, "held": shas, "commands": h.commands, "snapshot": d, "since": since, "at": now});
    l.append(
        "landed",
        &json!({"batch": id, "landed": [], "ejected": [], "runs": runs, "minutes": minutes, "hold": hold}),
    )?;
    let set: Vec<&HandIn> = h.changes.iter().collect();
    let land = land_said(&h.commands);
    if earlier.is_empty() {
        let line = format!("lane: batch {id} (develop's snapshot {}) ended - nothing landed: its first change, {}, is held ({}) - the next snapshot forms when develop moves or the hold clears{land}: {}", short(d), named(&set[..1]), h.rows.join("; "), h.attempt);
        return l.append("owed", &json!({"batch": id, "line": line}));
    }
    let first = earlier[0].0["batch"].as_str().unwrap_or(id);
    let key = format!("hold-{first}");
    let filed = repairs::read(l.common)
        .iter()
        .any(|e| e["batch"] == key.as_str());
    if now - since <= HOLD_WAIT_S || filed {
        return Ok(());
    }
    let change = &h.changes[0];
    let entry = repairs::Entry {
        feature: spec_of(tree, id, &change.feature)?,
        tasks: change.tasks.clone(),
        kind: "integrate".to_owned(),
        ejected: vec![change.commit.clone()],
        batch: key,
        why: WHY_HOLD.to_owned(),
        units: h.rows.iter().chain(&h.commands).cloned().collect(),
        attempt: h.attempt.clone(),
    };
    let repair = repairs::file(l.common, &l7r_gate_core::record::repo::utc_now(), &entry)?;
    let waited = ((now - since) / 60.0).round();
    let line = format!("lane: {} held on develop for {waited} minutes ({}) - filed as repair {repair} (integrate, hold): a fresh agent runs the row's own command{land}", named(&set[..1]), h.rows.join("; "));
    l.append("owed", &json!({"batch": id, "line": line}))
}

#[cfg(test)]
mod tests;
