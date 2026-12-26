// The files a filing rolls over in the clone, by each one's own tool, before it is filed by ref: a request.md, feature 413's money backfill
// and a crate's row index, where the filing commits one past the md-size bar or the clone's commits carried one past it. Without this the
// file would be filed whole: the filing's md-size check lets a rolling file run to twice the bar once, and refuses the filing past that.
//
// A feature's plan.md and tasks.md are not rolled here: the clone's commit keeps them as written, and the filing rolls them over on the
// commit `staging` takes, once the clone's commits are laid on its tip ([`super::settled`]), so a part is never named on two sides.

use std::path::Path;

use l7r_gate_core::spec_dir;
use l7r_records::features::archive::{
    self, backfill_parts, plan_parts, series::Series, tasks_parts,
};

use super::super::unfinished::git;
use crate::guides;

// The rolling files whose staged roll-over a filing recognizes as such ([`only`]): the plan, the open tasks and feature 413's money
// backfill.
const SERIES: [Series; 3] = [
    plan_parts::SERIES,
    tasks_parts::SERIES,
    backfill_parts::SERIES,
];

// The feature directory name of a feature's file of `series` or of a file under its parts, none for any other path.
pub(super) fn feature_in<'a>(series: &Series, path: &'a str) -> Option<&'a str> {
    // the feature's own file, in either layout of `specs/`
    let (feature, file) = spec_dir::feature_of(path)?;
    let part = file
        .strip_prefix(series.dir)
        .is_some_and(|r| r.starts_with('/') && r.len() > 1);
    (!feature.is_empty() && (file == series.file || part)).then_some(feature)
}

// Feature `feature`'s whole file of `series` at `rev` (`HEAD`, or "" for the index), its parts read too; "" where it cannot be read.
fn whole_in(series: &Series, tree: &Path, rev: &str, feature: &str) -> String {
    series.full_with(&|rel: &str| {
        let home = spec_dir::rel(tree, feature);
        let (rc, out) = git(tree, &["show", &format!("{rev}:{home}/{rel}")]).ok()?;
        (rc == 0).then_some(out)
    })
}

// Feature `feature`'s whole plan at `rev` ([`whole_in`]).
fn whole_at(tree: &Path, rev: &str, feature: &str) -> String {
    whole_in(&plan_parts::SERIES, tree, rev, feature)
}

// Feature `feature`'s whole open tasks at `rev` ([`whole_in`]), none where `rev` holds no tasks.md of it.
pub fn tasks_at(tree: &Path, rev: &str, feature: &str) -> Option<String> {
    let (rc, _) = git(
        tree,
        &[
            "cat-file",
            "-e",
            &format!("{rev}:{}/tasks.md", spec_dir::rel_at(tree, rev, feature)),
        ],
    )
    .ok()?;
    (rc == 0).then(|| whole_in(&tasks_parts::SERIES, tree, rev, feature))
}

// Whether a staged `path` is a roll-over's alone, which the filing's refusal of staged work spares: a file of one of [`SERIES`] or one of
// its parts, where the file the index holds, read whole with its parts, is HEAD's - a roll-over changes no byte of it as it reads.
pub fn only(tree: &Path, path: &str) -> bool {
    SERIES.iter().any(|s| {
        feature_in(s, path)
            .is_some_and(|f| whole_in(s, tree, "", f) == whole_in(s, tree, "HEAD", f))
    })
}

// Feature `feature`'s whole plan at HEAD, none where HEAD holds no plan.md of it. Compare it trimmed at its end, as [`super::sections`]
// does.
pub fn at_head(tree: &Path, feature: &str) -> Option<String> {
    let (rc, _) = git(
        tree,
        &[
            "cat-file",
            "-e",
            &format!("HEAD:{}/plan.md", spec_dir::rel_at(tree, "HEAD", feature)),
        ],
    )
    .ok()?;
    (rc == 0).then(|| whole_at(tree, "HEAD", feature))
}

// Each rolling file of `mine` (the paths the filing commits) past the md-size bar rolled over by its own tool and staged with its parts, so
// the commit takes them: feature 413's money backfill and a crate's row index; a line said for each. An index within the bar is rolled too
// where it holds a row whose topic one of its parts claims.
pub fn rolled(tree: &Path, mine: &[String]) -> Result<Vec<String>, String> {
    let mut said = Vec::new();
    // feature 413's money backfill, which every money write session appends to by hand
    for p in mine {
        let Some(feature) = feature_in(&backfill_parts::SERIES, p)
            .filter(|_| p.ends_with(&format!("/{}", backfill_parts::FILE)))
        else {
            continue;
        };
        let parts = backfill_parts::write(&spec_dir::dir(tree, feature))?;
        let home = spec_dir::rel(tree, feature);
        if !parts.is_empty() {
            said.push(format!(
                "file-staged: {p} was past the {}-byte md-size bar, so it rolled over (487 T08) and was filed with its parts: {}",
                archive::MD_BOUND,
                parts.iter().map(|part| format!("{home}/{part}")).collect::<Vec<_>>().join(", ")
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

// Each crate directory whose `CLAUDE.md` or `guide/` part one of `paths` names, rolled over by topic in place by the step the hand-in uses
// too ([`guides::roll`]), with the paths written from the tree's root (the index first); a crate where nothing moved is left out. An index
// the session itself grew would otherwise stay past the bar until some hand-in touched the crate.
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

// A crate roll's written paths but its index, as its line names them.
fn parts_of(paths: &[String]) -> String {
    paths
        .iter()
        .filter(|p| !p.ends_with("/CLAUDE.md"))
        .cloned()
        .collect::<Vec<_>>()
        .join(", ")
}

// A rolling file of a feature directory as [`carried`] rolls it: the file, its parts' directory, its writer (which stages the file
// and its parts and names the parts written, none where the file stood within the bar) and what the line says was done.
type Roll = (
    &'static str,
    &'static str,
    fn(&Path) -> Result<Vec<String>, String>,
    &'static str,
);

// The two rolling files of a feature directory that a filing rolls over where the clone's commits carried them: the GM's words, and feature
// 413's money backfill, whose writer rolls that feature's alone.
const ROLLS: [Roll; 2] = [
    (
        archive::request::REQUEST,
        archive::request::DIR,
        archive::request::write,
        "it was split (make request-split, 477 T294)",
    ),
    (
        backfill_parts::FILE,
        backfill_parts::DIR,
        backfill_parts::write,
        "it rolled over (487 T08)",
    ),
];

// Each rolling file ([`ROLLS`]) that a commit on `tree`'s HEAD changed and `staging` lacks (`staging...HEAD`), standing past the md-size
// bar, rolled over by its own tool and committed on HEAD in a commit of its own (`git commit -- <file> <parts>`: nothing else staged or
// changed is taken); then each changed crate's row index, as [`rolled`] rolls one. A line said for each. Both forms of `make file-staged`
// ask it before they file by ref, since [`rolled`] sees only what the filing commits itself: a file another agent's commit grew in the
// clone would otherwise be filed whole.
//
// A file with an uncommitted edit is the session's and is left as it stands. Where the copy its commits carry is past the bar, the filing
// is refused (the inner error), since it would file that copy whole.
pub fn carried(tree: &Path) -> Result<Result<Vec<String>, String>, String> {
    let range = format!("{}...HEAD", super::super::branches::STAGING);
    let changed = super::must(tree, &["diff", "--name-only", "--no-renames", &range])?;
    // asked once for the whole of `specs/`, and of a feature's own files only where something there is uncommitted
    let clean = super::must(tree, &["status", "--porcelain", "--", "specs"])?.is_empty();
    let mut said = Vec::new();
    for (file, dir, write, done) in ROLLS {
        let mut features: Vec<&str> = changed
            .lines()
            .filter_map(|p| {
                let (feature, rest) = spec_dir::feature_of(p)?;
                let ours =
                    rest == file || rest.strip_prefix(dir).is_some_and(|r| r.starts_with('/'));
                (ours && !feature.is_empty()).then_some(feature)
            })
            .collect();
        features.dedup();
        for feature in features {
            // where the feature stands, open or closed
            let home = spec_dir::rel(tree, feature);
            let (at, parts_at) = (format!("{home}/{file}"), format!("{home}/{dir}"));
            if !clean
                && !super::must(tree, &["status", "--porcelain", "--", &at, &parts_at])?.is_empty()
            {
                // past the bar it cannot be rolled over under the edit, and filed it would stand whole on `staging`: refused
                let (_, bytes) = git(tree, &["cat-file", "-s", &format!("HEAD:{at}")])?;
                if bytes.trim().parse::<usize>().unwrap_or(0) > archive::MD_BOUND {
                    return Ok(Err(format!("refused - {} unmoved: {at} stands past the {}-byte md-size bar in a commit the clone's HEAD carries and holds an uncommitted edit, so it cannot be rolled over here (477 T411) - commit the edit by make file-staged MSG=\"<subject>\", which rolls it over with it, or set the edit aside, then run it again", super::super::branches::STAGING, archive::MD_BOUND)));
                }
                continue;
            }
            let parts = write(&spec_dir::dir(tree, feature))?;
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
                parts.iter().map(|part| format!("{home}/{part}")).collect::<Vec<_>>().join(", ")
            ));
        }
    }
    // a crate's row index, rolled over by topic: one the session is still editing is left as it stands, and the filing's md-size refuses it
    // only past what it allows a rolling file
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
    // The feature of a plan.md or one of its parts ([`super::feature_in`] over the plan's series).
    fn feature_of(path: &str) -> Option<&str> {
        super::feature_in(&super::plan_parts::SERIES, path)
    }

    #[test]
    fn a_plan_or_its_part_names_its_feature_and_nothing_else_does() {
        assert_eq!(
            feature_of("specs/open/features/451-x/plan.md"),
            Some("451-x")
        );
        assert_eq!(
            feature_of("specs/open/features/451-x/plan/01-t1.md"),
            Some("451-x")
        );
        let tasks = &super::tasks_parts::SERIES;
        assert_eq!(
            super::feature_in(tasks, "specs/open/features/451-x/tasks.md"),
            Some("451-x")
        );
        assert_eq!(
            super::feature_in(tasks, "specs/open/features/451-x/tasks/01-t1.md"),
            Some("451-x")
        );
        assert_eq!(
            super::feature_in(tasks, "specs/open/features/451-x/plan.md"),
            None
        );
        for no in [
            "specs//plan.md",
            "specs/open/features/451-x/plan/",
            "specs/open/features/451-x/plans.md",
            "specs/open/features/451-x/tasks.md",
            "specs/open/features/451-x/tasks/01-t1.md",
            "docs/plan.md",
            "specs/open/features/451-x",
        ] {
            assert_eq!(feature_of(no), None, "{no}");
        }
    }
}
