// The capture rules' mechanical parts (feature 483 T29; spec US8 scenario 5, FR-032; plan D16), beside the four judged rules of
// `docs/process/process-format.md`: `history_on_change`'s task-line check and `reasons_sourced`'s bundle section.
//
// The check: a ticked line of a `specs/*/tasks.md`, `tasks-done.md` or a part of it under `archive/tasks-done/` that declares a
// change to a new-layout ident's rule - the marker `changes <IDENT>.<rule>`, the plan's - is refused unless that ident's
// history.md names its `<feature> T<n>`. An open line has made no change yet; a line naming a rule without the marker owes no
// entry (history.md records decisions weighed, never what was done); an old-layout ident is not read until the roll-out
// rewrites it. The marker is new with this check, so every marked line is one ticked after it landed (none stood, observed
// 2026-12-12). The archive's parts are read because a landing moves its ticked lines there.
//
// WHY: the pilot's quiz found decisions whose behavior changed with no entry weighing the change, and its Q9 a reason restated
// from memory (483 spec US8 scenario 5); the bundle carries each entry's named source so the `process-format` agent judges a
// reason against the text it came from.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;

use super::{format, review, DIR};

// A feature and its task ids, `481 T10, T20` - a bare id after a comma continuing the feature before it.
static IDS: LazyLock<Regex> = LazyLock::new(|| {
    l7r_shared::regex::build(r"\b(\d{3}) (T\d+(?:, T\d+)*)\b")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// A round arbiter's ruling named by its trigger, `ask:lane-ejects-develop-ticks`, its capitals and underscores its own
// (`ask:444-T02-field-round-15`, `ask:444-T03-lane_wells-round-3`; 485 T152), a closing hyphen the prose's.
static RULING: LazyLock<Regex> = LazyLock::new(|| {
    l7r_shared::regex::build(r"\bask:[A-Za-z0-9_](?:[A-Za-z0-9_-]*[A-Za-z0-9_])?")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// The change marker of a task line (plan D16).
static MARKER: LazyLock<Regex> = LazyLock::new(|| {
    l7r_shared::regex::build(r"\bchanges `?([A-Z][A-Z0-9_]*)\.([a-z][a-z0-9_]*)")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// One id `ids` reads: the feature, the number and the id as written.
type HistoryRow = (String, u32, String);

// Each `<feature> T<n>` id of `text`, in order, each once by its number: the feature, the number and the id as written
// (`483 T06`).
pub(super) fn ids(text: &str) -> Vec<HistoryRow> {
    let mut out: Vec<HistoryRow> = Vec::new();
    for c in IDS.captures_iter(text).map_while(Result::ok) {
        let group = |i: usize| c.get(i).map_or("", |m| m.as_str());
        for t in group(2).split(", ") {
            let n = t.get(1..).and_then(|d| d.parse().ok()).unwrap_or(0);
            if !out.iter().any(|(f, m, _)| f == group(1) && *m == n) {
                out.push((group(1).to_owned(), n, format!("{} {t}", group(1))));
            }
        }
    }
    out
}

// The task number of a task box `- [ ] T<n> ...`, whether it is ticked, and its `T<n>` as written.
fn task_box(line: &str) -> Option<(u32, bool, String)> {
    let rest = line.strip_prefix("- [")?;
    let mut chars = rest.chars();
    let ticked = match chars.next()? {
        ' ' => false,
        'x' | 'X' => true,
        _ => return None,
    };
    let digits = chars.as_str().strip_prefix("] T")?;
    let n: String = digits.chars().take_while(char::is_ascii_digit).collect();
    let after = digits[n.len()..].chars().next();
    if n.is_empty() || after.is_some_and(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    Some((n.parse().ok()?, ticked, format!("T{n}")))
}

// Every feature directory of `specs/`, sorted, with its feature number.
pub(super) fn features(root: &Path) -> Vec<(String, String)> {
    let mut dirs: Vec<(String, String)> = std::fs::read_dir(root.join("specs"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter_map(|d| {
            let feature = d
                .get(..3)
                .filter(|f| f.bytes().all(|b| b.is_ascii_digit()))?;
            d[3..]
                .starts_with('-')
                .then(|| (feature.to_owned(), d.clone()))
        })
        .collect();
    dirs.sort();
    dirs
}

// A feature directory's task files, as paths from `root`: `tasks.md`, `tasks-done.md`, then the archive's parts in order.
fn task_files(root: &Path, dir: &str) -> Vec<String> {
    let mut out: Vec<String> = ["tasks.md", "tasks-done.md"]
        .iter()
        .map(|f| format!("specs/{dir}/{f}"))
        .filter(|f| root.join(f).is_file())
        .collect();
    let archive = format!("specs/{dir}/archive/tasks-done");
    let mut parts: Vec<String> = std::fs::read_dir(root.join(&archive))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|f| {
            Path::new(f)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md"))
        })
        .map(|f| format!("{archive}/{f}"))
        .collect();
    parts.sort();
    out.extend(parts);
    out
}

// `history_on_change`: each ticked, marked task line whose task the marked ident's history.md does not name.
pub(super) fn check(root: &Path, problems: &mut Vec<String>) {
    let mut histories: BTreeMap<String, Option<Vec<HistoryRow>>> = BTreeMap::new();
    for (feature, dir) in features(root) {
        for file in task_files(root, &dir) {
            let text = std::fs::read_to_string(root.join(&file)).unwrap_or_default();
            if !text.contains("changes ") {
                continue;
            }
            for (n, line) in text.lines().enumerate() {
                let Some((task, true, written)) = task_box(line) else {
                    continue;
                };
                for c in MARKER.captures_iter(line).map_while(Result::ok) {
                    let group = |i: usize| c.get(i).map_or("", |m| m.as_str());
                    let (ident, rule) = (group(1), group(2));
                    let named = histories.entry(ident.to_owned()).or_insert_with(|| {
                        review::new_layout(root, ident).then(|| {
                            ids(&std::fs::read_to_string(
                                root.join(DIR).join(ident).join("history.md"),
                            )
                            .unwrap_or_default())
                        })
                    });
                    let Some(named) = named else {
                        continue;
                    };
                    if named.iter().any(|(f, t, _)| *f == feature && *t == task) {
                        continue;
                    }
                    problems.push(format!(
                        "{file}:{}: {feature} {written} changes {ident}.{}, and {DIR}/{ident}/history.md names no {feature} {written} - add the entry that weighs the change (Weighed, Taken, Rejected, Reopens), naming {feature} {written} {}",
                        n + 1,
                        rule,
                        format::rule("history_on_change")
                    ));
                }
            }
        }
    }
}

// The task line of `feature`'s task `n`, with its file, from the first task file holding its box.
pub(super) fn task_line(
    root: &Path,
    dirs: &[(String, String)],
    feature: &str,
    n: u32,
) -> Option<(String, String)> {
    for (_, dir) in dirs.iter().filter(|(f, _)| f == feature) {
        for file in task_files(root, dir) {
            let text = std::fs::read_to_string(root.join(&file)).unwrap_or_default();
            if let Some(line) = text
                .lines()
                .find(|l| task_box(l).is_some_and(|(t, ..)| t == n))
            {
                return Some((file, line.to_owned()));
            }
        }
    }
    None
}

// The ruling recorded for `trigger` in a feature's `arbiter.jsonl`, with its file: its ruling, why and what.
fn ruling(root: &Path, dirs: &[(String, String)], trigger: &str) -> Option<(String, String)> {
    for (_, dir) in dirs {
        let file = format!("specs/{dir}/arbiter.jsonl");
        let text = std::fs::read_to_string(root.join(&file)).unwrap_or_default();
        for line in text.lines() {
            let Ok(row) = serde_json::from_str::<serde_json::Value>(line) else {
                continue;
            };
            if row.get("trigger").and_then(serde_json::Value::as_str) != Some(trigger) {
                continue;
            }
            let said: Vec<&str> = ["ruling", "why", "what"]
                .iter()
                .filter_map(|k| row.get(*k).and_then(serde_json::Value::as_str))
                .collect();
            return Some((file, said.join(" - ")));
        }
    }
    None
}

// `reasons_sourced`'s bundle section: under each history.md entry's heading, the task line of each id it names and the
// ruling of each trigger, or that none was found.
pub(super) fn sources(root: &Path, history: &str) -> String {
    let dirs = features(root);
    let mut entries: Vec<(&str, String)> = Vec::new();
    for line in history.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            entries.push((heading, String::new()));
        } else if let Some((_, body)) = entries.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    let mut md = String::new();
    for (heading, body) in entries {
        let _ = write!(md, "\n### {heading}\n\n");
        let whole = format!("{heading}\n{body}");
        for (feature, n, id) in ids(&whole) {
            match task_line(root, &dirs, &feature, n) {
                Some((file, line)) => {
                    let _ = writeln!(md, "- {id} ({file}): {line}");
                }
                None => {
                    let _ = writeln!(md, "- {id}: no task line found");
                }
            }
        }
        let mut seen: Vec<&str> = Vec::new();
        for m in RULING.find_iter(&whole).map_while(Result::ok) {
            if seen.contains(&m.as_str()) {
                continue;
            }
            seen.push(m.as_str());
            match ruling(root, &dirs, m.as_str()) {
                Some((file, said)) => {
                    let _ = writeln!(md, "- {} ({file}): {said}", m.as_str());
                }
                None => {
                    let _ = writeln!(md, "- {}: no ruling found", m.as_str());
                }
            }
        }
    }
    md
}
