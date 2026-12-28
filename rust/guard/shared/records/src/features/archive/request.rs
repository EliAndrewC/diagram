// A feature's `request.md` cut into parts: where the GM's words run past [`MD_BOUND`], the md-size bar, its dated `## `
// sections move, whole and in order, to `request/<nn>-<heading>.md` beside it, each part within the bar, and `request.md`
// becomes the index - its title, a note opening "Load this file when:", each part with its sections' headings, and the index's
// end mark, after which the session appends as before. A later run moves what was appended since into the next parts. A request
// grows with every amendment, and past the bar md-size refuses `make quick` and every lane gate's push-checks.
//
// THE GM'S WORDS ARE NEVER CUT: a part holds whole `## ` sections only (a `### ` stays with its section, a `## ` inside a code
// fence is no section), each byte as it stood; a part opens with one comment line naming it. A single section past the bar
// stands in a part of its own, over it.
//
// WHO READS IT: [`full`] (and [`full_with`]) gives the whole request as it stood before the split - the index's head, every
// part's sections in order, then what follows the index's end - for the plan lint's GM-quote rules, the plan review bundle and
// the round arbiter's bundle; the agents `spec-amend`, `spec-fidelity-verify`, `spec-cycle` and `escalation-check` read the part the
// index names.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::{io, report::slug, MD_BOUND};

// The request, feature-relative.
pub const REQUEST: &str = "request.md";
// Its parts' directory, feature-relative.
pub const DIR: &str = "request";
// The line a split request's index opens its own text with.
pub const MARK: &str =
    "<!-- request split into request/ (477 T294): the GM's words, whole dated sections, in the parts listed below -->";
// The line the index ends at: what follows it was appended since the last split, after every part.
pub const END: &str =
    "<!-- the index ends here: a section below it was added since the last split and follows every part -->";
// A part's first line opens with this.
const PART: &str = "<!-- Part ";

// `text`'s head (before its first `## ` section) and its `## ` sections, each to the next; a `## ` line inside a code fence opens
// no section.
fn sections(text: &str) -> (&str, Vec<&str>) {
    let mut starts = Vec::new();
    let (mut at, mut fenced) = (0, false);
    for line in text.split_inclusive('\n') {
        if line.starts_with("```") {
            fenced = !fenced;
        } else if !fenced && line.starts_with("## ") {
            starts.push(at);
        }
        at += line.len();
    }
    let head = &text[..starts.first().copied().unwrap_or(text.len())];
    starts.push(text.len());
    (head, starts.windows(2).map(|w| &text[w[0]..w[1]]).collect())
}

// A part's file name's number, none for a name that is no part's.
fn number(name: &str) -> Option<usize> {
    let stem = name.strip_suffix(".md")?;
    let digits: String = stem.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

// Feature directory `d`'s request parts, in their numbers' order.
#[must_use]
pub fn parts(d: &Path) -> Vec<PathBuf> {
    let mut found: Vec<(usize, PathBuf)> = std::fs::read_dir(d.join(DIR))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some((number(&e.file_name().to_string_lossy())?, e.path())))
        .collect();
    found.sort();
    found.into_iter().map(|(_, p)| p).collect()
}

// A part's sections, its opening comment line and the blank line after it left out.
fn body(part: &str) -> &str {
    if !part.starts_with(PART) {
        return part;
    }
    let rest = part.split_once('\n').map_or("", |(_, r)| r);
    rest.strip_prefix('\n').unwrap_or(rest)
}

// Where the line holding `at` ends, past its newline.
fn line_end(text: &str, at: usize) -> usize {
    text[at..].find('\n').map_or(text.len(), |n| at + n + 1)
}

// The whole request of feature directory `d` as it stood unsplit, each file read by `read`: `request.md` itself where it has no
// parts, else its head, every part's sections in order and what follows the index's end. A session may write a part by hand and only
// name it in a sentence, with no index (529's): then every part follows the whole of `request.md`.
// PROCESS: MARKDOWN_SIZE_CAPPED.units_moved_whole
pub fn full_with(d: &Path, read: impl Fn(&Path) -> String) -> String {
    let text = read(&d.join(REQUEST));
    let (Some(mark), Some(end)) = (text.find(MARK), text.find(END)) else {
        return parts(d).iter().fold(text, |whole, part| {
            format!("{}\n\n{}\n", whole.trim_end(), body(&read(part)).trim_end())
        });
    };
    let mut out = text[..mark].to_owned();
    for part in parts(d) {
        out += body(&read(&part));
    }
    out + &text[line_end(&text, end)..]
}

// [`full_with`] reading the working tree, a file that cannot be read as empty.
#[must_use]
pub fn full(d: &Path) -> String {
    full_with(d, |p| std::fs::read_to_string(p).unwrap_or_default())
}

// The note a request's first split opens its index with, after its title.
fn note(feature: &str) -> String {
    let number = feature.split('-').next().unwrap_or(feature);
    format!(
        "{MARK}\n\nLoad this file when: you need feature {number}'s request - the GM's words verbatim, the request and every \
amendment - or are sent to one of its sections. Past the md-size bar ({MD_BOUND} bytes) its dated sections moved, whole and in order, \
to the parts below (`make request-split`, 477 T294); a section added since stands after the index's end. Read the part whose headings \
hold the section you need; a reader of the whole request reads every part in order, then what follows the index. A part is his \
writing: never edit one.\n\n"
    )
}

// The split of a request's `text` whose parts so far run to number `last`: the index's text and each new part's (its path,
// feature-relative, and its text); none where `text` stands within [`MD_BOUND`] or holds no `## ` section to move. Sections are
// packed in order, whole, each part within [`MD_BOUND`] with its opening line; one larger than that stands in a part alone.
// PROCESS: MARKDOWN_SIZE_CAPPED.units_moved_whole
#[must_use]
pub fn split(feature: &str, text: &str, last: usize) -> Option<(String, Vec<(String, String)>)> {
    if text.len() <= MD_BOUND {
        return None;
    }
    let (mut index, moved) = if let (Some(_), Some(end)) = (text.find(MARK), text.find(END)) {
        (text[..end].to_owned(), &text[line_end(text, end)..])
    } else {
        let (head, _) = sections(text);
        (format!("{head}{}", note(feature)), &text[head.len()..])
    };
    let (lead, secs) = sections(moved);
    if secs.is_empty() {
        return None;
    }
    let header = |n: usize| {
        format!("{PART}{n} of feature {feature}'s request.md, the GM's words verbatim, whole dated sections (477 T294); the index there lists every part -->\n\n")
    };
    // the run of sections each part holds, the first part opening with what stood before the first section
    let mut runs: Vec<Vec<&str>> = vec![Vec::new()];
    for s in secs {
        let n = last + runs.len();
        let held = &runs[runs.len() - 1];
        let lead_in = if runs.len() == 1 { lead.len() } else { 0 };
        let size =
            header(n).len() + lead_in + held.iter().copied().map(str::len).sum::<usize>() + s.len();
        if !held.is_empty() && size > MD_BOUND {
            runs.push(Vec::new());
        }
        let at = runs.len() - 1;
        runs[at].push(s);
    }
    let mut parts = Vec::new();
    for (k, run) in runs.iter().enumerate() {
        let n = last + k + 1;
        let path = format!(
            "{DIR}/{n:02}-{}.md",
            slug(run[0].lines().next().unwrap_or(""))
        );
        let lead_in = if k == 0 { lead } else { "" };
        let text = format!("{}{lead_in}{}", header(n), run.concat());
        let _ = writeln!(index, "- `{path}` ({} bytes)", text.len());
        for s in run {
            let _ = writeln!(
                index,
                "  - {}",
                s.lines().next().unwrap_or("").trim_start_matches("## ")
            );
        }
        parts.push((path, text));
    }
    let _ = writeln!(index, "\n{END}");
    Some((index, parts))
}

// Split feature directory `d`'s request ([`split`]) where it runs past [`MD_BOUND`], its new parts numbered after any an earlier
// split wrote: the parts written, feature-relative, none where it stands as it was.
//
// # Errors
// A request that cannot be read, a file that cannot be written, or a `git add` that fails (a held index lock).
pub fn write(d: &Path) -> Result<Vec<String>, String> {
    let at = d.join(REQUEST);
    let text = io(&at, std::fs::read_to_string(&at))?;
    let feature = d.file_name().unwrap_or_default().to_string_lossy();
    let last = parts(d)
        .last()
        .and_then(|p| number(&p.file_name().unwrap_or_default().to_string_lossy()))
        .unwrap_or(0);
    let Some((index, parts)) = split(&feature, &text, last) else {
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
    // staged, so that a filing of tracked changes carries the new parts
    super::stage_parts(d, &written)?;
    io(&at, std::fs::write(&at, index))?;
    super::stage_paths(d, &[REQUEST, DIR])?;
    Ok(written)
}

#[cfg(test)]
mod tests;
