// Checks that a research feature has connected its findings to the code: `make impl-check F=NNN`, and a question that the closing check
// asks of every feature it is asked to close.
//
// Findings nobody checks against the code change nothing. The claims machinery holds most of the answer: a `Research:` claim
// cites a question, `impl-drift` judges it, the index keeps the verdict, and `make claims-report` lists every finding. What it cannot
// see is a question that no claim cites, so this asks for one. A mismatch need only be recorded: a DRIFTED claim answers this check,
// and the code is mended only where the feature asks for it.
//
// A feature tagged `research record` owes an answer for each question whose findings page (`research/questions/NNNN-<id>.html`, not its
// `.notes`, `.drawing` or `.originals`) its commits changed or created. Its commits are those whose subject opens with its number
// (`Feature NNN`, `NNN:` or `NNN `). The answer is one of:
// - at least one `Research:` claim that cites the question's findings page, and none of those claims owed a check; or
// - only for a question that no code decides, a line in the feature's `implementation-check.md`:
//   `- NNNN: no code implements it - <why>; searched: <the units and the grep that found none>`.
//
// A question still missing its answer keeps no feature open once an open standalone task holds it (`reviews::closing::follow_ups`): it is
// counted here all the same, its task named, and `FILE=1` files that task, the session's apart from a builder's.
//
// It stands in this crate because it reads the claims, the index and what is owed. The closing check (`reviews::closing`) is in a crate
// below this one and cannot call it, so its callers hand it [`missing_each`] as a function.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_records::features::splitlines;
use l7r_text::py_text::strip;
use l7r_text::pyjson::dumps;
use serde_json::Value;

use super::index::{current, owed, QUESTIONS};
use crate::record::repo::universal;
use crate::reviews::closing::follow_ups;
use crate::reviews::gm_review::name;
use crate::Reply;

mod history;
mod kept;

const TAG: &str = "research record";
const RECORD: &str = "implementation-check.md";
// What is printed when no argument is given.
const USAGE: &str = "impl_check.py <feature dir>           what is owed and what is missing; exit 1 if anything is missing";

fn re(p: &str) -> Regex {
    l7r_text::regex::build(p).unwrap_or_else(|_| unreachable!("a pattern of the code's own"))
}

// The directory where older commits have the research pages, in two halves so that no search for the old path finds it here.
const OLD_ROOT: &str = concat!(".claude/skills", "/diagram");
// A findings page, also under [`OLD_ROOT`].
static FINDINGS_PAGE: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"^(?:{}/)?research/questions/(\d{{4}})-[a-z0-9-]+\.html$",
        fancy_regex::escape(OLD_ROOT)
    ))
});
// A claim cites a question by its findings page alone. A claim on the drawing page only is fingerprinted on that page, so a rewritten
// finding would never owe it a check, and it would pass on a verdict reached before the change.
static CITED: LazyLock<Regex> =
    LazyLock::new(|| re(r"research/questions/(\d{4})-[a-z0-9-]+\.html$"));
static NONE_LINE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^-\s*(\d{4}):\s*no code implements it\s*-\s*(\S.*)$"));
// A line that says no code implements a question must say what was searched, or it is a reason with no search behind it.
static SEARCHED: LazyLock<Regex> = LazyLock::new(|| re(r";\s*searched:\s*\S"));
static AFFECTS: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\*\*Affects\*\*:?\s*(.+)$"));
// This module's patterns, listed so that the command's start can compile them side by side ([`super::warm`]).
pub(super) static WARM: [&LazyLock<Regex>; 5] =
    [&FINDINGS_PAGE, &CITED, &NONE_LINE, &SEARCHED, &AFFECTS];

// A JSON value's type, as an error names it.
fn py_type(v: &Value) -> &'static str {
    match v {
        Value::Null => "'NoneType'",
        Value::Bool(_) => "'bool'",
        Value::Number(n) if n.is_f64() => "'float'",
        Value::Number(_) => "'int'",
        Value::String(_) => "'str'",
        Value::Array(_) => "'list'",
        Value::Object(_) => "'dict'",
    }
}

fn matched(rx: &Regex, text: &str) -> bool {
    rx.is_match(text).unwrap_or(false)
}

// A file's text, undecodable bytes replaced and line ends made `\n`; `None` where it cannot be read.
fn read_replace(path: &Path) -> Option<String> {
    std::fs::read(path)
        .ok()
        .map(|b| universal(&String::from_utf8_lossy(&b)))
}

fn is_research_feature(d: &Path) -> bool {
    let Some(text) = read_replace(&d.join("spec.md")) else {
        return false;
    };
    let Ok(Some(c)) = AFFECTS.captures(&text) else {
        return false;
    };
    c[1].split(',').any(|t| strip(t).to_lowercase() == TAG)
}

// A feature's number: surrounding whitespace is ignored, a sign is taken, and single underscores may stand between the ASCII digits.
fn py_int(s: &str) -> Result<i128, String> {
    let body = strip(s);
    let digits = body.strip_prefix(['-', '+']).unwrap_or(body);
    let ok = !digits.is_empty()
        && !digits.starts_with('_')
        && !digits.ends_with('_')
        && !digits.contains("__")
        && digits.chars().all(|c| c.is_ascii_digit() || c == '_');
    let bad = || {
        format!(
            "ValueError: invalid literal for int() with base 10: {}",
            l7r_text::py_text::repr(s)
        )
    };
    if !ok {
        return Err(bad());
    }
    body.replace('_', "").parse().map_err(|_| bad())
}

// Every question whose findings page a commit of feature `number` changed or created. A commit is the feature's where its subject opens
// with the number; git's own `--grep` would also match a later line of the message. A merge belongs to no feature.
fn changed_questions(root: &Path, number: i128) -> Vec<String> {
    let rx = re(&format!(r"^(Feature )?0*{number}([: ]|$)"));
    let mut own = String::new();
    for (id, _) in history::commits(root)
        .iter()
        .filter(|(_, subject)| matched(&rx, subject))
    {
        own.push_str(id);
        own.push('\n');
    }
    if own.is_empty() {
        return Vec::new();
    }
    // one git for them all: a long feature has a hundred commits and more
    let mut ask = std::process::Command::new("git");
    ask.arg("-C").arg(root).args([
        "diff-tree",
        "--stdin",
        "-r",
        "-z",
        "--root",
        "--always",
        "--name-only",
        "--no-renames",
        "--",
    ]);
    // the two places the pages have stood, so that git compares no other directory
    ask.args([QUESTIONS.to_owned(), format!("{OLD_ROOT}/{QUESTIONS}")]);
    let said = l7r_os::spawn::fed(&mut ask, own).map(|o| o.stdout);
    let said = String::from_utf8_lossy(&said.unwrap_or_default()).into_owned();
    let mut found: Vec<String> = said
        .split(['\0', '\n'])
        .filter_map(|name| FINDINGS_PAGE.captures(name).ok().flatten())
        .map(|c| c[1].to_owned())
        .collect();
    found.sort();
    found.dedup();
    found
}

fn recorded_none(d: &Path) -> BTreeMap<String, String> {
    let text = read_replace(&d.join(RECORD)).unwrap_or_default();
    NONE_LINE
        .captures_iter(&text)
        .map_while(Result::ok)
        .map(|c| (c[1].to_owned(), c[2].to_owned()))
        .collect()
}

// What a feature's report reads of the claims: each question with the keys of the claims citing it, the keys owed their check, and each
// key's verdict in the index.
pub struct Cites {
    by_q: BTreeMap<String, Vec<String>>,
    due: Vec<String>,
    verdict: BTreeMap<String, Value>,
}

// A verdict as the report prints it: an empty, false or zero value is `-` and `true` is `1`. A list or an object that is not empty is an
// error.
fn shown(v: &Value) -> Result<String, String> {
    Ok(match v {
        Value::String(s) if !s.is_empty() => s.clone(),
        Value::Null | Value::Bool(false) | Value::String(_) => "-".to_owned(),
        Value::Number(n) if n.as_f64() == Some(0.0) => "-".to_owned(),
        Value::Bool(true) => "1".to_owned(),
        Value::Number(_) => l7r_text::pyjson::py_str(v),
        Value::Array(a) if a.is_empty() => "-".to_owned(),
        Value::Object(o) if o.is_empty() => "-".to_owned(),
        _ => {
            return Err(format!(
                "TypeError: unsupported format string passed to {}.__format__",
                if v.is_array() { "list" } else { "dict" }
            ))
        }
    })
}

// Reads the claims at `root`, the index, and what is owed.
//
// # Errors
//
// Where the index or the store cannot be read or does not parse, or a unit cannot be read.
pub fn citing(root: &Path) -> Result<Cites, String> {
    let cur = current(root, &root.join(QUESTIONS))?;
    let super::landing::Read { index, store, .. } = super::landing::read(root)?;
    let due = owed(&cur, &index, Some(&root.join(QUESTIONS)), Some(&store))?
        .into_iter()
        .map(|(k, _)| k)
        .collect();
    let mut by_q: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in cur.iter() {
        // every page the claim cites, those its account names included, and the pages their pointers reach
        for name in super::bundle::read_pages(&row.claim, &root.join(QUESTIONS)) {
            if let Ok(Some(c)) = CITED.captures(&format!("{QUESTIONS}/{name}")) {
                by_q.entry(c[1].to_owned())
                    .or_default()
                    .push(row.key.clone());
            }
        }
    }
    // a row that is no object is a broken index, and an error
    let mut verdict = BTreeMap::new();
    for (k, v) in &index {
        let row = v.as_object().ok_or_else(|| {
            format!(
                "AttributeError: {} object has no attribute 'get'",
                py_type(v)
            )
        })?;
        let said = row.get("verdict").cloned();
        verdict.insert(k.clone(), said.unwrap_or_else(|| Value::from("")));
    }
    Ok(Cites { by_q, due, verdict })
}

// (the lines to print, what is missing) for feature directory `d` of `root`. `cites` reads the claims, which is slow, so it is called only
// where the feature changed a question.
//
// # Errors
//
// Where a research feature's number is no number, or the claims cannot be read.
// PROCESS: RESEARCH_CLAIMS_CHECKED.closes_checked
pub fn report(
    root: &Path,
    d: &Path,
    cites: &mut dyn FnMut(&Path) -> Result<std::rc::Rc<Cites>, String>,
) -> Result<(Vec<String>, Vec<String>), String> {
    let n = name(d);
    if !is_research_feature(d) {
        return Ok((
            vec![format!(
                "impl-check: {n} is not tagged `{TAG}` - nothing is owed"
            )],
            Vec::new(),
        ));
    }
    let number = py_int(n.split('-').next().unwrap_or_default())?;
    let qs = changed_questions(root, number);
    if qs.is_empty() {
        return Ok((
            vec![format!(
                "impl-check: {n}'s commits changed no question's findings - nothing is owed"
            )],
            Vec::new(),
        ));
    }
    let c = cites(root)?;
    let nones = recorded_none(d);
    let mut lines = vec![format!(
        "impl-check: {n} changed {} question(s): {}",
        qs.len(),
        qs.join(" ")
    )];
    let mut missing = Vec::new();
    for q in &qs {
        let mut keys = c.by_q.get(q).cloned().unwrap_or_default();
        keys.sort();
        if !keys.is_empty() {
            let is_due = |k: &String| c.due.contains(k);
            let owed_n = keys.iter().filter(|k| is_due(k)).count();
            let tail = if owed_n > 0 {
                format!(", {owed_n} owed the check")
            } else {
                String::new()
            };
            lines.push(format!("  {q}: {} claim(s) cite it{tail}", keys.len()));
            for k in &keys {
                let v = shown(c.verdict.get(k).unwrap_or(&Value::Null))?;
                let mark = if is_due(k) { "  (owed)" } else { "" };
                lines.push(format!("      {v:<14} {k}{mark}"));
            }
            if owed_n > 0 {
                missing.push(format!(
                    "{q}: {owed_n} {} - `make claims-owed` names them",
                    follow_ups::CLAIMS_OWED
                ));
            }
        } else if let Some(why) = nones.get(q) {
            if matched(&SEARCHED, why) {
                lines.push(format!("  {q}: no code implements it - {why}"));
            } else {
                lines.push(format!(
                    "  {q}: no code implements it - {why}  (says nothing of what was searched)"
                ));
                missing.push(format!("{q}: its line in {RECORD} must say what was searched - `; searched: <the units and the grep that found none>`"));
            }
        } else {
            lines.push(format!(
                "  {q}: no claim cites it, and {RECORD} has no line for it"
            ));
            missing.push(format!("{q}: cite it in the `Research:` claim of the code that decides it (then its impl-drift check), or, only if NO code decides it, add `- {q}: no code implements it - <why>; searched: <what>` to {n}/{RECORD}"));
        }
    }
    lines.push(counted(root, number, &missing)?);
    Ok((lines, missing))
}

// The report's last line: how much of feature `number` is `missing`, and which standalone tasks hold it. What a task holds is still
// counted as missing, though the feature closes without it.
// PROCESS: FEATURE_CLOSES_WITH_REPORT.follow_up_held
fn counted(root: &Path, number: i128, missing: &[String]) -> Result<String, String> {
    if missing.is_empty() {
        return Ok("impl-check: nothing missing".to_owned());
    }
    let held = follow_ups::held(root)?;
    let mut by: BTreeMap<&str, usize> = BTreeMap::new();
    for line in missing {
        let question = line.split(':').next().unwrap_or_default();
        let key = follow_ups::question_key(&format!("{number:03}"), question);
        if let Some(id) = held.get(&key) {
            *by.entry(id).or_default() += 1;
        }
    }
    let by: String = by
        .iter()
        .map(|(id, n)| format!(", {n} held by {id}"))
        .collect();
    Ok(format!("impl-check: {} missing{by}", missing.len()))
}

// What feature directory `d` of `root` misses and no open standalone task holds, filed as one: `make impl-check F= FILE=1`.
fn file_unheld(root: &Path, d: &Path) -> Result<String, String> {
    let held = follow_ups::held(root)?;
    let found = missing_each(&[d])?.concat();
    let mut left: Vec<_> = found
        .iter()
        .filter_map(|r| follow_ups::of_reason(r))
        .collect();
    left.retain(|item| !held.contains_key(&item.key));
    if left.is_empty() {
        return Ok("nothing to file: what is missing, if anything, a task holds".to_owned());
    }
    follow_ups::checks_filed(root, &name(d), &left)
}

// The claims of each root, read once a run: the reading is the expensive part, and nothing a report does changes what it reads.
#[derive(Default)]
struct Memo(BTreeMap<PathBuf, std::rc::Rc<Cites>>);

impl Memo {
    fn get(&mut self, root: &Path) -> Result<std::rc::Rc<Cites>, String> {
        if let Some(c) = self.0.get(root) {
            return Ok(c.clone());
        }
        let c = std::rc::Rc::new(citing(root)?);
        self.0.insert(root.to_path_buf(), c.clone());
        Ok(c)
    }
}

// What is missing for each feature directory of `dirs`, in order, each item opening with its feature. The repository is the
// one whose `specs/` holds each, open or closed: read as two directories above, a feature in `specs/closed/features/` found no claim
// and owed every check (498 T12). This is what the closing check refuses on (`reviews::closing::ImplCheck`).
//
// # Errors
//
// Stops at the first directory that fails: its resolved path has no grandparent, a research feature's number is no number, or the claims
// cannot be read.
pub fn missing_each(dirs: &[&Path]) -> Result<Vec<Vec<String>>, String> {
    let mut memo = Memo::default();
    missing_by(dirs, &mut |r| memo.get(r))
}

// [`missing_each`] of directories in a clean checkout, nothing in it but its commit's files: the claims read there are kept for the next
// commit that differs under `specs/` alone ([`kept`]).
//
// # Errors
//
// As [`missing_each`]'s.
pub fn missing_each_committed(dirs: &[&Path]) -> Result<Vec<Vec<String>>, String> {
    missing_by(dirs, &mut kept::cites)
}

fn missing_by(
    dirs: &[&Path],
    cites: &mut dyn FnMut(&Path) -> Result<std::rc::Rc<Cites>, String>,
) -> Result<Vec<Vec<String>>, String> {
    let mut out = Vec::with_capacity(dirs.len());
    for d in dirs {
        let real = super::flight::resolved(d);
        if real.parent().and_then(Path::parent).is_none() {
            return Err("IndexError: 1".to_owned());
        }
        let root = l7r_records::features::lookup::place_of(&real).0;
        let (_, miss) = report(&root, d, cites)?;
        let n = name(d);
        out.push(
            miss.iter()
                .map(|m| format!("{n} owes its implementation check (feature 378): {m}"))
                .collect(),
        );
    }
    Ok(out)
}

fn raised(why: &str) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: format!("Traceback (most recent call last):\n  l7r-gate impl-check\n{why}\n"),
        code: 1,
    }
}

// The feature directory that a word names: the word itself where it is a directory, else the feature of that number under `root`'s
// `specs/`, else, for a number that no feature has, the word as a path. Any other word is an error.
fn feature_dir(word: &str, root: &Path) -> Result<PathBuf, String> {
    // an empty word means the current directory
    let d = PathBuf::from(if word.is_empty() { "." } else { word });
    if d.is_dir() {
        return Ok(d);
    }
    let n = py_int(word)?;
    let prefix = if n < 0 {
        format!("-{:02}-", -n)
    } else {
        format!("{n:03}-")
    };
    // a feature's directory may stand among the open or the closed, and `feature_dirs` reads both
    let found = l7r_records::features::feature_dirs(&root.join("specs"))
        .into_iter()
        .find(|d| l7r_records::features::py_name(d).starts_with(&prefix));
    Ok(found.unwrap_or(d))
}

// `l7r-gate impl-check <F | feature dir>` (`make impl-check F=`), `root` the repository whose features and claims it reads.
// `<F> --file` files what no standalone task holds ([`file_unheld`]).
// `--missing-json DIR...` asks [`missing_each`] from a command line and prints one JSON list a directory.
#[must_use]
pub fn cli(args: &[String], root: &Path) -> Reply {
    if args.first().map(String::as_str) == Some("--missing-json") {
        let dirs: Vec<&Path> = args[1..].iter().map(Path::new).collect();
        return match missing_each(&dirs) {
            Ok(each) => Reply {
                stdout: dumps(&Value::from(each), None, true) + "\n",
                stderr: String::new(),
                code: 0,
            },
            Err(why) => raised(&why),
        };
    }
    let Some(word) = args.first() else {
        return Reply {
            stdout: String::new(),
            stderr: format!("{USAGE}\n"),
            code: 2,
        };
    };
    if args.get(1).map(String::as_str) == Some("--file") {
        return match feature_dir(word, root).and_then(|d| file_unheld(root, &d)) {
            Ok(said) => Reply {
                stdout: format!("impl-check: {said}\n"),
                stderr: String::new(),
                code: 0,
            },
            Err(why) => raised(&why),
        };
    }
    let run = || -> Result<(Vec<String>, Vec<String>), String> {
        let d = feature_dir(word, root)?;
        let mut memo = Memo::default();
        report(root, &d, &mut |r| memo.get(r))
    };
    match run() {
        Ok((lines, miss)) => Reply {
            stdout: lines.join("\n") + "\n",
            stderr: String::new(),
            code: i32::from(!miss.is_empty()),
        },
        Err(why) => raised(&why),
    }
}

#[cfg(test)]
mod tests;
