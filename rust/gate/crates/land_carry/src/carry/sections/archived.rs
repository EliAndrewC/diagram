// PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.archived_section_wins
// A section one side archived and the other edited: [`super::merged_with`] leaves it out of the merged plan and hands back the open side's
// words, which go into the archive part that holds the section - `specs/open/features/<feature>/archive/plan-done/<n>-...md`, or an older feature's
// `plan-done.md` - so the edit is kept where the section now lives and the merge does not stop for it.
//
// Which side archived it: the one whose commit's archive holds more copies of the heading as a line than the other side's. Counts, since
// a reopened task's second copy can stand beside the older one both sides hold. Equal counts archive nothing.
//
// Two routes ask it. In a work tree, the carry's plan rule (`ruled` in `rust/gate/crates/land_carry/src/carry.rs`) and
// `rust/gate/crates/land_carry/src/pull_archive.rs` ask [`by_section`]. The fast track's merge-tree
// (`rust/gate/crates/land_filing/src/fast_track/spec_files.rs`) asks [`of_commits`], and [`in_tree`] on the tree it writes, after its
// archive parts are settled.
//
// What the part takes: nothing where its copy says what the open side does; the open side's words where its copy is the base's; else both
// sides' changes against the base merged by words ([`words::merged`]). Where those overlap, or the base held no copy, it takes the open
// side's words, the copy that went on changing after the tick froze the part's. The part's own tail (its blank lines, the marker before
// the next section) is kept.

use std::path::Path;

use super::super::words::{self, Prose};
use super::super::{feature_dir, git};
use super::{marker, merged_with, named, same_words, split, unmarked, Carried, Whose};

// The part's `text` with the section `carried` names holding its open words, or `None` where it is unchanged or holds no such section.
//
// # Errors
// A part holding one heading over two different texts.
pub fn into_part(text: &str, carried: &Carried) -> Result<Option<String>, String> {
    let (opening, mut sections) = split(text).map_err(|head| {
        format!(
            "an archive part holds the heading {} twice, over different texts",
            named(&head)
        )
    })?;
    let Some(at) = sections.iter().position(|s| s.0 == carried.head) else {
        return Ok(None);
    };
    let kept = &sections[at].1;
    let open = unmarked(&carried.open);
    if same_words(kept, &open) {
        return Ok(None);
    }
    let said = match &carried.was {
        Some(was) if same_words(kept, was) => open,
        Some(was) => {
            words::merged(&unmarked(was), &unmarked(kept), &open, Prose::Markdown).unwrap_or(open)
        }
        None => open,
    };
    // the part's tail: what follows its last line of words
    let mut end = 0;
    let mut at_line = 0;
    for line in kept.split_inclusive('\n') {
        at_line += line.len();
        if !marker(line) && !line.trim().is_empty() {
            end = at_line;
        }
    }
    let tail = &kept[end..];
    sections[at].1 = format!("{}\n{tail}", said.trim_end());
    let mut out = opening;
    for (_, section) in sections {
        out.push_str(&section);
    }
    Ok(Some(out))
}

// The archive files of the feature directory `dir` (`specs/open/features/<feature>/`), as pathspecs.
fn archive(dir: &str) -> [String; 2] {
    [
        format!("{dir}archive/plan-done"),
        format!("{dir}plan-done.md"),
    ]
}

// `git grep -F -e <head>` with `flags` over `dir`'s archive at `at` (a commit or tree; none: the work tree): its lines, none
// where nothing matches.
fn grep(
    root: &Path,
    at: Option<&str>,
    dir: &str,
    head: &str,
    flags: &str,
) -> Result<String, String> {
    let parts = archive(dir);
    let mut args = vec!["grep", flags, "-F", "-e", head];
    args.extend(at);
    args.extend(["--", parts[0].as_str(), parts[1].as_str()]);
    match git(root, &args)? {
        (0, out) => Ok(out),
        (1, _) => Ok(String::new()),
        (_, out) => Err(format!(
            "git grep in {}'s archive failed: {}",
            at.unwrap_or("the work tree"),
            out.trim()
        )),
    }
}

// The lines of `rev`'s archive of `dir` that may be a section's heading, each trimmed at its end.
fn heads(root: &Path, rev: &str, dir: &str) -> Result<Vec<String>, String> {
    let out = grep(root, Some(rev), dir, "### T", "-h")?;
    Ok(out.lines().map(|l| l.trim_end().to_owned()).collect())
}

// The question [`merged_with`] asks, answered from two commits: did `whose` side archive `head`, its archive holding more copies? Each
// side's archive is read once, at the first question: a plan of many sections asks one for each.
fn asked<'a>(
    root: &'a Path,
    clone: &'a str,
    builder: &'a str,
    dir: &'a str,
) -> impl FnMut(Whose, &str) -> Result<bool, String> + 'a {
    let mut read: Option<[Vec<String>; 2]> = None;
    move |whose, head| {
        let sides = match &mut read {
            Some(sides) => sides,
            none => none.insert([heads(root, clone, dir)?, heads(root, builder, dir)?]),
        };
        let [clone, builder] = sides
            .each_ref()
            .map(|lines| lines.iter().filter(|l| *l == head).count());
        Ok(match whose {
            Whose::Clone => clone > builder,
            Whose::Builder => builder > clone,
        })
    }
}

// The archive file of `dir` at `at` (none: the work tree) holding the heading `head` as a line, the last by name - a part after
// an older feature's `plan-done.md`.
fn holding(
    root: &Path,
    at: Option<&str>,
    dir: &str,
    head: &str,
    read: &dyn Fn(&str) -> Result<String, String>,
) -> Result<String, String> {
    let prefix = at.map(|a| format!("{a}:")).unwrap_or_default();
    let out = grep(root, at, dir, head, "-l")?;
    let mut files: Vec<&str> = out
        .lines()
        .map(|l| l.strip_prefix(&prefix).unwrap_or(l))
        .collect();
    files.sort_by_key(|f| (!f.ends_with("/plan-done.md"), *f));
    for file in files.into_iter().rev() {
        if read(file)?.lines().any(|l| l.trim_end() == head) {
            return Ok(file.to_owned());
        }
    }
    Err(format!(
        "the section {} is archived, but no archive part in the tree holds it",
        named(head)
    ))
}

// The plan file `path` merged by section from `sides` (the base, the clone's, the builder's) in the working tree `root`. The clone's
// commit `clone` and the builder's `builder` are asked which archived a section, and each section one archived is carried into its part
// there and that part staged.
//
// # Errors
// The rule's stop, a git call that fails, or an archived section whose part the tree lacks.
pub fn by_section(
    root: &Path,
    path: &str,
    clone: &str,
    builder: &str,
    sides: [&str; 3],
) -> Result<String, String> {
    let dir = feature_dir(path);
    let (text, carried) = merged_with(
        sides[0],
        sides[1],
        sides[2],
        &mut asked(root, clone, builder, &dir),
    )?;
    let read =
        |file: &str| std::fs::read_to_string(root.join(file)).map_err(super::super::super::io);
    for one in &carried {
        let part = holding(root, None, &dir, &one.head, &read)?;
        if let Some(now) = into_part(&read(&part)?, one)? {
            std::fs::write(root.join(&part), now).map_err(super::super::super::io)?;
            git(root, &["add", "--", &part])?;
        }
    }
    Ok(text)
}

// [`merged_with`] on the plan file `path`'s three texts (the base, the clone's, the builder's), the commits `clone` and
// `builder` asked which archived a section - for [`in_tree`] to carry after.
//
// # Errors
// The rule's stop, or a git call that fails.
pub fn of_commits(
    root: &Path,
    path: &str,
    clone: &str,
    builder: &str,
    sides: [&str; 3],
) -> Result<(String, Vec<Carried>), String> {
    let dir = feature_dir(path);
    let merged = merged_with(
        sides[0],
        sides[1],
        sides[2],
        &mut asked(root, clone, builder, &dir),
    );
    merged
}

// Each of `carried` (the sections a merge of the plan file `path` archived) into its part in the tree `of`: each part changed,
// `(mode, path, text)`, for the caller to write into its tree.
//
// # Errors
// A git call that fails, or an archived section whose part the tree lacks.
pub fn in_tree(
    root: &Path,
    of: &str,
    path: &str,
    carried: &[Carried],
) -> Result<Vec<(String, String, String)>, String> {
    let dir = feature_dir(path);
    let mut changed: Vec<(String, String, String)> = Vec::new();
    for one in carried {
        let text = |file: &str| -> Result<String, String> {
            match changed.iter().find(|c| c.1 == file) {
                Some(c) => Ok(c.2.clone()),
                None => Ok(git(root, &["show", &format!("{of}:{file}")])?.1),
            }
        };
        let part = holding(root, Some(of), &dir, &one.head, &text)?;
        let Some(now) = into_part(&text(&part)?, one)? else {
            continue;
        };
        if let Some(c) = changed.iter_mut().find(|c| c.1 == part) {
            c.2 = now;
        } else {
            let entry = git(root, &["ls-tree", of, "--", &part])?.1;
            let mode = entry.split(' ').next().unwrap_or("100644").to_owned();
            changed.push((mode, part, now));
        }
    }
    Ok(changed)
}

#[cfg(test)]
mod tests;
