// The operative documents must describe the coverage mechanism the tree actually has.
// PROCESS: COVERAGE_FLOOR_FULL.documents_tell_floor
// A document that a session reads before acting must not name the wrong place for the floor. One that says the floor is `fail_under = 100`
// in `[tool.coverage.report]` invites a session to put it there, where `pytest-cov` reads it: the floor would then fire on every partial
// run, and before a run's own failures are reported, when it is meant to run last. Reading the prose for such a sentence was tried round
// after round and kept missing one; the check asks the config instead.

use std::path::{Path, PathBuf};

use l7r_base::py_text::strip;
use l7r_records::features::splitlines;

use super::{files_in, files_under, re, read, rel, root};

// The files a session reads before it acts. A document not listed here is free to be a historical record; these are the ones that instruct.
const OPERATIVE: [&str; 8] = [
    "CLAUDE.md",
    ".tooling/templates/plan-template.md",
    "docs/process/efficiency-tooling.md",
    "l7r/diagram/CLAUDE.md",
    "docs/guidance/maps/usage.md",
    "tests/CLAUDE.md",
    "docs/guidance/engine/gate.md",
    "docs/guidance/maps/migration-plan.md",
];

// A moved or renamed document must be re-pointed here: passed over in silence, it would leave its check checking nothing.
fn missing(root: &Path) -> Vec<String> {
    OPERATIVE
        .iter()
        .filter(|p| !root.join(p).is_file())
        .map(|p| format!("OPERATIVE names {p}, which does not exist - re-point the list in rust/gate/crates/checks/src/checks/documents/docs_mechanism.rs"))
        .collect()
}

// Each `OPERATIVE` document that exists, followed by the `.md` parts a split left beside it under `<stem>/`. A document over the size bar
// keeps its path as a head naming its parts, so a check that read the head alone would not see a sentence in a part.
fn operative(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for p in OPERATIVE
        .iter()
        .map(|p| root.join(p))
        .filter(|p| p.is_file())
    {
        let parts = files_in(&p.with_extension(""), ".md");
        out.push(p);
        out.extend(parts);
    }
    out
}

// Whether `pyproject.toml` sets `fail_under` in `tool.coverage.report`, by its table header and dotted keys, or an inline table. A
// line scan, not a TOML parser (the workspace has none): it reads the forms TOML allows for the key, outside comments.
fn sets_fail_under(pyproject: &str) -> bool {
    const KEY: &str = "tool.coverage.report.fail_under";
    let bare = |s: &str| {
        s.chars()
            .filter(|c| !matches!(c, '"' | '\'' | ' ' | '\t'))
            .collect::<String>()
    };
    let mut table = String::new();
    for line in splitlines(pyproject) {
        let t = strip(line);
        if t.starts_with('[') {
            table = bare(t.trim_matches(['[', ']']));
        } else if let Some((key, value)) = t.split_once('=').filter(|_| !t.starts_with('#')) {
            let full = [table.as_str(), &bare(key)]
                .iter()
                .filter(|s| !s.is_empty())
                .copied()
                .collect::<Vec<_>>()
                .join(".");
            if full == KEY
                || (KEY.starts_with(&format!("{full}.")) && bare(value).contains("fail_under="))
            {
                return true;
            }
        }
    }
    false
}

// The two lines before `at`, its own and the two after, lowercased: a sentence wraps, so the words that excuse a line are often on the one
// before or after it.
fn window(lines: &[&str], at: usize) -> String {
    lines[at.saturating_sub(2)..(at + 3).min(lines.len())]
        .join(" ")
        .to_lowercase()
}

fn shown(line: &str, n: usize) -> String {
    strip(line).chars().take(n).collect()
}

// `fail_under` is deliberately NOT in `[tool.coverage.report]` - the floor is a command-line flag in the Makefile so it runs last and
// so partial runs do not trip it. A document naming the config key is not describing the mechanism, it is prescribing a change that
// would break it.
fn prescribed(root: &Path) -> Vec<String> {
    if sets_fail_under(&read(&root.join("pyproject.toml"))) {
        return vec!["pyproject.toml sets `fail_under` in [tool.coverage.report] after all - the floor is the Makefile's `coverage report --fail-under=100`; remove the key, or revisit this check and the docs together".to_owned()];
    }
    let names = re(
        r"\[tool\.coverage\.report\][^\n]*fail_under|fail_under[^\n]*\[tool\.coverage\.report\]|`fail_under = 100` in the config",
    );
    let excused = re(r"\bnot\b|never|omits|deliberately|used to|no longer|would break|forbid");
    let mut bad = Vec::new();
    for p in operative(root) {
        let text = read(&p);
        let lines = splitlines(&text);
        for (at, line) in lines.iter().enumerate() {
            if names.is_match(line).unwrap_or(false)
                && !excused.is_match(&window(&lines, at)).unwrap_or(false)
            {
                bad.push(format!("{}:{}: {} - this PRESCRIBES a coverage config key that is not set; the floor is `coverage report --fail-under=100` in the Makefile: describe that", rel(&p, root), at + 1, shown(line, 90)));
            }
        }
    }
    bad
}

// PROCESS: COVERAGE_FLOOR_FULL.every_crate_owes
// A new tool owes 100% coverage the day it lands, without anyone saying so, and no module exempts itself. A module can claim an exemption
// in many wordings, so this asks for the claim and not for one phrase.
fn exempt_claims(root: &Path) -> Vec<String> {
    let claim = re(
        r"(?i)not under the (100%|coverage)|NOT UNDER THE COVERAGE|outside the coverage gate|stays outside the coverage|exempt from the (100%|coverage)|owes no (coverage|tests)",
    );
    // a docstring that says it used to claim an exemption wraps, so the words that excuse it are often on the line above the claim
    let excused = re(r"used to|no longer|this paragraph|the opposite|was removed|abolished");
    let mut bad = Vec::new();
    for p in files_under(&root.join("l7r"), ".py") {
        let text = read(&p);
        let lines = splitlines(&text);
        for (at, line) in lines.iter().enumerate() {
            if claim.is_match(line).unwrap_or(false)
                && !excused.is_match(&window(&lines, at)).unwrap_or(false)
            {
                bad.push(format!("{}:{}: {} - an engine module claiming it owes no coverage, the opt-in the GM abolished; remove the claim", rel(&p, root), at + 1, shown(line, 80)));
            }
        }
    }
    bad
}

// A plain `make done` enforces the coverage floors. A document that says they are deferred sends a session to `make done FULL=1` for a
// floor it already has, and implies that a plain gate can go green below it.
fn deferred(root: &Path) -> Vec<String> {
    let says = re(r"(?i)floors? (are |is )?deferred|deferred to `make done FULL=1`");
    // a line that says it USED to be so, or marks it retired, is the record and is fine
    let record =
        re(r"(?i)retired|had been|used to|was DEFERRED|is what that feature closed|printed");
    let mut bad = Vec::new();
    for p in operative(root) {
        let text = read(&p);
        for (at, line) in splitlines(&text).iter().enumerate() {
            if says.is_match(line).unwrap_or(false) && !record.is_match(line).unwrap_or(false) {
                bad.push(format!("{}:{}: {} - this describes the retired deferral as current; a plain `make done` enforces the floors", rel(&p, root), at + 1, shown(line, 90)));
            }
        }
    }
    bad
}

// Asserts COVERAGE_FLOOR_FULL.documents_tell_floor.
#[test]
fn every_operative_document_exists() {
    assert_eq!(missing(&root()), Vec::<String>::new());
}

// Asserts COVERAGE_FLOOR_FULL.documents_tell_floor.
#[test]
fn no_operative_document_names_a_coverage_key_the_config_does_not_set() {
    assert_eq!(prescribed(&root()), Vec::<String>::new());
}

// Asserts COVERAGE_FLOOR_FULL.every_crate_owes.
#[test]
fn no_engine_module_claims_exemption_from_the_coverage_rule() {
    assert_eq!(exempt_claims(&root()), Vec::<String>::new());
}

// Asserts COVERAGE_FLOOR_FULL.documents_tell_floor.
#[test]
fn no_operative_document_says_the_coverage_floors_are_deferred() {
    assert_eq!(deferred(&root()), Vec::<String>::new());
}

// Asserts COVERAGE_FLOOR_FULL.documents_tell_floor.
#[test]
fn the_config_scan_reads_each_form_of_the_key() {
    assert!(sets_fail_under(
        "[tool.coverage.report]\nfail_under = 100\n"
    ));
    assert!(sets_fail_under(
        "[tool.coverage]\nreport.fail_under = 100\n"
    ));
    assert!(sets_fail_under(
        "[ \"tool\".coverage ]\nreport = { fail_under = 100 }\n"
    ));
    assert!(sets_fail_under("tool.coverage.report.fail_under = 100\n"));
    assert!(!sets_fail_under("[tool.coverage.report]\n# fail_under = 100\nshow_missing = true\n[tool.coverage.run]\nfail_under = 1\n"));
    assert!(!sets_fail_under(
        "[tool.coverage]\nreport = { show_missing = true }\n"
    ));
}

// Asserts COVERAGE_FLOOR_FULL.documents_tell_floor.
#[test]
fn a_split_operative_documents_parts_are_read_and_a_non_md_file_beside_them_is_not() {
    let dir = crate::checks::scratch("docs-mechanism-parts");
    crate::checks::tests::put(&dir, "docs/process/efficiency-tooling.md", "# Head\n");
    crate::checks::tests::put(
        &dir,
        "docs/process/efficiency-tooling/part-1.md",
        "Put `fail_under = 100` in the config.\n",
    );
    crate::checks::tests::put(
        &dir,
        "docs/process/efficiency-tooling/part-2.md",
        "The floors are deferred to the full run.\n",
    );
    crate::checks::tests::put(
        &dir,
        "docs/process/efficiency-tooling/notes.txt",
        "The floors are deferred to the full run.\n",
    );
    assert_eq!(prescribed(&dir), ["docs/process/efficiency-tooling/part-1.md:1: Put `fail_under = 100` in the config. - this PRESCRIBES a coverage config key that is not set; the floor is `coverage report --fail-under=100` in the Makefile: describe that"]);
    assert_eq!(deferred(&dir), ["docs/process/efficiency-tooling/part-2.md:1: The floors are deferred to the full run. - this describes the retired deferral as current; a plain `make done` enforces the floors"]);
}

// Asserts COVERAGE_FLOOR_FULL.every_crate_owes.
// Asserts COVERAGE_FLOOR_FULL.documents_tell_floor.
#[test]
fn a_seeded_document_and_module_are_caught() {
    let dir = crate::checks::scratch("docs-mechanism");
    assert_eq!(missing(&dir).len(), OPERATIVE.len());
    for p in OPERATIVE {
        crate::checks::tests::put(&dir, p, "");
    }
    assert_eq!(missing(&dir), Vec::<String>::new());
    crate::checks::tests::put(&dir, "CLAUDE.md", "a\nPut `fail_under = 100` in the config.\nb\n\nc\nd\nThe config deliberately omits\n`fail_under = 100` in the config.\nThe floors are deferred to the full run.\nThe floors were retired; deferred to `make done FULL=1` printed.\n");
    crate::checks::tests::put(&dir, "l7r/diagram/x.py", "\"\"\"This module is NOT UNDER THE COVERAGE GATE.\n\n\n\nIt used to say: owes no tests.\"\"\"\n");
    assert_eq!(prescribed(&dir), ["CLAUDE.md:2: Put `fail_under = 100` in the config. - this PRESCRIBES a coverage config key that is not set; the floor is `coverage report --fail-under=100` in the Makefile: describe that"]);
    assert_eq!(exempt_claims(&dir), ["l7r/diagram/x.py:1: \"\"\"This module is NOT UNDER THE COVERAGE GATE. - an engine module claiming it owes no coverage, the opt-in the GM abolished; remove the claim"]);
    assert_eq!(deferred(&dir), ["CLAUDE.md:9: The floors are deferred to the full run. - this describes the retired deferral as current; a plain `make done` enforces the floors"]);
    crate::checks::tests::put(
        &dir,
        "pyproject.toml",
        "[tool.coverage.report]\nfail_under = 100\n",
    );
    assert!(prescribed(&dir)[0].starts_with("pyproject.toml sets `fail_under`"));
}
