// The operative documents must describe the coverage floor the tree actually has.
// PROCESS: COVERAGE_FLOOR_FULL.documents_tell_floor
// The floor is `make static`'s `rust cover` step. A document that a session reads before acting and that puts it elsewhere, in a
// configuration key or a Makefile flag of the Python engine's, sends the session to a place that holds no floor. Readers of the prose
// kept missing such a sentence, so its words are searched for.

use std::path::{Path, PathBuf};

use karo_records::features::splitlines;
use karo_text::py_text::strip;

use super::{files_in, re, read, rel};

// The files a session reads before it acts. A document not listed here is free to be a historical record; these are the ones that instruct.
static OPERATIVE: karo_project::Kept<[&str; 11]> = karo_project::Kept::new(|| {
    [
        "CLAUDE.md",
        "docs/instructions/any-session.md",
        "docs/instructions/main-session.md",
        "docs/instructions/any-code.md",
        ".tooling/templates/plan-template.md",
        "docs/process/efficiency-tooling.md",
        karo_text::data_dir::path("CLAUDE.md"),
        "pool/CLAUDE.md",
        "tests/CLAUDE.md",
        "docs/process/MAP_RULE_KEPT_BY_ITS_PLACER/CLAUDE.md",
        "pool/CONVERSION.md",
    ]
});

// A moved or renamed document must be re-pointed here: passed over in silence, it would leave its check checking nothing.
fn missing(root: &Path, named: &[&str]) -> Vec<String> {
    named
        .iter()
        // a project with no data folder has no such document of it
        .filter(|p| !p.starts_with('/') && !root.join(p).is_file())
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

// A sentence that puts the floor in the coverage configuration or in a `coverage report` command, the Python engine's two places for it.
// The Rust step's own flag is `--fail-under-lines`, which these words do not match.
fn prescribed(root: &Path) -> Vec<String> {
    let names = re(r"\bfail_under\b|\[tool\.coverage\b|\bcoverage report --fail-under\b(?!-)");
    let excused = re(
        r"\bnot\b|never|omits|deliberately|used to|no longer|would break|forbid|retired|was deleted|were deleted",
    );
    let mut bad = Vec::new();
    for p in operative(root) {
        let text = read(&p);
        let lines = splitlines(&text);
        for (at, line) in lines.iter().enumerate() {
            if names.is_match(line).unwrap_or(false)
                && !excused.is_match(&window(&lines, at)).unwrap_or(false)
            {
                bad.push(format!("{}:{}: {} - this tells of a coverage floor the gate does not have; the floor is `make static`'s `rust cover` step: describe that", rel(&p, root), at + 1, shown(line, 90)));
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

// The scan: the operative documents stand, and none tells the coverage floor wrong.
pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    [|at: &Path| missing(at, &*OPERATIVE), prescribed, deferred]
        .iter()
        .flat_map(|ask| ask(root))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Catches a retired place for the floor told as current, and the Rust step's own flag refused as one.
    // Asserts COVERAGE_FLOOR_FULL.documents_tell_floor.
    #[test]
    fn each_retired_place_of_the_floor_is_refused_and_the_rust_step_is_not() {
        let dir = crate::checks::scratch("docs-mechanism-places");
        for (line, refused) in [
            ("Set `fail_under = 100`.", true),
            ("The floor is in `[tool.coverage.report]`.", true),
            ("The floor is `coverage report --fail-under=100`.", true),
            ("`coverage report --fail-under=100` was deleted.", false),
            (
                "`rust cover` runs `cargo llvm-cov --fail-under-lines 100`.",
                false,
            ),
            ("The coverage report --fail-under-lines 100 prints.", false),
        ] {
            crate::checks::tests::put(&dir, "CLAUDE.md", line);
            assert_eq!(prescribed(&dir).len(), usize::from(refused), "{line}");
        }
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
        assert_eq!(prescribed(&dir), ["docs/process/efficiency-tooling/part-1.md:1: Put `fail_under = 100` in the config. - this tells of a coverage floor the gate does not have; the floor is `make static`'s `rust cover` step: describe that"]);
        assert_eq!(deferred(&dir), ["docs/process/efficiency-tooling/part-2.md:1: The floors are deferred to the full run. - this describes the retired deferral as current; a plain `make done` enforces the floors"]);
    }

    // Catches a page of rules that every session has, moved out of the root file and no longer read here.
    // Asserts COVERAGE_FLOOR_FULL.documents_tell_floor.
    #[test]
    fn the_pages_that_the_root_file_imports_are_read() {
        for page in ["any-session.md", "main-session.md", "any-code.md"] {
            let dir = crate::checks::scratch(&format!("docs-mechanism-{page}"));
            let at = format!("docs/instructions/{page}");
            crate::checks::tests::put(&dir, &at, "Put `fail_under = 100` in the config.\n");
            assert!(prescribed(&dir)[0].starts_with(&format!("{at}:1: ")));
        }
    }

    // Asserts COVERAGE_FLOOR_FULL.documents_tell_floor.
    #[test]
    fn a_seeded_document_is_caught() {
        karo_project::testkit::shop();
        let dir = crate::checks::scratch("docs-mechanism");
        assert_eq!(missing(&dir, &*OPERATIVE).len(), OPERATIVE.len());
        for &p in OPERATIVE.iter() {
            crate::checks::tests::put(&dir, p, "");
        }
        assert_eq!(missing(&dir, &*OPERATIVE), Vec::<String>::new());
        // a project with no data folder is not told that it lacks that folder's document
        assert_eq!(missing(&dir, &["/CLAUDE.md"]), Vec::<String>::new());
        crate::checks::tests::put(&dir, "CLAUDE.md", "a\nPut `fail_under = 100` in the config.\nb\n\nc\nd\nThe config deliberately omits\n`fail_under = 100` in the config.\nThe floors are deferred to the full run.\nThe floors were retired; deferred to `make done FULL=1` printed.\n");
        assert_eq!(prescribed(&dir), ["CLAUDE.md:2: Put `fail_under = 100` in the config. - this tells of a coverage floor the gate does not have; the floor is `make static`'s `rust cover` step: describe that"]);
        assert_eq!(deferred(&dir), ["CLAUDE.md:9: The floors are deferred to the full run. - this describes the retired deferral as current; a plain `make done` enforces the floors"]);
    }
}
