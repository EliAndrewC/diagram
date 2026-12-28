// The mechanical parts of two of the capture rules of `docs/process/process-format.md`: `history_on_change`'s task-line check and
// `reasons_sourced`'s bundle section. Without them a decision's behavior can change with no entry weighing the change, and a reason
// can be restated from memory: the bundle carries each entry's named source, so the `process-format` agent judges a reason against
// the text it came from.
//
// The check: a ticked line of a `specs/open/features/*/tasks.md`, of a part of it under `tasks/`, of `tasks-done.md` or of a part of that under
// `archive/tasks-done/`, that declares a change to a new-layout ident's rule by the marker `changes <IDENT>.<rule>`, or adds one by its `rule` field, is refused
// unless that ident's history.md names its `<feature> T<n>`. An open line has made no change yet; a line naming a rule without the
// marker owes no entry (history.md records decisions weighed, never what was done); an old-layout ident is not read, having no such
// rules. The archive's parts are read because a landing moves its ticked lines there.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_plan::plan::rule::{self, Said, Way};
use l7r_records::features::{rulings, task_view};
use l7r_text::names::STANDALONE;

use super::{format, refs, review, DIR};

// A feature and its task ids, `481 T10, T20` or `F481.T10` - a bare id after a comma continuing the feature before it - or a standalone
// task's, `S12`.
static IDS: LazyLock<Regex> = LazyLock::new(|| {
    l7r_text::regex::build(r"\bF?(\d{3})[ .](T\d+[a-z]?(?:, T\d+[a-z]?)*)\b|\b(S\d+[a-z]?)\b")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// A round arbiter's ruling named by its trigger, `ask:lane-ejects-develop-ticks`, its capitals and underscores its own
// (`ask:444-T02-field-round-15`, `ask:444-T03-lane_wells-round-3`), a closing hyphen the prose's.
static RULING: LazyLock<Regex> = LazyLock::new(|| {
    l7r_text::regex::build(r"\bask:[A-Za-z0-9_](?:[A-Za-z0-9_-]*[A-Za-z0-9_])?")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// The change marker of a task line.
static MARKER: LazyLock<Regex> = LazyLock::new(|| {
    l7r_text::regex::build(r"\bchanges `?([A-Z][A-Z0-9_]*)\.([a-z][a-z0-9_]*)")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// The rules that a task's `line` says it changes: each after the marker, in its words or in its file's `rule` field, which stands on the
// line as the tag `[rule: ...]`; and each that the field says it adds. One it only serves is not among them.
// PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.rule_named_at_filing
fn marked(line: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for c in MARKER.captures_iter(line).map_while(Result::ok) {
        let group = |i: usize| c.get(i).map_or("", |m| m.as_str()).to_owned();
        out.push((group(1), group(2)));
    }
    if let Some(Ok(Said::Rules(named))) = rule::of_line(line).map(rule::read) {
        let new = named.into_iter().filter(|n| n.way == Way::Adds);
        out.extend(new.map(|n| (n.ident, n.rule)));
    }
    out
}

// A task's number and its letter: a late note's task, `S12a`, is another than its host's `S12`.
pub(super) type Number = (u32, Option<char>);

// The number of the task id `id`, `T06` or `S12a`; none for any other word.
pub(super) fn number(id: &str) -> Option<Number> {
    let own = id.get(1..).filter(|_| l7r_text::py_text::is_task(id))?;
    let digits = own.trim_end_matches(|c: char| c.is_ascii_lowercase());
    Some((digits.parse().ok()?, own[digits.len()..].chars().next()))
}

// One id `ids` reads: the feature, the number and the id as written.
type HistoryRow = (String, Number, String);

// What `IDS` found, as the feature and its list of ids: a standalone task's feature is the word `standalone`.
fn found<'t>(c: &fancy_regex::Captures<'t>) -> (&'t str, &'t str) {
    let group = |i: usize| c.get(i).map(|m| m.as_str());
    match group(3) {
        Some(id) => (STANDALONE, id),
        None => (group(1).unwrap_or_default(), group(2).unwrap_or_default()),
    }
}

// Each `<feature> T<n>` id of `text`, in order, each once by its number: the feature, the number and the id as written
// (`483 T06`); a standalone task's `S12` as `standalone S12`.
pub(super) fn ids(text: &str) -> Vec<HistoryRow> {
    let mut out: Vec<HistoryRow> = Vec::new();
    for c in IDS.captures_iter(text).map_while(Result::ok) {
        let (feature, list) = found(&c);
        for t in list.split(", ") {
            let n = number(t).unwrap_or_default();
            if !out.iter().any(|(f, m, _)| f == feature && *m == n) {
                out.push((feature.to_owned(), n, format!("{feature} {t}")));
            }
        }
    }
    out
}

// The last `<feature> T<n>` id of `text`: the feature and the task, of a list its last.
pub(super) fn last_id(text: &str) -> Option<(&str, &str)> {
    let c = IDS.captures_iter(text).map_while(Result::ok).last()?;
    let (feature, list) = found(&c);
    Some((feature, list.rsplit(", ").next()?))
}

// The task number of a task box `- [ ] T<n> ...`, or a standalone task's `S<n>`, whether it is ticked, and its id as written.
fn task_box(line: &str) -> Option<(Number, bool, String)> {
    let rest = line.strip_prefix("- [")?;
    let mut chars = rest.chars();
    let ticked = match chars.next()? {
        ' ' => false,
        'x' | 'X' => true,
        _ => return None,
    };
    let id = chars.as_str().strip_prefix("] ")?;
    let own = id.split(|c: char| !c.is_ascii_alphanumeric()).next()?;
    Some((number(own)?, ticked, own.to_owned()))
}

// Every feature directory, open or closed, sorted, with its feature number: its path from `root`; the standalone tasks'
// home last, by their word.
pub(super) fn features(root: &Path) -> Vec<(String, String)> {
    let mut dirs: Vec<(String, String)> = l7r_records::features::feature_dirs(&root.join("specs"))
        .iter()
        .filter_map(|path| {
            let d = l7r_records::features::py_name(path);
            let feature = d
                .get(..3)
                .filter(|f| f.bytes().all(|b| b.is_ascii_digit()))?;
            d[3..].starts_with('-').then(|| {
                (
                    feature.to_owned(),
                    l7r_records::features::lookup::place_of(path).1,
                )
            })
        })
        .collect();
    dirs.sort();
    let home = l7r_records::features::spec_dir::rel(root, STANDALONE);
    dirs.push((STANDALONE.to_owned(), home));
    dirs
}

// A feature directory's tasks, as paths from `root`, each with its text: `tasks.md`, whose open task lines are left out, `tasks-done.md`,
// the archive's parts in order, then each task's own file, its text the line a list would hold. Read as asked, since a reader mostly finds
// its line early.
fn task_files<'r>(root: &'r Path, dir: &str) -> impl Iterator<Item = (String, String)> + 'r {
    let own = task_view::of_dir(&root.join(dir));
    list_files(root, dir)
        .into_iter()
        .map(|file| {
            let text = std::fs::read_to_string(root.join(&file)).unwrap_or_default();
            (file, l7r_records::features::tasks::listed_in(&text))
        })
        .chain(own.into_iter().map(|f| {
            let line = task_view::line(&f);
            (f.path, line)
        }))
}

// The lists among them.
fn list_files(root: &Path, dir: &str) -> Vec<String> {
    let mut out: Vec<String> = ["tasks.md", "tasks-done.md"]
        .iter()
        .map(|f| format!("{dir}/{f}"))
        .filter(|f| root.join(f).is_file())
        .collect();
    out.extend(md_files(root, &format!("{dir}/archive/tasks-done")));
    out
}

// The `.md` files directly under `sub`, as paths from `root`, sorted; none where it is no directory.
pub(super) fn md_files(root: &Path, sub: &str) -> Vec<String> {
    let mut parts: Vec<String> = std::fs::read_dir(root.join(sub))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|f| {
            Path::new(f)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md"))
        })
        .map(|f| format!("{sub}/{f}"))
        .collect();
    parts.sort();
    parts
}

// Whether a problem of `dir`'s task lines can name one of `delta`'s files: each names its task file and its ident, so it is one of the
// directory's own files, or any file of an ident. The standalone tasks stand in more than one folder, so any file under `specs/`
// asks for theirs.
fn reached(delta: &[String], feature: &str, dir: &str) -> bool {
    let under = |f: &str, dir: &str| f.strip_prefix(dir).is_some_and(|r| r.starts_with('/'));
    delta.iter().any(|f| {
        under(f, DIR) || under(f, dir) || feature == STANDALONE && f.starts_with(refs::SPECS)
    })
}

// `history_on_change`: each ticked, marked task line whose task the marked ident's history.md does not name. With `delta`, the files a
// builder's work changes, only the task lines a problem of theirs could name: every feature's took a third of a builder's check, and
// each builder waits on it several times a task.
pub(super) fn check(root: &Path, delta: Option<&[String]>, problems: &mut Vec<String>) {
    let mut histories: BTreeMap<String, Option<Vec<HistoryRow>>> = BTreeMap::new();
    for (feature, dir) in features(root) {
        if delta.is_some_and(|d| !reached(d, &feature, &dir)) {
            continue;
        }
        #[cfg(test)]
        super::asked("task lines");
        for (file, text) in task_files(root, &dir) {
            if !text.contains("changes ") && !text.contains("[rule: ") {
                continue;
            }
            for (n, line) in text.lines().enumerate() {
                let Some((task, true, written)) = task_box(line) else {
                    continue;
                };
                for (ident, rule) in marked(line) {
                    let named = histories.entry(ident.clone()).or_insert_with(|| {
                        review::new_layout(root, &ident)
                            .then(|| ids(&super::history::text(&root.join(DIR).join(&ident))))
                    });
                    let Some(named) = named else {
                        continue;
                    };
                    if named.iter().any(|(f, t, _)| *f == feature && *t == task) {
                        continue;
                    }
                    problems.push(format!(
                        "{file}:{}: {feature} {written} changes {ident}.{rule}, and {DIR}/{ident}/history.md names no {feature} {written} - add the entry that weighs the change (Weighed, Taken, Rejected, Reopens), naming {feature} {written} {}",
                        n + 1,
                        format::rule("history_on_change")
                    ));
                }
            }
        }
    }
}

// The task line of `feature`'s task `n`, with its file, from the first task file holding its box: the box's line and the indented
// lines that wrap it, whole, since a reason may stand in any of them.
pub(super) fn task_line(
    root: &Path,
    dirs: &[(String, String)],
    feature: &str,
    n: Number,
) -> Option<(String, String)> {
    for (_, dir) in dirs.iter().filter(|(f, _)| f == feature) {
        for (file, text) in task_files(root, dir) {
            let mut lines = text
                .lines()
                .skip_while(|l| task_box(l).is_none_or(|(t, ..)| t != n));
            if let Some(first) = lines.next() {
                let wrapped =
                    lines.take_while(|l| l.starts_with([' ', '\t']) && !l.trim().is_empty());
                let whole = std::iter::once(first)
                    .chain(wrapped)
                    .collect::<Vec<_>>()
                    .join("\n");
                return Some((file, whole));
            }
        }
    }
    None
}

// A feature's plan decisions named after its number, `243 D1, D2`, `243 D3 to D5`, `485 plan D2/D5`, `461 T136, D21`: the feature
// and the list as written.
static DECISIONS: LazyLock<Regex> = LazyLock::new(|| {
    l7r_text::regex::build(
        r"\bF?(\d{3})(?: |\.(?=T))(?:plan )?(?:T\d+, )*(D\d+[a-z]?(?:(?:, and |, | and | to |-|/)D\d+[a-z]?)*)",
    )
    .unwrap_or_else(|e| unreachable!("{e}"))
});

// Each `<feature> D<n>` of `text`, in order, once each: the feature and the decision's id, a range `D3 to D5` or `D1-D5` read as
// every decision in it.
pub(super) fn decision_ids(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for c in DECISIONS.captures_iter(text).map_while(Result::ok) {
        let group = |i: usize| c.get(i).map_or("", |m| m.as_str());
        let list = group(2).replace(" to ", "-");
        for part in list.split([',', '/']).flat_map(|p| p.split(" and ")) {
            let ids: Vec<&str> = part
                .split('-')
                .map(str::trim)
                .filter(|d| !d.is_empty())
                .collect();
            let number = |d: &str| d.strip_prefix('D').and_then(|n| n.parse::<u32>().ok());
            let expanded: Vec<String> = match ids.as_slice() {
                [a, b] => match (number(a), number(b)) {
                    (Some(x), Some(y)) if x <= y => (x..=y).map(|n| format!("D{n}")).collect(),
                    _ => ids.iter().map(|d| (*d).to_owned()).collect(),
                },
                _ => ids.iter().map(|d| (*d).to_owned()).collect(),
            };
            for id in expanded {
                if !out.iter().any(|(f, d)| f == group(1) && *d == id) {
                    out.push((group(1).to_owned(), id));
                }
            }
        }
    }
    out
}

// Decision `id`'s block in `feature`'s plan, as `make plan-section T=<id>` prints it, else in its spec (spec.md, then its parts
// under spec/, in order), since some features keep their decisions there; with its file.
pub(super) fn decision(
    root: &Path,
    dirs: &[(String, String)],
    feature: &str,
    id: &str,
) -> Option<(String, String)> {
    dirs.iter()
        .filter(|(f, _)| f == feature)
        .find_map(|(_, dir)| {
            l7r_gate_plan::plan::decision(&root.join(dir), id)
                .map(|(file, block)| (format!("{dir}/{file}"), block))
                .or_else(|| {
                    std::iter::once(format!("{dir}/spec.md"))
                        .chain(md_files(root, &format!("{dir}/spec")))
                        .find_map(|file| {
                            let text = std::fs::read_to_string(root.join(&file)).ok()?;
                            l7r_gate_plan::plan::decision_in(&text, id).map(|block| (file, block))
                        })
                })
        })
}

// The ruling recorded for `trigger` in a feature, with its file: its ruling, why and what.
fn ruling(root: &Path, dirs: &[(String, String)], trigger: &str) -> Option<(String, String)> {
    for (_, dir) in dirs {
        let home = root.join(dir);
        let text = rulings::text(&home);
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
            let (file, _) = rulings::found(&home, trigger)?;
            return Some((file, said.join(" - ")));
        }
    }
    None
}

// `reasons_sourced`'s bundle section: under each history.md entry's heading, the task line of each id it names, the block of each
// plan decision, the ruling of each trigger and the text of each other form (`named.rs`), or that none was found.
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
    let mut given = Vec::new();
    for (heading, body) in entries {
        let _ = write!(md, "\n### {heading}\n\n");
        // history.md is hard-wrapped, so an id can stand across a line break
        let flat = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
        let heading = flat(heading);
        let whole = format!("{heading}\n{}", flat(&body));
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
        for (feature, id) in decision_ids(&whole) {
            match decision(root, &dirs, &feature, &id) {
                Some((file, block)) => {
                    let _ = write!(
                        md,
                        "- {feature} {id} ({file}):\n\n{}",
                        review::fenced(block.trim_end())
                    );
                }
                None => {
                    let _ = writeln!(md, "- {feature} {id}: no plan decision found");
                }
            }
        }
        md.push_str(&super::named::sources(
            root, &dirs, &heading, &whole, &mut given,
        ));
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
