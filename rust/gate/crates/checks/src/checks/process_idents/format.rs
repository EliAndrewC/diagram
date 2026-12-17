// The GM's format standards, the checked ones (feature 483 T14, T13 folded in; spec US7 scenarios 4 and 5, FR-026, FR-027,
// SC-015, SC-016; plan D13): `docs/process/process-format.md` names each standard once, `checked` or `judged`; this module
// refuses the checked ones no other module holds, each refusal naming its rule, on a new-layout ident alone - but `no_ok_ident`,
// asked of every ident. The rest of the checked rules are held where they were built ([`HELD_ELSEWHERE`]); the judged ones are
// the `process-format` agent's (`review.rs` bundles them).
//
// WHY: the standards set in his reviews of the pilot (2026-12-09, -10 and -11) were written into the pilot alone; the roll-out
// rewrites 106 idents, and a standard checked when the pilot was made is left to drift in the rest (the GM, 2026-12-11: "do we
// have adversarial subagent reviews for all of these standards ... something will be checking whether we did things correctly?").

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use super::place;

// The standards file (plan D13's path).
pub(super) const STANDARDS: &str = "docs/process/process-format.md";

// The checked rules this module refuses, each a `checked` rule of [`STANDARDS`].
pub(super) const CHECKED_HERE: [&str; 8] = [
    "no_title",
    "no_file_index",
    "history_bullets",
    "runs_under_entries",
    "why_no_ids",
    "no_clone_words",
    "escapes_backticked",
    "no_ok_ident",
];

// The checked rules held where they were built: `summary_first` by `summary.rs` (and an absent summary here), `measured_runs` by
// `ident.rs`, `refs_generated` by `refs.rs`, `rule_names` by `rules.rs`, `measurement_recorded` by `measurement.rs`,
// `tested_behaviors_stated` by `tested.rs` (485 T131).
pub(super) const HELD_ELSEWHERE: [&str; 6] = [
    "summary_first",
    "measured_runs",
    "refs_generated",
    "rule_names",
    "measurement_recorded",
    "tested_behaviors_stated",
];

// The decision's own prose files, each read for the rules of its text; `measurements/CLAUDE.md` is its tools' card. Its history,
// history.md and its parts (477 T695), is read beside them.
const PROSE: [&str; 3] = ["CLAUDE.md", "why.md", "measurements/CLAUDE.md"];

// The standard files, as a list line of an index opens with one (US5 scenario 2's set).
const STANDARD_FILES: [&str; 7] = [
    "CLAUDE.md",
    "ident.json",
    "why.md",
    "history.md",
    "refs.json",
    "measurements/",
    "measurements",
];

// A history entry's labels (US6 scenarios 1 and 2: his four and Measurements, no other).
const LABELS: [&str; 5] = ["Weighed", "Taken", "Rejected", "Reopens", "Measurements"];

// A clone-era word (US6 scenario 8).
static CLONE: LazyLock<Regex> = LazyLock::new(|| {
    l7r_shared::regex::build(r"(?i)\bclones?\b").unwrap_or_else(|e| unreachable!("{e}"))
});

// An escape token (US7 scenario 4: the guards' 81 end so, observed 2026-12-11).
static ESCAPE: LazyLock<Regex> = LazyLock::new(|| {
    l7r_shared::regex::build(r"\b[A-Z][A-Z0-9_]*_OK\b").unwrap_or_else(|e| unreachable!("{e}"))
});

// A refusal's closing words, naming its rule.
pub(super) fn rule(name: &str) -> String {
    format!("({STANDARDS} `{name}`)")
}

// `no_ok_ident`, asked of every ident: an ident's name ending `_OK` reads as an escape token.
pub(super) fn name(ident: &str, problems: &mut Vec<String>) {
    if ident.ends_with("_OK") {
        problems.push(format!("{} is an ident ending _OK, the form of a guard's escape token - rename the decision so its name says what it decides {}", place(ident), rule("no_ok_ident")));
    }
}

// The checked rules of a new-layout ident's files.
pub(super) fn check(ident: &str, dir: &Path, v: &Value, problems: &mut Vec<String>) {
    if v.get("summary").is_none() {
        problems.push(format!("{}ident.json holds no summary - a new-layout ident's card opens with it, one line of about 80 characters {}", place(ident), rule("summary_first")));
    }
    for file in PROSE {
        let Ok(text) = std::fs::read_to_string(dir.join(file)) else {
            continue;
        };
        let at = format!("{}{file}", place(ident));
        prose(&at, &text, problems);
        if file == "why.md" {
            why(&at, &text, problems);
        }
        // every line but the history's, whose Weighed bullets and run lines keep their date's term (FR-023: the system as it stands)
        for (n, line) in text.lines().enumerate() {
            clone(&at, n + 1, line, problems);
        }
    }
    // the history's files, each by its own path, its runs named across them all
    let mut named: Vec<(String, String)> = Vec::new();
    let files = super::history::files(dir);
    for (file, text) in &files {
        let at = format!("{}{file}", place(ident));
        prose(&at, text, problems);
        history(&at, text, &mut named, problems);
    }
    if !files.is_empty() {
        runs(ident, dir, &named, problems);
    }
}

// `no_title`, `no_file_index` and `escapes_backticked`, of any of the decision's prose files.
fn prose(at: &str, text: &str, problems: &mut Vec<String>) {
    let mut index = 0;
    let mut fenced = false;
    for (n, line) in text.lines().enumerate() {
        let n = n + 1;
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if line.starts_with("# ") {
            problems.push(format!(
                "{at}:{n}: a title heading, {line} - the path names the file; cut it {}",
                rule("no_title")
            ));
        }
        if line.contains("Files here") {
            problems.push(format!("{at}:{n}: a \"Files here\" index - the standard files are the format's, said once there; cut it {}", rule("no_file_index")));
        }
        let opens = line
            .trim_start()
            .strip_prefix("- ")
            .map(|item| item.trim_start_matches(['*', '`']))
            .is_some_and(|item| {
                STANDARD_FILES.iter().any(|f| {
                    item.strip_prefix(f).is_some_and(|rest| {
                        !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_')
                    })
                })
            });
        index = if opens { index + 1 } else { 0 };
        if index == 2 {
            problems.push(format!("{at}:{n}: a list of the standard files - the set is the format's, said once there; cut it {}", rule("no_file_index")));
        }
        for token in unquoted(line) {
            problems.push(format!("{at}:{n}: the escape {token} outside backticks - write it `{token}`, the literal the guard matches, so it never reads as a decision's name {}", rule("escapes_backticked")));
        }
    }
}

// Each escape token of `line` standing outside a backticked span.
fn unquoted(line: &str) -> Vec<String> {
    line.split('`')
        .step_by(2)
        .flat_map(|part| {
            ESCAPE
                .find_iter(part)
                .map_while(Result::ok)
                .map(|m| m.as_str().to_owned())
                .collect::<Vec<_>>()
        })
        .collect()
}

// `no_clone_words` on one line.
fn clone(at: &str, n: usize, line: &str, problems: &mut Vec<String>) {
    if let Ok(Some(m)) = CLONE.find(line) {
        problems.push(format!("{at}:{n}: \"{}\", the old system of clones - name the tree as it stands (the coordinator's tree, a pool tree, the lane's tree) {}", m.as_str(), rule("no_clone_words")));
    }
}

// `why_no_ids`: no `Origin:` line and no feature or task id.
fn why(at: &str, text: &str, problems: &mut Vec<String>) {
    for (n, line) in text.lines().enumerate() {
        let n = n + 1;
        let bare = line.trim_start().trim_start_matches(['-', '*', ' ']);
        if bare.starts_with("Origin:") {
            problems.push(format!("{at}:{n}: an Origin line - history.md's entries carry where the rule came from; cut it {}", rule("why_no_ids")));
        }
        if let Ok(Some(m)) = super::refs::ID.find(line) {
            problems.push(format!("{at}:{n}: the task id {} - why.md names no feature or task, history.md's entries carry them {}", m.as_str(), rule("why_no_ids")));
        }
    }
}

// `history_bullets` and `no_clone_words` of one of the history's files, at `at` (history.md or a part, 477 T695): each entry a
// heading and bold-labeled bullets, a nested bullet under Measurements alone, no "clone" in a Taken or Reopens bullet; the run
// lines under its entries' Measurements added to `named`, by entry, for `runs`.
fn history(at: &str, text: &str, named: &mut Vec<(String, String)>, problems: &mut Vec<String>) {
    let bullets = |n: usize, line: &str| {
        format!("{at}:{n}: {line} - an entry is a `## ` heading and bullets, each `- **<label>**: ...`, its label one of {}, a run nested under Measurements {}", LABELS.join(", "), rule("history_bullets"))
    };
    let mut entry: Option<(String, usize, usize)> = None;
    let mut label = String::new();
    let close = |entry: &Option<(String, usize, usize)>, problems: &mut Vec<String>| {
        if let Some((heading, n, 0)) = entry {
            problems.push(format!("{at}:{n}: the entry {heading} holds no bullet - write its Weighed, Taken, Rejected and Reopens as bold-labeled bullets {}", rule("history_bullets")));
        }
    };
    for (n, line) in text.lines().enumerate() {
        let n = n + 1;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(heading) = line.strip_prefix("## ") {
            close(&entry, problems);
            if heading
                .trim_start()
                .to_lowercase()
                .starts_with("measurement runs")
            {
                problems.push(format!("{at}:{n}: a \"Measurement runs\" section - each run is a nested bullet under the Measurements of the entry it informed {}", rule("history_bullets")));
            }
            entry = Some((heading.to_owned(), n, 0));
            label.clear();
            continue;
        }
        let Some((heading, _, count)) = entry.as_mut() else {
            problems.push(bullets(n, "a line before the first entry"));
            continue;
        };
        if let Some(item) = line.strip_prefix("- ") {
            let said = item
                .strip_prefix("**")
                .and_then(|r| r.split_once("**"))
                .filter(|(l, rest)| LABELS.contains(l) && rest.starts_with(':'));
            if let Some((l, _)) = said {
                l.clone_into(&mut label);
                *count += 1;
            } else {
                problems.push(bullets(n, "a bullet with no bold label"));
                label.clear();
            }
        } else if label == "Measurements" && line.starts_with(' ') {
            // a run's nested bullet, or the line it runs on to
            named.push((heading.clone(), line.to_owned()));
        } else if line.trim_start().starts_with("- ") {
            problems.push(bullets(n, "a nested bullet outside Measurements"));
        } else if !line.starts_with(' ') {
            problems.push(bullets(n, "a line outside a bullet"));
        }
        if label == "Taken" || label == "Reopens" {
            clone(at, n, line, problems);
        }
    }
    close(&entry, problems);
}

// `runs_under_entries`: each directory of `measurements/results/` named in exactly one entry's Measurements.
fn runs(ident: &str, dir: &Path, named: &[(String, String)], problems: &mut Vec<String>) {
    let mut found: Vec<String> = std::fs::read_dir(dir.join("measurements").join("results"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    found.sort();
    for run in found {
        let mut entries: BTreeSet<&str> = BTreeSet::new();
        for (heading, line) in named {
            if line.contains(&run) {
                entries.insert(heading);
            }
        }
        let held = format!("{}measurements/results/{run}/", place(ident));
        match entries.len() {
            1 => {}
            0 => problems.push(format!("{held} is named under no entry of history.md - list it, a nested bullet under the Measurements of the entry it informed, with what it measured and its conclusion {}", rule("runs_under_entries"))),
            more => problems.push(format!("{held} is named under {more} entries of history.md ({}) - a run informs one entry; name it under that one {}", entries.iter().copied().collect::<Vec<_>>().join("; "), rule("runs_under_entries"))),
        }
    }
}
