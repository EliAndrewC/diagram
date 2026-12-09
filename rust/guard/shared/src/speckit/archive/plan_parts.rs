//! A feature's OPEN plan rolled over into parts (477 T238): where `plan.md` runs past [`MD_BOUND`], the md-size bar, its oldest
//! open task sections move, whole and in order, to `plan/<nn>-<heading>.md` beside it, and `plan.md` keeps its head, a list of the
//! parts where the sections stood, and its newer sections after the list's end mark, where a filing or a builder appends as before.
//! A later run moves the oldest sections after the end mark into the next parts. WHY: 477's plan.md stood at 40,984 bytes against
//! its 25,108-byte md-size row on 2026-12-09, every section in it an open task's (so `make plan-archive` freed nothing), and every
//! lane batch failed `make done`'s preflight md-size on it (ask:lane-370-stuck-on-rows-naming-no-change).
//!
//! THE PLAN IS NEVER CHANGED BY THE CUT: a part holds whole task sections (a `## ` or `### ` heading led by a task id, to the next
//! such heading of another task), each byte as it stood, after one comment line naming it; [`full`] reads the plan back byte for
//! byte as it stood unsplit. A section's own edits (a builder filling its stub) are made in the part that holds it.
//!
//! WHO READS IT: every reader of the whole plan or of one task's section reads [`full`] (or [`full_with`] at a revision): the plan
//! crate's reads of plan.md (`make plan-section`, `make plan-delta`, `make decide`, the verdict's record, the push at its
//! reference) and the tick's. A writer that takes a section out (the tick's archive) takes it from the file holding it
//! ([`files`]) and then runs [`tidy`], which drops an emptied part from the list.
//!
//! WHO ROLLS IT OVER (477 T328): the writers themselves - `make task-add` before its section goes in ([`write_room`]), a builder's
//! hand-in after its work is applied onto the base, and `make file-staged` before its commit ([`write`]); `make plan-split` by hand.
// GUARD_EDIT_OK: 477 T238 a new operation - the open plan's roll-over into parts, beside the request's split, adding no refusal

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::{io, report::slug, Read, MD_BOUND};
use crate::plan_text::leading_tasks;

/// The plan, feature-relative.
pub const PLAN: &str = "plan.md";
/// Its parts' directory, feature-relative.
pub const DIR: &str = "plan";
/// The line the list of parts opens with, where the moved sections stood.
pub const MARK: &str = "<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->";
/// The line the list ends at: the plan's newer sections follow it.
pub const END: &str =
    "<!-- the open plan's parts end here: a section below it was added since the last split -->";
/// A part's first line opens with this.
const PART: &str = "<!-- Part ";
/// What a split leaves `plan.md` at most, its oldest sections moved until it stands within: half the bar, so filings and the
/// builders' sections have room before the next split (a stub is about 2,500 bytes, 477's of 2026-12-09).
/// PROCESS: GUESS
const KEEP: usize = MD_BOUND / 2;
/// A part's most bytes as written: half the bar, so a builder filling a stub in place (477 T308's and T310's filled sections ran
/// 3,919 and 3,701 bytes, 2026-12-09) leaves the part within the bar.
/// PROCESS: GUESS
const FILL: usize = MD_BOUND / 2;

/// The start of each task's run of sections in `text` from byte `from`: a `## ` or `### ` heading led by a task id other than the
/// heading before it's, outside a code fence.
fn cuts(text: &str, from: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let (mut at, mut fenced, mut last) = (0, false, Vec::new());
    for line in text.split_inclusive('\n') {
        if line.starts_with("```") {
            fenced = !fenced;
        } else if !fenced && at >= from && (line.starts_with("## ") || line.starts_with("### ")) {
            let title = line.trim_start_matches('#').trim();
            let led: Vec<String> = leading_tasks(title)
                .into_iter()
                .map(str::to_owned)
                .collect();
            if !led.is_empty() && led != last {
                out.push(at);
                last = led;
            }
        }
        at += line.len();
    }
    out
}

/// Where the line holding `at` ends, past its newline.
fn line_end(text: &str, at: usize) -> usize {
    text[at..].find('\n').map_or(text.len(), |n| at + n + 1)
}

/// The parts a split plan's `text` lists, feature-relative, in order; none for a plan not split.
#[must_use]
pub fn listed(text: &str) -> Vec<String> {
    let (Some(mark), Some(end)) = (text.find(MARK), text.find(END)) else {
        return Vec::new();
    };
    text[mark..end]
        .lines()
        .filter_map(|l| l.strip_prefix("- `")?.split('`').next())
        .map(str::to_owned)
        .collect()
}

/// A part's sections, its opening comment line and the blank line after it left out.
fn body(part: &str) -> &str {
    if !part.starts_with(PART) {
        return part;
    }
    let rest = part.split_once('\n').map_or("", |(_, r)| r);
    rest.strip_prefix('\n').unwrap_or(rest)
}

/// What follows the list's end in `text`: past the end line and the one blank line a split writes after it.
fn after_end(text: &str, end: usize) -> &str {
    let rest = &text[line_end(text, end)..];
    rest.strip_prefix('\n').unwrap_or(rest)
}

/// The whole plan of a feature directory as it stood unsplit, each file read by `read` (feature-relative, the working tree's or a
/// revision's): `plan.md` itself where it is not split, else its head, every listed part's sections in order and what follows the
/// list's end. A plan that cannot be read is "".
#[must_use]
pub fn full_with(read: Read) -> String {
    let text = read(PLAN).unwrap_or_default();
    let (Some(mark), Some(end)) = (text.find(MARK), text.find(END)) else {
        return text;
    };
    let mut out = text[..mark].to_owned();
    for part in listed(&text) {
        out += body(&read(&part).unwrap_or_default());
    }
    out + after_end(&text, end)
}

/// [`full_with`] reading feature directory `d`'s working tree.
#[must_use]
pub fn full(d: &Path) -> String {
    full_with(&super::files(d))
}

/// Where byte `at` of the whole plan [`full_with`] reads (each file read by `read`) stands (477 T331): its file, feature-relative,
/// and its 1-based line there - plan.md's head, a part's sections below the part's opening line, or plan.md's lines after the
/// list's end. None for a plan not split, where the whole plan is plan.md itself and `at` its own offset.
#[must_use]
pub fn place_with(read: Read, at: usize) -> Option<(String, usize)> {
    let text = read(PLAN)?;
    let (Some(mark), Some(end)) = (text.find(MARK), text.find(END)) else {
        return None;
    };
    let line = |file: &str, offset: usize| file[..offset.min(file.len())].matches('\n').count() + 1;
    if at < mark {
        return Some((PLAN.to_owned(), line(&text, at)));
    }
    let mut start = mark;
    for part in listed(&text) {
        let whole = read(&part).unwrap_or_default();
        let own = body(&whole).len();
        if at < start + own {
            return Some((part, line(&whole, whole.len() - own + at - start)));
        }
        start += own;
    }
    let tail = text.len() - after_end(&text, end).len();
    Some((PLAN.to_owned(), line(&text, tail + at - start)))
}

/// The files a section of feature directory `d`'s plan may stand in: `plan.md`, then each listed part that stands.
#[must_use]
pub fn files(d: &Path) -> Vec<PathBuf> {
    let text = std::fs::read_to_string(d.join(PLAN)).unwrap_or_default();
    std::iter::once(d.join(PLAN))
        .chain(
            listed(&text)
                .into_iter()
                .map(|p| d.join(p))
                .filter(|p| p.is_file()),
        )
        .collect()
}

/// Whether `path` (absolute, or relative from the repository or a directory above `specs/`) names a rolled-over part of a
/// feature's plan, `specs/<feature>/plan/<name>.md` (477 T329): a file a task's section may stand in beside plan.md, read, held and
/// merged as plan.md is.
#[must_use]
pub fn is_part(path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    let n = parts.len();
    n >= 4 && parts[n - 4] == "specs" && parts[n - 2] == DIR && parts[n - 1].ends_with(".md")
}

/// A part's file name's number, none for a name that is no part's.
fn number(path: &str) -> Option<usize> {
    let name = path.rsplit('/').next()?.strip_suffix(".md")?;
    let digits: String = name.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// The split of a plan's `text`: the new plan.md's text and each new part's (its path, feature-relative, and its text); none where
/// `text` stands within [`MD_BOUND`] or holds no task section to move. The oldest sections after the list's end (after the plan's
/// head where it is not split yet) move, whole runs of one task's sections, until plan.md stands within [`KEEP`] or one run is
/// left; they are packed in order, each part within [`FILL`] with its opening line, a run larger than that in a part alone.
#[must_use]
pub fn split(feature: &str, text: &str) -> Option<(String, Vec<(String, String)>)> {
    split_room(feature, text, 0)
}

/// [`split`] where `adding` more bytes would carry `text` past [`MD_BOUND`] (477 T328): a writer about to append that much rolls
/// the plan over first, so what it appends goes into plan.md within the bar.
fn split_room(feature: &str, text: &str, adding: usize) -> Option<(String, Vec<(String, String)>)> {
    if text.len() + adding <= MD_BOUND {
        return None;
    }
    let had = listed(text);
    let last = had.iter().filter_map(|p| number(p)).max().unwrap_or(0);
    let (head, from) = match (text.find(MARK), text.find(END)) {
        (Some(_), Some(end)) => (
            text[..end].to_owned(),
            text.len() - after_end(text, end).len(),
        ),
        _ => {
            let first = *cuts(text, 0).first()?;
            (format!("{}{MARK}\n", &text[..first]), first)
        }
    };
    let starts = cuts(text, from);
    // each run of one task's sections, to the next run's start
    let runs: Vec<&str> = starts
        .iter()
        .zip(starts.iter().skip(1).chain(std::iter::once(&text.len())))
        .map(|(a, b)| &text[*a..*b])
        .collect();
    let lead = &text[from..starts.first().copied().unwrap_or(text.len())];
    let header = |n: usize| {
        format!("{PART}{n} of specs/{feature}/plan.md, its open task sections, whole and in order (477 T238); plan.md lists every part -->\n\n")
    };
    // the runs to move: the oldest, until what stays stands within KEEP, never the last
    let mut stays = text.len();
    let mut take = 0;
    while take + 1 < runs.len() && stays > KEEP {
        stays -= runs[take].len();
        take += 1;
    }
    if take == 0 {
        return None;
    }
    let mut packs: Vec<Vec<&str>> = vec![Vec::new()];
    for run in &runs[..take] {
        let n = last + packs.len();
        let held = &packs[packs.len() - 1];
        let lead_in = if packs.len() == 1 { lead.len() } else { 0 };
        let size = header(n).len()
            + lead_in
            + held.iter().copied().map(str::len).sum::<usize>()
            + run.len();
        if !held.is_empty() && size > FILL {
            packs.push(Vec::new());
        }
        let at = packs.len() - 1;
        packs[at].push(run);
    }
    let mut index = head;
    let mut parts = Vec::new();
    for (k, pack) in packs.iter().enumerate() {
        let n = last + k + 1;
        // named for its first and last task, a stub's heading saying nothing of its task
        let led = |run: &str| {
            let title = run
                .lines()
                .next()
                .unwrap_or("")
                .trim_start_matches('#')
                .trim();
            leading_tasks(title)
                .first()
                .copied()
                .unwrap_or_default()
                .to_owned()
        };
        let (first, last) = (led(pack[0]), led(pack[pack.len() - 1]));
        let ids = if first == last {
            first
        } else {
            format!("{first} to {last}")
        };
        let path = format!("{DIR}/{n:02}-{}.md", slug(&ids));
        let _ = writeln!(index, "- `{path}`");
        // the first part opens with what stood between the list's end and the first moved section, so the order stands
        let lead_in = if k == 0 { lead } else { "" };
        parts.push((path, format!("{}{lead_in}{}", header(n), pack.concat())));
    }
    let kept: String = runs[take..].concat();
    Some((format!("{index}{END}\n\n{kept}"), parts))
}

/// Split feature directory `d`'s plan ([`split`]) where it runs past [`MD_BOUND`], its new parts numbered after any an earlier
/// split wrote: the parts written, feature-relative, none where it stands as it was. The plan and the parts are staged.
///
/// # Errors
/// A plan that cannot be read, or a file that cannot be written.
pub fn write(d: &Path) -> Result<Vec<String>, String> {
    write_room(d, 0)
}

/// [`write`] where `adding` more bytes would carry the plan past [`MD_BOUND`] (477 T328): `make task-add` runs it before its
/// section goes in, so the section lands in plan.md within the bar.
///
/// # Errors
/// As [`write`]'s.
pub fn write_room(d: &Path, adding: usize) -> Result<Vec<String>, String> {
    let at = d.join(PLAN);
    let text = io(&at, std::fs::read_to_string(&at))?;
    let feature = d.file_name().unwrap_or_default().to_string_lossy();
    let Some((plan, parts)) = split_room(&feature, &text, adding) else {
        return Ok(Vec::new());
    };
    let dir = d.join(DIR);
    io(&dir, std::fs::create_dir_all(&dir))?;
    let mut written = Vec::new();
    for (path, body) in parts {
        let part = d.join(&path);
        io(&part, std::fs::write(&part, body))?;
        written.push(path);
    }
    io(&at, std::fs::write(&at, plan))?;
    // staged, so a filing of tracked changes carries the new parts (464 T81's); outside a repository there is nothing to stage
    let _ = super::git(d, &["add", "-A", "--", PLAN, DIR]);
    Ok(written)
}

/// Whether a part's body holds no section: blank, or only the lines the tick's archive leaves where sections moved out.
fn emptied(part: &str) -> bool {
    body(part)
        .lines()
        .all(|l| l.trim().is_empty() || l.starts_with("<!-- plan-archive:"))
}

/// After a writer took sections out of feature directory `d`'s parts: each emptied part removed and dropped from plan.md's list,
/// and the list itself where no part is left; whether anything changed.
///
/// # Errors
/// A plan or part that cannot be written or removed.
pub fn tidy(d: &Path) -> Result<bool, String> {
    let at = d.join(PLAN);
    let Ok(text) = std::fs::read_to_string(&at) else {
        return Ok(false);
    };
    let gone: Vec<String> = listed(&text)
        .into_iter()
        .filter(|p| std::fs::read_to_string(d.join(p)).map_or(true, |t| emptied(&t)))
        .collect();
    if gone.is_empty() {
        return Ok(false);
    }
    for p in &gone {
        let part = d.join(p);
        if part.is_file() {
            io(&part, std::fs::remove_file(&part))?;
        }
    }
    let (Some(mark), Some(end)) = (text.find(MARK), text.find(END)) else {
        return Ok(false);
    };
    let left = listed(&text).len() == gone.len();
    let out = if left {
        format!("{}{}", &text[..mark], after_end(&text, end))
    } else {
        let kept: String = text[mark..end]
            .split_inclusive('\n')
            .filter(|l| !gone.iter().any(|g| l.starts_with(&format!("- `{g}`"))))
            .collect();
        format!("{}{kept}{}", &text[..mark], &text[end..])
    };
    io(&at, std::fs::write(&at, out))?;
    let _ = super::git(d, &["add", "-A", "--", PLAN, DIR]);
    Ok(true)
}

#[cfg(test)]
mod tests;
