// Which repair a builder's tree holds, and whether the lane waits for it: the move to `develop` (promotion) or the lane's next batch
// (validation). A build in such a tree takes the critical build slot (`rust/gate/crates/rustc/src/rustc/slot/critical.rs`,
// `build-slot.sh`), since every change behind the repair would otherwise wait while its builder waits for a slot like any other. It is read
// from the files (the pool's registry and log, the repairs and the lane's log), with one git call where a hand-in is held short of the
// snapshot ([`held_short`]).
//
// Which repairs count, none once answered moot:
// - Develop's own red (`why` `develop`), over which nothing is promoted.
// - An ejected change's, while a hand-in built on that change holds `develop` at the commit before it ([`held_short`], what `make lane`
//   names).
// - An `integrate` repair of a red snapshot that no ejection clears ([`red_holds`]): a red merge of main, the hand-ins' red behind one, a
//   revert that cannot be made, a fix on top, a tier review's findings. `develop` stands until that red is fixed on `staging`.
// - An `integrate` repair of main's conflict while validation stands for it ([`declined_for`]): the lane's newest decline names the main
//   commit the repair takes, and no batch has formed since.
// - A batch's fix-up, from the batch's asking for it to its taking it or its end ([`asks`]), whether or not its gate still runs.
//
// The other `integrate` repairs are told apart by the lane's log, not by the entry's `why`. One of main's conflict carries `why` `main` as
// a red merge's does, but its `owed` line is the taking's and not a red snapshot's: it keeps main's change off `staging`, and promotion
// goes on without it, so only the lane's decline counts it. The repair of a landing batch has no such line either, and holds main, not
// `develop`.
// PROCESS: COMPILER_PLACES_SHARED.awaited_is_critical

use std::borrow::Borrow;
use std::path::Path;

use karo_os::tool;
use karo_text::builder_pool;
use serde_json::Value;

use super::{lines_with, mooted, write};
use crate::repair_type::{FIXUP, INTEGRATE, WHY_DEVELOP};

// The event of the correctness tier's line on a hand-in held short of the snapshot (`rust/gate/crates/lane_tier/src/snapshot/waits.rs`
// writes it). A line of this event with no `tier` is the batch former's, on a hand-in that a batch was cut short of
// (`rust/gate/crates/lane_snapshot/src/run/form.rs`).
pub const WAITS: &str = "waits";
// The `why` of the tier's `owed` line on a red snapshot (`rust/gate/crates/lane_tier/src/snapshot.rs`, whose `RED` this is).
pub const RED: &str = "check-red";
// The words of such a line where no change is named and the search begins (`lane_tier/src/snapshot/red/unnamed.rs` writes them). The
// coordinator's watchdog knows the line by them, and keeps it from a second helper while one has the standstill.
pub const UNNAMED: &str = "and its output names no change";

// The entry of the repair that `tree`'s builder holds, none once answered moot. The repair is the one the newest brief of the tree's
// present hold names, so it is none once the tree is released or handed out again.
fn held(common: &Path, tree: &Path) -> Option<Value> {
    let hold = builder_pool::read(common)
        .into_iter()
        .find(|t| !t.free() && t.tree == tree)?;
    let pool = super::kept::pool_lines(common, &["\"brief\"", "\"moot\""]);
    let of_tree = |l: &&Value| {
        l["event"] == "brief" && l["tree"].as_str().is_some_and(|t| Path::new(t) == tree)
    };
    let brief = pool.iter().rev().find(of_tree)?;
    if brief["utc"].as_str()? < hold.since.as_str() {
        return None;
    }
    let repair = brief["repair"].as_str()?;
    let entries = write::repairs(common);
    let entry = entries.into_iter().rev().find(|e| e["repair"] == repair)?;
    mooted(&pool, repair).is_none().then_some(entry)
}

// The crates, by directory, whose lint the gate found red in the repair that `tree`'s builder holds: the `<crates> lint` units of its
// entry. `lint --fix` takes them first; none for a tree that holds no repair.
#[must_use]
pub fn red_lints(common: &Path, tree: &Path) -> Vec<String> {
    let entry = held(common, tree).unwrap_or_default();
    let units = entry["units"].as_array().into_iter().flatten();
    units
        .filter_map(|u| u.as_str()?.strip_suffix(" lint"))
        .flat_map(str::split_whitespace)
        .map(str::to_owned)
        .collect()
}

// The repair that `tree`'s builder holds and promotion or validation waits for; none for any other tree.
#[must_use]
pub fn awaited(common: &Path, tree: &Path) -> Option<String> {
    let entry = &held(common, tree)?;
    let repair = entry["repair"].as_str()?;
    let waits = entry["why"] == WHY_DEVELOP || {
        let tokens = [
            "\"event\":\"waits\"",
            "\"event\":\"snapshot\"",
            "\"event\":\"moved\"",
            "\"check-red\"",
            "\"event\":\"declines\"",
            "\"event\":\"batch\"",
            "\"event\":\"take-main\"",
            "\"event\":\"fixup\"",
            "\"event\":\"taken\"",
            "\"event\":\"landed\"",
            "\"event\":\"stop\"",
        ];
        let lane = lines_with(&write::path(common), &tokens);
        (entry["kind"] == INTEGRATE
            && (red_holds(lane.iter().rev(), repair)
                || taken(entry, &lane)
                    .is_some_and(|main| declined_for(common, lane.iter().rev(), main))))
            || (entry["kind"] == FIXUP && asks(entry, &lane) && !crate::validation::off(common))
            || held_short(lane.iter().rev(), common).is_some_and(|w| w["repair"] == repair)
    };
    waits.then(|| repair.to_owned())
}

// Whether its batch still asks for the fix-up `entry`, from the lane's lines in order: a `fixup` line of the batch names it, and no line of
// the batch since takes a fix-up (`taken`) or ends the batch (`landed`, `stop`).
fn asks(entry: &Value, lane: &[Value]) -> bool {
    let of_batch = lane.iter().rev().filter(|l| l["batch"] == entry["batch"]);
    of_batch
        .take_while(|l| !matches!(l["event"].as_str(), Some("taken" | "landed" | "stop")))
        .any(|l| l["event"] == "fixup" && l["repair"] == entry["repair"])
}

// The commit of main that the conflict's repair `entry` takes: the one the entry names (the lane's own, of `develop` and main), else the
// one of the tier's `take-main` line in `lane` that filed it. None for a red's repair, which takes no main.
fn taken<'a>(entry: &'a Value, lane: &'a [Value]) -> Option<&'a str> {
    let filed = |l: &&Value| {
        l["event"] == "take-main" && l["conflict"].is_array() && l["repair"] == entry["repair"]
    };
    let own = entry["main"].as_str();
    own.or_else(|| lane.iter().rev().find(filed)?["main"].as_str())
}

// Whether validation stands for `main`, from the lane's lines `newest` first: its newest `declines` line, with no batch formed since, names
// that commit of `origin/main` by its first characters. The commit is read out of the words of that line's `why`, which
// `rust/gate/crates/lane_snapshot/src/run/snapshot.rs` writes. Never with validation switched off under `common`, since the last decline
// then stands for nothing. The status line asks it too.
pub fn declined_for<L: Borrow<Value>>(
    common: &Path,
    newest: impl Iterator<Item = L>,
    main: &str,
) -> bool {
    let named = |why: &str| {
        let rest = why.split_once("origin/main ").map_or("", |(_, r)| r);
        let end = rest.find(|c: char| !c.is_ascii_hexdigit());
        let sha = &rest[..end.unwrap_or(rest.len())];
        !sha.is_empty() && main.starts_with(sha)
    };
    newest
        .take_while(|l| l.borrow()["event"] != "batch")
        .find(|l| l.borrow()["event"] == "declines")
        .is_some_and(|l| l.borrow()["why"].as_str().is_some_and(named))
        && !crate::validation::off(common)
}

// Whether a red snapshot's `owed` line names `repair` (or a later red as its duplicate) with no whole move of `develop` since, from
// the tier's lines `newest` first; a green prefix's move leaves the red ahead of it. Of an `integrate` repair alone: an ejected
// change's is named by such a line too, and the next snapshot runs without the change.
pub fn red_holds<'a>(newest: impl Iterator<Item = &'a Value>, repair: &str) -> bool {
    newest
        .take_while(|l| l["event"] != "moved" || !l["prefix"].is_null())
        .any(|l| {
            l["event"] == "owed"
                && l["why"] == RED
                && (l["repair"] == repair || l["duplicate_of"] == repair)
        })
}

// The wait that stands, from the tier's lines `newest` first: the newest `waits` line, unless a snapshot since has taken its dependent.
// `make lane` and the status line name it.
pub fn standing<'a>(newest: impl Iterator<Item = &'a Value>) -> Option<&'a Value> {
    let mut taken: Vec<&Value> = Vec::new();
    for l in newest {
        if l["event"] == "snapshot" {
            taken.extend(l["changes"].as_array().into_iter().flatten());
        } else if l["event"] == WAITS {
            return (!taken.contains(&&l["change"])).then_some(l);
        }
    }
    None
}

// The standing wait once `develop`, read from `cwd`, has reached the commit it is cut to: before that the tier still promotes what
// stands short of the cut.
pub fn held_short<'a>(newest: impl Iterator<Item = &'a Value>, cwd: &Path) -> Option<&'a Value> {
    let wait = standing(newest)?;
    let args = [
        "merge-base",
        "--is-ancestor",
        wait["cut"].as_str()?,
        "develop",
    ];
    tool::ask(cwd, "git", &args, "").ok().then_some(wait)
}

#[cfg(test)]
mod tests;
