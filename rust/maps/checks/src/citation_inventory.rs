// The citation-rule inventory in `research/citation-rules.md` and its parts names tools that exist.
//
// The inventory lists every citation rule with the tool that holds it, so that the rules are enforced and not only remembered. A tool
// renamed or deleted would leave a rule held by nothing while the table still claimed otherwise. So every file the table names - a script,
// a hook, an agent contract, an engine module - is checked to exist, here or in the running build of the tools,
// and every row names one or says why it is out of scope.

use std::path::{Path, PathBuf};

use karo_text::py_text::strip;

use karo_gate_tree::scans::{dirs_under, re, read};

const DOC: &str = "research/citation-rules.md";
// The table's later parts, `part-2.md` and on, read after the head, which is the first, up to the first number absent.
const PARTS: &str = "research/citation-rules";
const HEADING: &str = "## What enforces each citation rule (feature 312, FR-005)";
const PATH: &str = r"`([A-Za-z0-9_./-]+\.(?:py|sh|md|json|jsonl|rs))(?:::[A-Za-z0-9_]+)?`";

// Where a bare name in the table may live: the scripts are sorted into directories by purpose, so every directory under `scripts/` is one
// it may name.
fn roots(repo: &Path) -> Vec<PathBuf> {
    let mut out = vec![repo.to_path_buf(), repo.join("scripts")];
    let mut under: Vec<PathBuf> = dirs_under(&repo.join("scripts"))
        .into_iter()
        .skip(1)
        .filter(|d| d.file_name().is_some_and(|n| n != "__pycache__"))
        .collect();
    under.sort();
    out.extend(under);
    out.extend(
        [
            karo_text::data_dir::path("interactive"),
            karo_text::data_dir::path("interactive/record"),
            "research",
            "tests/interactive",
            "tests/hooks",
        ]
        .iter()
        .map(|d| repo.join(d)),
    );
    out
}

// A row's cells: split at each `|` that no backslash escapes (a cell may hold `make canon TERMS="a\|b"`).
fn cells(line: &str) -> Vec<String> {
    let body = strip(line).trim_matches('|');
    let mut out = Vec::new();
    let mut cell = String::new();
    let mut prev = '\0';
    for c in body.chars() {
        if c == '|' && prev != '\\' {
            out.push(strip(&cell).to_owned());
            cell.clear();
        } else {
            cell.push(c);
        }
        prev = c;
    }
    out.push(strip(&cell).to_owned());
    out
}

// The numbered rows of the inventory, or None where its heading is gone.
fn rows(doc: &str) -> Option<Vec<Vec<String>>> {
    let start = doc.find(HEADING)?;
    let row = re(r"^\| \d+ \|");
    Some(
        karo_records::features::splitlines(&doc[start..])
            .into_iter()
            .filter(|l| row.is_match(l).unwrap_or(false))
            .map(cells)
            .collect(),
    )
}

fn tool_cell(row: &[String]) -> &str {
    row.get(2).map_or("", String::as_str)
}

// `tools` is the running build of the tools. A row names a file of theirs by its path in their repository: `scripts/` stands at the build's
// top, the crates in its `source/`.
fn missing(repo: &Path, tools: &Path, rows: &[Vec<String>]) -> Vec<String> {
    let path = re(PATH);
    let mut roots = roots(repo);
    roots.extend([tools.to_path_buf(), tools.join("source")]);
    let mut out = Vec::new();
    for row in rows {
        for caps in path.captures_iter(tool_cell(row)).map_while(Result::ok) {
            let named = &caps[1];
            // a test is not looked for: a row may name a Python test that is gone, as the record of what held its rule
            if named.starts_with("tests/") || named.starts_with("test_") {
                continue;
            }
            if !roots.iter().any(|r| r.join(named).exists()) {
                out.push(format!("rule {}: `{named}` stands neither here nor in the tools' running build - name the tool that holds the rule now in {DOC}", row[0]));
            }
        }
    }
    out
}

fn bare(rows: &[Vec<String>]) -> Vec<String> {
    let path = re(PATH);
    let mut out = Vec::new();
    // PROCESS: CHECK_PROVEN_TO_FIRE.subjects_counted
    if rows.len() < 60 {
        out.push(format!("{DOC}'s inventory has {} numbered rows, fewer than 60 - the table's rows were lost or reformatted", rows.len()));
    }
    out.extend(
        rows.iter()
            .filter(|r| {
                let cell = tool_cell(r);
                !path.is_match(cell).unwrap_or(false) && !cell.contains("out of FR-005's scope") && !cell.contains("private")
            })
            .map(|r| format!("rule {} names no tool - name the file that enforces it, or say it is out of FR-005's scope", r[0])),
    );
    out
}

// The inventory's text: its head, which holds the first rows, then each part in number order to the first absent. The table is split to
// stay within the size bar.
fn inventory(repo: &Path) -> String {
    let mut text = read(&repo.join(DOC));
    for n in 2.. {
        let part = repo.join(format!("{PARTS}/part-{n}.md"));
        if !part.is_file() {
            break;
        }
        text.push_str(&read(&part));
    }
    text
}

fn problems(repo: &Path, tools: &Path) -> (Vec<String>, Vec<String>) {
    rows(&inventory(repo)).map_or_else(
        || {
            let gone = vec![format!("{DOC} has no '{HEADING}' heading - restore it")];
            (gone.clone(), gone)
        },
        |rows| (missing(repo, tools, &rows), bare(&rows)),
    )
}

// The scan: every file the inventory names exists, and every rule names a tool or says why not.
pub(super) fn scan(root: &Path) -> Vec<String> {
    let (mut gone, bare) = problems(root, &crate::tree_scans::running());
    gone.extend(bare);
    gone.dedup();
    gone
}

#[cfg(test)]
mod tests {
    use super::*;

    // Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
    #[test]
    fn a_seeded_inventory_is_caught() {
        let dir = crate::scratch("citation-inventory");
        crate::tests::put(&dir, "scripts/gates/held.sh", "");
        crate::tests::put(&dir, "scripts/__pycache__/x.pyc", "");
        let mut doc = format!("# x\n\n{HEADING}\n\n| # | rule | by | m |\n");
        doc.push_str("| 1 | a | `held.sh`, `tests/test_x.py`, `test_y.py` | yes |\n");
        doc.push_str("| 2 | a\\|b | `gone.py::f` | yes |\n");
        doc.push_str("| 3 | a | nothing | no |\n| 4 | a | out of FR-005's scope | no |\n| 5 | a | private | no |\n");
        crate::tests::put(&dir, DOC, &doc);
        let (gone, no_tool) = problems(&dir, Path::new(""));
        assert_eq!(
            gone,
            [format!(
                "rule 2: `gone.py` stands neither here nor in the tools' running build - name the tool that holds the rule now in {DOC}"
            )]
        );
        assert!(no_tool[0].contains("has 5 numbered rows, fewer than 60"));
        assert_eq!(no_tool[1..], ["rule 3 names no tool - name the file that enforces it, or say it is out of FR-005's scope"]);
        assert_eq!(cells("| 7 | a\\|b |"), ["7", "a\\|b"]);
        crate::tests::put(&dir, DOC, "# no inventory\n");
        let (gone, no_tool) = problems(&dir, Path::new(""));
        assert!(gone[0].contains("heading - restore it"));
        assert_eq!(gone, no_tool);
        assert_eq!(tool_cell(&["1".to_owned()]), "");
    }

    // Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
    #[test]
    fn a_split_inventorys_parts_are_read_in_number_order_to_the_first_absent() {
        let dir = crate::scratch("citation-inventory-parts");
        crate::tests::put(&dir, "scripts/gates/held.sh", "");
        let header = "| # | rule | by | m |\n|---|---|---|---|\n";
        crate::tests::put(
            &dir,
            DOC,
            &format!("# x\n\n{HEADING}\n\n{header}| 1 | a | `held.sh` | yes |\n"),
        );
        let more = (3..=11).fold(String::new(), |mut s, n| {
            use std::fmt::Write as _;
            _ = writeln!(s, "| {n} | a | `held.sh` | yes |");
            s
        });
        crate::tests::put(
            &dir,
            &format!("{PARTS}/part-2.md"),
            &format!(
                "# x - part 2\n\n{HEADING} (continued)\n\n{header}| 2 | a | `gone.sh` | yes |\n"
            ),
        );
        crate::tests::put(
            &dir,
            &format!("{PARTS}/part-10.md"),
            &format!("# x - part 10\n\n{header}{more}| 12 | a | nothing | no |\n"),
        );
        crate::tests::put(
            &dir,
            &format!("{PARTS}/part-3.md"),
            "# x - part 3\n\n| 13 | a | nothing | no |\n",
        );
        let (gone, no_tool) = problems(&dir, Path::new(""));
        assert_eq!(
            gone,
            [format!(
                "rule 2: `gone.sh` stands neither here nor in the tools' running build - name the tool that holds the rule now in {DOC}"
            )]
        );
        assert!(no_tool[0].contains("has 3 numbered rows, fewer than 60"));
        assert_eq!(no_tool[1..], ["rule 13 names no tool - name the file that enforces it, or say it is out of FR-005's scope"]);
    }

    // Would catch a tool of the running build refused, in its scripts or its source, and a name that neither holds passed.
    #[test]
    fn a_tool_of_the_running_build_is_found_there() {
        let dir = crate::scratch("citation-inventory-tools");
        let tools = crate::scratch("citation-inventory-running");
        crate::tests::put(&tools, "scripts/sync.sh", "");
        crate::tests::put(&tools, "source/rust/guard/a.rs", "");
        let row = "| 1 | a | `scripts/sync.sh`, `rust/guard/a.rs`, `rust/guard/b.rs` | yes |\n";
        crate::tests::put(&dir, DOC, &format!("{HEADING}\n\n{row}"));
        let (gone, _) = problems(&dir, &tools);
        assert!(gone.len() == 1 && gone[0].contains("`rust/guard/b.rs`"));
        assert_eq!(problems(&dir, Path::new("")).0.len(), 3);
    }
}
