//! AN OPEN BOX IN A CLOSED FEATURE (470 T153, found 2026-12-05): 467 T60 [bugfix] and T61, filed into 467 after its spec's Status read
//! `Done 2026-12-04`, and 464 T179 and T180 (`Done 2026-12-01`), sat open where nothing offered them and nothing named them - the class
//! walk drops a feature its Status closes (`set_down_hooks::active`'s `closed_by_status`), the unqueued walk one whose Status opens
//! Done, Superseded, Withdrawn, Deferred or Draft (`unqueued::ready`), and the passed-over list names only what a walk reached. Such a
//! box is not offered - the Status is the spec's word that the feature's work is over, and a builder handed its box would build what
//! the spec says is closed - but named here, passed over with its reason, so the session reopens the Status or ticks, withdraws or
//! moves it ([`passed`]). `make task-add` says the same at the filing.
//!
//! WHO ASKS: `make builder-next` with no pick, beside the ranking's own passed-over list - not every ranking: it reads every closed
//! feature's `tasks.md` (some 250 of 392 directories, 2026-12-05), a cost the pool-idle Stop, which ranks every turn, should not pay
//! (a DECISION of T153).
// GUARD_EDIT_OK: feature 470 T153 - open boxes of features their spec Status closes, named passed over

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::{Passed, Ranking};

/// Why a closed feature's open box is passed over, in one clause.
pub const WHY: &str = "its feature's spec Status closes it (Done, Superseded by or Withdrawn), so no walk offers it: reopen the Status (a spec amendment), or tick, withdraw or move the box";

/// The open boxes of every feature under `clone/specs` whose spec's `**Status**:` closes it, the newest feature first and each in
/// its `tasks.md` order, less any `r` already names - passed over, owed its tick or landing, held by a tree or on a queue line - each
/// with [`WHY`]. The GM's review box is no task and is never named.
#[must_use]
pub fn passed(clone: &Path, r: &Ranking) -> Vec<Passed> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(clone.join("specs"))
        .map(|d| d.filter_map(Result::ok).map(|e| e.path()).collect())
        .unwrap_or_default();
    dirs.retain(|d| d.join("tasks.md").is_file());
    dirs.sort_by(|a, b| b.cmp(a));
    let specs = super::super::facts::spec_texts(&dirs, "spec.md");
    let closed: Vec<PathBuf> = dirs
        .into_iter()
        .zip(specs)
        .filter(|(_, s)| crate::speckit::closed_text(s))
        .map(|(d, _)| d)
        .collect();
    let named: BTreeSet<String> = r
        .passed
        .iter()
        .map(|p| p.name.clone())
        .chain(r.owed.iter().map(super::on_main::Owed::name))
        .chain(
            r.held
                .iter()
                .flat_map(|t| t.tasks.iter().map(move |id| format!("{} {id}", t.feature))),
        )
        .chain(r.boards.iter().flat_map(|b| {
            b.entries
                .iter()
                .flat_map(move |e| e.tasks.iter().map(move |id| format!("{} {id}", b.key)))
        }))
        .collect();
    let tasks = super::super::facts::spec_texts(&closed, "tasks.md");
    let mut out = Vec::new();
    for (d, text) in closed.iter().zip(tasks) {
        let key = super::super::key_of(d);
        let (open, _) = super::boxes_by(&|n| {
            if n == "tasks.md" {
                text.clone()
            } else {
                String::new()
            }
        });
        for (id, _) in open {
            let name = format!("{key} {id}");
            if !named.contains(&name) {
                out.push(Passed {
                    name,
                    why: WHY.to_owned(),
                });
            }
        }
    }
    out
}
