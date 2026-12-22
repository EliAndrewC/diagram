// THE REVIEW LEDGER IS A FOLDER OF MONTH FILES (484 T04; spec US4 scenario 2, plan D7): `docs/records/review-ledger/<YYYY-MM>.md`,
// then `<YYYY-MM>-2.md` and on when the next row would cross the bar, as the plan archive's chunks do; `CLAUDE.md` beside them says
// what the columns mean and who writes them. A writer appends a row to the last file of the row's own month ([`append`]); a reader
// reads the folder ([`read`]), the month files joined in order, so the measured table's rows run on across them
// ([`super::measured_rows`] reads past a later file's own copy of the heading).
//
// WHY: the one file had reached 4,150,179 bytes (2026-12-08), past what a session can read; the GM's defaults: "review-ledger.md
// split by month" (484 request.md, "Go-ahead for the spec"), each file within the 20,000-byte bar (spec FR-009).
//
// A row goes to its own date's month, not today's (484 T04's choice, the plan silent): the split put each existing row by its date
// cell, and a row written later for an earlier pass (46 such steps in the measured table, 2026-12-08) keeps every file to one month.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use super::MEASURED_HEADING;

// The folder, from the clone's root.
pub const DIR: &str = "docs/records/review-ledger";
// PROCESS: GUESS
// The bar a file stays within: the GM's "Something like 20 KB?" (484 request.md, "The size bar"), read as 20,000 bytes as
// `check md-size` reads it.
pub const CAP: usize = 20_000;
// The table before feature 294, its head and rule: the rows of 2026-08-26 to 2026-10-01 alone.
pub const LEGACY_HEAD: &str = "| date | agent | subject (wall) | verdict | found | author had missed? | acted on |\n|---|---|---|---|---|---|---|\n";
// The measured table's head and rule.
pub const MEASURED_HEAD: &str = "| date | check | subject | verdict | finding | class | author missed? | acted on | wall | tokens |\n|---|---|---|---|---|---|---|---|---|---|\n";

// The month and part a file's name gives: `2026-11.md` is part 1, `2026-11-3.md` part 3; any other name none.
#[must_use]
pub fn part(name: &str) -> Option<(String, u32)> {
    let stem = name.strip_suffix(".md")?;
    let (month, n) = match stem.get(7..) {
        Some("") => (stem, 1),
        Some(rest) => (&stem[..7], rest.strip_prefix('-')?.parse().ok()?),
        None => return None,
    };
    let b = month.as_bytes();
    let digits = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    (n >= 1 && (n > 1 || stem.len() == 7) && digits(0..4) && b[4] == b'-' && digits(5..7))
        .then(|| (month.to_owned(), n))
}

// A file's name for `month`'s part `n`.
#[must_use]
pub fn name(month: &str, n: u32) -> String {
    if n == 1 {
        format!("{month}.md")
    } else {
        format!("{month}-{n}.md")
    }
}

// Whether `rel`, a path from the clone's root as git names it, is one of the ledger's month files.
#[must_use]
pub fn is_ledger(rel: &str) -> bool {
    rel.strip_prefix(DIR)
        .and_then(|r| r.strip_prefix('/'))
        .is_some_and(|n| part(n).is_some())
}

// The month files of the folder `dir`, by month and then part; none where it is no folder.
#[must_use]
pub fn files(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<((String, u32), PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some((part(&e.file_name().to_string_lossy())?, e.path())))
        .collect();
    out.sort();
    out.into_iter().map(|(_, p)| p).collect()
}

// The ledger's text: a folder's month files joined in order, each ending in a newline; a file (a test's, or a copy a commit held) as
// it is.
//
// # Errors
//
// A file that cannot be read, or is not UTF-8.
pub fn read(path: &Path) -> std::io::Result<String> {
    if !path.is_dir() {
        return std::fs::read_to_string(path);
    }
    let mut text = String::new();
    for f in files(path) {
        text.push_str(&std::fs::read_to_string(f)?);
        if !text.ends_with('\n') {
            text.push('\n');
        }
    }
    Ok(text)
}

// Each measured row of the folder `dir` short of a cell ([`super::problems`]), named by its month file and line: a line number of
// the joined folder would point at no file.
//
// # Errors
//
// A month file that cannot be read, or is not UTF-8.
pub fn problems(dir: &Path) -> std::io::Result<Vec<String>> {
    let mut out = Vec::new();
    for f in files(dir) {
        let name = f
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let text = std::fs::read_to_string(&f)?;
        out.extend(
            super::problems(&text)
                .into_iter()
                .map(|p| format!("{name} {p}")),
        );
    }
    Ok(out)
}

// A new file's opening: its title, where the rules are, and the measured table's heading, head and rule.
#[must_use]
pub fn head(month: &str, n: u32) -> String {
    let which = if n == 1 {
        String::new()
    } else {
        format!(", part {n}")
    };
    format!("# Review ledger, {month}{which}\n\nThe review ledger's rows of {month}, a new file where the next row would cross 20,000 bytes (484 T04, plan D7); what the columns mean and who writes them: `CLAUDE.md` beside this file.\n\n{MEASURED_HEADING}\n\n{MEASURED_HEAD}")
}

// The month a row belongs to: its date cell's, else `today`'s (a date, `YYYY-MM-DD`).
#[must_use]
pub fn month_of(row: &str, today: &str) -> String {
    let date = row
        .trim_start()
        .trim_start_matches('|')
        .trim_start()
        .as_bytes();
    let dated = date.len() >= 10
        && date[7] == b'-'
        && date[8..10].iter().all(u8::is_ascii_digit)
        && part(&format!("{}.md", String::from_utf8_lossy(&date[..7]))).is_some();
    let month = if dated {
        &date[..7]
    } else {
        today.as_bytes().get(..7).unwrap_or(today.as_bytes())
    };
    String::from_utf8_lossy(month).into_owned()
}

// The file `add` more bytes of `month` go to: its last part while they keep it within the bar, else the next part (part 1 where the
// month has none).
#[must_use]
pub fn target(dir: &Path, month: &str, add: usize) -> PathBuf {
    let last = files(dir)
        .into_iter()
        .filter_map(|p| Some((part(&p.file_name()?.to_string_lossy())?, p)))
        .filter(|((m, _), _)| m == month)
        .map(|((_, n), p)| (n, p))
        .next_back();
    match last {
        Some((n, p)) => {
            let size =
                std::fs::metadata(&p).map_or(0, |m| usize::try_from(m.len()).unwrap_or(usize::MAX));
            if size + add <= CAP {
                p
            } else {
                dir.join(name(month, n + 1))
            }
        }
        None => dir.join(name(month, 1)),
    }
}

// `row` appended to the folder `dir`: to the last file of its month ([`month_of`], `today` where its date cell is none), a new part
// started with its [`head`] where the row would cross the bar. Returns the file written.
//
// # Errors
//
// What the folder's making, the open or the write raised.
pub fn append(dir: &Path, row: &str, today: &str) -> std::io::Result<PathBuf> {
    let line = format!("{}\n", row.trim_end_matches('\n'));
    let month = month_of(&line, today);
    let to = target(dir, &month, line.len());
    std::fs::create_dir_all(dir)?;
    let fresh = !to.is_file();
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(&to)?;
    if fresh {
        let n = to
            .file_name()
            .and_then(|n| part(&n.to_string_lossy()))
            .map_or(1, |(_, n)| n);
        f.write_all(head(&month, n).as_bytes())?;
    }
    f.write_all(line.as_bytes())?;
    Ok(to)
}

// THE PART `file` OF THE FOLDER `dir` BROUGHT BACK WITHIN THE BAR (500 T97): its newest rows, those past the bar, moved in their order to
// the month's last part or a new one, as [`append`] would have written them. The parts written, `file` first; none where it stands
// within the bar, or ends in a line that is no row, or holds one row alone. WHY: two trees each append within the bar to one part and
// their merge holds both (500 T60 and T61: 2026-12-50.md, 21,533 bytes), and the next change to that part was then refused by
// `check md-size` and its rows moved by hand.
//
// # Errors
//
// What the read or a write raised.
pub fn roll(dir: &Path, file: &str) -> std::io::Result<Vec<String>> {
    let text = std::fs::read_to_string(dir.join(file))?;
    let Some((month, _)) = part(file) else {
        return Ok(Vec::new());
    };
    let mut lines: Vec<&str> = text.lines().collect();
    let (mut size, mut past) = (text.len(), Vec::new());
    while size > CAP {
        let [.., before, last] = lines[..] else { break };
        if !last.starts_with("| ") || before.starts_with("|---") {
            break;
        }
        size -= last.len() + 1;
        past.push(last);
        lines.pop();
    }
    if past.is_empty() {
        return Ok(Vec::new());
    }
    let mut wrote = vec![file.to_owned()];
    // the rows written before they leave `file`: a write that fails between loses none
    for row in past.iter().rev() {
        let to = append(dir, row, &month)?;
        let to = to.file_name().unwrap_or_default().to_string_lossy();
        if !wrote.iter().any(|w| *w == to) {
            wrote.push(to.into_owned());
        }
    }
    std::fs::write(dir.join(file), lines.join("\n") + "\n")?;
    Ok(wrote)
}

#[cfg(test)]
mod tests;
