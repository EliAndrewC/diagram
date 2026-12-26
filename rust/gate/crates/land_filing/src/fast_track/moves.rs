// A feature that a filing moves between the open and the closed folder: a close, or a reopening. Every file of it then reads as taken away
// in one folder and added in the other, so the grounds of a single file (`specs_alone.rs`) would hold every close back. The folder goes onto
// `develop` whole instead, as the filing leaves it, and with it what earlier commits did to it on `staging`, since the folder has no other
// right state on `develop`.
//
// A standalone task that one of those commits filed goes with it, where `develop` lacks it: a feature that closes hands what it leaves open to
// such tasks, and `develop` would else have it in neither place until the promotion.
//
// Such a move waits, and it alone, where:
// - a commit that `develop` lacks changed the folder, or such a task, together with code: a hand-in's words belong on `develop` with its
//   code only;
// - `develop` changed the folder since `staging` last took it, or holds the feature in neither folder;
// - `develop`'s size baseline names a file of it by its path: the row's change is outside `specs/`, and a row that names no file is a red;
// - the landing's first pass would refuse `develop` for it (asked by [`super::tried`]).
//
// A commit that changed the folder beside another document of the record, a review ledger row, is no ground: the folder's part of it goes,
// the row waits for the promotion.
//
// The move of the whole of `specs/` to another layout is no such move: there a feature stands in no folder before or after.

use std::path::Path;

use l7r_records::features::archive::size_row::BASELINE;
use l7r_records::features::lookup::{self, At, Feature, Folder, Unit, Which};

use super::super::unfinished::lines;
use super::{commit, must, refs::regenerated, short, spec_files, spec_only};

// A feature the filing moves: its directory's name, and its path before and after.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Move {
    pub(super) name: String,
    from: String,
    into: String,
    // The standalone tasks that go with it, by path.
    tasks: Vec<String>,
}

impl Move {
    // Whether `path` is a file of the feature, in either folder.
    pub(super) fn holds(&self, path: &str) -> bool {
        [&self.from, &self.into].iter().any(|home| {
            path.strip_prefix(home.as_str())
                .is_some_and(|rest| rest.starts_with('/'))
        })
    }

    // Why it waits, as the filing says it.
    pub(super) fn waits(&self, why: &str) -> String {
        format!("the move of {} to {}: {why}", self.from, self.into)
    }
}

// Each feature that stands in one folder in `before` and in the other in `after`.
pub(super) fn of(before: &[Feature], after: &[Feature]) -> Vec<Move> {
    let there = |f: &Feature| after.iter().find(|a| a.name == f.name).cloned();
    before
        .iter()
        .filter_map(|f| Some((f, there(f)?)))
        .filter(|(f, a)| f.folder.is_some() && a.folder.is_some() && f.folder != a.folder)
        .map(|(f, a)| Move {
            name: f.name.clone(),
            from: f.path.clone(),
            into: a.path,
            tasks: Vec::new(),
        })
        .collect()
}

// Every feature the revision `rev` holds.
pub(super) fn held(tree: &Path, rev: &str) -> Result<Vec<Feature>, String> {
    lookup::features(At::Rev(tree, rev), Which::All)
}

// `m`, moved by the filing whose commit is `to`, with the tasks that go with it, for `develop` at `d`, which holds the features `there`;
// `Ok(Err)` why it waits for the promotion.
//
// # Errors
// A git call that fails.
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.move_laid_whole
pub(super) fn ready(
    tree: &Path,
    [d, to]: [&str; 2],
    there: &[Feature],
    m: &Move,
) -> Result<Result<Move, String>, String> {
    let homes = [m.from.clone(), m.into.clone()];
    if !there.iter().any(|f| homes.contains(&f.path)) {
        return Ok(Err(m.waits("develop holds it in neither")));
    }
    let rows = l7r_text::settings_dir::either(BASELINE, |p| spec_files::file(tree, d, p).ok())
        .map_or(String::new(), |(_, text)| text);
    if rows.contains(&format!("\"{}/", m.from)) {
        return Ok(Err(m.waits(&format!("{BASELINE} names a file of it there"))));
    }
    // `to` lacks a commit of `develop` where another filing went there after `staging` was read
    if let Some(newer) = changing(tree, to, d, &homes)?.first() {
        let why = format!("develop changed it meanwhile, in {}", short(&newer.id));
        return Ok(Err(m.waits(&why)));
    }
    let carried = changing(tree, d, to, &homes)?;
    let mut tasks: Vec<String> = carried.iter().flat_map(|c| c.paths.clone()).collect();
    tasks.sort();
    tasks.dedup();
    let lacks = |p: &String| spec_files::file(tree, d, p).is_err();
    let stands = |p: &String| spec_files::file(tree, to, p).is_ok();
    tasks.retain(|p| open_standalone(p) && lacks(p) && stands(p));
    let beside = if tasks.is_empty() {
        Vec::new()
    } else {
        changing(tree, d, to, &tasks)?
    };
    let with_code = [("it", &carried), ("a task it leaves", &beside)]
        .into_iter()
        .find_map(|(what, all)| Some((what, all.iter().find_map(|c| Some((c, c.code()?)))?)));
    if let Some((what, (c, code))) = with_code {
        return Ok(Err(m.waits(&format!(
            "{} ({}) changed {what} together with {code}, and develop lacks that commit",
            short(&c.id),
            c.subject
        ))));
    }
    Ok(Ok(Move { tasks, ..m.clone() }))
}

// Whether `path` is an open standalone task's file.
fn open_standalone(path: &str) -> bool {
    lookup::read(path)
        .is_some_and(|r| matches!(r.unit, Unit::Standalone(_)) && r.folder == Some(Folder::Open))
}

// A commit, and every path it changed.
struct Changing {
    id: String,
    subject: String,
    paths: Vec<String>,
}

impl Changing {
    // Its first path that is no record of the work.
    fn code(&self) -> Option<&String> {
        self.paths.iter().find(|p| !spec_only(p) && !regenerated(p))
    }
}

// The commits of `to` that `from` lacks and that change one of `under`, the newest first: once the first that waits is promoted, so is
// every older one. A merge is passed over, its sides being walked.
fn changing(tree: &Path, from: &str, to: &str, under: &[String]) -> Result<Vec<Changing>, String> {
    let lacking = format!("{from}..{to}");
    let mut args = vec![
        "log",
        "--full-history",
        "--no-merges",
        "--format=%H",
        &lacking,
        "--",
    ];
    args.extend(under.iter().map(String::as_str));
    let commits = must(tree, &args)?;
    if commits.is_empty() {
        return Ok(Vec::new());
    }
    // asked again with no path, for every file of each
    let mut args = vec![
        "log",
        "--no-walk=unsorted",
        "--no-renames",
        "--name-only",
        "--format=%x00%H %s",
    ];
    args.extend(commits.lines());
    let said = must(tree, &args)?;
    let read = |one: &str| {
        let (head, paths) = one.split_once('\n')?;
        let (id, subject) = head.split_once(' ')?;
        Some(Changing {
            id: id.to_owned(),
            subject: subject.to_owned(),
            paths: lines(paths),
        })
    };
    Ok(said.split('\0').filter_map(read).collect())
}

// The tree `of` with each of `moves` made there: the feature in neither folder but as `to` has it, and its
// tasks beside it.
//
// # Errors
// A git call that fails.
pub(super) fn made(tree: &Path, of: &str, to: &str, moves: &[Move]) -> Result<String, String> {
    if moves.is_empty() {
        return Ok(of.to_owned());
    }
    let homes: Vec<[&str; 2]> = moves
        .iter()
        .map(|m| [m.from.as_str(), m.into.as_str()])
        .collect();
    let of = spec_files::moved(tree, of, to, &homes)?;
    let tasks: Vec<String> = moves.iter().flat_map(|m| m.tasks.clone()).collect();
    spec_files::with_files(tree, &of, to, &tasks)
}

// `green`, a snapshot of `staging`, as the merge with `develop` at `now` takes it: each feature that `develop` alone moved, by a filing laid
// while the snapshot was checked, stands in it as `develop` has it. Such a folder holds all the snapshot has of it, since the filing's
// commit held the snapshot, and git would read the two as edits of files the other side moved, and stop. `green` itself where there is no
// such feature; else a commit on it that no branch holds.
//
// # Errors
// A git call that fails.
pub(super) fn before_merge(tree: &Path, green: &str, now: &str) -> Result<String, String> {
    let base = must(tree, &["merge-base", green, now])?;
    let [was, ours, theirs] = [held(tree, &base)?, held(tree, green)?, held(tree, now)?];
    let still = |m: &Move| ours.iter().any(|f| f.path == m.from);
    let moves: Vec<Move> = of(&was, &theirs).into_iter().filter(still).collect();
    if moves.is_empty() {
        return Ok(green.to_owned());
    }
    let own = format!("{green}^{{tree}}");
    let tree_of = made(tree, &own, now, &moves)?;
    commit(tree, &tree_of, &[green], "the features develop moved")
}
