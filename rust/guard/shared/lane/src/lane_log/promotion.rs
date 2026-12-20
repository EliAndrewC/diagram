// A REPAIR PROMOTION OR VALIDATION WAITS FOR (494 T58; the GM 2026-12-17: "Can we reserve a builder slot for the promotion queue?"): which
// repair a builder's tree holds, and whether the move to `develop`, or the lane's next batch (497 T31), waits for it, read from the files alone - the registry, the pool's log,
// the repairs and the lane's log - so a build in that tree takes the critical slot (`rustc/slot/critical.rs`, `build-slot.sh`).
//
// WHICH REPAIRS COUNT, none once answered moot:
// - develop's own red (`why` `develop`), over which nothing is promoted;
// - an ejected change's, while a hand-in built on that change holds `develop` at the commit before it (470 T36, as 494 T52 narrows
//   it: [`held_short`], what `make lane` names);
// - an `integrate` repair of a red snapshot no ejection clears ([`red_holds`]): a red merge of main, the hand-ins' red behind one, a
//   revert that cannot be made, a fix on top, a tier review's findings. `develop` stands until that red is fixed on `staging`;
// - an `integrate` repair of main's CONFLICT while VALIDATION stands for it ([`declined_for`], 497 T31): the lane's newest decline names
//   the main commit the repair takes, and no batch has formed since. WHY: on 2026-12-20 r653's builder waited 600 s and more for a
//   counted slot while the lane formed no batch over main 5ae3ba2036, ten changes waiting.
//
// Told apart by the lane's log, not by the entry's `why`: an `integrate` repair of main's CONFLICT carries a red merge's `why`
// `main`, but its owed line is the taking's and not a red snapshot's - it keeps main's change off `staging`, and promotion goes on
// without it (r635, 2026-12-19), so only the lane's decline counts it. A landing batch's repair has no such line either (r631), and holds main, not `develop`.
// GUARD_EDIT_OK: feature 494 T58 - a new operation, the repair a tree holds that promotion waits for; no guard reads it
// GUARD_EDIT_OK: feature 497 T31 - adding an operation, the repair of main's conflict while validation waits for it; no guard reads it

use std::borrow::Borrow;
use std::path::Path;

use l7r_base::{builder_pool, names, tool};
use serde_json::Value;

use super::{lines_with, mooted, write};
use crate::repair_type::{INTEGRATE, WHY_DEVELOP};

// The tier's line of a hand-in held short of the snapshot (470 T36, the lane's `snapshot/waits.rs`, which writes it).
pub const WAITS: &str = "waits";
// The `why` of the tier's `owed` line on a red snapshot (the lane's `snapshot.rs`, whose `RED` this is).
pub const RED: &str = "check-red";

// The repair that `tree`'s builder holds and promotion or validation waits for; none for any other tree. The repair is the one the newest brief of
// the tree's present hold names, so it is none once the tree is released or handed out again.
#[must_use]
pub fn awaited(common: &Path, tree: &Path) -> Option<String> {
    let hold = builder_pool::read(common)
        .into_iter()
        .find(|t| !t.free() && t.tree == tree)?;
    let pool = lines_with(&common.join(names::POOL_LOG), &["\"brief\"", "\"moot\""]);
    let of_tree = |l: &&Value| {
        l["event"] == "brief" && l["tree"].as_str().is_some_and(|t| Path::new(t) == tree)
    };
    let brief = pool.iter().rev().find(of_tree)?;
    if brief["utc"].as_str()? < hold.since.as_str() {
        return None;
    }
    let repair = brief["repair"].as_str()?;
    let entries = write::repairs(common);
    let entry = entries.iter().rev().find(|e| e["repair"] == repair)?;
    if mooted(&pool, repair).is_some() {
        return None;
    }
    let waits = entry["why"] == WHY_DEVELOP || {
        let tokens = [
            "\"event\":\"waits\"",
            "\"event\":\"snapshot\"",
            "\"event\":\"moved\"",
            "\"check-red\"",
            "\"event\":\"declines\"",
            "\"event\":\"batch\"",
            "\"event\":\"take-main\"",
        ];
        let lane = lines_with(&write::path(common), &tokens);
        (entry["kind"] == INTEGRATE
            && (red_holds(lane.iter().rev(), repair)
                || taken(entry, &lane)
                    .is_some_and(|main| declined_for(common, lane.iter().rev(), main))))
            || held_short(lane.iter().rev(), common).is_some_and(|w| w["repair"] == repair)
    };
    waits.then(|| repair.to_owned())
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

// WHETHER VALIDATION STANDS FOR `main` (497 T31), from the lane's lines `newest` first: its newest `declines` line, with no batch formed
// since, names that commit of `origin/main` (the lane's `run/snapshot.rs` words it, by the commit's first ten characters). Never with
// validation switched off under `common`, the last decline then standing for nothing. The status line asks it too.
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

// THE WAIT THAT STANDS (494 T52), from the tier's lines `newest` first: the newest `waits` line, unless a snapshot since has taken its
// dependent. `make lane` and the status line name it.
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
