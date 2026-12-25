// A filing that only adds, laid as an addition. Where a filing's change conflicts on its way onto `develop`, what it adds - an open
// task, its plan sections, its queue lines, its words at the end of request.md - is put into `develop`'s own copy of each file, a task
// and its sections after the last of a lower number. Without this, a new task would wait for the next promotion whenever `staging` had
// archived a plan section that `develop` still holds open, or `develop` lacked the queue.txt, and a red `staging` can hold that
// promotion up for hours.
//
// Only an addition is laid so ([`laid`]). Each feature's tasks and plan are read whole at both ends, parts and archive as one, so a box
// or section that a roll-over moved is no change, and it stays where `develop` has it till the promotion. The filing waits where it
// changes or takes away a task line, section, queue line or word that stands, touches any other file of a standing feature, or removes
// a line of a file outside `specs/`.
//
// The promotion after it ([`both`]) then meets a `develop` that holds a box, a queue line or words the snapshot lacks, beside the
// snapshot's own. `spec_files.rs` merges those files by putting what one side only added into the other's. For a tasks.md this comes
// before the merge that keeps both sides' lines, which can lay a new box between a box the snapshot ticked in place and that box's own
// `research:` line.
//
// This is a stopgap: once every task is a file of its own nothing here is needed, and the file goes with its two calls
// (`fast_track.rs`'s `filed`, `spec_files.rs`'s `ruled`) and its tests.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_base::plan_text::leading_task;
use l7r_records::features::archive::{self, PLAN_DONE};
use l7r_records::features::tasks::{all_text_at, id_key, line_id};

use super::super::carry::pick::open_plan_at;
use super::super::carry::{feature_dir, once, plan_file, tasks_md};
use super::super::unfinished::git;
use super::{commit, must, spec_files};

// Whether `path` is a file whose additions stand at its end: a feature's queue.txt or request.md.
pub(super) fn ends(path: &str) -> bool {
    path.starts_with("specs/") && (path.ends_with("/queue.txt") || path.ends_with("/request.md"))
}

// The tree of `develop`'s tip `d` with what `tip`..`to` adds laid into it (the file's opening comment), or why it is no addition.
// PROCESS: FILING_STRAIGHT_TO_DEVELOP.conflict_laid_as_addition
pub(super) fn laid(tree: &Path, tip: &str, d: &str, to: &str) -> Result<String, String> {
    let changed = |path: &str| format!("{path} (what stands there is changed)");
    let stat = must(tree, &["diff", "--no-renames", "--numstat", tip, to])?;
    let mut own: Vec<String> = Vec::new();
    for line in stat.lines() {
        let mut f = line.splitn(3, '\t').skip(1);
        let (removed, path) = (f.next().unwrap_or_default(), f.next().unwrap_or_default());
        // a file of a feature that stands; a new feature's files are all new, so they are laid as any other file is
        let stands = path.starts_with("specs/")
            && !must(tree, &["ls-tree", tip, "--", &feature_dir(path)])?.is_empty();
        if stands {
            own.push(path.to_owned());
        } else if removed != "0" {
            return Err(changed(path));
        }
    }
    // every other file by git's own merge, the filing without its features' files
    let rest = spec_files::as_at(tree, to, tip, &own)?;
    let rest = commit(
        tree,
        &rest,
        &[tip],
        "file-staged: the filing beside its features' files",
    )?;
    let of = spec_files::merged(tree, Some(tip), d, &rest)??;
    let mut files = Vec::new();
    let mut dirs: BTreeSet<String> = BTreeSet::new();
    for path in own {
        let dir = feature_dir(&path);
        let rel = &path[dir.len()..];
        if ends(&path) {
            let text = |at: &str| spec_files::file(tree, at, &path).map(|(_, text)| text);
            let filed = text(to)?;
            let tail = added_at_end(&text(tip).unwrap_or_default(), &filed)
                .ok_or_else(|| changed(&path))?
                .to_owned();
            // a queue develop lacks opens with the comment lines that say how one is written
            let onto = text(d).or_else(|why| {
                let comments = filed.split_inclusive('\n').filter(|l| l.starts_with('#'));
                rel.ends_with(".txt").then(|| comments.collect()).ok_or(why)
            })?;
            files.push((
                "100644".to_owned(),
                path.clone(),
                with_tail(&path, &onto, &tail),
            ));
        } else if tasks_md(&path)
            || plan_file(&path)
            || rel.starts_with("archive/")
            || rel.ends_with("-done.md")
        {
            dirs.insert(dir);
        } else {
            return Err(changed(&path));
        }
    }
    for dir in dirs {
        files.extend(feature(tree, [tip, d, to], &dir).map_err(|why| format!("{dir} ({why})"))?);
    }
    spec_files::written(tree, &of, &files, &[])
}

// What `now` adds after the whole of `was`, none where it changes `was`.
fn added_at_end<'a>(was: &str, now: &'a str) -> Option<&'a str> {
    let was = was.trim_end();
    now.strip_prefix(was)
        .filter(|rest| was.is_empty() || rest.trim().is_empty() || rest.starts_with('\n'))
}

// `onto` with each piece of `tail` it lacks at its end: a line of a queue, a `## ` section of a request.
fn with_tail(path: &str, onto: &str, tail: &str) -> String {
    let queue = path.ends_with(".txt");
    let mut pieces: Vec<String> = Vec::new();
    for line in tail.split_inclusive('\n') {
        match pieces.last_mut() {
            Some(last) if !queue && !line.starts_with("## ") => last.push_str(line),
            _ => pieces.push(line.to_owned()),
        }
    }
    let mut out = onto.trim_end().to_owned() + "\n";
    for piece in pieces.iter().map(|p| p.trim()).filter(|p| !p.is_empty()) {
        if !format!("\n{out}").contains(&format!("\n{piece}\n")) {
            let gap = if queue { "" } else { "\n" };
            out = format!("{out}{gap}{piece}\n");
        }
    }
    out
}

// A queue.txt, request.md or tasks.md two sides changed, where one of them only added to it: the other's text with the additions it
// lacks; none for any other file, and where both changed what stands.
pub fn both(path: &str, [base, ours, theirs]: [&str; 3]) -> Option<String> {
    let onto = |a: &str, b: &str| {
        if tasks_md(path) {
            with_boxes(base, a, b)
        } else {
            added_at_end(base, b).map(|tail| with_tail(path, a, tail))
        }
    };
    let ruled = ends(path) || tasks_md(path);
    ruled.then(|| onto(ours, theirs).or_else(|| onto(theirs, ours)))?
}

// `onto` with each open box `with` adds to `base` put in; none where `with` does more than add boxes `onto` has no task for.
fn with_boxes(base: &str, onto: &str, with: &str) -> Option<String> {
    let mut units = once::units(onto);
    let has = |id: &str| units.iter().filter_map(|u| line_id(u)).any(|i| i == id);
    let boxes = added(&once::units(base), once::units(with))?;
    if !boxes
        .iter()
        .all(|b| open_box(b) && !line_id(b).is_some_and(has))
    {
        return None;
    }
    for b in boxes {
        put_in(&mut units, b, line_id);
    }
    Some(units.concat())
}

fn open_box(unit: &str) -> bool {
    line_id(unit).is_some() && unit.starts_with("- [ ] ")
}

// `text`'s sections: what stands before the first `### T<n>` heading, then each such heading with everything down to the next.
fn sections(text: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    for line in text.split_inclusive('\n') {
        if section_id(line).is_some() {
            out.push(String::new());
        }
        let at = out.len() - 1;
        out[at].push_str(line);
    }
    out
}

fn section_id(unit: &str) -> Option<&str> {
    leading_task(unit.lines().next()?.strip_prefix("### ")?)
}

// A unit's words: its comment lines (a split's list, an archive's markers) and the blank space around it aside.
fn words(unit: &str) -> String {
    let lines = unit.lines().filter(|l| !l.starts_with("<!--"));
    lines.collect::<Vec<_>>().join("\n").trim().to_owned()
}

// The units of `now` that `was` lacks, or none where a unit of `was` is not in `now`.
fn added(was: &[String], now: Vec<String>) -> Option<Vec<String>> {
    let mut left: Vec<String> = now.into_iter().filter(|u| !words(u).is_empty()).collect();
    for unit in was.iter().filter(|u| !words(u).is_empty()) {
        let at = left.iter().position(|u| words(u) == words(unit))?;
        left.remove(at);
    }
    Some(left)
}

// A task id's place among others: its number, then its letter.
fn place(id: &str) -> (u64, String) {
    let id = id_key(id);
    let digits: String = id[1..].chars().take_while(char::is_ascii_digit).collect();
    (digits.parse().unwrap_or(u64::MAX), id)
}

// `units` with `unit` after the last of a lower number, else before the first that has one, else before the first box, else at the
// end; `id_of` a unit's task id. Where it now stands: past the first unit in a plan, whose first is what stands before its sections.
pub(super) fn put_in(
    units: &mut Vec<String>,
    unit: String,
    id_of: fn(&str) -> Option<&str>,
) -> usize {
    let own = id_of(&unit).map(place);
    let lower = |u: &String| id_of(u).is_some_and(|id| Some(place(id)) <= own);
    let at = units
        .iter()
        .rposition(lower)
        .map(|i| i + 1)
        .or_else(|| units.iter().position(|u| id_of(u).is_some()))
        .or_else(|| units.iter().position(|u| u.starts_with("- [")))
        .unwrap_or(units.len());
    units.insert(at, unit);
    at
}

// `dir`'s tasks.md and plan.md as `d` holds them with the tasks `tip`..`to` files and their plan sections put in, or why that change
// is more than those.
fn feature(
    tree: &Path,
    [tip, d, to]: [&str; 3],
    dir: &str,
) -> Result<Vec<(String, String, String)>, String> {
    // the feature's name read from its directory, in either layout of `specs/`
    let name = l7r_gate_core::spec_dir::feature_of(dir).map_or("", |(n, _)| n);
    let first = |unit: &str| unit.lines().next().unwrap_or_default().to_owned();
    let tasks = |at: &str| once::units(&all_text_at(tree, at, name));
    let boxes = added(&tasks(tip), tasks(to)).ok_or("a task that stands is changed")?;
    if let Some(b) = boxes.iter().find(|b| !open_box(b)) {
        return Err(format!("it adds `{}`, no open task", first(b)));
    }
    let plan = |at: &str| {
        let read = |rel: &str| {
            let (rc, text) = git(tree, &["show", &format!("{at}:{dir}{rel}")]).ok()?;
            (rc == 0).then_some(text)
        };
        let mut all = sections(&open_plan_at(tree, at, dir));
        all.extend(sections(&archive::text(&read, PLAN_DONE)));
        all
    };
    let stubs = added(&plan(tip), plan(to)).ok_or("a plan section that stands is changed")?;
    let filed: BTreeSet<&str> = boxes.iter().filter_map(|b| line_id(b)).collect();
    if let Some(u) = stubs
        .iter()
        .find(|u| !section_id(u).is_some_and(|id| filed.contains(id)))
    {
        return Err(format!("it adds `{}`, of no task it files", first(u)));
    }
    let mut files = Vec::new();
    if !boxes.is_empty() {
        let (mode, text) = spec_files::file(tree, d, &format!("{dir}tasks.md"))?;
        let mut units = once::units(&text);
        for b in boxes {
            put_in(&mut units, b, line_id);
        }
        files.push((mode, format!("{dir}tasks.md"), units.concat()));
    }
    if !stubs.is_empty() {
        let (mode, text) = spec_files::file(tree, d, &format!("{dir}plan.md"))?;
        let mut units = sections(&text);
        for u in stubs {
            let at = put_in(&mut units, format!("{}\n\n", u.trim_end()), section_id);
            // a blank line before it
            if !units[at - 1].ends_with("\n\n") {
                units[at - 1].push('\n');
            }
        }
        files.push((mode, format!("{dir}plan.md"), units.concat()));
    }
    Ok(files)
}
