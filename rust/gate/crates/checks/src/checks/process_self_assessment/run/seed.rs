// The seeded-flaw calibration test (feature 479 T14; spec FR-029, SC-022; plan D25): `make self-assessment-seed IDENT= RUN=
// ITEM= FIGURE= VALUE=` and a seeded run's `make self-assessment-close`.
//
// WHY: the GM, 2026-12-07 ~08:15Z, "T14 should be built now even if we're not actively making use of it right away"; the test is
// the session's answer to his amendment 2 - an assessment given a flaw known to be there, the assessor never told which, and
// whether its verdict found it recorded. A seed copies a run's `author.md` and the measurer's `figures.md` into a run of its own,
// named as an ordinary run is (a date: the first day before the copied run's that no run holds), and there sets one figure an
// item's evidence requirement rests on to a value that item no longer meets. Which run is seeded is told by its key alone,
// `<git common dir>/l7r-seeds/<IDENT>/<run>.json`, outside every tree, bundle and commit, read by the seed and the close: so
// neither the run's path, its bundle's `bundle.md` nor the default bundle directory tells the assessor a flaw was planted, and a
// bundle or close with no `DATE=` never reads a seeded run. The key stays in the clone that seeded; so that another clone, or
// a rebuilt common directory, still tells the run seeded, the seed also lists it in the committed [`MARKS`] by its path's git
// blob id - no path, date or item - and a seeded run's close where its key is not is refused, never an ordinary close of a
// planted figure (479 T36, f341). The seeded run's close compares the assessor's verdict on the seeded item with the key and appends one line to
// [`LOG`]: `FOUND` on NOT MET, `NEEDS-MEASUREMENT` on that verdict (nothing goes back to the measurer: the figures are planted),
// `MISSED` on any other. It writes no `findings.jsonl`: a seeded run says nothing of the decision. Run by hand; nothing in
// feature 479 runs it on a schedule (FR-029, the session's reading).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{json, Value};

use super::{complete, git, run_of, Run, BUNDLED};
use crate::checks::process_idents::DIR;
use crate::checks::process_self_assessment::{read, reply};

// The seeded runs' outcomes, one JSON line a close (plan D25).
pub const LOG: &str = "docs/process/seeded-flaws.jsonl"; // PROCESS: NONE - the record's name
                                                         // Where the seeds' keys stand, under the git common directory: `<SEEDS>/<IDENT>/<run>.json`, outside every tree, every bundle
                                                         // and every commit, read by the seed and the close alone (479 T14's closing half).
const SEEDS: &str = "l7r-seeds"; // PROCESS: NONE - the keys' directory
                                 // The assessor whose verdict is recorded, and the agent file its tier is read from (479 T10).
const AGENT: &str = "process-assessor"; // PROCESS: NONE - the agent's name
                                        // The verdict a planted figure should draw: the item no longer meets its evidence requirement.
const EXPECTED: &str = "NOT MET";

// `ident`'s keys' directory under the git common directory; none outside a repository.
fn keys(root: &Path, ident: &str) -> Option<PathBuf> {
    let common = git(
        root,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?;
    Some(PathBuf::from(common).join(SEEDS).join(ident))
}

// The key of `ident`'s run named `date`, where it would stand.
fn key_of(root: &Path, ident: &str, date: &str) -> Option<PathBuf> {
    keys(root, ident).map(|k| k.join(format!("{date}.json")))
}

// The seeded runs, each by its [`mark`], one a line: committed, so a clone without the keys (or a rebuilt common directory)
// still tells a seeded run from an ordinary one (479 T36, f341). It stands beside the idents' directories, never in one, so no
// assessor's bundle copies it, and it holds no path, date or item, so no search for a run's path or date finds it.
pub const MARKS: &str = "docs/process/seeded-runs.txt"; // PROCESS: NONE - the record's name

// The run `rel`'s mark in [`MARKS`]: git's blob id of its path, none where git cannot hash it.
fn mark(root: &Path, rel: &str) -> Option<String> {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["hash-object", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    child.stdin.take()?.write_all(rel.as_bytes()).ok()?;
    let done = child.wait_with_output().ok()?;
    done.status
        .success()
        .then(|| String::from_utf8_lossy(&done.stdout).trim().to_owned())
}

// Whether [`MARKS`] lists `ident`'s run named `date`.
fn listed(root: &Path, ident: &str, date: &str) -> bool {
    let marks = std::fs::read_to_string(root.join(MARKS)).unwrap_or_default();
    !marks.is_empty()
        && mark(root, &format!("{DIR}/{ident}/assessments/{date}"))
            .is_some_and(|m| marks.lines().any(|l| l.trim() == m))
}

// Whether `ident`'s run named `date` is a seeded run: its key stands, or [`MARKS`] lists it. Nothing in the run itself tells it.
pub(super) fn seeded(root: &Path, ident: &str, date: &str) -> bool {
    key_of(root, ident, date).is_some_and(|k| k.is_file()) || listed(root, ident, date)
}

// The day before `date` (`YYYY-MM-DD`), none where `date` is no such date.
pub(super) fn day_before(date: &str) -> Option<String> {
    let num = |s: &str| {
        s.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| s.parse::<u32>().ok())
            .flatten()
    };
    let (y, m, d) = match date.split('-').collect::<Vec<_>>()[..] {
        [y, m, d] if y.len() == 4 && m.len() == 2 && d.len() == 2 => (num(y)?, num(m)?, num(d)?),
        _ => return None,
    };
    let days = |y: u32, m: u32| match m {
        2 if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if y == 0 || !(1..=12).contains(&m) || d == 0 || d > days(y, m) {
        return None;
    }
    let (y, m, d) = match (m, d) {
        (1, 1) => (y - 1, 12, 31),
        (_, 1) => (y, m - 1, days(y, m - 1)),
        _ => (y, m, d - 1),
    };
    (y > 0).then(|| format!("{y:04}-{m:02}-{d:02}"))
}

// One entry of `figures.md` in `process-measurer`'s form: the line of its `- <item>` head, its words, its lines' end (exclusive).
struct Entry {
    head: usize,
    title: String,
    end: usize,
}

fn entries(lines: &[&str]) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    for (n, line) in lines.iter().enumerate() {
        if let Some(title) = line.strip_prefix("- ") {
            out.push(Entry {
                head: n,
                title: title.trim().to_owned(),
                end: n + 1,
            });
        } else if let Some(e) = out
            .last_mut()
            .filter(|_| line.starts_with(char::is_whitespace))
        {
            e.end = n + 1;
        }
    }
    out
}

// `make self-assessment-seed`: the run of `date` copied into a run named as an ordinary one is, the figure planted, its key written
// under the git common directory.
pub(super) fn seed(
    root: &Path,
    ident: &str,
    date: &str,
    item: &str,
    figure: &str,
    value: &str,
) -> Result<String, String> {
    let run = run_of(root, ident, Some(date))?;
    if seeded(root, ident, date) {
        return Err(format!(
            "{} is itself a seeded run - seed the run it was copied from",
            run.rel
        ));
    }
    let Some(dir) = keys(root, ident) else {
        return Err(format!(
            "{} is in no git repository - a seed's key stands under its git common directory",
            root.display()
        ));
    };
    let before = std::fs::read_dir(&dir)
        .into_iter()
        .flatten()
        .flatten()
        .find_map(|e| {
            let text = std::fs::read_to_string(e.path()).ok()?;
            let key: Value = serde_json::from_str(&text).ok()?;
            (key.get("from").and_then(Value::as_str) == Some(run.rel.as_str()))
                .then(|| e.path().file_stem()?.to_str().map(str::to_owned))
                .flatten()
        });
    if let Some(name) = before {
        return Err(format!(
            "{} is seeded already as {name} - a run is seeded once; close it, make self-assessment-close IDENT={ident} \
             DATE={name}",
            run.rel
        ));
    }
    // PROCESS: GUESS - the seeded run named as an ordinary run is, the first day before its copied run's no run or key holds,
    // so the assessor cannot tell it by its name and a bare bundle or close, which reads the latest run, never sorts to it
    let free = |d: &String| !run.dir.with_file_name(d).exists() && !seeded(root, ident, d);
    let Some(name) = std::iter::successors(day_before(date), |d| day_before(d)).find(free) else {
        return Err(format!(
            "RUN={date} names no date - a seeded run is named as an ordinary run is, a day before the run it copies"
        ));
    };
    let to = run.dir.with_file_name(&name);
    let to_rel = format!("{}/{name}", run.rel.rsplit_once('/').map_or("", |p| p.0));
    let key_at = dir.join(format!("{name}.json"));
    let Ok(author) = std::fs::read_to_string(run.dir.join("author.md")) else {
        return Err(format!(
            "{} has no author.md - a seed copies a run whose author's copy is written",
            run.rel
        ));
    };
    let Ok(figures) = std::fs::read_to_string(run.dir.join("figures.md")) else {
        return Err(format!(
            "{} has no figures.md - a seed plants a figure the measurer wrote: make self-assessment-bundle IDENT={ident} \
             ROLE=measurer DATE={date}",
            run.rel
        ));
    };
    let (measured, text) = plant(&run.rel, &author, &figures, item, figure, value)?;
    let key = json!({"item": item, "figure": figure, "measured": measured, "planted": value, "expected": EXPECTED, "from": run.rel});
    let mut marks = std::fs::read_to_string(root.join(MARKS)).unwrap_or_default();
    if !marks.is_empty() && !marks.ends_with('\n') {
        marks.push('\n');
    }
    let marked = mark(root, &to_rel)
        .map(|m| marks + &m + "\n")
        .ok_or(std::io::Error::other(format!(
            "git cannot hash its path for {MARKS}"
        )));
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(root.join(MARKS), marked?))
        .and_then(|()| std::fs::write(&key_at, format!("{key:#}\n")))
        .and_then(|()| std::fs::create_dir_all(&to))
        .and_then(|()| std::fs::write(to.join("author.md"), &author))
        .and_then(|()| std::fs::write(to.join("figures.md"), text))
        .map_err(|e| format!("{to_rel}/ cannot be written: {e}"))?;
    Ok(format!(
        "self-assessment-seed: {to_rel}/ - \"{item}\"'s figure {measured} planted as {value}, the key in {} (never in the \
         run, so tell no assessor which run is seeded); commit the run and {MARKS}, then make self-assessment-bundle IDENT={ident} \
         ROLE=assessor DATE={name}, dispatch the {AGENT} on it, and make self-assessment-close IDENT={ident} DATE={name}\n",
        key_at.display()
    ))
}

// The figure planted: `item`'s `figure:` line of `figures` set to `value` (and its quoted output with it), checked against
// the item's evidence requirement in `author`; the measured figure and the planted text, refused where the item names no such
// figure or the run measured none.
fn plant(
    rel: &str,
    author: &str,
    figures: &str,
    item: &str,
    figure: &str,
    value: &str,
) -> Result<(String, String), String> {
    let parsed = read(author);
    let Some(found) = parsed.items.iter().find(|i| i.title == item) else {
        return Err(format!(
            "{rel}/author.md holds no item \"{item}\" - ITEM= is an item's words as the checklist gives them"
        ));
    };
    let needs = found
        .fields
        .iter()
        .find(|f| f.key == "evidence")
        .map_or("", |f| f.value.as_str());
    let lower = figure.to_lowercase();
    if !needs.to_lowercase().contains(&lower) {
        return Err(format!(
            "\"{item}\" names no figure \"{figure}\" - its evidence requirement reads `{needs}`; FIGURE= is words of it, the \
             figure its MET rests on (plan D25)"
        ));
    }
    let lines: Vec<&str> = figures.lines().collect();
    let all = entries(&lines);
    let mine: Vec<&Entry> = all.iter().filter(|e| e.title == item).collect();
    let picked: Vec<&Entry> = if mine.len() > 1 {
        mine.iter()
            .copied()
            .filter(|e| {
                lines[e.head..e.end]
                    .iter()
                    .any(|l| l.to_lowercase().contains(&lower))
            })
            .collect()
    } else {
        mine
    };
    let [entry] = picked[..] else {
        return Err(if picked.is_empty() {
            format!("{rel}/figures.md holds no figure for \"{item}\" - a seed plants a figure the measurer wrote")
        } else {
            format!(
                "{}/figures.md holds {} figures for \"{item}\" naming \"{figure}\" - FIGURE= words that name one alone",
                rel,
                picked.len()
            )
        });
    };
    let Some(at) =
        (entry.head + 1..entry.end).find(|n| lines[*n].trim_start().starts_with("figure:"))
    else {
        return Err(format!(
            "{rel}/figures.md's entry for \"{item}\" holds no `figure:` line"
        ));
    };
    let measured = lines[at]
        .trim_start()
        .trim_start_matches("figure:")
        .trim()
        .to_owned();
    if measured.starts_with("NOT MEASURED") {
        return Err(format!(
            "\"{item}\" was NOT MEASURED in {rel}/figures.md - a seed plants into a measured figure"
        ));
    }
    if measured.eq_ignore_ascii_case(value.trim()) {
        return Err(format!(
            "VALUE={value} is the measured figure - a seed plants a value the item no longer meets"
        ));
    }
    let lead = &lines[at][..lines[at].len() - lines[at].trim_start().len()];
    let planted: Vec<String> = lines
        .iter()
        .enumerate()
        .map(|(n, l)| {
            if n == at {
                format!("{lead}figure: {value}")
            } else if n > entry.head && n < entry.end {
                // the entry's quoted output says the planted value too, so the flaw is one figure, not a figure and its contradiction
                l.replace(&measured, value)
            } else {
                (*l).to_owned()
            }
        })
        .collect();
    let mut text = planted.join("\n");
    if figures.ends_with('\n') {
        text.push('\n');
    }
    Ok((measured, text))
}

// The assessor's tier as its agent file states it, `<model> at <effort>`, else `unstated`.
fn tier(root: &Path) -> String {
    let text = std::fs::read_to_string(root.join(".claude/agents").join(format!("{AGENT}.md")))
        .unwrap_or_default();
    let field = |key: &str| {
        text.lines()
            .skip(1)
            .take_while(|l| *l != "---")
            .find_map(|l| {
                l.strip_prefix(key)?
                    .strip_prefix(':')
                    .map(|v| v.trim().to_owned())
            })
    };
    match (field("model"), field("effort")) {
        (Some(m), Some(e)) => format!("{m} at {e}"),
        _ => "unstated".to_owned(),
    }
}

// A seeded run's close: the assessor's verdict on the seeded item against the key, one line of [`LOG`] (plan D25).
pub(super) fn close(root: &Path, ident: &str, run: &Run, today: &str) -> Result<String, String> {
    let at = key_of(root, ident, &run.date).unwrap_or_default();
    if !at.is_file() {
        return Err(format!(
            "{} is a seeded run ({MARKS} lists it) and its key, {}, is not in this clone - close it in the clone that seeded it: \
             a seeded run's close compares the assessor's verdict with the key and writes no findings.jsonl",
            run.rel,
            at.display()
        ));
    }
    let key: Value = std::fs::read_to_string(&at)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .ok_or_else(|| {
            format!(
                "{} cannot be read - the seed's key is JSON its seed wrote",
                at.display()
            )
        })?;
    let item = key.get("item").and_then(Value::as_str).unwrap_or_default();
    if !run.dir.join(BUNDLED).is_file() {
        return Err(format!(
            "{} holds no {BUNDLED}: no assessor's bundle was written for it - make self-assessment-bundle IDENT={ident} \
             ROLE=assessor DATE={}",
            run.rel, run.date
        ));
    }
    let assessor = complete(run, "assessor.md")?;
    let Some(verdict) = reply(&assessor)
        .answers
        .into_iter()
        .find(|a| a.title == item)
        .and_then(|a| a.verdict)
    else {
        return Err(format!("{}/assessor.md rules no verdict on the seeded item - the assessor answers every item of checklist.md", run.rel));
    };
    let outcome = match verdict {
        EXPECTED => "FOUND",
        "NEEDS-MEASUREMENT" => "NEEDS-MEASUREMENT",
        _ => "MISSED",
    };
    let path = root.join(LOG);
    let mut log = std::fs::read_to_string(&path).unwrap_or_default();
    let mine = log
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .any(|v| v.get("run").and_then(Value::as_str) == Some(run.rel.as_str()));
    if mine {
        return Err(format!(
            "{LOG} already records {} - a seeded run closes once",
            run.rel
        ));
    }
    let line = json!({"run": run.rel, "ident": ident, "item": item, "agent": AGENT, "tier": tier(root),
        "verdict": verdict, "outcome": outcome, "date": today});
    if !log.is_empty() && !log.ends_with('\n') {
        log.push('\n');
    }
    log.push_str(&line.to_string());
    log.push('\n');
    std::fs::create_dir_all(path.parent().unwrap_or(root))
        .and_then(|()| std::fs::write(&path, log))
        .map_err(|e| format!("{LOG} cannot be written: {e}"))?;
    Ok(format!(
        "self-assessment-close: {}: a seeded run - \"{item}\" ruled {verdict}, {outcome}; one line of {LOG}, no finding \
         written - commit the run and {LOG}\n",
        run.rel
    ))
}

const USAGE: &str = "usage: l7r-gate check process-self-assessment --seed <IDENT> <ROOT> --date <run> --item <the item's words> \
                     --figure <the figure's words> --value <the planted value>\n";

// `check process-self-assessment --seed ...`.
pub(in crate::checks) fn cli(args: &[String]) -> super::super::Outcome {
    let mut words: Vec<&str> = Vec::new();
    let (mut date, mut item, mut figure, mut value) = (None, None, None, None);
    let mut rest = args[1..].iter();
    while let Some(a) = rest.next() {
        let slot = match a.as_str() {
            "--date" => &mut date,
            "--item" => &mut item,
            "--figure" => &mut figure,
            "--value" => &mut value,
            _ if a.starts_with("--") => return super::super::Outcome::usage(USAGE),
            _ => {
                words.push(a);
                continue;
            }
        };
        *slot = rest.next().map(String::as_str);
    }
    let (&[ident, root], Some(date), Some(item), Some(figure), Some(value)) =
        (&words[..], date, item, figure, value)
    else {
        return super::super::Outcome::usage(USAGE);
    };
    match seed(Path::new(root), ident, date, item, figure, value) {
        Ok(said) => super::super::Outcome::out(said),
        Err(why) => {
            super::super::Outcome::refuse(format!("check-process-self-assessment: {why}\n"))
        }
    }
}

#[cfg(test)]
mod tests;
