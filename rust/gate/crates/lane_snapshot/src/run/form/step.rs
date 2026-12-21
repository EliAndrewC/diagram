// WHAT A STEP WITH NO BATCH OPEN DOES (feature 491 T08; plan D1, D6), as [`super::super::seam`]'s loop over what its reader found: the
// batch picked run - unless the lane's tree's tool is no longer this runner's build - else, under the staged setting, `develop`'s
// snapshot, else nothing, the state that declined it said.

use super::super::seam::Action;
use super::super::MOVED;

// THE DESCRIPTION: the staged setting, a ruling's repair filed by this step, a batch picked, the wait that cut it (the change's commit
// and the one it is built on), and a waiting hand-in put off on its hold.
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

// What the actor does, one call each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::run) enum Do {
    Snapshot,
    // the runner's build asked against the tree's tool
    Outrun,
    Run,
}

// How the step ends: whether it did anything, and why it formed no batch, where it says.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::run) struct Fin {
    pub ran: bool,
    pub declined: Option<String>,
}

// THE DECIDER: `outs` is what each call so far returned - a snapshot's step that ran, a runner outrun.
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
