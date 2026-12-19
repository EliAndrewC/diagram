use super::{append, files, head, is_ledger, month_of, name, part, read, target, CAP, DIR};
use crate::ledger::{measured_rows, MEASURED_HEADING};
use l7r_base::tempdir::TempDir;

fn row(date: &str, subject: &str) -> String {
    format!("| {date} | glyph-check | {subject} | CLEAR | - | nothing | - | verified | 5 s | 1k in (0k cached) / 0.1k out |")
}

#[test]
fn a_month_file_is_named_by_its_month_and_part() {
    assert_eq!(part("2026-11.md"), Some(("2026-11".to_owned(), 1)));
    assert_eq!(part("2026-11-3.md"), Some(("2026-11".to_owned(), 3)));
    for no in [
        "README.md",
        "2026-11-1.md",
        "2026-11-0.md",
        "2026-11-x.md",
        "2026-11",
        "2026_11.md",
        "20x6-11.md",
        "26-1.md",
        "2026-11-3.txt",
    ] {
        assert_eq!(part(no), None, "{no}");
    }
    assert_eq!(name("2026-11", 1), "2026-11.md");
    assert_eq!(name("2026-11", 4), "2026-11-4.md");
    assert!(is_ledger(&format!("{DIR}/2026-12-2.md")));
    assert!(!is_ledger(&format!("{DIR}/README.md")));
    assert!(!is_ledger("docs/records/review-ledger.md"));
    assert!(!is_ledger("docs/records/review-ledgers/2026-12.md"));
}

#[test]
fn a_row_goes_to_its_own_dates_month_else_todays() {
    assert_eq!(month_of(&row("2026-10-03", "x"), "2026-12-08"), "2026-10");
    assert_eq!(month_of("| date | check |", "2026-12-08"), "2026-12");
    assert_eq!(month_of("| 2026-10-0x | a |", "2026-12-08"), "2026-12");
    assert_eq!(month_of("| 2026-10/03 | a |", "2026-12-08"), "2026-12");
    assert_eq!(month_of("short", "2026"), "2026");
}

#[test]
fn appends_roll_over_at_the_bar_and_the_folder_reads_as_one_table() {
    let tmp = TempDir::new("ledger-folder");
    let dir = tmp.path().join(DIR);
    assert!(files(&dir).is_empty());
    assert_eq!(target(&dir, "2026-12", 10), dir.join("2026-12.md"));
    // a test append lands in a file within the bar: rows past it start part 2 with the table's head
    let wide = "w".repeat(900);
    let mut written = Vec::new();
    for i in 0..30 {
        written.push(
            append(
                &dir,
                &row("2026-12-08", &format!("{i} {wide}")),
                "2026-12-08",
            )
            .unwrap(),
        );
    }
    let back = append(
        &dir,
        &format!("{}\n", row("2026-11-30", "late")),
        "2026-12-08",
    )
    .unwrap();
    assert_eq!(back, dir.join("2026-11.md"));
    assert!(written.contains(&dir.join("2026-12-2.md")));
    for f in files(&dir) {
        let text = std::fs::read_to_string(&f).unwrap();
        assert!(text.len() <= CAP, "{}: {}", f.display(), text.len());
        assert!(text.contains(MEASURED_HEADING));
    }
    assert!(std::fs::read_to_string(dir.join("2026-12-2.md"))
        .unwrap()
        .starts_with(&head("2026-12", 2)));
    let names: Vec<String> = files(&dir)
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["2026-11.md", "2026-12.md", "2026-12-2.md"]);
    let joined = read(&dir).unwrap();
    let rows = measured_rows(&joined);
    assert_eq!(rows.len(), 31);
    assert_eq!(rows[0].1[2], "late");
    // a file is read as it is; one without its last newline gets one in the join
    std::fs::write(dir.join("2026-12-3.md"), "| 2026-12-09 | x |").unwrap();
    std::fs::write(dir.join("README.md"), "## not a month\n").unwrap();
    assert!(read(&dir).unwrap().ends_with("| 2026-12-09 | x |\n"));
    assert_eq!(
        read(&dir.join("2026-12-3.md")).unwrap(),
        "| 2026-12-09 | x |"
    );
    assert!(head("2026-12", 1).starts_with("# Review ledger, 2026-12\n"));
}

#[test]
fn a_short_row_is_named_by_its_month_file_and_line() {
    let tmp = TempDir::new("ledger-folder-lint");
    let dir = tmp.path().join(DIR);
    append(&dir, &row("2026-12-08", "fine"), "2026-12-08").unwrap();
    assert_eq!(super::problems(&dir).unwrap(), Vec::<String>::new());
    append(&dir, "| 2026-12-08 | glyph-check | short |", "2026-12-08").unwrap();
    let found = super::problems(&dir).unwrap();
    let one = found.len() == 1 && found[0].starts_with("2026-12.md line 10: 3 cells");
    assert!(one, "{found:?}");
    std::fs::write(dir.join("2026-12-2.md"), [0xff_u8]).unwrap();
    assert!(super::problems(&dir).is_err());
    assert!(read(&dir).is_err());
}
