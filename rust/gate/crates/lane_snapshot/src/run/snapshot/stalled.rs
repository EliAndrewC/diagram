// A taking of main that has stalled. While a taking of `origin/main` is in flight (`super::main_in_flight`), `develop`'s tip does
// not hold main and does not merge clean with it, so the step declines and waits for the correctness tier to move `develop` past
// it. Once that decline has stood [`declines::OWED_S`], the step reads the open repairs that name the taking: those whose `main` is
// that tip, and any taking's of any tip (`main` set, no `snapshot`).
//
// - One of them is held by a builder: a pool tree holds it, or the lane's runner owns it with its builder started (`RUNNER_OWNS`),
//   as the queue's own `offer` reads it. The step stays silent, its holder at work. A repair merely due to the runner
//   (`RUNNER_DUE`) has no builder yet and is not held.
// - Some are open and none is held: nothing is filed beside them, since the queue already offers them, but one `owed` line [`OWED`]
//   names them, said once for each spell without a holder. A repair found held after it was said is marked by one [`HELD`] line,
//   and found unheld again it is said again. That happens because a builder may release its tree with the repair still open: a tree
//   at `staging` may hold nothing to merge, and only `develop`'s move closes the repair.
// - None is open, and the taking's own conflict repair was answered (a `take-main` line with a `conflict` names it): nothing is
//   filed, because `develop` takes that main when the correctness tier promotes `staging`, which holds it, and the builder of a
//   second repair would find nothing to hand in. One `owed` line [`OWED`] names the answered repair, said once.
// - None is open and there is no such repair: one `integrate` entry with `why` `main` is filed, its ends the two tips and its units
//   the files `git merge-tree` finds in conflict, as the lane's own `red::unmerged` files one. But its `closes` is `develop`
//   (`karo_queue::builder_queue::repairs::staged::CLOSES_ON_DEVELOP`): the queue closes it once `develop` holds that main. Closed
//   once `staging` holds both ends, it would close with `develop` unmoved. One `owed` line [`OWED`] names it. It is filed once for
//   each pair of tips, by its batch [`key`]: an entry of that key that was answered while the decline still stands is not filed
//   again, since the first did not end the stall and the session has to ask why.
//
// Every new `owed` line wakes the session. The step's end says its own decline too (`declines::after`), but that line names no
// repair and files none; this one says which repair to act on. The step files the entry itself because no make target files an
// integrate repair by hand.

use std::path::Path;

use karo_gate_land_base::branches::{self, short};
use karo_queue::builder_queue::repairs::{open, staged::CLOSES_ON_DEVELOP, Repair, RUNNER_OWNS};
use serde_json::{json, Value};

use super::{git, Lane};
use crate::run::declines;
use crate::{log, repairs};

// The `why` of the `owed` line a stalled taking's repairs are said by.
pub const OWED: &str = "main-stalled";
// The lane log's event marking a said repair found held: its unheld spell ended.
pub const HELD: &str = "stalled-held";

// The `batch` of the entry for develop's tip `d` and main's tip `main`.
fn key(d: &str, main: &str) -> String {
    format!("stalled-{d}-{main}")
}

// Whether repair `id` stands said in `lane`: an [`OWED`] line names it and no [`HELD`] line after it does.
fn said(lane: &[Value], id: &str) -> bool {
    let names = |x: &Value| {
        x["repairs"]
            .as_array()
            .is_some_and(|a| a.iter().any(|r| r == id))
    };
    lane.iter().fold(false, |said, x| {
        if x["event"] == "owed" && x["why"] == OWED && names(x) {
            true
        } else if x["event"] == HELD && x["repair"] == id {
            false
        } else {
            said
        }
    })
}

// The open repairs `naming` the taking of main `main` over `develop`'s tip `d`, stood `stood` seconds (the module's doc). One held:
// each said one that is held is marked [`HELD`] and nothing is said. None held: one `owed` line [`OWED`] names those not said in
// this spell.
fn spell(
    l: &Lane,
    lane: &[Value],
    naming: &[Repair],
    (d, main): (&str, &str),
    stood: f64,
) -> Result<(), String> {
    let trees: Vec<_> = karo_text::builder_pool::read(l.common)
        .into_iter()
        .filter(|t| !t.free())
        .collect();
    let offer = karo_queue::builder_queue::repairs::offer(l.common, &trees);
    let held = |id: &str| {
        offer
            .passed
            .iter()
            .any(|(r, w)| r.id == id && (w.starts_with("in flight") || w == RUNNER_OWNS))
    };
    if naming.iter().any(|r| held(&r.id)) {
        for r in naming.iter().filter(|r| held(&r.id) && said(lane, &r.id)) {
            l.append(HELD, &json!({"repair": r.id}))?;
        }
        return Ok(());
    }
    let ids: Vec<&str> = naming
        .iter()
        .map(|r| r.id.as_str())
        .filter(|id| !said(lane, id))
        .collect();
    let Some(first) = ids.first() else {
        return Ok(());
    };
    let text = format!(
        "lane: a taking of origin/main {} has held the batch {} minutes - develop {} does not hold it, and the open repair(s) naming it, {}, no builder holds: brief one (make builder-next), or rule it moot (477 T476)",
        short(main),
        (stood / 60.0).round(),
        short(d),
        ids.join(", ")
    );
    l.append(
        "owed",
        &json!({"why": OWED, "repair": first, "repairs": ids, "snapshot": d, "main": main, "line": text}),
    )
}

// The repair the tier's taking of main `main` filed for its conflict: the last `take-main` line of `lane` with that `main`, a
// `conflict` and a `repair` (`karo_gate_land_carry::take_main`).
fn conflict_of(lane: &[Value], main: &str) -> Option<String> {
    lane.iter()
        .rev()
        .find(|x| x["event"] == "take-main" && x["main"] == main && x.get("conflict").is_some())
        .and_then(|x| x["repair"].as_str())
        .map(str::to_owned)
}

// The taking's own conflict repair `r`, answered, where no open repair names the taking: nothing filed, one [`OWED`] line naming
// `r`, said once. `develop` takes that main when the correctness tier promotes `staging`, which no builder's hand-in moves.
fn answered(
    l: &Lane,
    lane: &[Value],
    r: &str,
    (d, main): (&str, &str),
    stood: f64,
) -> Result<(), String> {
    if said(lane, r) {
        return Ok(());
    }
    let text = format!(
        "lane: a taking of origin/main {} has held the batch {} minutes - develop {} does not hold it, and its conflict repair {r} answered it on staging: nothing more is filed, develop takes it when the correctness tier promotes staging (477 T652)",
        short(main),
        (stood / 60.0).round(),
        short(d)
    );
    l.append(
        "owed",
        &json!({"why": OWED, "repair": r, "repairs": [r], "snapshot": d, "main": main, "line": text}),
    )
}

// The step's decline `why`, a taking of main in flight over `develop`'s tip `d` (the module's doc): its entry and `owed` line
// where due.
//
// # Errors
//
// An entry or a line that could not be written.
pub(super) fn step(l: &Lane, coordinator: &Path, d: &str, why: &str) -> Result<(), String> {
    let lane = log::read(l.common);
    let Some(stood) = stood(&lane, why, (l.now)()) else {
        return Ok(());
    };
    let main = git(
        coordinator,
        &["rev-parse", "-q", "--verify", branches::MAIN],
    )
    .1;
    let files = || {
        let names = ["merge-tree", "--write-tree", "--name-only", "--no-messages"];
        git(coordinator, &[&names[..], &[d, main.trim()]].concat()).1
    };
    stalled(l, &lane, (d, main.trim()), stood, &files)
}

// The seconds the decline `why` has stood by `now`, where that is past the bound.
fn stood(lane: &[Value], why: &str, now: f64) -> Option<f64> {
    // the decline is written after the step, so the state's first line is an earlier step's
    let stood = now - declines::since(lane, why)?;
    (stood >= declines::OWED_S).then_some(stood)
}

// The taking of main `main` over `develop`'s tip `d`, which has stood `stood` seconds, past the bound. `files` gives the
// conflicting paths (`git merge-tree`'s lines) and is asked only where an entry is filed.
// PROCESS: LANE_CARRIED_PAST_A_STICK.stalled_main_owned
fn stalled(
    l: &Lane,
    lane: &[Value],
    (d, main): (&str, &str),
    stood: f64,
    files: &dyn Fn() -> String,
) -> Result<(), String> {
    let naming: Vec<Repair> = open(l.common)
        .into_iter()
        .filter(|r| r.main == main || (!r.main.is_empty() && r.snapshot.is_empty()))
        .collect();
    if !naming.is_empty() {
        return spell(l, lane, &naming, (d, main), stood);
    }
    if let Some(r) = conflict_of(lane, main) {
        return answered(l, lane, &r, (d, main), stood);
    }
    let batch = key(d, main);
    if repairs::read(l.common)
        .iter()
        .any(|e| e["batch"] == batch.as_str())
    {
        return Ok(());
    }
    let entry = repairs::Entry {
        feature: String::new(),
        tasks: Vec::new(),
        kind: karo_queue::builder_queue::repairs::INTEGRATE.to_owned(),
        ejected: Vec::new(),
        batch,
        why: "main".to_owned(),
        // the first line is the tree written, the rest the conflicting paths
        units: files().lines().skip(1).map(str::to_owned).collect(),
        attempt: format!(
            "git merge of origin/main {} into develop {}, not made: staging holds it, develop does not",
            short(main),
            short(d)
        ),
    };
    let utc = karo_gate_core::record::repo::utc_now();
    let ends = [
        ("snapshot", d),
        ("main", main),
        ("closes", CLOSES_ON_DEVELOP),
    ];
    let repair = repairs::file_with(l.common, &utc, &entry, &ends)?;
    let minutes = (stood / 60.0).round();
    let text = format!(
        "lane: a taking of origin/main {} has held the batch {minutes} minutes - develop {} does not hold it, and no open repair names it - filed as integrate repair {repair} (merge main into develop; closed once develop holds it) (477 T476)",
        short(main),
        short(d)
    );
    l.append(
        "owed",
        &json!({"why": OWED, "repair": repair, "repairs": [repair], "snapshot": d, "main": main, "line": text}),
    )
}

#[cfg(test)]
mod tests;
