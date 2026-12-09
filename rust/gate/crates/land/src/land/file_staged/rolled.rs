//! THE OPEN PLAN'S ROLL-OVER AT ITS FILING (477 T328): `make task-add` rolls a feature's plan.md near the md-size bar over into its
//! `plan/` parts (`l7r_shared`'s `archive::plan_parts`, 477 T238) before its section goes in, and the parts' writer stages them; and
//! a plan.md the filing commits that stands past the bar is rolled over here, as a request.md is split ([`super::requests_split`]).
//! WHY: the roll-over was `make plan-split` by hand, so 477's plan.md reached `staging` at 48,580 bytes against its 25,108-byte row
//! and every lane batch failed `make done`'s preflight md-size on it (ask:lane-370-stuck-on-rows-naming-no-change, 2026-12-09).

use std::path::Path;

use l7r_shared::speckit::archive::{self, plan_parts};

use super::super::unfinished::git;

/// The feature directory name of a feature's plan.md or of a file under its `plan/` parts, none for any other path.
fn feature_of(path: &str) -> Option<&str> {
    let rest = path.strip_prefix("specs/")?;
    let (feature, file) = rest.split_once('/')?;
    let part = file
        .strip_prefix(plan_parts::DIR)
        .is_some_and(|r| r.starts_with('/') && r.len() > 1);
    (!feature.is_empty() && (file == plan_parts::PLAN || part)).then_some(feature)
}

/// Feature `feature`'s whole plan at `rev` (`HEAD`, or "" for the index), its parts read too; "" where it cannot be read.
fn whole_at(tree: &Path, rev: &str, feature: &str) -> String {
    plan_parts::full_with(&|rel: &str| {
        let (rc, out) = git(tree, &["show", &format!("{rev}:specs/{feature}/{rel}")]).ok()?;
        (rc == 0).then_some(out)
    })
}

/// Whether a staged `path` is a roll-over's alone (step 1's spare, beside the tick's archive writes): a feature's plan.md or one of
/// its parts, where the plan the index holds, read whole, is HEAD's - the roll-over changes no byte of the plan as it reads.
pub(super) fn only(tree: &Path, path: &str) -> bool {
    feature_of(path).is_some_and(|f| whole_at(tree, "", f) == whole_at(tree, "HEAD", f))
}

/// Feature `feature`'s whole plan at HEAD, none where HEAD holds no plan.md of it (`git show` keeps no trailing newline, as
/// [`super::sections`] compares).
pub(super) fn at_head(tree: &Path, feature: &str) -> Option<String> {
    let (rc, _) = git(
        tree,
        &["cat-file", "-e", &format!("HEAD:specs/{feature}/plan.md")],
    )
    .ok()?;
    (rc == 0).then(|| whole_at(tree, "HEAD", feature))
}

/// Each plan.md of `mine` (the paths the filing commits) past the md-size bar rolled over by `make plan-split`'s own step
/// ([`plan_parts::write`], which stages plan.md and the parts, so the commit takes them); a line each said.
pub(super) fn rolled(tree: &Path, mine: &[String]) -> Result<Vec<String>, String> {
    let mut said = Vec::new();
    for p in mine {
        let Some(feature) = feature_of(p).filter(|_| p.ends_with(plan_parts::PLAN)) else {
            continue;
        };
        let parts = plan_parts::write(&tree.join("specs").join(feature))?;
        if !parts.is_empty() {
            said.push(format!(
                "file-staged: {p} was past the {}-byte md-size bar, so it rolled over (make plan-split, 477 T328) and was filed with its parts: {}",
                archive::MD_BOUND,
                parts.iter().map(|part| format!("specs/{feature}/{part}")).collect::<Vec<_>>().join(", ")
            ));
        }
    }
    Ok(said)
}

#[cfg(test)]
mod tests {
    use super::feature_of;

    #[test]
    fn a_plan_or_its_part_names_its_feature_and_nothing_else_does() {
        assert_eq!(feature_of("specs/451-x/plan.md"), Some("451-x"));
        assert_eq!(feature_of("specs/451-x/plan/01-t1.md"), Some("451-x"));
        for no in [
            "specs//plan.md",
            "specs/451-x/plan/",
            "specs/451-x/plans.md",
            "specs/451-x/tasks.md",
            "docs/plan.md",
            "specs/451-x",
        ] {
            assert_eq!(feature_of(no), None, "{no}");
        }
    }
}
