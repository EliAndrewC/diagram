//! A MEASUREMENT BRIEF'S TOOLS LINE (461 T210; the GM 2026-11-29: "measurement / review tasks should default to producing reusable
//! metrics-gathering scripts, even if those scripts are rarely used"): the measure subcommands a measurement starts from, and the
//! earlier records' scripts whose names share a word with the task's line, so a repeat analysis is run or promoted, not rewritten.
//! WHY: 249 scripts were saved under `docs/records/measurements/` that month and none was reused as a tool; 461 T31's builder made 78 calls,
//! 37 reads and 28 inline snippets, re-deriving what `make task-time` computes.

use std::collections::BTreeSet;
use std::path::Path;

/// The measure subcommands a measurement of the session's own time and load starts from, as the line names them.
pub const TOOLS: &str = "`make task-time`, `make measure-compare A= B=`, `make census SECONDS=` (run_in_background), `make sampler-report`, `make tier-counts`, `make where-time F=`";

/// The most earlier scripts the line names. GUESS, a knob: two keeps the block under its 2,000-character cap on a real tree's path.
/// Three until 474 T31 folded the decision entry's place into the STOP POINT (+78 characters): the block then ran past 2,000 with
/// three of the test's 80-character paths (real ones: median 55, longest 75 of 283 under docs/records/measurements/, counted 2026-12-02).
pub const MOST: usize = 2;

/// Words too common in task lines and record names to tie a script to a question.
const COMMON: [&str; 16] = [
    "about",
    "after",
    "before",
    "every",
    "their",
    "there",
    "these",
    "which",
    "while",
    "where",
    "measure",
    "measured",
    "measurement",
    "measurements",
    "script",
    "scripts",
];

/// The words of `text` that can tie a script to a question: lowercased, five letters or more, letters only, not [`COMMON`].
fn words(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|w| w.len() >= 5 && w.chars().all(|c| c.is_ascii_alphabetic()))
        .filter(|w| !COMMON.contains(&w.as_str()))
        .collect()
}

/// The scripts of `docs/records/measurements/<date>/<record>/` under `clone` (`.py`, `.sh`) whose record or file name shares a word with
/// `lines`, the most shared first, then the newest record, at most [`MOST`].
#[must_use]
pub fn earlier(clone: &Path, lines: &[String]) -> Vec<String> {
    let asked = words(&lines.join(" "));
    let base = clone.join("docs/records/measurements");
    let list = |p: &Path| -> Vec<std::path::PathBuf> {
        let mut v: Vec<_> = std::fs::read_dir(p)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .collect();
        v.sort();
        v
    };
    let mut found: Vec<(usize, String)> = Vec::new();
    for day in list(&base) {
        for record in list(&day).into_iter().filter(|p| p.is_dir()) {
            for file in list(&record) {
                let script = file.extension().is_some_and(|x| x == "py" || x == "sh");
                let rel = file
                    .strip_prefix(clone)
                    .unwrap_or(&file)
                    .display()
                    .to_string();
                let (dir, stem) = (
                    record.file_name().unwrap_or_default(),
                    file.file_stem().unwrap_or_default(),
                );
                let named = words(&format!(
                    "{} {}",
                    dir.to_string_lossy(),
                    stem.to_string_lossy()
                ));
                let shared = named.intersection(&asked).count();
                if script && shared > 0 {
                    found.push((shared, rel));
                }
            }
        }
    }
    // the most shared first, then the newest record (its path's date) first
    found.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
    found.into_iter().take(MOST).map(|(_, p)| p).collect()
}

/// The line, for a measurement brief over `clone` whose tasks' lines are `lines`.
#[must_use]
pub fn line(clone: &Path, lines: &[String]) -> String {
    let found = earlier(clone, lines);
    let scripts = if found.is_empty() {
        "none matched its line".to_owned()
    } else {
        found.join(", ")
    };
    format!("TOOLS first: {TOOLS}; earlier scripts for its question: {scripts}. A repeat analysis becomes a `measure` subcommand (rust/gate/crates/measure/), never a copied script.\n")
}

#[cfg(test)]
mod tests {
    use super::{earlier, line, words};

    #[test]
    fn a_script_is_named_by_the_words_its_record_shares_with_the_line() {
        let d = l7r_gate_core::checks::scratch("brief-tools");
        let root = d.join("clone");
        let put = |rel: &str| {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "").unwrap();
        };
        put("docs/records/measurements/2026-11-28/451-t9-quoted/t9-reader.py");
        put("docs/records/measurements/2026-11-29/462-t3-quoted/count.sh");
        put("docs/records/measurements/2026-11-27/462-t4-quoted/count.sh");
        put("docs/records/measurements/2026-11-26/462-t5-quoted/old.py");
        put("docs/records/measurements/2026-11-29/462-t3-quoted/quoted.txt");
        put("docs/records/measurements/2026-11-29/other/unrelated.py");
        put("docs/records/measurements/2026-11-29/loose-quoted.py");
        let lines = ["the reader misreads a quoted path, measured".to_owned()];
        let got = earlier(&root, &lines);
        assert_eq!(
            got,
            [
                "docs/records/measurements/2026-11-28/451-t9-quoted/t9-reader.py",
                "docs/records/measurements/2026-11-29/462-t3-quoted/count.sh",
            ]
        );
        let said = line(&root, &lines);
        let opens = said.starts_with("TOOLS first: `make task-time`, `make measure-compare A= B=`");
        assert!(opens, "{said}");
        assert!(said.contains("earlier scripts for its question: docs/records/measurements/2026-11-28/451-t9-quoted/t9-reader.py, "), "{said}");
        let none = line(&root, &["a new question".to_owned()]);
        let unmatched =
            none.contains("earlier scripts for its question: none matched its line. A repeat");
        assert!(unmatched, "{none}");
        assert!(earlier(&d.join("none"), &lines).is_empty());
        let w: Vec<String> = words("T162's census-report, measured 2x faster")
            .into_iter()
            .collect();
        assert_eq!(w, ["census", "faster", "report"]);
    }
}
