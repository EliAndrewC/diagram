// A measurement brief's TOOLS line: the measure subcommands a measurement starts from, and the earlier records' scripts whose names
// share a word with the task's line, so that a repeat analysis is run or promoted and not written again. The scripts saved with
// measurements are many, and a builder who is not pointed at one derives anew what it already computes.

use std::collections::BTreeSet;
use std::path::Path;

use karo_text::measurements;

// The measure subcommands a measurement of the session's own time and load starts from, as the line names them.
pub const TOOLS: &str = "`make task-time`, `make measure-compare A= B=`, `make census SECONDS=` (run_in_background), `make sampler-report`, `make tier-counts`, `make where-time F=`";

// The most earlier scripts the line names. GUESS, a knob: two keeps the block under its 2,000-character cap on a real tree's path;
// three ran past it with paths of 80 characters, about as long as the longest are.
pub const MOST: usize = 2;

// Words too common in task lines and record names to tie a script to a question.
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

// The words of `text` that can tie a script to a question: lowercased, five letters or more, letters only, not [`COMMON`].
fn words(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|w| w.len() >= 5 && w.chars().all(|c| c.is_ascii_alphabetic()))
        .filter(|w| !COMMON.contains(&w.as_str()))
        .collect()
}

// The scripts of the measurements saved under `clone` (`.py`, `.sh`, directly in a measurement's folder, `<date>/<record>/`) whose record or
// file name shares a word with `lines`, the most shared first, then the newest record, at most [`MOST`].
#[must_use]
pub fn earlier(clone: &Path, lines: &[String]) -> Vec<String> {
    let asked = words(&lines.join(" "));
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
    let mut found: Vec<(usize, String, String)> = Vec::new();
    let homes = [
        "docs/process",
        "specs/open/features",
        "specs/closed/features",
    ];
    let mut homes: Vec<_> = homes.iter().flat_map(|d| list(&clone.join(d))).collect();
    homes.push(clone.join("specs/open/standalone-tasks"));
    for day in homes.iter().flat_map(|h| list(&h.join("measurements"))) {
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
                    let dated = measurements::unit(&rel).map_or_else(String::new, |u| u.dated);
                    found.push((shared, dated, rel));
                }
            }
        }
    }
    // the most shared first, then the newest record first, by its date and not by the folder it stands in
    found.sort_by(|a, b| b.cmp(a));
    found.into_iter().take(MOST).map(|(_, _, p)| p).collect()
}

// The line, for a measurement brief over `clone` whose tasks' lines are `lines`.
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
        let d = karo_gate_core::checks::scratch("brief-tools");
        let root = d.join("clone");
        let put = |rel: &str| {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "").unwrap();
        };
        put("docs/process/NO_POLLING/measurements/2026-11-28/451-t9-quoted/t9-reader.py");
        put("specs/closed/features/462-x/measurements/2026-11-29/462-t3-quoted/count.sh");
        put("specs/open/standalone-tasks/measurements/2026-11-27/462-t4-quoted/count.sh");
        put("specs/open/features/451-x/measurements/2026-11-26/462-t5-quoted/old.py");
        put("specs/closed/features/462-x/measurements/2026-11-29/462-t3-quoted/quoted.txt");
        put("specs/open/standalone-tasks/measurements/2026-11-29/other/unrelated.py");
        put("specs/open/standalone-tasks/measurements/2026-11-29/loose-quoted.py");
        let lines = ["the reader misreads a quoted path, measured".to_owned()];
        let got = earlier(&root, &lines);
        assert_eq!(
            got,
            [
                "docs/process/NO_POLLING/measurements/2026-11-28/451-t9-quoted/t9-reader.py",
                "specs/closed/features/462-x/measurements/2026-11-29/462-t3-quoted/count.sh",
            ]
        );
        let said = line(&root, &lines);
        let opens = said.starts_with("TOOLS first: `make task-time`, `make measure-compare A= B=`");
        assert!(opens, "{said}");
        assert!(said.contains("earlier scripts for its question: docs/process/NO_POLLING/measurements/2026-11-28/451-t9-quoted/t9-reader.py, "), "{said}");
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
