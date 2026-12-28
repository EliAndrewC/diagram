// The checked rule `tested_behaviors_stated`: each test of the code citing a new-layout ident says which rule of the ident's card it
// tests. It does so on a comment line opening `Asserts` (`// Asserts <IDENT>.<rule>.`): a Rust `#[test]` in its doc comment or a body
// comment, a guard suite's case (`tested/suite.rs`) in a `#` comment of its section or, under no heading, directly above it. Or the
// test names a rule of another decision so, the one it does assert: a file often cites several, and a test of it seldom holds a rule of
// each (S2309: of 153 older tests refused in four hours, 99 named another decision's rule already). Else the test must be listed in the ident's `untested_by_design` in `ident.json` (`{"tests": "<file>", "<file>::<test>" or "<directory>/",
// "why": ...}`, which covers every test under it: `untested.rs`; one covering no test that owes a rule is refused), or be counted by the baseline. The check refuses a file with any
// other test, naming each. A program checks this, and not the `process-format` agent, because the tests' text would be most of the
// bundle the agent reads, for this one rule.
//
// The baseline (`rust/gate/crates/process_checks/tested-behaviors-baseline.jsonl`) has a row `{"ident", "file", "unstated": <n>}` for each file whose
// tests stood unstated when the rule first reached them. It only shrinks: a file past its row is refused, and a row above what is
// found is refused until it is lowered or taken out.
//
// A test that names a card's rule on no `Asserts` line is refused, whatever entry or row covers it. A builder who converts a decision
// may change a test file only where the file cites the decision, tests code that cites it or states a rule of it on an `Asserts` line
// (`l7r_gate_comments::ident_scope`, whose `asserted` is read here too). If a bare name passed here, the hand-in could refuse the file as
// out of scope. A comment that only mentions a rule and does not test it must name the decision alone, without `.<rule>`.
//
// The tests are found from the code files citing the ident as the tree stands (`refs.rs`'s `Scan::code`: its citations and its rules'
// files), never from the stored `refs.json`. A file that names the ident on `Asserts` lines alone is no such code file. In a builder's tree that file stays as the base had it until the hand-in writes it again,
// so a test the work had just brought in would pass unread. `l7r_gate_comments::test_files` finds them, as it does for a conversion's
// scope: a `.rs` file's own `#[test]`s, its module's `tests.rs` and `tests/` directory, its parent's `tests/<stem>.rs`, and for a
// guard's file, one under the `src/guards/` of a crate of `rust/guard/`, its suite `tests/hooks/test-<guard>.sh`.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_comments::{comment_form, ident_scope, test_files};
use serde_json::Value;

use super::format::rule;
use super::place;

mod suite;

// PROCESS: DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule
// The baseline: the tests that stood unstated when the rule first reached them.
pub(super) const BASELINE: &str = "rust/gate/crates/process_checks/tested-behaviors-baseline.jsonl";
// The ident.json key listing tests untested by design.
pub(super) const DESIGN: &str = "untested_by_design";

// One test of the code citing an ident: its file, its name (a suite case's label) and the words a citation of a rule is read from, a
// line each: a Rust test's doc and body comments; a suite case's section heading and that section's comments, or under no heading the
// comment directly above it.
pub(super) struct Listed {
    pub file: String,
    pub name: String,
    pub text: String,
}

// Each `#[test]` of a Rust file's `text`: its name and its doc and body comments.
fn rust_tests(rel: &str, text: &str, out: &mut Vec<Listed>) {
    let lines: Vec<&str> = text.lines().collect();
    for (at, line) in lines.iter().enumerate() {
        if line.trim() != "#[test]" {
            continue;
        }
        // its doc: the comment run above it, in any comment form
        let mut said: Vec<&str> = comment_form::item_doc(&lines, at)
            .into_iter()
            .map(str::trim)
            .collect();
        let Some((head, sig)) = lines
            .iter()
            .enumerate()
            .skip(at + 1)
            .find(|(_, l)| l.contains("fn "))
        else {
            continue;
        };
        let name = sig
            .split_once("fn ")
            .and_then(|(_, r)| r.split('(').next())
            .unwrap_or_default()
            .trim();
        let close = format!("{}}}", &sig[..sig.len() - sig.trim_start().len()]);
        // its body to its closing brace at its own indent, none where it closes on its signature's line, and never past the
        // next test: read on past a one-line test, the body would take the next test's doc as its own
        let end = if sig.trim_end().ends_with('}') {
            head + 1
        } else {
            lines
                .iter()
                .skip(head + 1)
                .position(|l| *l == close || l.trim() == "#[test]")
                .map_or(lines.len(), |n| head + 1 + n)
        };
        said.extend(
            lines[head + 1..end]
                .iter()
                .filter_map(|l| comment_form::text(l))
                .map(str::trim),
        );
        out.push(Listed {
            file: rel.to_owned(),
            name: name.to_owned(),
            text: said.join("\n"),
        });
    }
}

// Whether `file` names the ident `name`'s rules on `Asserts` lines alone and cites it nowhere: tests of some other code, one of which
// states a rule of it. Taken for code citing the ident, it would owe a rule from every other test it holds (S2312).
fn asserts_alone(root: &Path, name: &str, file: &str) -> bool {
    let text = std::fs::read_to_string(root.join(file)).unwrap_or_default();
    let mut naming = text
        .lines()
        .filter(|l| !super::rules::in_line(name, l).is_empty())
        .peekable();
    naming.peek().is_some()
        && naming.all(|l| ident_scope::asserted(l).is_some())
        && !ident_scope::cites(&text, name)
}

// The test files that owe a rule of the ident `name`: those of `code`, less the files there that name its rules in a test's own
// statement alone ([`asserts_alone`]).
// PROCESS: DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule
fn owing(root: &Path, name: &str, code: &[String]) -> Vec<String> {
    let cites = |f: &&String| !asserts_alone(root, name, f);
    let citing: Vec<String> = code.iter().filter(cites).cloned().collect();
    test_files::of(root, &citing)
}

// The tests of `code`, the files citing an ident, in the order found.
pub(super) fn listed(root: &Path, code: &[String]) -> Vec<Listed> {
    let mut out = Vec::new();
    for rel in test_files::of(root, code) {
        let text = std::fs::read_to_string(root.join(&rel)).unwrap_or_default();
        if Path::new(&rel)
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("sh"))
        {
            suite::cases(&rel, &text, &mut out);
        } else {
            rust_tests(&rel, &text, &mut out);
        }
    }
    out
}

// The baseline's rows for `ident`: each file's admitted count.
fn baseline(root: &Path, ident: &str) -> BTreeMap<String, u64> {
    std::fs::read_to_string(l7r_text::settings_dir::at(root, BASELINE))
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["ident"].as_str() == Some(ident))
        .filter_map(|v| Some((v["file"].as_str()?.to_owned(), v["unstated"].as_u64()?)))
        .collect()
}

// The first rule of the ident `name`, whose card names `card`, that `text` names.
fn named(name: &str, card: &[(String, usize)], text: &str) -> Option<String> {
    super::rules::in_line(name, text)
        .into_iter()
        .find(|r| card.iter().any(|(c, _)| *r == format!("{name}.{c}")))
}

// Whether the test `t` states a rule of the ident `name`, whose card names `card`: names it on an `Asserts` line.
pub(super) fn stated(name: &str, card: &[(String, usize)], t: &Listed) -> bool {
    t.text
        .lines()
        .filter_map(ident_scope::asserted)
        .any(|said| named(name, card, said).is_some())
}

// Whether the test `t` states a rule of any decision whose card, as it stands under `root`, names it: a name no card has is no rule.
fn states_another(root: &Path, t: &Listed) -> bool {
    let word = |c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '.');
    t.text
        .lines()
        .filter_map(ident_scope::asserted)
        .flat_map(|said| said.split(word))
        .filter_map(|w| Some((w.split_once('.')?.0, w)))
        .filter(|(name, _)| crate::checks::process_coverage::ledger::ident_form(name))
        .any(|(name, w)| {
            let card = super::rules::card(root, name, &mut Vec::new());
            named(name, &card, w).is_some()
        })
}

// The line stating `rule` in the test file `file`, a comment of its kind.
fn form(file: &str, rule: &str) -> String {
    let marker = if file.ends_with(".rs") { "//" } else { "#" };
    format!("`{marker} Asserts {rule}.`")
}

// The refusal of each file of `tests` whose tests name a rule of the card on no `Asserts` line, each test with the line to write.
fn bare(name: &str, card: &[(String, usize)], tests: &[Listed], problems: &mut Vec<String>) {
    let mut found: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for t in tests.iter().filter(|t| !stated(name, card, t)) {
        if let Some(r) = named(name, card, &t.text) {
            let fix = format!("{} ({})", t.name, form(&t.file, &r));
            found.entry(&t.file).or_default().push(fix);
        }
    }
    for (file, fixes) in found {
        problems.push(format!(
            "{file}: a rule of {name} named on no comment line opening `Asserts`, the one form a test states a rule in - write each test's line: {}; a test that only mentions the rule names {name} without it {}",
            fixes.join(", "),
            rule("tested_behaviors_stated")
        ));
    }
}

// An entry of the ident's `untested_by_design`: the tests it names, whether it gives a why, whether it covers a test found, and
// whether one it covers stands in a file that owes the ident a rule ([`owing`]).
struct Entry {
    tests: String,
    why: bool,
    found: bool,
    owed: bool,
}

// The refusal of each entry of `design`, the list in `json`, that nothing asks for: it covers no test found, or tests only of files
// that owe the ident `name` no rule. Left in silence, the second kind had grown to 193 of 2,208 entries (S2322, S2353).
// PROCESS: DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule
fn unasked(json: &str, name: &str, design: &[Entry], problems: &mut Vec<String>) {
    for e in design.iter().filter(|e| !e.owed) {
        let why = if e.found {
            format!("covers only tests that owe {name} no rule, their files naming it on `Asserts` lines alone")
        } else {
            format!("names no test of the code citing {name}")
        };
        problems.push(format!(
            "{json}: the {DESIGN} entry {} {why} - take it out {}",
            e.tests,
            rule("tested_behaviors_stated")
        ));
    }
}

// PROCESS: DECISION_FILES_HELD_TO_FORMAT.tests_name_their_rule
// `tested_behaviors_stated` of the new-layout ident `name`, cited by the files `code`, its `ident.json` `v`.
pub(super) fn check(
    root: &Path,
    name: &str,
    code: &[String],
    v: &Value,
    problems: &mut Vec<String>,
) {
    let mut scratch = Vec::new();
    let card = super::rules::card(root, name, &mut scratch);
    let rules: Vec<String> = card.iter().map(|(r, _)| format!("{name}.{r}")).collect();
    let tests = listed(root, code);
    let owing = owing(root, name, code);
    bare(name, &card, &tests, problems);
    // the entries listed untested by design
    let json = format!("{}ident.json", place(name));
    let mut design: Vec<Entry> = Vec::new();
    for entry in v
        .get(DESIGN)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(tests) = entry.get("tests").and_then(Value::as_str) else {
            problems.push(format!("{json}: an {DESIGN} entry names no tests - write {{\"tests\": \"<file>\", \"<file>::<test>\" or \"<directory>/\", \"why\": \"<why>\"}} {}", rule("tested_behaviors_stated")));
            continue;
        };
        let why = entry
            .get("why")
            .and_then(Value::as_str)
            .is_some_and(|w| !w.trim().is_empty());
        if !why {
            problems.push(format!("{json}: the {DESIGN} entry {tests} gives no why - say why its tests state no rule of the card (a seam, a parser's corner, plumbing) {}", rule("tested_behaviors_stated")));
        }
        design.push(Entry {
            tests: tests.to_owned(),
            why,
            found: false,
            owed: false,
        });
    }
    // the unstated tests, by file
    let mut unstated: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for t in &tests {
        // a bare name is refused above, in its own words
        if named(name, &card, &t.text).is_some() {
            continue;
        }
        let owes = owing.contains(&t.file);
        let mut covered = false;
        for e in &mut design {
            if super::untested::covers(&e.tests, &t.file, &t.name) {
                e.found = true;
                e.owed |= owes;
                covered |= e.why;
            }
        }
        if !covered && owes && !states_another(root, t) {
            unstated
                .entry(t.file.clone())
                .or_default()
                .push(t.name.clone());
        }
    }
    unasked(&json, name, &design, problems);
    let admitted = baseline(root, name);
    let cite = |file: &str| {
        rules.first().map_or_else(
            || {
                format!(
                    "its card names no rule - name the rule each states on {}CLAUDE.md",
                    place(name)
                )
            },
            |first| {
                format!(
                    "state the rule each asserts on a comment line of its own, {} (one of {}), in a Rust test's doc or body, a suite case's section or, under no heading, the comment directly above it, or the rule of another decision it does assert",
                    form(file, first),
                    rules.join(", ")
                )
            },
        )
    };
    for (file, names) in &unstated {
        let count = names.len();
        let allowed = admitted.get(file).copied().unwrap_or(0);
        if count as u64 <= allowed {
            continue;
        }
        let plural = if count == 1 { "test" } else { "tests" };
        let mut said = format!(
            "{file}: {count} {plural} of the code citing {name} names no rule of its card: {} - ",
            names.join(", ")
        );
        if allowed > 0 {
            let _ = write!(said, "the baseline ({BASELINE}) admits {allowed}; ");
        }
        problems.push(format!(
            "{said}{}, or list it in {json}'s {DESIGN} with why {}",
            cite(file),
            rule("tested_behaviors_stated")
        ));
    }
    for (file, allowed) in &admitted {
        let count = unstated.get(file).map_or(0, Vec::len) as u64;
        if count < *allowed {
            let fix = if count == 0 {
                "take the row out".to_owned()
            } else {
                format!("lower it to {count}")
            };
            problems.push(format!("{BASELINE}: {name}'s row for {file} admits {allowed} unstated tests, {count} are - {fix} {}", rule("tested_behaviors_stated")));
        }
    }
}
