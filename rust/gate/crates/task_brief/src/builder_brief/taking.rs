// THE WORDS THAT TAKE A BRIEF'S TREE ([`take`]): where the tree starts, and what a repair's handout merges, reverts or picks there
// with its conflict kept.

use karo_queue::builder_queue::repairs::{self, staged, Repair};

use super::{Ask, STAGING};
use crate::builder_tree;

// The words that take the brief's tree. An integrate repair's handout leaves its conflict in the tree, since resolving it is that
// builder's job, and so does any brief that is no repair, over its task's own done commit.
pub(super) fn take(a: &Ask, key: &str, repair: Option<&Repair>, staged: bool) -> Vec<String> {
    let mut words = vec!["take".to_owned(), a.task.to_owned(), key.to_owned()];
    // the staged setting's integrate repairs stand at `staging`: main merged in, or the change reverted, its conflict kept
    if let Some(keep) = repair.and_then(staged_keep) {
        words.push(format!("{}{STAGING}", builder_tree::AT));
        words.extend(keep);
        return words;
    }
    // its other repairs stand there too, their ejected changes applied uncommitted: at develop's tip, which can hold the change
    // committed while staging holds it reverted, the hand-in would carry only the fix
    if let Some(pick) = repair.filter(|_| staged).and_then(staged_pick) {
        words.push(format!("{}{STAGING}", builder_tree::AT));
        words.push(pick);
        return words;
    }
    // a brief that is no repair keeps its task's own done commit's conflict too: a build half kept off `staging` meets the work
    // that landed since at its closing half's handout, whose builder is the one to resolve it. Refused instead, the tree is put
    // back and no builder can be given it.
    if repair.is_none() || repair.is_some_and(|r| r.kind == repairs::INTEGRATE) {
        words.push(builder_tree::CONFLICT_KEPT.to_owned());
    }
    // a batch's fix-up starts at the batch as carried, building on no done commit
    if let Some(r) = repair.filter(|r| r.kind == repairs::FIXUP) {
        words.push(format!("{}{}", builder_tree::AT, r.at));
    }
    words
}

// The words a staged integrate repair's handout at `staging` adds after its start: what is merged, reverted or picked there with
// its conflict kept, or no words where the red is mended on top. None for an entry that does not start at `staging`, which builds
// on its done commits as any repair's handout does (a `with` entry's among them: its base is the handout's start, `develop`'s tip
// in the staged setting).
fn staged_keep(r: &Repair) -> Option<Vec<String>> {
    if r.kind != repairs::INTEGRATE {
        return None;
    }
    match r.why.as_str() {
        "main" if r.main.is_empty() => Some(Vec::new()),
        "main" => Some(vec![format!("{}merge:{}", builder_tree::KEEP, r.main)]),
        "revert" => Some(
            r.changes
                .first()
                .map(|c| format!("{}revert:{c}", builder_tree::KEEP))
                .into_iter()
                .collect(),
        ),
        // Nothing to keep, the red mended on top of `staging`:
        // - a red batch of develop's own commits alone, no hand-in among them: they are already on `staging`;
        // - develop's own red, or a spent fix-up's findings: at develop's tip with main merged as its base, the handout would be
        //   refused while main does not merge onto develop, and develop cannot move until this repair is made;
        // - the hand-ins' red behind a red merge of main: the code it mends is on `staging` alone;
        // - an eject whose stacked revert reached past its files: nothing is reverted;
        // - the round arbiter's ruling on a change nothing reverted: `staging` holds the change.
        _ if r.alone()
            || r.ruled_on_top()
            || [
                staged::WHY_DEVELOP,
                staged::WHY_SPENT,
                staged::WHY_HAND_INS,
                staged::WHY_ON_TOP,
            ]
            .contains(&r.why.as_str()) =>
        {
            Some(Vec::new())
        }
        // an ended batch's stopped carry: the kept delta picked onto `staging`, its conflict kept for the builder
        staged::WHY_ENDED => Some(vec![format!(
            "{}{}:{}",
            builder_tree::KEEP,
            builder_tree::keep::PICK,
            r.changes.join(",")
        )]),
        _ => None,
    }
}

// PROCESS: REPAIR_TREE_AT_ITS_REF.change_applied_at_staging
// The keep of a repair's ejected changes, applied at `staging`'s tip: `keep=pick:<sha>,...`, none for an integrate entry (its own keep or its
// conflict-kept build), a fix-up (at its batch) or an entry ejecting nothing.
fn staged_pick(r: &Repair) -> Option<String> {
    (r.kind != repairs::INTEGRATE && r.kind != repairs::FIXUP && !r.changes.is_empty()).then(|| {
        format!(
            "{}{}:{}",
            builder_tree::KEEP,
            builder_tree::keep::PICK,
            r.changes.join(",")
        )
    })
}
