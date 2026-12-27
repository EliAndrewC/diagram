// What a step with no batch open does, decided from what its reader found: the batch picked is run, unless the lane's tree's tool
// is no longer this runner's build, which is said; with none picked, `develop`'s snapshot is taken.

use super::super::seam::Action;
use super::super::MOVED;

// What the reader found: whether this step filed a ruling's repair, and whether a batch was picked.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::run) struct Desc {
    pub filed: bool,
    pub picked: bool,
}

// The calls the caller makes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::run) enum Do {
    Snapshot,
    // whether the runner's build is behind the tree's tool
    Outrun,
    Run,
}

// How the step ends: whether it did anything, and why it formed no batch, where it says.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::run) struct Fin {
    pub ran: bool,
    pub declined: Option<String>,
}

// The next call, or the end. `outs` holds what each call so far returned: whether a snapshot's step ran, whether the runner's build
// is behind.
pub(in crate::run) fn next(d: &Desc, outs: &[(Do, bool)]) -> Action<Do, Fin> {
    let end = |ran, declined| Action::End(Fin { ran, declined });
    match outs.last() {
        None if d.picked => Action::Do(Do::Outrun),
        None => Action::Do(Do::Snapshot),
        Some((Do::Snapshot, ran)) => end(*ran || d.filed, None),
        Some((Do::Outrun, true)) => end(d.filed, Some(MOVED.to_owned())),
        Some((Do::Outrun, false)) => Action::Do(Do::Run),
        Some((Do::Run, _)) => end(true, None),
    }
}

#[cfg(test)]
mod tests;
