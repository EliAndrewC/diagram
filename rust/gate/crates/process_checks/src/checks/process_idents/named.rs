// The sources a history.md entry names in other forms than a task id, an adjacent decision id or an `ask:` trigger, which `capture.rs`
// reads: a feature's research section (`243 research R1`), its amendment (`375 amendment 11`), a decision further along the same clause
// (`375 amendment 11, FR-043, D60`), a task's plan section or brief (`451 T84's plan section`), a reviewer note (`RN-210`). A form
// passed over in silence had true reasons ruled unsourced and cut, so each one named here gives its text or a line saying none was
// found.
//
// A form's feature is the last one named before it in its clause, else the entry heading's where the heading names exactly one.

use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_text::names::key_for;

use super::{capture, review};

// The process reviewer's notes, in parts.
const NOTES: &str = "docs/process/reviewer-notes";
// Where the lane keeps each brief it started a builder with, under the git common directory: `run-<feature>-T<n>-<time>.log.prompt`.
const BRIEFS: &str = "l7r-lane/agents";

fn re(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

// A feature's number, where what follows it is something a feature holds: `243 D1`, `375 plan amendment 1`, `379's amendment 2`,
// `F477.T381`.
static FEATURE: LazyLock<Regex> = LazyLock::new(|| {
    re(r"\bF?(\d{3})(?:'s)?(?=\.T\d| (?:[TDR]\d|FR-|SC-|[Aa]mendment|plan\b|spec\b|research\b))")
});

// The forms read here, a group each: research sections, amendments, a decision, a task's plan section or brief, the plan section
// of the task just named, a reviewer note.
static FORMS: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r"(?:\b[Rr]esearch|\b\d{3}) (R\d+(?:(?:, and |, | and | to )R\d+)*)\b",
        r"|\b[Aa]mendments? (\d{1,2}\b(?:(?:, and |, | and | to )\d{1,2}\b)*)",
        r"|\b(D\d+[a-z]?)\b",
        r"|\b([ST]\d+[a-z]?)'s (plan section|brief)\b",
        r"|(\(its plan section)\b",
        r"|\b(RN-\d+)\b",
    ))
});

// The numbers of a list as written, `R14 and R16`, `6, 7`, `R3 to R5`, a range read as every number in it.
fn numbers(list: &str) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    let mut range = false;
    for word in list.split([' ', ',']) {
        if let Ok(n) = word.trim_start_matches('R').parse::<u32>() {
            let from = out.last().filter(|_| range).map_or(n, |last| last + 1);
            out.extend(from.min(n)..=n);
        }
        range = word == "to";
    }
    out
}

// The feature of `named` that stands last in the clause of `text` up to `at`: since the last parenthesis, semicolon, sentence or line end.
fn in_clause<'a>(text: &str, at: usize, named: &[(usize, &'a str)]) -> Option<&'a str> {
    let before = &text[..at];
    let ends = [before.rfind(['(', ')', ';', '\n']), before.rfind(". ")];
    let start = ends.into_iter().max().flatten().unwrap_or(0);
    named
        .iter()
        .rfind(|(place, _)| (start..=at).contains(place))
        .map(|(_, f)| *f)
}

// Each feature of `dirs` that `text` names, with its place.
fn features<'a>(text: &'a str, dirs: &[(String, String)]) -> Vec<(usize, &'a str)> {
    FEATURE
        .captures_iter(text)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1))
        .map(|m| (m.start(), m.as_str()))
        .filter(|(_, f)| dirs.iter().any(|(d, _)| d == f))
        .collect()
}

// The first text `read` gives of the directories of `feature`.
fn of_feature(
    dirs: &[(String, String)],
    feature: &str,
    read: impl Fn(&str) -> Option<(String, String)>,
) -> Option<(String, String)> {
    dirs.iter()
        .filter(|(f, _)| f == feature)
        .find_map(|(_, dir)| read(dir))
}

// The sections headed `query` in the first of `files` holding one, with that file.
fn headed(root: &Path, files: Vec<String>, query: &str) -> Option<(String, String)> {
    files.into_iter().find_map(|file| {
        let text = std::fs::read_to_string(root.join(&file)).ok()?;
        let found = l7r_gate_plan::plan::headings_in(&text, query);
        (!found.is_empty()).then(|| (file, found.concat()))
    })
}

// `<dir>/<name>.md`, then its parts under `<dir>/<name>/`.
fn with_parts(root: &Path, dir: &str, name: &str) -> Vec<String> {
    let mut files = vec![format!("{dir}/{name}.md")];
    files.extend(capture::md_files(root, &format!("{dir}/{name}")));
    files
}

// The newest brief the lane kept of `feature`'s `task`.
fn brief(root: &Path, feature: &str, task: &str) -> Option<(String, String)> {
    let kept = review::common(root)?.join(BRIEFS);
    let opening = format!("run-{feature}-{task}-");
    let name = std::fs::read_dir(&kept)
        .ok()?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with(&opening) && n.ends_with(".log.prompt"))
        .max()?;
    let text = std::fs::read_to_string(kept.join(&name)).ok()?;
    Some((format!("{BRIEFS}/{name}"), text))
}

// The item `id` of the reviewer's notes: its `<!-- item: RN-<n> -->` line to the next item's.
pub(super) fn note(root: &Path, id: &str) -> Option<(String, String)> {
    let mark = format!("<!-- item: {id} -->");
    capture::md_files(root, NOTES).into_iter().find_map(|file| {
        let text = std::fs::read_to_string(root.join(&file)).ok()?;
        let from = &text[text.find(&mark)?..];
        let end = from[mark.len()..]
            .find("<!-- item: ")
            .map_or(from.len(), |at| at + mark.len());
        Some((file, from[..end].to_owned()))
    })
}

// One source an entry names of a feature, by what it is and its id.
enum Kind {
    Research(u32),
    Amendment(u32),
    Decision(String),
    Section(String),
    Brief(String),
}

impl Kind {
    fn label(&self) -> String {
        match self {
            Self::Research(n) => format!("research R{n}"),
            Self::Amendment(n) => format!("amendment {n}"),
            Self::Decision(id) => id.clone(),
            Self::Section(task) => format!("{task}'s plan section"),
            Self::Brief(task) => format!("{task}'s brief"),
        }
    }

    // Its text in `feature`'s records, with the file.
    fn text(
        &self,
        root: &Path,
        dirs: &[(String, String)],
        feature: &str,
    ) -> Option<(String, String)> {
        let in_plan = |dir: &str, (file, text): (&str, String)| (format!("{dir}/{file}"), text);
        match self {
            Self::Research(n) => of_feature(dirs, feature, |dir| {
                headed(root, with_parts(root, dir, "research"), &format!("R{n}"))
            }),
            Self::Amendment(n) => of_feature(dirs, feature, |dir| {
                let query = format!("Amendment {n}");
                l7r_gate_plan::plan::heading(&root.join(dir), &query)
                    .map(|found| in_plan(dir, found))
                    .or_else(|| headed(root, with_parts(root, dir, "spec"), &query))
            }),
            Self::Decision(id) => capture::decision(root, dirs, feature, id),
            Self::Section(task) => of_feature(dirs, feature, |dir| {
                l7r_gate_plan::plan::task_section(&root.join(dir), task)
                    .map(|found| in_plan(dir, found))
            }),
            Self::Brief(task) => brief(root, feature, task),
        }
    }
}

// The bundle's lines on each source `whole`, an entry's heading and body, names in the forms above, in order, once each; one whose
// text an earlier entry has (`given`) is said to stand above.
pub(super) fn sources(
    root: &Path,
    dirs: &[(String, String)],
    heading: &str,
    whole: &str,
    given: &mut Vec<String>,
) -> String {
    let mut titled: Vec<&str> = features(heading, dirs)
        .into_iter()
        .map(|(_, f)| f)
        .collect();
    titled.sort_unstable();
    titled.dedup();
    let only = match titled.as_slice() {
        [one] => Some(*one),
        _ => None,
    };
    let named = features(whole, dirs);
    // the decisions `capture.rs` lists already
    let mut seen: Vec<String> = capture::decision_ids(whole)
        .into_iter()
        .map(|(f, d)| format!("{f} {d}"))
        .collect();
    let mut md = String::new();
    let mut say = |label: String, found: Option<(String, String)>, none: &str| {
        if seen.contains(&label) {
            return;
        }
        let _ = match found {
            Some(_) if given.contains(&label) => writeln!(md, "- {label}: given above"),
            Some((file, text)) => write!(
                md,
                "- {label} ({file}):\n\n{}",
                review::fenced(text.trim_end())
            ),
            None => writeln!(md, "- {label}: {none}"),
        };
        given.push(label.clone());
        seen.push(label);
    };
    for c in FORMS.captures_iter(whole).map_while(Result::ok) {
        let group = |i: usize| c.get(i).map(|m| m.as_str());
        let start = c.get(0).map_or(0, |m| m.start());
        if let Some(id) = group(7) {
            say(id.to_owned(), note(root, id), "no such reviewer note found");
            continue;
        }
        let mut feature = in_clause(whole, start, &named);
        let kinds: Vec<Kind> = if let Some(list) = group(1) {
            numbers(list).into_iter().map(Kind::Research).collect()
        } else if let Some(list) = group(2) {
            numbers(list).into_iter().map(Kind::Amendment).collect()
        } else if let Some(id) = group(3) {
            vec![Kind::Decision(id.to_owned())]
        } else if let Some(task) = group(4) {
            feature = Some(key_for(feature.unwrap_or_default(), task)).filter(|f| !f.is_empty());
            let task = task.to_owned();
            vec![if group(5) == Some("brief") {
                Kind::Brief(task)
            } else {
                Kind::Section(task)
            }]
        } else {
            // `(its plan section`: that of the last task named before it
            let Some((of, task)) = capture::last_id(&whole[..start]) else {
                continue;
            };
            feature = Some(of);
            vec![Kind::Section(task.to_owned())]
        };
        let feature = feature.or(only);
        for kind in kinds {
            let label = kind.label();
            match feature {
                Some(f) => {
                    let none = if matches!(kind, Kind::Brief(_)) {
                        "not kept"
                    } else {
                        "none found"
                    };
                    say(format!("{f} {label}"), kind.text(root, dirs, f), none);
                }
                None => say(label, None, "the entry names no feature for it"),
            }
        }
    }
    md
}
