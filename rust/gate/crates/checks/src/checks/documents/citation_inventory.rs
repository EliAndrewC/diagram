// The citation-rule inventory in `docs/guidance/research/research-doctrine.md` and its parts names tools that exist.
//
// The inventory lists every citation rule with the tool that holds it, so that the rules are enforced and not only remembered. A tool
// renamed or deleted would leave a rule held by nothing while the table still claimed otherwise. So every file the table names - a script,
// a hook, an agent contract, an engine module - is checked to exist, and every row names one or says why it is out of scope.

use std::path::{Path, PathBuf};

use l7r_text::py_text::strip;

use super::{dirs_under, re, read};

const DOC: &str = "docs/guidance/research/research-doctrine.md";
// The doctrine's parts, `part-1.md`, `part-2.md` and on, read after the head up to the first number absent.
const PARTS: &str = "docs/guidance/research/research-doctrine";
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
            l7r_text::map_data_path!("interactive"),
            l7r_text::map_data_path!("interactive/record"),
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
        l7r_records::features::splitlines(&doc[start..])
            .into_iter()
            .filter(|l| row.is_match(l).unwrap_or(false))
            .map(cells)
            .collect(),
    )
}

fn tool_cell(row: &[String]) -> &str {
    row.get(3).map_or("", String::as_str)
}

fn missing(repo: &Path, rows: &[Vec<String>]) -> Vec<String> {
    let path = re(PATH);
    let roots = roots(repo);
    let mut out = Vec::new();
    for row in rows {
        for caps in path.captures_iter(tool_cell(row)).map_while(Result::ok) {
            let named = &caps[1];
            // a test is not looked for: a row may name a Python test that is gone, as the record of what held its rule
            if named.starts_with("tests/") || named.starts_with("test_") {
                continue;
            }
            if !roots.iter().any(|r| r.join(named).exists()) {
                out.push(format!("rule {}: `{named}` does not exist - name the tool that holds the rule now in {DOC}", row[0]));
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

// The doctrine's text: its head, then each part in number order to the first absent. The document is split to stay within the size bar, its
// head keeping the path and naming the parts, so the inventory's heading and rows sit in the parts.
fn doctrine(repo: &Path) -> String {
    let mut text = read(&repo.join(DOC));
    for n in 1.. {
        let part = repo.join(format!("{PARTS}/part-{n}.md"));
        if !part.is_file() {
            break;
        }
        text.push_str(&read(&part));
    }
    text
}

fn problems(repo: &Path) -> (Vec<String>, Vec<String>) {
    rows(&doctrine(repo)).map_or_else(
        || {
            let gone = vec![format!("{DOC} has no '{HEADING}' heading - restore it")];
            (gone.clone(), gone)
        },
        |rows| (missing(repo, &rows), bare(&rows)),
    )
}

// The scan: every file the inventory names exists, and every rule names a tool or says why not.
pub(in crate::checks) fn scan(root: &Path) -> Vec<String> {
    let (mut gone, bare) = problems(root);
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
        let dir = crate::checks::scratch("citation-inventory");
        crate::checks::tests::put(&dir, "scripts/gates/held.sh", "");
        crate::checks::tests::put(&dir, "scripts/__pycache__/x.pyc", "");
        let mut doc = format!("# x\n\n{HEADING}\n\n| # | rule | in | by | m |\n");
        doc.push_str("| 1 | a | b | `held.sh`, `tests/test_x.py`, `test_y.py` | yes |\n");
        doc.push_str("| 2 | a\\|b | b | `gone.py::f` | yes |\n");
        doc.push_str("| 3 | a | b | nothing | no |\n| 4 | a | b | out of FR-005's scope | no |\n| 5 | a | b | private | no |\n");
        crate::checks::tests::put(&dir, DOC, &doc);
        let (gone, no_tool) = problems(&dir);
        assert_eq!(
            gone,
            [format!(
                "rule 2: `gone.py` does not exist - name the tool that holds the rule now in {DOC}"
            )]
        );
        assert!(no_tool[0].contains("has 5 numbered rows, fewer than 60"));
        assert_eq!(no_tool[1..], ["rule 3 names no tool - name the file that enforces it, or say it is out of FR-005's scope"]);
        assert_eq!(cells("| 7 | a\\|b |"), ["7", "a\\|b"]);
        crate::checks::tests::put(&dir, DOC, "# no inventory\n");
        let (gone, no_tool) = problems(&dir);
        assert!(gone[0].contains("heading - restore it"));
        assert_eq!(gone, no_tool);
        assert_eq!(tool_cell(&["1".to_owned()]), "");
    }

    // Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
    #[test]
    fn a_split_inventorys_parts_are_read_in_number_order_to_the_first_absent() {
        let dir = crate::checks::scratch("citation-inventory-parts");
        crate::checks::tests::put(&dir, "scripts/gates/held.sh", "");
        crate::checks::tests::put(&dir, DOC, "# x\n\n## Parts\n");
        let header = "| # | rule | in | by | m |\n|---|---|---|---|---|\n";
        crate::checks::tests::put(
            &dir,
            &format!("{PARTS}/part-1.md"),
            &format!("# x - part 1\n\n{HEADING}\n\n{header}| 1 | a | b | `held.sh` | yes |\n"),
        );
        let more = (3..=11).fold(String::new(), |mut s, n| {
            use std::fmt::Write as _;
            _ = writeln!(s, "| {n} | a | b | `held.sh` | yes |");
            s
        });
        crate::checks::tests::put(
            &dir,
            &format!("{PARTS}/part-2.md"),
            &format!(
            "# x - part 2\n\n{HEADING} (continued)\n\n{header}| 2 | a | b | `gone.sh` | yes |\n"
        ),
        );
        crate::checks::tests::put(
            &dir,
            &format!("{PARTS}/part-10.md"),
            &format!("# x - part 10\n\n{header}{more}| 12 | a | b | nothing | no |\n"),
        );
        crate::checks::tests::put(
            &dir,
            &format!("{PARTS}/part-3.md"),
            "# x - part 3\n\n| 13 | a | b | nothing | no |\n",
        );
        let (gone, no_tool) = problems(&dir);
        assert_eq!(
            gone,
            [format!(
                "rule 2: `gone.sh` does not exist - name the tool that holds the rule now in {DOC}"
            )]
        );
        assert!(no_tool[0].contains("has 3 numbered rows, fewer than 60"));
        assert_eq!(no_tool[1..], ["rule 13 names no tool - name the file that enforces it, or say it is out of FR-005's scope"]);
    }
}
