//! The md-size bar at a filing onto `staging` (477 T411, RN-190): [`md_sized`].

use std::path::Path;

use super::super::branches::{self, STAGING};
use super::must;

/// THE MD-SIZE BAR AT THE FILING (477 T411, RN-190): `checks`' md-size asked in process in the scratch tree `aside`, a clean checkout
/// of the filing's `head` (no draft of the clone's in it), over the .md files `head` changed since its merge base with `staging` - after
/// the roll-overs, so what it refuses is a file no tool rolls (a reviewer-notes part, a row-index CLAUDE.md). The refusal, nothing
/// filed and `staging` unmoved, none where it is clean. WHY: the session's own commits reached `staging` unjudged and were first
/// refused at the lane, as a builder's were before `hand_in/md_size.rs`.
pub(super) fn md_sized(aside: &Path, head: &str) -> Result<Option<String>, String> {
    let Some(base) = branches::tip(aside, STAGING)?
        .map(|tip| must(aside, &["merge-base", &tip, head]))
        .transpose()?
    else {
        return Ok(None);
    };
    let said =
        l7r_gate_checks::checks::cli(&["md-size", "--base", &base].map(str::to_owned), aside);
    Ok((said.code != 0).then(|| format!("refused - nothing filed, {STAGING} unmoved: md-size refused a .md the clone's commits touch, as the lane's gate would (477 T411) - bring each within the bar as its line says (split it by topic into parts its index names, or roll it over by its tool) in a commit of the clone, then run make file-staged again:\n{}", (said.stdout + &said.stderr).trim_end())))
}

#[cfg(test)]
mod tests {
    /// A tree with no `staging` branch has no merge base to judge against: nothing to refuse.
    #[test]
    fn a_tree_with_no_staging_branch_is_not_judged() {
        let root = l7r_gate_core::ci::fixtures::repo("md-size-no-staging");
        assert_eq!(super::md_sized(&root, "HEAD"), Ok(None));
    }
}
