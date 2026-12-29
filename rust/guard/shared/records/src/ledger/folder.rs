// The review ledger is a folder of month files, `.tooling/logs/review-ledger/<YYYY-MM>.md`, then `<YYYY-MM>-2.md` and on where the next
// row would cross the bar, so that no file grows past what a session can read; `CLAUDE.md` beside them says what the columns mean and who
// writes them. A writer appends a row to the last file of the row's own month ([`append`]). A reader reads the folder ([`read`]), the
// month files joined in order, so the measured table's rows run on across them ([`super::measured_rows`] reads past a later file's own
// copy of the heading).
//
// A row goes to its own date's month, not today's, so that a row written late for an earlier pass keeps every file to one month.

use std::collections::{BTreeSet, HashMap};
use std::io::Write as _;
use std::path::{Path, PathBuf};

use super::MEASURED_HEADING;

// The folder, from the clone's root.
pub const DIR: &str = karo_text::logs_dir::LEDGER;
// The bar a file stays within, in bytes, the one `check md-size` holds documents to.
// PROCESS: MARKDOWN_SIZE_CAPPED.appender_rolls
pub const CAP: usize = 20_000;
// The older table's head and rule, whose rows were written before a pass's class and cost had columns.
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

// Whether `rel`, a path from the clone's root as git names it, is one of the ledger's month files, by its path today or the one it had
// in a commit made before the folder moved.
#[must_use]
pub fn is_ledger(rel: &str) -> bool {
    karo_text::logs_dir::today(rel)
        .strip_prefix(DIR)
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

fn file_name(file: &Path) -> String {
    let name = file.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

// A month file's text; its error opens with the file's name, since a reader of the folder is told of no other.
fn month_text(file: &Path) -> std::io::Result<String> {
    std::fs::read_to_string(file)
        .map_err(|e| std::io::Error::new(e.kind(), format!("{}: {e}", file_name(file))))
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
        text.push_str(&month_text(&f)?);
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
        let text = month_text(&f)?;
        let name = file_name(&f);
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

// Brings the part `file` of the folder `dir` back within the bar: rows move in their order to the month's last part or a new one, as
// [`append`] would have written them, the lowest first of those the text `held` (the same part as another commit holds it) lacks, then
// the lowest of the rest. Returns the parts written, `file` first; none where it stands within the bar or holds one row alone. A part can
// pass the bar though every append keeps within it, since two trees may each append to the same part and their merge holds both; `check
// md-size` would then refuse the next change to it.
//
// # Errors
//
// What the read or a write raised.
pub fn roll(dir: &Path, file: &str, held: &str) -> std::io::Result<Vec<String>> {
    let text = std::fs::read_to_string(dir.join(file))?;
    let Some((month, _)) = part(file) else {
        return Ok(Vec::new());
    };
    let lines: Vec<&str> = text.lines().collect();
    let moved = past(&lines, text.len(), held);
    if moved.is_empty() {
        return Ok(Vec::new());
    }
    let mut wrote = vec![file.to_owned()];
    // The rows are written before they leave `file`, so a write that fails between the two loses none.
    for at in &moved {
        let to = append(dir, lines[*at], &month)?;
        let to = to.file_name().unwrap_or_default().to_string_lossy();
        if !wrote.iter().any(|w| *w == to) {
            wrote.push(to.into_owned());
        }
    }
    let kept: Vec<&str> = (0..lines.len())
        .filter(|at| !moved.contains(at))
        .map(|at| lines[at])
        .collect();
    std::fs::write(dir.join(file), kept.join("\n") + "\n")?;
    Ok(wrote)
}

// The places in `lines`, a part of `size` bytes, of the rows [`roll`] moves, in order.
fn past(lines: &[&str], mut size: usize, held: &str) -> BTreeSet<usize> {
    let rule = lines.iter().rposition(|l| l.starts_with("|---"));
    let rows: Vec<usize> = (rule.map_or(lines.len(), |at| at + 1)..lines.len())
        .filter(|at| lines[*at].starts_with("| "))
        .collect();
    // a row `held` has as many times as it stands here is its own
    let mut left: HashMap<&str, usize> = HashMap::new();
    for l in held.lines() {
        *left.entry(l).or_default() += 1;
    }
    let (mut own, mut others) = (Vec::new(), Vec::new());
    for at in &rows {
        match left.get_mut(lines[*at]) {
            Some(n) if *n > 0 => {
                *n -= 1;
                own.push(*at);
            }
            _ => others.push(*at),
        }
    }
    let mut moved = BTreeSet::new();
    for at in others.into_iter().rev().chain(own.into_iter().rev()) {
        if size <= CAP || moved.len() + 1 >= rows.len() {
            break;
        }
        size -= lines[at].len() + 1;
        moved.insert(at);
    }
    moved
}

#[cfg(test)]
mod tests;
