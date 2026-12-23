// What a step with no batch open does, decided from what its reader found: the batch picked is run, unless the lane's tree's tool
// is no longer this runner's build; with none picked, under the staged setting, `develop`'s snapshot is taken; else nothing, and
// the reason is said.

use super::super::seam::Action;
use super::super::MOVED;

// What the reader found: the staged setting, whether this step filed a ruling's repair, whether a batch was picked, the wait that
// cut it short (the change's commit and the one it is built on), and whether a waiting hand-in is put off by a hold.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is one independent reading of the lane, not a state (491 T08)"
)]
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::run) struct Desc {
    pub staged: bool,
    pub filed: bool,
    pub picked: bool,
    pub wait: Option<(String, String)>,
    pub held: bool,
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
        None if d.staged => Action::Do(Do::Snapshot),
        None => end(d.filed, declined(d)),
        Some((Do::Snapshot, ran)) => end(*ran || d.filed, None),
        Some((Do::Outrun, true)) => end(d.filed, Some(MOVED.to_owned())),
        Some((Do::Outrun, false)) => Action::Do(Do::Run),
        Some((Do::Run, _)) => end(true, None),
    }
}

// Why no batch was picked, where a hand-in waits.
fn declined(d: &Desc) -> Option<String> {
    let short = |sha: &str| sha[..sha.len().min(10)].to_owned();
    match &d.wait {
        Some((change, on)) => Some(format!(
            "hand-in {} waits on {}, the change it is built on (477 T175)",
            short(change),
            short(on)
        )),
        None => d.held.then(|| {
            "every waiting hand-in is held and put off until origin/main moves or its recheck is due (461 T123)".to_owned()
        }),
    }
}

#[cfg(test)]
mod tests;
