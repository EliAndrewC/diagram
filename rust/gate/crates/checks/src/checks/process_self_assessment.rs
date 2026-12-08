//! `l7r-gate check process-self-assessment <file>` behind `make self-assessment-check FILE=` (feature 479 T08; spec FR-021, FR-022,
//! FR-024, FR-025, SC-014, SC-015, SC-017, SC-018; plan D19): a self-assessment checklist's form, and a filled copy's completeness.
//!
//! WHY: the GM wanted a self-assessment's reviewer "actually considering each of the things and then checking them off", not told to
//! consider them; a checklist is the reviewer's answer form, each item answered with one verdict and what backs it. This tool reads
//! a reply's completeness, never its judgment (FR-022): an item with no verdict, a word outside the four ("considered" among them), a
//! MET with no evidence, a NOT MET with no short, an N/A with no why fail it; a complete reply passes whatever its verdicts, a
//! NEEDS-MEASUREMENT included. An item naming no origin is listed as a pruning candidate, never failed (FR-025).
//!
//! The form (`docs/process/process-idents.md`, "The self-assessment checklist"): items `- [ ] <the item>`, each with indented `evidence:`
//! (what its MET needs) and `origin:` lines, then the open question as the last heading, `## What is wrong that no item covers?`.
//! A filled copy adds `verdict:` to each item and, AFTER it, the answer's own lines - `evidence:`, `short:` or `why:`. The form's
//! `evidence:` above the verdict is the requirement and never counts as the answer's. [`form`] is what `check process-idents` asks
//! of an ident's `self-assessment.md`.

use super::Outcome;

pub mod run;

pub(super) const USAGE_LOG_TOOL: &str = "check-process-self-assessment";
/// The open question every checklist ends in (FR-024): a heading of its own, after every item.
pub const QUESTION: &str = "What is wrong that no item covers?";
/// The four verdicts (FR-021).
const VERDICTS: [&str; 4] = ["MET", "NOT MET", "N/A", "NEEDS-MEASUREMENT"];
/// An item's field names.
const KEYS: [&str; 5] = ["evidence", "origin", "verdict", "short", "why"];

/// One field line of an item, its value with its continuation lines.
struct Field {
    key: &'static str,
    value: String,
}

/// One item: its line, its words, its fields in order.
struct Item {
    line: usize,
    title: String,
    fields: Vec<Field>,
}

/// A checklist read: the items before the open question, its line, and the first heading or item after it.
struct Read {
    items: Vec<Item>,
    question: Option<usize>,
    after: Option<usize>,
}

fn item_start(line: &str) -> Option<&str> {
    ["- [ ] ", "- [x] ", "- [X] "]
        .iter()
        .find_map(|p| line.strip_prefix(p))
}

fn field(line: &str) -> Option<(&'static str, &str)> {
    let t = line.trim_start();
    KEYS.iter()
        .find_map(|k| t.strip_prefix(k)?.strip_prefix(':').map(|v| (*k, v)))
}

fn read(text: &str) -> Read {
    let mut r = Read {
        items: Vec::new(),
        question: None,
        after: None,
    };
    let mut open = false;
    let mut fence = false;
    for (n, line) in text.lines().enumerate() {
        let n = n + 1;
        let t = line.trim_start();
        if t.starts_with("```") || t.starts_with("~~~") {
            fence = !fence;
        }
        if !fence && line.starts_with('#') {
            open = false;
            if r.question.is_some() {
                r.after.get_or_insert(n);
            } else if line.trim_start_matches('#').trim() == QUESTION {
                r.question = Some(n);
            }
            continue;
        }
        if let Some(title) = item_start(line).filter(|_| !fence) {
            if r.question.is_some() {
                r.after.get_or_insert(n);
                open = false;
                continue;
            }
            r.items.push(Item {
                line: n,
                title: title.trim().to_owned(),
                fields: Vec::new(),
            });
            open = true;
            continue;
        }
        if !fence && !line.is_empty() && !line.starts_with(char::is_whitespace) {
            open = false;
        }
        let Some(item) = r.items.last_mut().filter(|_| open) else {
            continue;
        };
        match field(line).filter(|_| !fence) {
            Some((key, value)) => item.fields.push(Field {
                key,
                value: value.trim().to_owned(),
            }),
            None => {
                if let Some(f) = item.fields.last_mut() {
                    f.value.push_str(t.trim_end());
                }
            }
        }
    }
    r
}

/// A blank checklist's form problems (SC-014, SC-017), each with its line (0 the file whole): an item stating no evidence, no
/// item, and the open question missing or not last.
#[must_use]
pub fn form(text: &str) -> Vec<(usize, String)> {
    let r = read(text);
    let mut problems = Vec::new();
    if r.items.is_empty() {
        problems.push((0, "holds no item - each item is a line `- [ ] <the item>`, with `evidence:` and `origin:` lines indented under it (docs/process/process-idents.md)".to_owned()));
    }
    for item in &r.items {
        if !item
            .fields
            .iter()
            .any(|f| f.key == "evidence" && !f.value.is_empty())
        {
            problems.push((item.line, format!("\"{}\" states no evidence - an indented `evidence:` line under it says what its MET needs: a figure, a quote or a command's output (spec FR-021)", item.title)));
        }
    }
    match (r.question, r.after) {
        (None, _) => problems.push((0, format!("does not end in the open question - its last heading is `## {QUESTION}`, after every item (spec FR-024)"))),
        (Some(_), Some(n)) => problems.push((n, format!("the open question is not last - no heading or item follows `## {QUESTION}` (spec FR-024)"))),
        (Some(_), None) => {}
    }
    problems
}

/// One item's answer as read: its line, its words, and its verdict - `None` where it has none, two, or a word outside the four.
/// T09 diffs the author's and the assessor's copies by these.
pub struct Answer {
    pub line: usize,
    pub title: String,
    pub verdict: Option<&'static str>,
}

/// A filled checklist's completeness (SC-015): each problem and each pruning candidate, with its line, and each item's answer.
pub struct Reply {
    pub problems: Vec<String>,
    pub pruning: Vec<String>,
    pub answers: Vec<Answer>,
}

/// A filled checklist read for completeness, its items those before the open question (the answers under it are proposed items).
#[must_use]
pub fn reply(text: &str) -> Reply {
    let mut out = Reply {
        problems: Vec::new(),
        pruning: Vec::new(),
        answers: Vec::new(),
    };
    for item in read(text).items {
        out.answers.push(Answer {
            line: item.line,
            title: item.title.clone(),
            verdict: None,
        });
        let at = format!("{}: \"{}\"", item.line, item.title);
        if !item
            .fields
            .iter()
            .any(|f| f.key == "origin" && !f.value.is_empty())
        {
            out.pruning.push(format!("{} {}", item.line, item.title));
        }
        let verdicts: Vec<usize> = (0..item.fields.len())
            .filter(|i| item.fields[*i].key == "verdict")
            .collect();
        let [v] = verdicts[..] else {
            out.problems.push(if verdicts.is_empty() {
                format!(
                    "{at} has no verdict - an indented `verdict:` line, one of {} (spec FR-021)",
                    VERDICTS.join(", ")
                )
            } else {
                format!(
                    "{at} has {} verdicts - one only (spec SC-014)",
                    verdicts.len()
                )
            });
            continue;
        };
        let word = item.fields[v].value.as_str();
        let Some(k) = VERDICTS.iter().position(|w| *w == word) else {
            out.problems.push(format!("{at}: \"{word}\" is not a verdict - one of {}; \"considered\" is no answer (spec FR-021)", VERDICTS.join(", ")));
            continue;
        };
        if let Some(a) = out.answers.last_mut() {
            a.verdict = Some(VERDICTS[k]);
        }
        let needs = match word {
            "MET" => Some(("evidence", "MET with no evidence after its verdict - `evidence:` a figure, a quote or a command's output (the form's `evidence:` above the verdict is what it needs, not the answer)")),
            "NOT MET" => Some(("short", "NOT MET with no short - `short:` what falls short")),
            "N/A" => Some(("why", "N/A with no why - `why:` why the item does not apply")),
            _ => None,
        };
        if let Some((key, says)) = needs {
            if !item.fields[v + 1..]
                .iter()
                .any(|f| f.key == key && !f.value.is_empty())
            {
                out.problems
                    .push(format!("{at}: {says} (spec FR-021, FR-022)"));
            }
        }
    }
    out
}

/// `check process-self-assessment <file>`.
pub(super) fn cli(args: &[String]) -> Outcome {
    if args
        .first()
        .is_some_and(|a| ["--start", "--bundle", "--close"].contains(&a.as_str()))
    {
        return run::cli(args);
    }
    if args.first().is_some_and(|a| a == "--dispute") {
        return run::dispute::cli(args);
    }
    if args.first().is_some_and(|a| a == "--seed") {
        return run::seed::cli(args);
    }
    let [file] = args else {
        return Outcome::usage(
            "usage: l7r-gate check process-self-assessment <a filled self-assessment.md>\n",
        );
    };
    if file.starts_with("--") {
        return Outcome::usage(
            "usage: l7r-gate check process-self-assessment <a filled self-assessment.md>\n",
        );
    }
    let Ok(text) = std::fs::read_to_string(file) else {
        return Outcome::refuse(format!(
            "check-process-self-assessment: cannot read {file}\n"
        ));
    };
    let name = std::path::Path::new(file)
        .file_name()
        .map_or(file.clone(), |n| n.to_string_lossy().into_owned());
    let r = reply(&text);
    let mut lines: Vec<String> = r
        .pruning
        .iter()
        .map(|p| format!("check-process-self-assessment: pruning candidate: {name}:{p} - names no origin (spec FR-025)"))
        .collect();
    let counts = VERDICTS
        .iter()
        .map(|w| {
            let c = r.answers.iter().filter(|a| a.verdict == Some(*w)).count();
            format!("{c} {w}")
        })
        .collect::<Vec<_>>()
        .join(", ");
    let state = if r.problems.is_empty() {
        "complete".to_owned()
    } else {
        format!("{} problem(s)", r.problems.len())
    };
    lines.push(format!(
        "check-process-self-assessment: {name}: {} item(s): {counts}; {state}; {} pruning candidate(s)",
        r.answers.len(),
        r.pruning.len()
    ));
    let out = lines.join("\n") + "\n";
    if r.problems.is_empty() {
        return Outcome::out(out);
    }
    let mut refused: Vec<String> = r
        .problems
        .iter()
        .map(|p| format!("check-process-self-assessment: {name}:{p}"))
        .collect();
    refused.push(format!(
        "check-process-self-assessment: {name}: {} problem(s)",
        r.problems.len()
    ));
    Outcome {
        stdout: out,
        stderr: refused.join("\n") + "\n",
        code: 1,
    }
}

#[cfg(test)]
mod tests;
