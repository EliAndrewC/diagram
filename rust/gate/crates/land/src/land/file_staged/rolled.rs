//! THE OPEN PLAN'S ROLL-OVER AT ITS FILING (477 T328): `make task-add` rolls a feature's plan.md near the md-size bar over into its
//! `plan/` parts (`l7r_shared`'s `archive::plan_parts`, 477 T238) before its section goes in, and the parts' writer stages them; and
//! a plan.md the filing commits that stands past the bar is rolled over here, as a request.md is split ([`super::requests_split`]).
//! WHY: the roll-over was `make plan-split` by hand, so 477's plan.md reached `staging` at 48,580 bytes against its 25,108-byte row
//! and every lane batch failed `make done`'s preflight md-size on it (ask:lane-370-stuck-on-rows-naming-no-change, 2026-12-09).

use std::path::Path;

use l7r_shared::speckit::archive::{self, backfill_parts, plan_parts, series::Series, tasks_parts};

use super::super::hand_in::plan::guides;
use super::super::unfinished::git;

/// The rolling files a filing rolls over: the plan (477 T328), the open tasks (477 T330) and feature 413's money backfill (487 T08).
const SERIES: [Series; 3] = [
    plan_parts::SERIES,
    tasks_parts::SERIES,
    backfill_parts::SERIES,
];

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
    // feature 413's money backfill, which every money write session appends to by hand (487 T08)
    for p in mine {
        let Some(feature) = feature_in(&backfill_parts::SERIES, p)
            .filter(|_| p.ends_with(&format!("/{}", backfill_parts::FILE)))
        else {
            continue;
        };
        let parts = backfill_parts::write(&tree.join("specs").join(feature))?;
        if !parts.is_empty() {
            said.push(format!(
                "file-staged: {p} was past the {}-byte md-size bar, so it rolled over (487 T08) and was filed with its parts: {}",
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
    for (dir, paths) in guides_rolled(tree, mine)? {
        let mut add = vec!["add", "--"];
        add.extend(paths.iter().map(String::as_str));
        super::must(tree, &add)?;
        said.push(format!(
            "file-staged: {dir}/CLAUDE.md, a crate's row index past the {}-byte md-size bar, rolled over by topic (477 T423) and was filed with its parts: {}",
            archive::MD_BOUND,
            parts_of(&paths)
        ));
    }
    Ok(said)
}

/// THE CRATES' ROW INDEXES AT THE FILING (477 T463): each crate directory whose `CLAUDE.md` or `guide/` part one of `paths` names,
/// rolled over by topic in place by the hand-in's own step ([`guides::roll`], 477 T423), with the paths written from the tree's
/// root (the index first); a crate where nothing moved left out. WHY: only the hand-in rolled a crate index, so one the session grew
/// past the bar was held by the filing's md-size (477 T411) until a hand-in touching the crate rolled it.
fn guides_rolled(tree: &Path, paths: &[String]) -> Result<Vec<(String, Vec<String>)>, String> {
    let mut out = Vec::new();
    for dir in guides::crates_of(paths) {
        let written = guides::roll(&tree.join(&dir))?;
        if !written.is_empty() {
            let paths = written.iter().map(|w| format!("{dir}/{w}")).collect();
            out.push((dir, paths));
        }
    }
    Ok(out)
}

/// A crate roll's written paths but its index, as its line names them.
fn parts_of(paths: &[String]) -> String {
    paths
        .iter()
        .filter(|p| !p.ends_with("/CLAUDE.md"))
        .cloned()
        .collect::<Vec<_>>()
        .join(", ")
}

/// A rolling file of a feature directory as [`carried`] rolls it: the file, its parts' directory, its writer (which stages the file
/// and its parts and names the parts written, none where the file stood within the bar) and what the line says was done.
type Roll = (
    &'static str,
    &'static str,
    fn(&Path) -> Result<Vec<String>, String>,
    &'static str,
);

/// The four rolling series a filing carries: the GM's words (477 T294), the plan (477 T238), the open tasks (477 T330) and feature
/// 413's money backfill (487 T08), whose writer rolls 413's alone.
const ROLLS: [Roll; 4] = [
    (
        archive::request::REQUEST,
        archive::request::DIR,
        archive::request::write,
        "it was split (make request-split, 477 T294)",
    ),
    (
        plan_parts::PLAN,
        plan_parts::DIR,
        plan_parts::write,
        "it rolled over (make plan-split, 477 T328)",
    ),
    (
        tasks_parts::SERIES.file,
        tasks_parts::DIR,
        tasks_parts::write,
        "it rolled over (477 T330)",
    ),
    (
        backfill_parts::FILE,
        backfill_parts::DIR,
        backfill_parts::write,
        "it rolled over (487 T08)",
    ),
];

/// THE ROLL-OVER OF WHAT THE CLONE'S COMMITS CARRIED (477 T411, RN-190): each rolling file ([`ROLLS`]) a commit on `tree`'s HEAD that
/// `staging` lacks changed (`staging...HEAD`), standing past the md-size bar, rolled over by its own tool and committed on HEAD in a
/// commit of its own (`git commit -- <file> <parts>`: nothing else staged or changed is taken), as `process_refs` commits the refs -
/// before either clone door's by-ref filing; a file with an uncommitted edit is the session's, left as it stands - and where its
/// carried copy stands past the bar, the filing refused (the inner error), which would file it whole. A line each said. WHY: step 2 rolls only what it commits itself, and `COMMITTED=1` nothing, so a spec-cycle's own commit of a request.md past the
/// bar reached `staging` whole and was first refused at the lane (lane-430: 483's request.md at 22,442 bytes, 2026-12-12; lane-424
/// 477's), a hand split and a lane round each.
pub(super) fn carried(tree: &Path) -> Result<Result<Vec<String>, String>, String> {
    let range = format!("{}...HEAD", super::super::branches::STAGING);
    let changed = super::must(tree, &["diff", "--name-only", "--no-renames", &range])?;
    let mut said = Vec::new();
    for (file, dir, write, done) in ROLLS {
        let mut features: Vec<&str> = changed
            .lines()
            .filter_map(|p| {
                let (feature, rest) = p.strip_prefix("specs/")?.split_once('/')?;
                let ours =
                    rest == file || rest.strip_prefix(dir).is_some_and(|r| r.starts_with('/'));
                (ours && !feature.is_empty()).then_some(feature)
            })
            .collect();
        features.dedup();
        for feature in features {
            let (at, parts_at) = (
                format!("specs/{feature}/{file}"),
                format!("specs/{feature}/{dir}"),
            );
            if !super::must(tree, &["status", "--porcelain", "--", &at, &parts_at])?.is_empty() {
                // past the bar it cannot be rolled under the edit, and filed it would stand whole on staging: refused
                let (_, bytes) = git(tree, &["cat-file", "-s", &format!("HEAD:{at}")])?;
                if bytes.trim().parse::<usize>().unwrap_or(0) > archive::MD_BOUND {
                    return Ok(Err(format!("refused - {} unmoved: {at} stands past the {}-byte md-size bar in a commit the clone's HEAD carries and holds an uncommitted edit, so it cannot be rolled over here (477 T411) - commit the edit by make file-staged MSG=\"<subject>\", which rolls it over with it, or set the edit aside, then run it again", super::super::branches::STAGING, archive::MD_BOUND)));
                }
                continue;
            }
            let parts = write(&tree.join("specs").join(feature))?;
            if parts.is_empty() {
                continue;
            }
            let short = feature.split('-').next().unwrap_or(feature);
            let subject = format!(
                "{short}: {file} rolled over at the md-size bar (make file-staged, 477 T411)"
            );
            super::must(
                tree,
                &["commit", "-q", "-m", &subject, "--", &at, &parts_at],
            )?;
            said.push(format!(
                "file-staged: {at} was past the {}-byte md-size bar, so {done} in a commit of its own on the clone's HEAD, its parts: {}",
                archive::MD_BOUND,
                parts.iter().map(|part| format!("specs/{feature}/{part}")).collect::<Vec<_>>().join(", ")
            ));
        }
    }
    // a crate's row index (477 T463), rolled by topic: one the session is still editing is left as it stands, the filing's md-size
    // refusing it where it stands past the bar
    let changed: Vec<String> = changed.lines().map(str::to_owned).collect();
    let mut clean = Vec::new();
    for dir in guides::crates_of(&changed) {
        let (index, guide) = (format!("{dir}/CLAUDE.md"), format!("{dir}/guide"));
        if super::must(tree, &["status", "--porcelain", "--", &index, &guide])?.is_empty() {
            clean.push(index);
        }
    }
    for (dir, paths) in guides_rolled(tree, &clean)? {
        let mut add = vec!["add", "--"];
        add.extend(paths.iter().map(String::as_str));
        super::must(tree, &add)?;
        let name = dir.rsplit('/').next().unwrap_or(&dir);
        let subject = format!(
            "{name}: CLAUDE.md rolled over by topic at the md-size bar (make file-staged, 477 T463)"
        );
        let mut commit = vec!["commit", "-q", "-m", &subject, "--"];
        commit.extend(paths.iter().map(String::as_str));
        super::must(tree, &commit)?;
        said.push(format!(
            "file-staged: {dir}/CLAUDE.md, a crate's row index past the {}-byte md-size bar, rolled over by topic (477 T423) in a commit of its own on the clone's HEAD, its parts: {}",
            archive::MD_BOUND,
            parts_of(&paths)
        ));
    }
    Ok(Ok(said))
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
