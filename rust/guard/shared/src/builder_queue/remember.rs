//! A `SCHED_OK` REMEMBERED (468 T163; the GM 2026-12-05: "I keep seeing this stop hook error over and over again, which looks like it
//! is costing us a lot of extra turns and tokens"): a `SCHED_OK` satisfied one Stop only, so from ~04:10Z on 2026-12-05 463 T151
//! (repair r224) and 470 T115 were named at alternate Stops, each a forced turn of the coordinator's whole context. Each pick the line
//! names is now kept in `make pool-hold`'s record with its state, and passed over until it changes ([`remember`]).
// GUARD_EDIT_OK: feature 468 T163 - adding an operation, the SCHED_OK remembered for each pick it names

use std::path::Path;

use super::policy;

/// Whether `skip` names `n` whole: `461 T8` passes over no `461 T83`.
pub(super) fn named(skip: &str, n: &str) -> bool {
    skip.match_indices(n)
        .any(|(i, _)| !skip[i + n.len()..].starts_with(|c: char| c.is_ascii_alphanumeric()))
}

// GUARD_EDIT_OK: feature 468 T163 - a SCHED_OK remembered for each pick it names, with its state, in make pool-hold's record
/// A `SCHED_OK` REMEMBERED (468 T163): each piece of `r`'s work the line `skip` names whole set aside in `make pool-hold`'s record
/// (`crate::pool_hold::aside`) with the line as its reason and its state - a repair by its id with [`super::repairs::Repair::state`], a
/// task by its name with its handout command - so the policy passes it over at later Stops until it changes; unwritten, nothing kept
/// (a hold only silences a nudge).
pub(super) fn remember(common: &Path, r: &policy::Ranking, skip: &str) {
    let mut picks = Vec::new();
    for w in r.work.iter().filter(|w| named(skip, &w.work.name())) {
        if let policy::Source::Repair(id) = &w.work.source {
            if let Some(rep) = r.offered.ready.iter().find(|x| x.id == *id) {
                picks.push((id.clone(), rep.state()));
            }
        } else {
            for t in &w.work.tasks {
                picks.push((format!("{} {t}", w.work.key), w.work.command.clone()));
            }
        }
    }
    if picks.is_empty() {
        return;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds"
    )]
    let utc = crate::handover::utc(crate::checks::now() as u64);
    let _ = crate::pool_hold::aside(common, &picks, &format!("SCHED_OK: {skip}"), &utc);
}
