// A process decision's `history.md` rolled over at the md-size bar: past it, its oldest entries (each a `## ` heading with its bullets)
// move whole, in the file's own order, into the next `history/<nn>.md` beside it, and `history.md` keeps the newest. Every reader of a
// history reads the parts before the file (`process_idents/history.rs` of the gate), so nothing in it names them.
//
// WHO ROLLS IT OVER: the two writers onto `staging`, the hand-in and `make file-staged`, each on the commit `staging` takes ([`write`]). A
// builder's own copy past the bar is not refused (`check md-size`): the edit is always the same, and two trees that each made it would
// name two parts alike.

use std::path::Path;

use super::{io, stage_parts, stage_paths, MD_BOUND};

// The file, and its parts' directory beside it.
pub const FILE: &str = "history.md";
pub const DIR: &str = "history";
// The most bytes a history keeps once rolled over, so that the next entries do not roll it over again at once: half the bar.
// PROCESS: GUESS
const KEPT: usize = MD_BOUND / 2;

// The decision's directory that `path`, from the root, is the history of: `docs/process/<IDENT>`.
#[must_use]
pub fn ident_dir(path: &str) -> Option<&str> {
    let dir = path.strip_suffix(FILE)?.strip_suffix('/')?;
    let ident = dir.strip_prefix("docs/process/")?;
    (!ident.contains('/')).then_some(dir)
}

// `text` less its oldest entries, and those entries packed into parts of at most the bar; none where it stands within the bar or
// holds one entry. The newest entry stays, and one longer than the bar stays with all after it, since no part could hold it.
fn split(text: &str) -> Option<(String, Vec<String>)> {
    if text.len() <= MD_BOUND {
        return None;
    }
    let mut cuts: Vec<usize> = text.match_indices("\n## ").map(|(at, _)| at + 1).collect();
    if text.starts_with("## ") {
        cuts.insert(0, 0);
    }
    let head = *cuts.first()?;
    let (mut parts, mut from) = (vec![String::new()], head);
    for next in cuts.into_iter().skip(1) {
        let entry = format!("{}\n", text[from..next].trim_end());
        if head + text.len() - from <= KEPT || entry.len() > MD_BOUND {
            break;
        }
        // an entry is parted from the one before it by a blank line
        let last = parts.last_mut()?;
        if last.is_empty() {
            *last = entry;
        } else if last.len() + 1 + entry.len() <= MD_BOUND {
            last.push('\n');
            last.push_str(&entry);
        } else {
            parts.push(entry);
        }
        from = next;
    }
    (from > head).then(|| (format!("{}{}", &text[..head], &text[from..]), parts))
}

// The history of the decision's directory `d` rolled over where it stands past the bar, the file and its new parts staged: the parts
// written, from `d`; none where nothing moved.
//
// # Errors
// A file that cannot be read or written, or a `git add` that fails (a held index lock).
// PROCESS: MARKDOWN_SIZE_CAPPED.one_writer_rolls
pub fn write(d: &Path) -> Result<Vec<String>, String> {
    let (at, dir) = (d.join(FILE), d.join(DIR));
    let text = io(&at, std::fs::read_to_string(&at))?;
    let Some((kept, parts)) = split(&text) else {
        return Ok(Vec::new());
    };
    io(&dir, std::fs::create_dir_all(&dir))?;
    let number = |name: &str| name.strip_suffix(".md")?.parse::<usize>().ok();
    let last = io(&dir, std::fs::read_dir(&dir))?
        .flatten()
        .filter_map(|e| number(&e.file_name().to_string_lossy()))
        .max()
        .unwrap_or(0);
    let mut written = Vec::new();
    for (n, part) in parts.iter().enumerate() {
        let name = format!("{DIR}/{:02}.md", last + 1 + n);
        io(&d.join(&name), std::fs::write(d.join(&name), part))?;
        written.push(name);
    }
    // staged before the file is cut: refused the index, they are removed and the history stands whole (S1237)
    stage_parts(d, &written)?;
    io(&at, std::fs::write(&at, kept))?;
    stage_paths(d, &[FILE])?;
    Ok(written)
}

// [`write`] in `tree` for each history among `paths`, from its root, that stands there: a line for each rolled over.
//
// # Errors
// As [`write`].
pub fn rolled<'a>(
    tree: &Path,
    paths: impl Iterator<Item = &'a str>,
) -> Result<Vec<String>, String> {
    let mut said = Vec::new();
    for dir in paths
        .filter(|p| tree.join(p).is_file())
        .filter_map(ident_dir)
    {
        let parts = write(&tree.join(dir))?;
        if !parts.is_empty() {
            let named: Vec<String> = parts.iter().map(|p| format!("{dir}/{p}")).collect();
            said.push(format!(
                "{dir}/{FILE} was past the {MD_BOUND}-byte md-size bar, so it rolled over: its oldest entries moved whole into {}",
                named.join(", ")
            ));
        }
    }
    Ok(said)
}

#[cfg(test)]
mod tests;
