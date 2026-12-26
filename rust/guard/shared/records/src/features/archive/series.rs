// A feature's open file rolled over into parts: where the file (plan.md or tasks.md) runs past [`MD_BOUND`], the md-size bar, its
// oldest units - a plan's task sections ([`super::plan_parts`]), a backfill's lines ([`super::backfill_parts`]) - move, whole
// and in order, to `<dir>/<nn>-<first>-to-<last>.md` beside it. The file keeps its head, a list of the parts where the units stood,
// and its newer units after the list's end mark, where a filing appends as before. A later run moves the oldest units after the end
// mark into the next parts. A series may carry a second inside its file's head ([`Series::head`]: the plan's decisions), read back
// first and rolled where the first leaves the file past the bar.
//
// THE CUT CHANGES NO UNIT: a part holds whole units, each byte as it stood, after one comment line naming it, and
// [`Series::full_with`] reads the file back byte for byte as it stood unsplit. A unit's own edits are made in the part that holds
// it.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use super::{io, report::slug, Read, MD_BOUND};
use l7r_os::plan_text::leading_tasks;

// A part's first line opens with this.
const PART: &str = "<!-- Part ";
// What a split leaves the file at most, its oldest units moved until it stands within: half the bar, a guess, so filings and the builders'
// sections have room before the next split (a plan stub is about 2,500 bytes).
// PROCESS: MARKDOWN_SIZE_CAPPED.units_moved_whole
pub(super) const KEEP: usize = MD_BOUND / 2;
// A part's most bytes as written: half the bar, a guess, so a builder filling a stub in place (a filled section runs to about 3,900 bytes)
// leaves the part within the bar.
// PROCESS: MARKDOWN_SIZE_CAPPED.units_moved_whole
pub(super) const FILL: usize = MD_BOUND / 2;

// One rolling file of a feature directory and how it rolls over.
pub struct Series {
    // The file, feature-relative.
    pub file: &'static str,
    // Its parts' directory, feature-relative.
    pub dir: &'static str,
    // The line the list of parts opens with, where the moved units stood.
    pub mark: &'static str,
    // The line the list ends at: the newer units follow it.
    pub end: &'static str,
    // What a part holds, in its opening line ("its open task sections").
    pub holds: &'static str,
    // The task that rolls the file over, in a part's opening line.
    pub task: &'static str,
    // The start of each unit in a text from a byte on: each a run moved whole.
    pub cuts: fn(&str, usize) -> Vec<usize>,
    // Whether a part's line is one a taken-out unit leaves behind (a part of nothing else is emptied).
    pub left: fn(&str) -> bool,
    // What a part's file name opens with before its number ("" for the task units, `decisions-` for the plan's decisions).
    pub prefix: &'static str,
    // The name a unit gives a part's file name: its leading task id ([`led`]), or its decision's id.
    pub name: fn(&str) -> String,
    // A series rolled over inside this file's head, read back before this one's and rolled where this one's units leave the file
    // past the bar (the decisions in the plan's head, `plan_parts::HEAD`); none for a file whose head never rolls.
    pub head: Option<&'static Series>,
}

// Where the line holding `at` ends, past its newline.
fn line_end(text: &str, at: usize) -> usize {
    text[at..].find('\n').map_or(text.len(), |n| at + n + 1)
}

// A part's units, its opening comment line and the blank line after it left out.
pub(super) fn body(part: &str) -> &str {
    if !part.starts_with(PART) {
        return part;
    }
    let rest = part.split_once('\n').map_or("", |(_, r)| r);
    rest.strip_prefix('\n').unwrap_or(rest)
}

// What follows the list's end in `text`: past the end line and the one blank line a split writes after it.
pub(super) fn after_end(text: &str, end: usize) -> &str {
    let rest = &text[line_end(text, end)..];
    rest.strip_prefix('\n').unwrap_or(rest)
}

// The number a part's file name opens with, its series' [`Series::prefix`] taken off by the caller; none where it opens with no
// digit or is no .md.
pub(super) fn number(path: &str) -> Option<usize> {
    let name = path.rsplit('/').next()?.strip_suffix(".md")?;
    let digits: String = name.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

// The parts `line` names: each path that opens with `opens` and a digit, and ends in .md, no longer path's tail.
fn names<'l>(line: &'l str, opens: &'l str) -> impl Iterator<Item = &'l str> {
    line.split(|c: char| !c.is_ascii_alphanumeric() && !"/-_.".contains(c))
        .map(|path| path.trim_end_matches('.'))
        .filter(move |path| {
            let name = path.strip_prefix(opens).and_then(|n| n.strip_suffix(".md"));
            name.is_some_and(|n| n.starts_with(|c: char| c.is_ascii_digit()))
        })
}

// The first task id a unit's first line leads with (a heading's or a box's), "" where none.
#[must_use]
pub fn led(unit: &str) -> String {
    let first = unit.lines().next().unwrap_or("");
    let title = first
        .trim_start_matches('#')
        .trim_start_matches("- [ ]")
        .trim_start_matches("- [x]")
        .trim_start_matches("- [X]")
        .trim();
    leading_tasks(title)
        .first()
        .copied()
        .unwrap_or_default()
        .to_owned()
}

impl Series {
    // Where the list's mark and its end first stand in `text`; none where either is missing. Every reader of a feature's tasks or plan asks
    // it of the whole file, so it is `memmem`'s search, and the end is not looked for where there is no mark: `str::find` of both was 8% of a
    // `make builder-next` (S1790).
    fn marks(&self, text: &str) -> Option<(usize, usize)> {
        let find = |what: &str| memchr::memmem::find(text.as_bytes(), what.as_bytes());
        Some((find(self.mark)?, find(self.end)?))
    }

    // The parts a split file's `text` lists, feature-relative, in order; none for a file not split.
    #[must_use]
    pub fn listed(&self, text: &str) -> Vec<String> {
        let Some((mark, end)) = self.marks(text) else {
            return Vec::new();
        };
        text[mark..end]
            .lines()
            .filter_map(|l| l.strip_prefix("- `")?.split('`').next())
            .map(str::to_owned)
            .collect()
    }

    // The parts `text` names by hand, outside its list, each with the byte its units are read in at: past the paragraph naming it. A
    // session that split its plan itself wrote a link and no mark (13 plans by 2026-12-25), and a reader that asked for the mark left the
    // decisions out of the plan's review. Asked only of a series whose parts' names open with a [`Self::prefix`], over the lines before
    // the first task's section, each part once, at its first name; another feature's part (a longer path) is none of these.
    // PROCESS: MARKDOWN_SIZE_CAPPED.units_moved_whole
    fn named(&self, text: &str) -> Vec<(usize, String)> {
        let opens = format!("{}/{}", self.dir, self.prefix);
        let found = memchr::memmem::find(text.as_bytes(), opens.as_bytes());
        if self.prefix.is_empty() || found.is_none() {
            return Vec::new();
        }
        let mark = self.marks(text).map(|(mark, _)| mark);
        // the list's own parts are read in at its mark
        let mut seen = self.listed(text);
        let (mut out, mut waiting) = (Vec::new(), Vec::new());
        let (mut at, mut fenced) = (0, false);
        for line in text.split_inclusive('\n') {
            fenced ^= line.starts_with("```");
            let heading = !fenced && line.starts_with('#');
            if heading || mark == Some(at) {
                out.extend(waiting.drain(..).map(|p| (at, p)));
            }
            if heading && !led(line).is_empty() {
                break;
            }
            at += line.len();
            if line.trim().is_empty() {
                out.extend(waiting.drain(..).map(|p| (at, p)));
            }
            if fenced {
                continue;
            }
            for part in names(line, &opens) {
                if !seen.iter().any(|had| had == part) {
                    seen.push(part.to_owned());
                    waiting.push(part.to_owned());
                }
            }
        }
        out.extend(waiting.into_iter().map(|p| (at, p)));
        out
    }

    // Every part `text` names, feature-relative: its list's, then those named by hand ([`Self::named`]).
    #[must_use]
    pub fn parts(&self, text: &str) -> Vec<String> {
        let mut parts = self.listed(text);
        parts.extend(self.named(text).into_iter().map(|(_, part)| part));
        parts
    }

    // `text` with each part read in where it stands, as runs in order: the file each run is from, the byte it starts at there, and its
    // words. One run, the file's own, where `text` names no part.
    fn runs(&self, text: &str, read: Read) -> Vec<(String, usize, String)> {
        // where parts are read in: the byte the file's own text stops at, the byte it goes on from (the same for a part named
        // by hand, which replaces nothing), the parts
        let mut stops: Vec<(usize, usize, Vec<String>)> = self
            .named(text)
            .into_iter()
            .map(|(at, part)| (at, at, vec![part]))
            .collect();
        if let Some((mark, end)) = self.marks(text) {
            let on = text.len() - after_end(text, end).len();
            stops.push((mark, on, self.listed(text)));
        }
        stops.sort_by_key(|stop| stop.0);
        let mut out = Vec::new();
        let mut from = 0;
        for (at, on, parts) in stops {
            out.push((self.file.to_owned(), from, text[from..at].to_owned()));
            for part in parts {
                let whole = read(&part).unwrap_or_default();
                let mut units = body(&whole).to_owned();
                let start = whole.len() - units.len();
                // a part named by hand was cut by hand: its last unit may lack the blank line that parts it from what follows
                if at == on && !units.is_empty() {
                    units.truncate(units.trim_end().len());
                    units += "\n\n";
                }
                out.push((part, start, units));
            }
            from = on;
        }
        out.push((self.file.to_owned(), from, text[from..].to_owned()));
        out
    }

    // The whole file of a feature directory as it stood unsplit, each file read by `read` (feature-relative, the working tree's or
    // a revision's): the file itself where it is not split, else its head, every listed part's units in order and what follows the
    // list's end, and each part named by hand after the paragraph naming it; a [`Self::head`] series' parts are read back first. A file
    // that cannot be read is "".
    #[must_use]
    pub fn full_with(&self, read: Read) -> String {
        let text = self.head.map_or_else(
            || read(self.file).unwrap_or_default(),
            |head| head.full_with(read),
        );
        let runs = self.runs(&text, read).into_iter();
        runs.map(|(_, _, words)| words).collect()
    }

    // Where byte `at` of `text`, the file read whole by this series' own parts, stands: its file, feature-relative, and its byte
    // there - `text`'s own around the parts, a part's below its opening line. `text` is the file with any [`Self::head`] series'
    // parts already read back; none where it names no part of this series.
    #[must_use]
    pub fn locate(&self, text: &str, read: Read, at: usize) -> Option<(String, usize)> {
        let runs = self.runs(text, read);
        if runs.len() == 1 {
            return None;
        }
        let mut start = 0;
        for (file, from, words) in runs {
            if at < start + words.len() {
                return Some((file, from + at - start));
            }
            start += words.len();
        }
        Some((self.file.to_owned(), text.len() + at - start))
    }

    // [`Self::full_with`] reading feature directory `d`'s working tree.
    #[must_use]
    pub fn full(&self, d: &Path) -> String {
        self.full_with(&super::files(d))
    }

    // The files a unit of feature directory `d`'s file may stand in: the file, then each part that stands, its
    // [`Self::head`] series' after its own.
    #[must_use]
    pub fn files(&self, d: &Path) -> Vec<PathBuf> {
        let text = std::fs::read_to_string(d.join(self.file)).unwrap_or_default();
        std::iter::once(d.join(self.file))
            .chain(
                self.listed(&text)
                    .into_iter()
                    .chain(self.head.map_or_else(Vec::new, |head| head.parts(&text)))
                    .into_iter()
                    .map(|p| d.join(p))
                    .filter(|p| p.is_file()),
            )
            .collect()
    }

    // Whether `path` (absolute, or relative from the repository or a directory above it) names a part of this series: `<name>.md` in
    // the feature's `<dir>`, in either layout.
    #[must_use]
    pub fn is_part(&self, path: &str) -> bool {
        crate::features::lookup::read_in(path)
            .and_then(|read| read.file.strip_prefix(self.dir)?.strip_prefix('/'))
            .is_some_and(|name| {
                let md = Path::new(name).extension().is_some_and(|e| e == "md");
                md && !name.contains('/')
            })
    }

    // The split of a file's `text` where `adding` more bytes would carry it past [`MD_BOUND`]: the new file's text and each new
    // part's (its path, feature-relative, and its text); none where it stands within or holds no unit to move. The oldest units
    // after the list's end (after the head where it is not split yet) move, whole, until the file stands within [`KEEP`] or one
    // unit is left; they are packed in order, each part within [`FILL`] with its opening line, a unit larger than that in a part
    // alone. Where the file still runs past the bar, as a plan does whose head alone is past it, its [`Self::head`] series rolls
    // the same way.
    #[must_use]
    pub fn split_room(
        &self,
        feature: &str,
        text: &str,
        adding: usize,
    ) -> Option<(String, Vec<(String, String)>)> {
        let own = self.split_units(feature, text, adding);
        let Some(head) = self.head else {
            return own;
        };
        let (file, mut parts) = own.unwrap_or_else(|| (text.to_owned(), Vec::new()));
        if let Some((rolled, more)) = head.split_units(feature, &file, adding) {
            parts.extend(more);
            return Some((rolled, parts));
        }
        (!parts.is_empty()).then_some((file, parts))
    }

    // [`Self::split_room`] over this series' own units alone.
    fn split_units(
        &self,
        feature: &str,
        text: &str,
        adding: usize,
    ) -> Option<(String, Vec<(String, String)>)> {
        if text.len() + adding <= MD_BOUND {
            return None;
        }
        let last = self.last_number(text);
        let (head, from) = if let (Some(_), Some(end)) = (text.find(self.mark), text.find(self.end))
        {
            (
                text[..end].to_owned(),
                text.len() - after_end(text, end).len(),
            )
        } else {
            let first = *(self.cuts)(text, 0).first()?;
            (format!("{}{}\n", &text[..first], self.mark), first)
        };
        let starts = (self.cuts)(text, from);
        let runs: Vec<&str> = starts
            .iter()
            .zip(starts.iter().skip(1).chain(std::iter::once(&text.len())))
            .map(|(a, b)| &text[*a..*b])
            .collect();
        let lead = &text[from..starts.first().copied().unwrap_or(text.len())];
        // the units to move: the oldest, until what stays stands within KEEP, never the last
        let mut stays = text.len();
        let mut take = 0;
        while take + 1 < runs.len() && stays > KEEP {
            stays -= runs[take].len();
            take += 1;
        }
        if take == 0 {
            return None;
        }
        let mut index = head;
        let parts = self.packed(feature, last, lead, &runs[..take]);
        for (path, _) in &parts {
            let _ = writeln!(index, "- `{path}`");
        }
        let kept: String = runs[take..].concat();
        Some((format!("{index}{}\n\n{kept}", self.end), parts))
    }

    // A part's opening line, part `n` of `feature`'s file.
    fn header(&self, feature: &str, n: usize) -> String {
        format!(
            "{PART}{n} of feature {feature}'s {}, {}, whole and in order ({}); {} lists every part -->\n\n",
            self.file, self.holds, self.task, self.file
        )
    }

    // `runs` packed in order into new parts numbered after `last`, each within [`FILL`] with its opening line (a unit larger than that
    // in a part alone), named for its first and last unit, the first opening with `lead` so the order stands: each part's path,
    // feature-relative, and its text.
    fn packed(
        &self,
        feature: &str,
        last: usize,
        lead: &str,
        runs: &[&str],
    ) -> Vec<(String, String)> {
        let mut packs: Vec<Vec<&str>> = vec![Vec::new()];
        for run in runs {
            let n = last + packs.len();
            let open_pack = &packs[packs.len() - 1];
            let lead_in = if packs.len() == 1 { lead.len() } else { 0 };
            let size = self.header(feature, n).len()
                + lead_in
                + open_pack.iter().copied().map(str::len).sum::<usize>()
                + run.len();
            if !open_pack.is_empty() && size > FILL {
                packs.push(Vec::new());
            }
            let at = packs.len() - 1;
            packs[at].push(run);
        }
        let mut parts = Vec::new();
        for (k, pack) in packs.iter().enumerate() {
            let n = last + k + 1;
            let (first, last) = ((self.name)(pack[0]), (self.name)(pack[pack.len() - 1]));
            let ids = if first == last {
                first
            } else {
                format!("{first} to {last}")
            };
            let path = format!("{}/{}{n:02}-{}.md", self.dir, self.prefix, slug(&ids));
            // the first part opens with what stood between the list's end and the first moved unit, so the order stands
            let lead_in = if k == 0 { lead } else { "" };
            parts.push((
                path,
                format!("{}{lead_in}{}", self.header(feature, n), pack.concat()),
            ));
        }
        parts
    }

    // The highest number this series' parts named in `text` carry, 0 where none.
    fn last_number(&self, text: &str) -> usize {
        self.parts(text)
            .iter()
            .filter_map(|p| number(p.rsplit('/').next()?.strip_prefix(self.prefix)?))
            .max()
            .unwrap_or(0)
    }

    // Split feature directory `d`'s file ([`Self::split_room`]) where `adding` more bytes would carry it past [`MD_BOUND`], its new
    // parts numbered after any an earlier split wrote: the parts written, feature-relative, none where it stands as it was. The file
    // and the parts are staged.
    //
    // # Errors
    // A file that cannot be read or written, or a `git add` that fails (a held index lock).
    pub fn write_room(&self, d: &Path, adding: usize) -> Result<Vec<String>, String> {
        let at = d.join(self.file);
        let text = io(&at, std::fs::read_to_string(&at))?;
        let feature = d.file_name().unwrap_or_default().to_string_lossy();
        // a part that grew past the bar by a hand edit rolls over first, so a split below numbers after its new parts
        let (text, mut written) = self.roll_parts(d, &feature, text)?;
        let Some((file, parts)) = self.split_room(&feature, &text, adding) else {
            return Ok(written);
        };
        let dir = d.join(self.dir);
        io(&dir, std::fs::create_dir_all(&dir))?;
        let mut new = Vec::new();
        for (path, body) in parts {
            let part = d.join(&path);
            io(&part, std::fs::write(&part, body))?;
            new.push(path);
        }
        // staged, so a filing, which carries tracked changes alone, takes the new parts
        super::stage_parts(d, &new)?;
        written.extend(new);
        io(&at, std::fs::write(&at, file))?;
        super::stage_paths(d, &[self.file, self.dir])?;
        Ok(written)
    }

    // Whether a part's body holds no unit: blank, or only the lines a taken-out unit leaves behind.
    fn emptied(&self, part: &str) -> bool {
        body(part)
            .lines()
            .all(|l| l.trim().is_empty() || (self.left)(l))
    }

    // After a writer took units out of feature directory `d`'s parts: each emptied part removed and dropped from the file's list, and
    // the list itself where no part is left; whether anything changed.
    //
    // # Errors
    // A file or part that cannot be written or removed, or a `git add` that fails (a held index lock).
    pub fn tidy(&self, d: &Path) -> Result<bool, String> {
        let at = d.join(self.file);
        let Ok(text) = std::fs::read_to_string(&at) else {
            return Ok(false);
        };
        // no list, no part to drop (a part is listed only between the list's mark and its end)
        let (Some(mark), Some(end)) = (text.find(self.mark), text.find(self.end)) else {
            return Ok(false);
        };
        let gone: Vec<String> = self
            .listed(&text)
            .into_iter()
            .filter(|p| std::fs::read_to_string(d.join(p)).map_or(true, |t| self.emptied(&t)))
            .collect();
        if gone.is_empty() {
            return Ok(false);
        }
        for p in &gone {
            let part = d.join(p);
            if part.is_file() {
                super::size_row::remove(&part)?;
            }
        }
        let left = self.listed(&text).len() == gone.len();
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
        super::stage_paths(d, &[self.file, self.dir])?;
        Ok(true)
    }
}

mod once;
mod parts;

#[cfg(test)]
mod tests;
