// The report's cut over scratch feature directories.

use std::fmt::Write as _;

use super::*;
use crate::features::archive::BOUND;
use l7r_base::tempdir::TempDir;

// A report far past [`MD_BOUND`]: a title, a small section, a large table of three-row runs per task, a small table and a large
// section with no table.
fn report() -> String {
    let mut t = String::from("# Feature report - 999-scratch\n\n## Where the time went\n\n- a line\n\n## Each task's phases (plan D32)\n\n| task | span |\n|---|---|\n");
    for n in 1..=900 {
        for k in 0..3 {
            let _ = writeln!(t, "| T{n:03} | 06:{k:02}-07:00 {} |", "x".repeat(40));
        }
    }
    t += "\n## Small table\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n## Prose only\n\n";
    t += &"word ".repeat(4000);
    t += "\n";
    t
}

fn scratch(tag: &str) -> (TempDir, std::path::PathBuf) {
    let t = TempDir::new(&format!("report-{tag}"));
    let d = t.join("999-scratch");
    std::fs::create_dir_all(&d).unwrap();
    (t, d)
}

// Asserts FEATURE_CLOSES_WITH_REPORT.large_report_cut.
#[test]
fn a_large_report_is_cut_at_its_rows_and_its_index_names_every_part() {
    let text = report();
    let (index, parts) = split("999-scratch", &text).unwrap();
    assert!(index.starts_with("# Feature report - 999-scratch\n\n<!-- report split"));
    assert!(index.contains("Load this file when: you need feature 999's report"));
    assert!(index.contains("## Where the time went\n\n- a line\n") && index.contains("| 1 | 2 |"));
    assert!(index.len() < INLINE);
    // the table's parts and the prose's one
    let table: Vec<&(String, String)> = parts
        .iter()
        .filter(|(p, _)| p.contains("-each-task-s-phases-plan-d32-"))
        .collect();
    assert!(table.len() > 1);
    assert!(parts
        .iter()
        .any(|(p, b)| p == "report/04-prose-only-1.md" && b.starts_with("## Prose only")));
    let mut rows = String::new();
    let mut seen = std::collections::BTreeSet::new();
    for (path, body) in &table {
        assert!(
            body.len() <= MD_BOUND
                && index.contains(&format!("- `{path}` ({} bytes, rows ", body.len()))
        );
        assert!(
            body.starts_with("## Each task's phases (plan D32)\n\n| task | span |\n|---|---|\n")
        );
        let own: Vec<&str> = body.lines().filter(|l| l.starts_with("| T")).collect();
        // a task's three rows stand in one part
        let mut held = std::collections::BTreeMap::new();
        for l in &own {
            *held.entry(first_cell(l)).or_insert(0) += 1;
        }
        assert!(held.values().all(|n| *n == 3));
        for l in &own {
            seen.insert((first_cell(l).to_owned(), path.clone()));
            rows += l;
            rows += "\n";
        }
    }
    let flat: String = text
        .lines()
        .filter(|l| l.starts_with("| T"))
        .flat_map(|l| [l, "\n"])
        .collect();
    assert_eq!(rows, flat);
    let cells: std::collections::BTreeSet<&String> = seen.iter().map(|(c, _)| c).collect();
    assert_eq!(cells.len(), seen.len());
    // a split report, and a small one, are left as they stand
    assert!(split("999-scratch", &index).is_none() && split("999-scratch", "# small\n").is_none());
}

// A report past the bar is split with no `archive/` beside it.
// Asserts FEATURE_CLOSES_WITH_REPORT.large_report_cut.
#[test]
fn write_splits_past_the_bar_with_no_archive_and_clears_an_earlier_split() {
    let (_t, d) = scratch("write");
    let text = report();
    assert!(!d.join("archive").exists());
    let written = write(&d, &text).unwrap();
    assert!(!written.is_empty() && written.iter().all(|p| d.join(p).is_file()));
    assert!(std::fs::read_to_string(d.join(REPORT))
        .unwrap()
        .contains(MARK));
    // a second split of the index keeps its parts
    let index = std::fs::read_to_string(d.join(REPORT)).unwrap();
    assert_eq!(write(&d, &index).unwrap(), Vec::<String>::new());
    assert!(d.join(DIR).is_dir());
    // a whole write (a report within the bar) removes the parts
    assert_eq!(write(&d, "# small\n").unwrap(), Vec::<String>::new());
    assert!(!d.join(DIR).exists());
    assert_eq!(
        std::fs::read_to_string(d.join(REPORT)).unwrap(),
        "# small\n"
    );
    // a part that cannot be written, and a report that cannot be
    std::fs::write(d.join(DIR), "a file where the directory goes").unwrap();
    let e = write(&d, &text).unwrap_err();
    assert!(e.contains("report"), "{e}");
    std::fs::remove_file(d.join(DIR)).unwrap();
    std::fs::remove_file(d.join(REPORT)).unwrap();
    std::fs::create_dir(d.join(REPORT)).unwrap();
    assert!(write(&d, "# small\n").is_err());
    assert!(write(&d, &text).is_err());
}

// Asserts FEATURE_CLOSES_WITH_REPORT.large_report_cut.
#[test]
fn a_section_with_no_rows_under_its_header_is_one_part() {
    let one = rows_cut("## A\n\n| h |\n|---|\n\ntext\n");
    assert_eq!(
        one,
        vec![(
            String::new(),
            String::new(),
            "## A\n\n| h |\n|---|\n\ntext\n".to_owned()
        )]
    );
    assert_eq!(
        slug("## The critical path and what was spent beside it (`make where-time`'s)"),
        "the-critical-path-and-what-was-spent"
    );
}

// A section may hold several tables, and one task may have more rows than a part can hold: a later table's part opens with that
// table's header, and one task's long run is cut between rows.
// Asserts FEATURE_CLOSES_WITH_REPORT.large_report_cut.
#[test]
fn every_table_of_a_section_is_cut_and_a_long_run_too() {
    let mut s = String::from("## Many\n\n| a | b |\n|---|---|\n");
    for n in 0..2000 {
        let _ = writeln!(s, "| T{n} | {} |", "x".repeat(30));
    }
    s += "\nbetween\n\n| c | d |\n|---|---|\n";
    for _ in 0..3000 {
        let _ = writeln!(s, "| T9 | {} |", "y".repeat(30));
    }
    let parts = rows_cut(&s);
    assert!(parts
        .iter()
        .all(|p| p.2.len() <= MD_BOUND && p.2.starts_with("## Many\n")));
    let joined: String = parts.iter().map(|p| p.2.as_str()).collect();
    assert_eq!(joined.matches("| T9 | y").count(), 3000);
    assert!(joined.contains("\nbetween\n"));
    let late = parts.last().unwrap();
    assert!(
        late.2
            .starts_with("## Many\n\n| c | d |\n|---|---|\n| T9 |")
            && late.0 == "T9"
            && late.1 == "T9"
    );
    assert!(parts.iter().filter(|p| p.2.contains("| T9 | y")).count() > 1);
}

// A report not far past the bar: its critical path is one table of about 21 KB among small sections. Every file the split
// writes - the index and each part - stands within the md-size bar ([`MD_BOUND`]).
fn report_484() -> String {
    let mut t = String::from(
        "# Feature report - 484-scratch\n\n## Where the time went\n\n| category | time |\n|---|---|\n",
    );
    for n in 0..25 {
        let _ = writeln!(t, "| category {n} | {n} min |");
    }
    t += "\n## The critical path\n\n| task | total | model |\n|---|---|---|\n";
    for n in 1..=250 {
        let _ = writeln!(t, "| T{n:02} | {n} | {} |", "0 | ".repeat(18));
    }
    for title in ["Dispatches", "Rounds per checked thing", "Process signals"] {
        let _ = write!(t, "\n## {title}\n\n{}\n", "a word ".repeat(250));
    }
    t
}

// Asserts FEATURE_CLOSES_WITH_REPORT.large_report_cut.
#[test]
fn a_report_past_the_md_bar_is_cut_and_every_file_stands_within_it() {
    let text = report_484();
    assert!(text.len() > MD_BOUND && text.len() < BOUND);
    let (index, parts) = split("484-scratch", &text).unwrap();
    assert!(index.len() <= MD_BOUND, "{}", index.len());
    assert!(index.contains("## Where the time went\n") && index.contains("## Process signals\n"));
    assert!(parts.len() > 1);
    for (path, body) in &parts {
        let ok = body.len() <= MD_BOUND && path.starts_with("report/02-the-critical-path-");
        assert!(ok, "{path}");
    }
}

// Small sections that together pass the bar: the index moves its largest ones to parts until it stands within it.
// Asserts FEATURE_CLOSES_WITH_REPORT.large_report_cut.
#[test]
fn the_index_stays_within_the_bar_when_its_small_sections_together_pass_it() {
    let mut text = String::from("# Feature report - 485-scratch\n\n");
    for (n, words) in [500, 1500, 1400, 1300].iter().enumerate() {
        let _ = write!(text, "## Section {n}\n\n{}\n\n", "a word ".repeat(*words));
    }
    assert!(text.len() > MD_BOUND);
    let (index, parts) = split("485-scratch", &text).unwrap();
    assert!(index.len() <= MD_BOUND, "{}", index.len());
    assert!(index.contains("## Section 0\n\na word"));
    // the largest moved first, the rest left inline
    assert!(parts.iter().any(|(p, _)| p == "report/02-section-1-1.md"));
    assert!(parts.iter().all(|(_, b)| b.len() <= MD_BOUND));
}
