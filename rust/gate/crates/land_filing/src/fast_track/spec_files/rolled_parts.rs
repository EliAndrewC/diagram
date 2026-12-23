// The promotion's side of `carry/rolled.rs`: where one side rolled a tasks.md box over into a part and the other edited the box, the
// edit is carried into the part of the merged tree that holds it. Here the parts are read from commits.

use std::path::Path;

use super::super::super::carry::rolled::{self, laid, Moved};
use super::super::super::carry::{spec_file, tasks_union};
use super::super::super::unfinished::{git, lines};
use super::file;

// Each rolled-over part beside the tasks.md at `path` in commit `at`: its path, mode and text; none for any other path.
fn parts(tree: &Path, at: &str, path: &str) -> Result<Vec<(String, String, String)>, String> {
    let Some(dir) = path
        .strip_suffix("tasks.md")
        .filter(|_| spec_file(path, "tasks.md"))
    else {
        return Ok(Vec::new());
    };
    let (_, named) = git(
        tree,
        &[
            "ls-tree",
            "-r",
            "--name-only",
            at,
            "--",
            &format!("{dir}tasks/"),
        ],
    )?;
    let mut out = Vec::new();
    for p in lines(&named) {
        let (mode, text) = file(tree, at, &p)?;
        out.push((p, mode, text));
    }
    Ok(out)
}

// The texts of the parts beside the tasks.md at `path` in each of `sides`' commits, each side's joined.
pub(super) fn joined(tree: &Path, sides: (&str, &str), path: &str) -> Result<[String; 2], String> {
    let text = |at| -> Result<String, String> {
        Ok(parts(tree, at, path)?
            .into_iter()
            .map(|(_, _, t)| t)
            .collect())
    };
    Ok([text(sides.0)?, text(sides.1)?])
}

// Each part of the merged tree `of` that a `(tasks.md path, edit)` of `moved` is laid into, `(mode, path, text)` - or the part and
// why not.
pub(super) fn carried(
    tree: &Path,
    of: &str,
    moved: &[(String, Moved)],
) -> Result<Vec<(String, String, String)>, String> {
    let mut out: Vec<(String, String, String)> = Vec::new();
    for (path, m) in moved {
        for (p, mode, text) in parts(tree, of, path)? {
            let text = out.iter().find(|f| f.1 == p).map_or(text, |f| f.2.clone());
            if let Some(new) = laid(&text, m).map_err(|why| format!("{p} ({why})"))? {
                out.retain(|f| f.1 != p);
                out.push((mode, p, new));
                break;
            }
        }
    }
    Ok(out)
}

// The tree `of`, which git merged from `sides` with no conflict, with the rolled boxes put right. git's text merge can lay an edit's
// lines under another box, where one side rolled the edited box over into a part. Each `specs/*/tasks.md` both sides changed in which
// that happened is merged again by the union of the sides with the box put back ([`rolled::unrolled`]), and the edit is laid in the
// part. `base` is the merge's base where given, else the sides' merge base.
pub(super) fn clean(
    tree: &Path,
    base: Option<&str>,
    sides: [&str; 2],
    of: &str,
) -> Result<String, String> {
    let base = match base {
        Some(b) => b.to_owned(),
        None => git(tree, &["merge-base", sides[0], sides[1]])?
            .1
            .trim()
            .to_owned(),
    };
    let (mut files, mut moved) = (Vec::new(), Vec::new());
    for path in super::both_changed(tree, sides, of)? {
        let Ok((_, was)) = file(tree, &base, &path) else {
            continue;
        };
        let [(mode, ours), (_, theirs)] =
            [file(tree, sides[0], &path)?, file(tree, sides[1], &path)?];
        let parts = joined(tree, (sides[0], sides[1]), &path)?;
        let (un, boxes) = rolled::unrolled([&was, &ours, &theirs], [&parts[0], &parts[1]]);
        if boxes.is_empty() {
            continue;
        }
        let text =
            tasks_union(tree, &un[0], &un[1], &un[2]).map_err(|why| format!("{path} ({why})"))?;
        moved.extend(boxes.into_iter().map(|m| (path.clone(), m)));
        files.push((mode, path, text));
    }
    if files.is_empty() {
        return Ok(of.to_owned());
    }
    let of = super::written(tree, of, &files, &[])?;
    let into = carried(tree, &of, &moved)?;
    super::written(tree, &of, &into, &[])
}

#[cfg(test)]
mod tests;
