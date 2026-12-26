// Which owed claims a builder must answer for at a hand-in, and which are the landing's.
//
// The claims gate refuses every claim that `index::owed` names. A builder's work is
// applied on top of staged work that has not landed, so a claim that another task left owed would refuse this builder's hand-in, and
// only that other task's claims round can cure it. So at a hand-in that names its base (`delta_base::named`), an owed claim that the
// work leaves exactly as the base held it is left for the landing to ask.
//
// Three bounds keep this from excusing a builder's own claims:
// - A claim whose unit's code or section text, claim text or cited page the work touches, or one that it adds or moves, is the
//   builder's, even where it was owed at the base too. The test compares the fingerprints that `index::owed` itself compares, the
//   base's against today's; a claim with no row at the base is the builder's.
// - With no base named, or one that names no commit, every owed claim is asked. A landing names none.
// - Only the refusal of owed claims is divided so. New findings, faults of form and carried findings are not.

use std::path::Path;

use super::index::{siblings_of, Cur, Index, Row};

// What the hand-in's base held: its claims, its index and its tree.
pub(super) struct Base<'a> {
    pub rows: &'a Cur,
    pub index: &'a Index,
    // The base tree's root, where its engine's sources are read.
    pub tree: &'a Path,
}

// Is the claim of `now` as the base held it, in everything that can make a claim owed: its code (the claim's own text and its
// unit's, a procedure section's words among it), its research (every page it cites, and those their pointers reach), the constants its
// unit reads, its unit's other claims and its index row? `engine` says whether the building-map engine is as the base held it. It is asked only where the claim is owed
// because the engine moved.
fn kept(
    now: &Row,
    at_now: &Index,
    base: &Base<'_>,
    why: &str,
    engine: &mut dyn FnMut() -> bool,
) -> bool {
    let Some(was) = base.rows.get(&now.key) else {
        return false;
    };
    now.code == was.code
        // a procedure section's claim is fingerprinted by its own line alone, so an edit of the section's text moves its core only
        && now.unit.core == was.unit.core
        && now.claim.normalized() == was.claim.normalized()
        && now.research == was.research
        && now.unit.reads == was.unit.reads
        && siblings_of(&now.unit) == siblings_of(&was.unit)
        && at_now.get(&now.key) == base.index.get(&now.key)
        && (why != super::drawn::DRAWN || engine())
}

// Owed claims, each (key, why).
type Owed = Vec<(String, String)>;

// Divides `due`, every owed claim, into (the builder's, the landing's). `root` is the tree as it is now.
// PROCESS: RESEARCH_CLAIMS_CHECKED.hand_in_own_claims
pub(super) fn split(
    root: &Path,
    due: Owed,
    cur: &Cur,
    at_now: &Index,
    base: &Base<'_>,
) -> (Owed, Owed) {
    let mut same_engine = None;
    let mut engine = || {
        *same_engine.get_or_insert_with(|| {
            super::drawn::drawn_by(root) == super::drawn::drawn_by(base.tree)
        })
    };
    due.into_iter().partition(|(k, why)| {
        !cur.get(k)
            .is_some_and(|row| kept(row, at_now, base, why, &mut engine))
    })
}

#[cfg(test)]
mod tests;
