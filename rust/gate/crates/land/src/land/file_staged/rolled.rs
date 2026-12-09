//! THE OPEN PLAN'S ROLL-OVER AT ITS FILING (477 T328): `make task-add` rolls a feature's plan.md near the md-size bar over into its
//! `plan/` parts (`l7r_shared`'s `archive::plan_parts`, 477 T238) before its section goes in, and the parts' writer stages them; and
//! a plan.md the filing commits that stands past the bar is rolled over here, as a request.md is split ([`super::requests_split`]).
//! WHY: the roll-over was `make plan-split` by hand, so 477's plan.md reached `staging` at 48,580 bytes against its 25,108-byte row
//! and every lane batch failed `make done`'s preflight md-size on it (ask:lane-370-stuck-on-rows-naming-no-change, 2026-12-09).

use std::path::Path;

use l7r_shared::speckit::archive::{self, plan_parts, series::Series, tasks_parts};

use super::super::unfinished::git;

/// The rolling files a filing rolls over: the plan (477 T328) and the open tasks (477 T330).
const SERIES: [Series; 2] = [plan_parts::SERIES, tasks_parts::SERIES];

/// The feature directory name of a feature's file of `series` or of a file under its parts, none for any other path.
fn feature_in<'a>(series: &Series, path: &'a str) -> Option<&'a str> {
    let rest = path.strip_prefix("specs/")?;
    let (feature, file) = rest.split_once('/')?;
    let part = file
        .strip_prefix(series.dir)
        .is_some_and(|r| r.starts_with('/') && r.len() > 1);
    (!feature.is_empty() && (file == series.file || part)).then_some(feature)
}

/// The feature directory name of a feature's plan.md or of a file under its `plan/` parts, none for any other path.
fn feature_of(path: &str) -> Option<&str> {
    feature_in(&plan_parts::SERIES, path)
}

/// Feature `feature`'s whole file of `series` at `rev` (`HEAD`, or "" for the index), its parts read too; "" where it cannot be read.
fn whole_in(series: &Series, tree: &Path, rev: &str, feature: &str) -> String {
    series.full_with(&|rel: &str| {
        let (rc, out) = git(tree, &["show", &format!("{rev}:specs/{feature}/{rel}")]).ok()?;
        (rc == 0).then_some(out)
    })
}

/// Feature `feature`'s whole plan at `rev` ([`whole_in`]).
fn whole_at(tree: &Path, rev: &str, feature: &str) -> String {
    whole_in(&plan_parts::SERIES, tree, rev, feature)
}

/// Feature `feature`'s whole open tasks at `rev` ([`whole_in`], 477 T330), none where `rev` holds no tasks.md of it.
pub(super) fn tasks_at(tree: &Path, rev: &str, feature: &str) -> Option<String> {
    let (rc, _) = git(
        tree,
        &["cat-file", "-e", &format!("{rev}:specs/{feature}/tasks.md")],
    )
    .ok()?;
    (rc == 0).then(|| whole_in(&tasks_parts::SERIES, tree, rev, feature))
}

/// Whether a staged `path` is a roll-over's alone (step 1's spare, beside the tick's archive writes): a feature's plan.md or
/// tasks.md or one of their parts, where the file the index holds, read whole, is HEAD's - the roll-over changes no byte of it as
/// it reads.
pub(super) fn only(tree: &Path, path: &str) -> bool {
    SERIES.iter().any(|s| {
        feature_in(s, path)
            .is_some_and(|f| whole_in(s, tree, "", f) == whole_in(s, tree, "HEAD", f))
    })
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
/// ([`plan_parts::write`], which stages plan.md and the parts, so the commit takes them), and each tasks.md likewise (477 T330,
/// [`tasks_parts::write`]); a line each said.
pub(super) fn rolled(tree: &Path, mine: &[String]) -> Result<Vec<String>, String> {
    let mut said = Vec::new();
    for p in mine {
        let Some(feature) =
            feature_in(&tasks_parts::SERIES, p).filter(|_| p.ends_with("/tasks.md"))
        else {
            continue;
        };
        let parts = tasks_parts::write(&tree.join("specs").join(feature))?;
        if !parts.is_empty() {
            said.push(format!(
                "file-staged: {p} was past the {}-byte md-size bar, so it rolled over (477 T330) and was filed with its parts: {}",
                archive::MD_BOUND,
                parts.iter().map(|part| format!("specs/{feature}/{part}")).collect::<Vec<_>>().join(", ")
            ));
        }
    }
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
        let tasks = &super::tasks_parts::SERIES;
        assert_eq!(
            super::feature_in(tasks, "specs/451-x/tasks.md"),
            Some("451-x")
        );
        assert_eq!(
            super::feature_in(tasks, "specs/451-x/tasks/01-t1.md"),
            Some("451-x")
        );
        assert_eq!(super::feature_in(tasks, "specs/451-x/plan.md"), None);
        for no in [
            "specs//plan.md",
            "specs/451-x/plan/",
            "specs/451-x/plans.md",
            "specs/451-x/tasks.md",
            "specs/451-x/tasks/01-t1.md",
            "docs/plan.md",
            "specs/451-x",
        ] {
            assert_eq!(feature_of(no), None, "{no}");
        }
    }
}
