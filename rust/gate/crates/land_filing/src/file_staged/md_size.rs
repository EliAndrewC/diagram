// The md-size bar at a filing onto `staging`: [`md_sized`].

use std::path::Path;

use super::super::branches::{self, STAGING};
use super::must;

// `checks`' md-size asked in this process over the .md files `head` changed since its merge base with `staging`, in the scratch tree
// `aside`, a clean checkout of the filing's `head` with no draft of the clone's in it. It runs after the roll-overs the clone's own
// commits take, so what it refuses is a file no tool rolls (a reviewer-notes part, a row-index CLAUDE.md). The review ledger's parts it
// leaves out (`--filing`), since the one writer rolls them later, on the merged commit ([`super::settled`]). Returns the refusal, nothing filed and `staging` unmoved, or
// none where all is clean. Without it the session's own commits would reach `staging` unjudged and first be refused at the lane;
// `make builder-checks` asks the same of a builder's.
// PROCESS: MARKDOWN_SIZE_CAPPED.bar_refused
pub(super) fn md_sized(aside: &Path, head: &str) -> Result<Option<String>, String> {
    let Some(base) = branches::tip(aside, STAGING)?
        .map(|tip| must(aside, &["merge-base", &tip, head]))
        .transpose()?
    else {
        return Ok(None);
    };
    let said = karo_gate_checks::checks::cli(
        &["md-size", "--base", &base, "--filing"].map(str::to_owned),
        aside,
    );
    Ok((said.code != 0).then(|| format!("refused - nothing filed, {STAGING} unmoved: md-size refused a .md the clone's commits touch, as the lane's gate would (477 T411) - bring each within the bar as its line says (split it by topic into parts its index names, or roll it over by its tool) in a commit of the clone, then run make file-staged again:\n{}", (said.stdout + &said.stderr).trim_end())))
}

#[cfg(test)]
mod tests {
    // A tree with no `staging` branch has no merge base to judge against: nothing to refuse.
    #[test]
    fn a_tree_with_no_staging_branch_is_not_judged() {
        let root = crate::held::bare("md-size-no-staging");
        assert_eq!(super::md_sized(&root, "HEAD"), Ok(None));
    }
}
