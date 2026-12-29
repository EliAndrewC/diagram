// The files a filing rolls over in the clone, by each one's own tool, before it is filed by ref: a request.md, a file of
// the project's own (`rolling-files` of its names, rolled by its `roll-over`) and a crate's row index, where the filing commits one past the md-size bar or the clone's commits carried one past it. Without this the
// file would be filed whole: the filing's md-size check lets a rolling file run to twice the bar once, and refuses the filing past that.
//
// A feature's plan.md is not rolled here: the clone's commit keeps it as written, and the filing rolls it over on the
// commit `staging` takes, once the clone's commits are laid on its tip ([`super::settled`]), so a part is never named on two sides.

use std::path::Path;

use karo_gate_core::spec_dir;
use karo_project::{listed::LANDING, Names};
use karo_records::features::archive::{self, plan_parts, series::Series};

use super::super::unfinished::git;
use crate::guides;

// A file of the project's own that rolls over, as `rolling-files` of its names lists it: `<feature>/<file>.md`, its parts in `<file>/`.
#[derive(Clone)]
pub(super) struct Rolling {
    pub(super) feature: String,
    file: String,
    dir: String,
}

// The project's own rolling files.
pub(super) fn of_project(tree: &Path) -> Vec<Rolling> {
    let names = Names::at(tree);
    let one = |name: &str| {
        let (feature, file) = name.split_once('/')?;
        let dir = file.strip_suffix(".md")?;
        Some(Rolling {
            feature: feature.to_owned(),
            file: file.to_owned(),
            dir: dir.to_owned(),
        })
    };
    let all = names.list("rolling-files").into_iter();
    all.filter_map(one).collect()
}

impl Rolling {
    // The file rolled over by the project's program where it stands past the bar, with its parts staged; the parts written, from the
    // tree's top.
    fn roll(&self, tree: &Path) -> Result<Vec<String>, String> {
        let home = spec_dir::rel(tree, &self.feature);
        let at = format!("{home}/{}", self.file);
        let size = std::fs::metadata(tree.join(&at)).map_or(0, |m| m.len());
        if size <= archive::MD_BOUND as u64 {
            return Ok(Vec::new());
        }
        let parts = asked(tree, "roll-over", &at)?;
        if !parts.is_empty() {
            super::must(tree, &["add", "--", &at, &format!("{home}/{}", self.dir)])?;
        }
        Ok(parts)
    }

    // Whether `path` is the file or one of its parts.
    fn holds(&self, path: &str) -> bool {
        let under = |file: &str| {
            file.strip_prefix(&self.dir)
                .is_some_and(|r| r.starts_with('/'))
        };
        spec_dir::feature_of(path).is_some_and(|(feature, file)| {
            feature == self.feature && (file == self.file || under(file))
        })
    }
}

// What the project's program `verb` prints of `path`, a line each.
// PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
fn asked(tree: &Path, verb: &str, path: &str) -> Result<Vec<String>, String> {
    let said = karo_os::listed::told(tree, (LANDING, verb), path)?;
    let said = said.ok_or_else(|| {
        format!("the project lists {path} as a rolling file and no `{verb}` in its landing.toml")
    })?;
    Ok(said.lines().map(str::to_owned).collect())
}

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

// Feature `feature`'s tasks.md at `rev`, none where `rev` holds none.
pub fn tasks_at(tree: &Path, rev: &str, feature: &str) -> Option<String> {
    let home = spec_dir::rel_at(tree, rev, feature);
    let (rc, out) = git(tree, &["show", &format!("{rev}:{home}/tasks.md")]).ok()?;
    (rc == 0).then_some(out)
}

// Whether a staged `path` is a roll-over's alone, which the filing's refusal of staged work spares: a plan.md or one of
// its parts, where the file the index holds, read whole with its parts, is HEAD's - a roll-over changes no byte of it as it reads. Of a file of
// the project's own, its program says so; one that gives no answer is said, and the path stays unfinished work.
pub fn only(tree: &Path, path: &str) -> bool {
    let plan = &plan_parts::SERIES;
    if let Some(f) = feature_in(plan, path) {
        return whole_in(plan, tree, "", f) == whole_in(plan, tree, "HEAD", f);
    }
    if !of_project(tree).iter().any(|r| r.holds(path)) {
        return false;
    }
    let alone = asked(tree, "roll-over-alone", path).unwrap_or_else(|why| {
        eprintln!("file-staged: {why}");
        Vec::new()
    });
    alone.iter().any(|p| p == path)
}

// Each rolling file of `mine` (the paths the filing commits) past the md-size bar rolled over by its own tool and staged with its parts, so
// the commit takes them: a file of the project's own and a crate's row index; a line said for each. An index within the bar is rolled too
// where it holds a row whose topic one of its parts claims.
pub fn rolled(tree: &Path, mine: &[String]) -> Result<Vec<String>, String> {
    let mut said = Vec::new();
    for own in of_project(tree) {
        let at = format!("{}/{}", spec_dir::rel(tree, &own.feature), own.file);
        if !mine.contains(&at) {
            continue;
        }
        let parts = own.roll(tree)?;
        if !parts.is_empty() {
            said.push(format!(
                "file-staged: {at} was past the {}-byte md-size bar, so it rolled over (487 T08) and was filed with its parts: {}",
                archive::MD_BOUND,
                parts.join(", ")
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

// A rolling file of a feature directory as [`carried`] rolls it.
struct Roll {
    // the project's own file, of its one feature; none for the GM's words, which every feature has
    own: Option<Rolling>,
    file: String,
    // its parts' directory
    dir: String,
    // what the line says was done
    done: &'static str,
}

impl Roll {
    // The rolling files that a filing rolls over where the clone's commits carried them: the GM's words, and the project's own.
    fn all(tree: &Path) -> Vec<Self> {
        let words = Self {
            own: None,
            file: archive::request::REQUEST.to_owned(),
            dir: archive::request::DIR.to_owned(),
            done: "it was split (make request-split, 477 T294)",
        };
        let own = of_project(tree).into_iter().map(|own| Self {
            file: own.file.clone(),
            dir: own.dir.clone(),
            own: Some(own),
            done: "it rolled over (487 T08)",
        });
        std::iter::once(words).chain(own).collect()
    }

    // The file of `feature` rolled over by its own tool, which stages it and its parts: the parts written, from the tree's top, none
    // where the file stood within the bar.
    fn write(&self, tree: &Path, feature: &str) -> Result<Vec<String>, String> {
        if let Some(own) = &self.own {
            return own.roll(tree);
        }
        let parts = archive::request::write(&spec_dir::dir(tree, feature))?;
        let home = spec_dir::rel(tree, feature);
        Ok(parts.iter().map(|part| format!("{home}/{part}")).collect())
    }
}

// Each rolling file ([`Roll::all`]) that a commit on `tree`'s HEAD changed and `staging` lacks (`staging...HEAD`), standing past the md-size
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
    for roll in Roll::all(tree) {
        let (file, dir, done) = (&roll.file, &roll.dir, roll.done);
        let mut features: Vec<&str> = changed
            .lines()
            .filter_map(|p| {
                let (feature, rest) = spec_dir::feature_of(p)?;
                let ours = rest == file
                    || rest
                        .strip_prefix(dir.as_str())
                        .is_some_and(|r| r.starts_with('/'));
                let its = roll.own.as_ref().is_none_or(|own| own.feature == feature);
                (ours && its && !feature.is_empty()).then_some(feature)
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
            let parts = roll.write(tree, feature)?;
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
                parts.join(", ")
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
