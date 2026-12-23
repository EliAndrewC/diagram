// PROCESS: BUILDER_SCHEDULING_POLICY.first_at_every_wait
// WHICH TASKS GO FIRST AT EVERY WAIT, read in one place: the start's base (`l7r_queue::builder_queue::staging_start`) and the compile
// places (`rust/gate/crates/rustc/src/rustc/slot/pool.rs`, `build-slot.sh`). The ranking itself reads the whole list.
//
// They are the first [`FIRST`] names of the priority: the run list's own where one stands, else the standing one (`make prioritize`).
// The list can hold over a hundred names, and a class that everyone is in puts nobody first.
//
// The names are taken as open: a hand-in that ticks a task takes its name off ([`landed`]), so that finished ones do not fill the
// places. A name ticked in another way stays until the list is next written, which costs one place and nothing else.

use std::path::Path;

use l7r_base::builder_pool;

use super::run;

// PROCESS: BUILDER_SCHEDULING_POLICY.first_at_every_wait
// How many names go first (GUESS, a knob): the figure the scripts this replaces ran on for two days.
pub const FIRST: usize = 8;

// The names that go first under the git common directory `common`, the first first.
#[must_use]
pub fn names(common: &Path) -> Vec<String> {
    let mut all = run::read(common).map_or_else(|| run::standing_priority(common), |r| r.priority);
    all.truncate(FIRST);
    all
}

// Whether task `id` of the feature `feature` (its number, or its directory's name) is one of them.
#[must_use]
pub fn holds(common: &Path, feature: &str, id: &str) -> bool {
    names(common).contains(&named(feature, id))
}

// Whether the pool tree `tree` is held by a task that goes first, by the pool's registry; not where it is free or no pool tree.
#[must_use]
pub fn held(common: &Path, tree: &Path) -> bool {
    let first = names(common);
    !first.is_empty()
        && builder_pool::read(common)
            .iter()
            .filter(|t| t.tree == tree)
            .flat_map(|t| t.tasks.iter().map(|id| named(&t.feature, id)))
            .any(|name| first.contains(&name))
}

// The tasks `done`, each its feature and id, taken off both lists' priority. The run list itself keeps them: it reads a ticked one as
// done.
//
// # Errors
// The file's path and the write's error, where one cannot be written.
pub fn landed(common: &Path, done: &[(String, String)], utc: &str) -> Result<(), String> {
    let gone: Vec<String> = done.iter().map(|(f, id)| named(f, id)).collect();
    let mut standing = run::standing_priority(common);
    let before = standing.len();
    standing.retain(|n| !gone.contains(n));
    if standing.len() < before {
        run::write_priority(common, &standing, utc)?;
    }
    let Some(mut r) = run::read(common) else {
        return Ok(());
    };
    let before = r.priority.len();
    r.priority.retain(|n| !gone.contains(n));
    if r.priority.len() < before {
        super::write_run(common, Some(&r))?;
    }
    Ok(())
}

// A task's name as the lists write it, `468 T108`; one held as `<feature>:<task>` by that feature, a lane repair by its id alone.
fn named(feature: &str, id: &str) -> String {
    let (feature, id) = id.split_once(':').unwrap_or((feature, id));
    if super::is_repair(id) {
        return id.to_owned();
    }
    let number: String = feature.chars().take_while(char::is_ascii_digit).collect();
    format!("{number} {id}")
}

#[cfg(test)]
mod tests;
