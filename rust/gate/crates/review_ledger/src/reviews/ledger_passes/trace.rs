// Which owed passes a feature's work can be traced to. A `--write` that names a feature's specs directory writes rows for those passes
// alone: the clone's pass log holds every feature's, and a row written for another's would claim this feature's file as where it was
// acted on. A pass is traced by a subject naming the feature, by one of the feature's questions (its rows of the claims sheet, its
// implementation check, its briefs' SECTION= lines), by a `key-<key>` bundle of a source those questions cite, or, while the feature is
// the active one, by one of the clone's own bundles. The rest stay owed for the feature that ran them.

use std::collections::BTreeSet;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_records::features::lookup::PATTERN;
use karo_text::py_text::py_lines;
use karo_text::py_text::strip;
use serde_json::Value;

use super::settle::Transcripts;
use super::{py_path, text, Env, Pass};
use crate::record::bundle::py_str;

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static FEATURE_DIR: LazyLock<Regex> = LazyLock::new(|| re(&[PATTERN, r"(\d{3})-"].concat()));
static QUESTION: LazyLock<Regex> = LazyLock::new(|| re(r"(?<![\d.])(\d{4})(?!\d)"));
static CHECKED: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^- (\d{4}):"));
static SECTION: LazyLock<Regex> = LazyLock::new(|| re(r"SECTION=(\d{4})"));
// The clone's own bundles, whose prompts name no feature (`make claims-bundle`, `make claims-triage`, `make work-budget-bundle`): a
// pass on one is the active feature's, or no feature's write would ever answer it.
static OWN_BUNDLE: LazyLock<Regex> = LazyLock::new(|| {
    re(r"karo-check/(?:claims-(?:owed|triage)|work-budget-(?:budget|audit|table)-)")
});
static KEY: LazyLock<Regex> = LazyLock::new(|| re(r"/key-([\w-]+?)(?:-whole)?/"));

fn found(pattern: &Regex, text: &str) -> bool {
    pattern.is_match(text).unwrap_or(false)
}

// Every group-1 match.
fn all(pattern: &Regex, text: &str) -> BTreeSet<String> {
    pattern
        .captures_iter(text)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1).map(|m| m.as_str().to_owned()))
        .collect()
}

// The first match's group 1.
fn first_group(pattern: &Regex, text: &str) -> Option<String> {
    pattern
        .captures(text)
        .ok()
        .flatten()
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().to_owned())
}

// The feature number a `--write` names by its specs directory, if any.
#[must_use]
pub fn feature_of(write: &str) -> Option<String> {
    first_group(&FEATURE_DIR, write)
}

// A file's text; an error where it cannot be read or is not UTF-8.
fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

// The entries of `dir` whose name `keep` takes, in listing order.
fn entries(dir: &Path, keep: &dyn Fn(&str) -> bool) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| keep(&p.file_name().unwrap_or_default().to_string_lossy()))
        .collect()
}

// The question numbers feature `num` worked: its claims on the claims sheet and the numbers its own files name.
//
// # Errors
//
// Where a file cannot be read or is not UTF-8.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "fnmatch on Linux is case-sensitive, as the Python's globs of `*.md` and `*.html` were"
)]
pub fn feature_questions(num: &str, repo: &Path, env: &Env) -> Result<BTreeSet<String>, String> {
    let mut out = BTreeSet::new();
    // `KARO_CLAIMS_SHEET` against the cwd, else the layout's sheet, the one `make research-claim` writes
    let sheet = env.claims_sheet.as_deref().map_or_else(
        || karo_text::layout::shared_sheet(&env.cwd),
        |named| Some(env.cwd.join(py_path(named))),
    );
    if let Some(sheet) = sheet.filter(|s| s.is_file()) {
        let named = re(&format!(r"\b{num}\b"));
        for line in py_lines(&read(&sheet)?) {
            let parts: Vec<&str> = line.split('|').map(strip).collect();
            if parts.len() > 2 && found(&named, parts[1]) {
                out.extend(all(&QUESTION, parts[2]));
            }
        }
    }
    let prefix = format!("{num}-");
    // a feature's directory stands under `specs/` itself or under `specs/open/features/<open|closed>/features/`
    let mut dirs = karo_gate_core::spec_dir::all(repo);
    dirs.retain(|d| karo_gate_core::spec_dir::name(d).starts_with(&prefix));
    dirs.sort_by_key(|d| karo_gate_core::spec_dir::name(d));
    for d in dirs {
        let mut files = vec![d.join("implementation-check.md")];
        files.extend(entries(&d.join("briefs"), &|n| n.ends_with(".md")));
        for f in files.iter().filter(|f| f.is_file()) {
            let body = read(f)?;
            out.extend(all(&CHECKED, &body));
            out.extend(all(&SECTION, &body));
        }
    }
    Ok(out)
}

// How many of a transcript's opening lines hold its prompt.
// PROCESS: NONE (a record's reading, no process decision)
const OPENING: usize = 5;

// The JSON values among a transcript's first [`OPENING`] lines; a line that is no JSON is skipped. The rest of the file, megabytes
// that a hand-in would read for every owed pass, is never read.
fn lines_of(path: Option<&Path>) -> Result<Vec<Value>, String> {
    let Some(path) = path.filter(|p| p.is_file()) else {
        return Ok(Vec::new());
    };
    let unread = |e: std::io::Error| format!("{}: {e}", path.display());
    let mut lines = BufReader::new(std::fs::File::open(path).map_err(unread)?);
    // a line of the text ends at a newline or sooner (`py_lines`), so its first lines stand in as many of the file's
    let mut opening = String::new();
    for _ in 0..OPENING {
        lines.read_line(&mut opening).map_err(unread)?;
    }
    Ok(py_lines(&opening)
        .into_iter()
        .take(OPENING)
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect())
}

// A check-wave unit's own prompt, read from its agent's transcript: its logged subject can be the workflow harness's frame line, which
// names no bundle. Kept between runs (`facts.rs`).
fn unit_prompt(p: &Pass, index: &mut Transcripts) -> Result<String, String> {
    let agent = text(p, "agent");
    let key = format!("prompt {agent}");
    if let Some(Value::String(kept)) = index.facts.get(&key) {
        return Ok(kept);
    }
    let prompt = prompt_in(index.any(agent).as_deref())?;
    if !agent.is_empty() {
        index.facts.put(&key, Value::String(prompt.clone()));
    }
    Ok(prompt)
}

// The task a transcript opens with: its first user message that is no relay of the user's request, the harness's frame taken off
// (`karo_base::harness`); "" where there is none.
pub(super) fn prompt_in(transcript: Option<&Path>) -> Result<String, String> {
    let said = said_in(transcript)?;
    Ok(karo_base::harness::first_task(said))
}

// The texts of a transcript's user messages among its first five lines, in order, up to and with the first that is no relay.
fn said_in(transcript: Option<&Path>) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let no_get = |v: &Value| format!("AttributeError: {v} has no attribute 'get'");
    for d in lines_of(transcript)? {
        let rec = d.as_object().ok_or_else(|| no_get(&d))?;
        if rec.get("type").and_then(Value::as_str) != Some("user") {
            continue;
        }
        let content = match rec.get("message") {
            Some(m) if !karo_text::pyjson::falsy(Some(m)) => {
                m.as_object().ok_or_else(|| no_get(m))?.get("content")
            }
            _ => None,
        };
        match content {
            None => {}
            c if karo_text::pyjson::falsy(c) => {}
            Some(Value::String(s)) => out.push(s.clone()),
            Some(Value::Array(items)) => {
                let mut said = Vec::new();
                for c in items.iter().filter_map(Value::as_object) {
                    match c.get("text") {
                        None => said.push(String::new()),
                        Some(Value::String(s)) => said.push(s.clone()),
                        Some(other) => return Err(format!("TypeError: a text part is {other}")),
                    }
                }
                out.push(said.join(" "));
            }
            Some(Value::Object(_)) => out.push(String::new()),
            Some(other) => return Err(format!("TypeError: {other} is not iterable")),
        }
        if out.last().is_some_and(|m| !karo_base::harness::relayed(m)) {
            break;
        }
    }
    Ok(out)
}

// The number of this tree's active feature, by its feature pointer, or "".
fn active_feature(repo: &Path) -> Result<String, String> {
    let Some(rec) = std::fs::read_to_string(karo_os::tooling_home::pointer(repo))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    else {
        return Ok(String::new());
    };
    let rec = rec
        .as_object()
        .ok_or_else(|| "AttributeError: the feature record has no attribute 'get'".to_owned())?;
    let fd = rec
        .get("feature_directory")
        .map_or_else(String::new, py_str);
    Ok(feature_of(&format!("{fd}-")).unwrap_or_default())
}

// Whether feature `num`'s work can be traced to this pass.
//
// # Errors
//
// Where a file cannot be read or is not UTF-8, the feature pointer is JSON but no object, or a transcript's first lines are not of a
// transcript's shape (`said_in`).
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "fnmatch on Linux is case-sensitive, as the Python's globs of `*.md` and `*.html` were"
)]
pub(super) fn belongs(
    p: &Pass,
    num: &str,
    questions: &BTreeSet<String>,
    repo: &Path,
    index: &mut Transcripts,
) -> Result<bool, String> {
    let mut subject = text(p, "subject").to_owned();
    if karo_base::harness::framed(&subject) {
        let prompt = unit_prompt(p, index)?;
        if !prompt.is_empty() {
            subject = prompt;
        }
    }
    let named = re(&format!(r"(?:feature |specs/|\b){num}-|feature {num}\b"));
    if found(&named, &subject) {
        return Ok(true);
    }
    // a logged subject is cut at 100 characters, so a prompt may name its feature past the cut: the whole prompt is read
    if subject.chars().count() >= 100 && found(&named, &unit_prompt(p, index)?) {
        return Ok(true);
    }
    if !questions.is_disjoint(&all(&QUESTION, &subject)) {
        return Ok(true);
    }
    if found(&OWN_BUNDLE, &subject) && active_feature(repo)? == num {
        return Ok(true);
    }
    let Some(key) = first_group(&KEY, &subject) else {
        return Ok(false);
    };
    for q in questions {
        let prefix = format!("{q}-");
        let pages = entries(&repo.join("research/questions"), &|n| {
            n.starts_with(&prefix) && n.ends_with(".html")
        });
        for page in pages {
            if read(&page)?.contains(&key) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

// The owed passes, each one logged under the harness's frame line given its real subject. Some logged passes hold that frame as their
// subject, which no `SUBJECT=` of a write takes, so the subject is read again from the agent's transcript by the pass log's own reading
// (`karo_check_rounds::checks::passes::logged_as`); one whose transcript is gone keeps the frame. A pass is answered by its check and
// cost cells, never by its subject, so no answered pass is owed again.
//
// # Errors
//
// Where a transcript's first lines are not of a transcript's shape (`said_in`).
pub(super) fn told(owed: Vec<Pass>, index: &mut Transcripts) -> Result<Vec<Pass>, String> {
    owed.into_iter()
        .map(|mut p| {
            if karo_base::harness::framed(text(&p, "subject")) {
                let prompt = unit_prompt(&p, index)?;
                let (_, head) =
                    karo_check_rounds::checks::passes::logged_as(text(&p, "check"), &prompt);
                if !head.is_empty() {
                    p.insert("subject".to_owned(), Value::String(head));
                }
            }
            Ok(p)
        })
        .collect()
}

#[cfg(test)]
mod tests;
