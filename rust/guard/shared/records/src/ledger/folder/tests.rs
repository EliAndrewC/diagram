use super::{append, files, head, is_ledger, month_of, name, part, read, roll, target, CAP, DIR};
use crate::ledger::{measured_rows, MEASURED_HEADING};
use karo_os::tempdir::TempDir;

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
    // the path a commit from before the folder moved gives
    assert!(is_ledger("docs/records/review-ledger/2026-12-2.md"));
    assert!(!is_ledger(".tooling/logs/review-ledger.md"));
    assert!(!is_ledger(".tooling/logs/review-ledgers/2026-12.md"));
}

#[test]
fn a_row_goes_to_its_own_dates_month_else_todays() {
    assert_eq!(month_of(&row("2026-10-03", "x"), "2026-12-08"), "2026-10");
    assert_eq!(month_of("| date | check |", "2026-12-08"), "2026-12");
    assert_eq!(month_of("| 2026-10-0x | a |", "2026-12-08"), "2026-12");
    assert_eq!(month_of("| 2026-10/03 | a |", "2026-12-08"), "2026-12");
    assert_eq!(month_of("short", "2026"), "2026");
}

// Asserts MARKDOWN_SIZE_CAPPED.appender_rolls.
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
    // the error names the month file, which the caller, holding the folder alone, cannot
    let told = [super::problems(&dir).map(drop), read(&dir).map(drop)];
    for e in told.map(Result::unwrap_err) {
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidData);
        assert!(e.to_string().starts_with("2026-12-2.md: "), "{e}");
    }
}

// A part that two trees' rows brought past the bar gives its newest rows, in their order, to the next part - to the month's last where
// one stands - and none is lost or written twice.
// Asserts MARKDOWN_SIZE_CAPPED.ledger_rolled_at_merge.
#[test]
fn a_part_past_the_bar_gives_its_newest_rows_to_the_months_last_part() {
    let tmp = TempDir::new("ledger-folder-roll");
    let dir = tmp.path().join(DIR);
    std::fs::create_dir_all(&dir).unwrap();
    let put = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
    let rows = |tag: &str, n: usize| -> Vec<String> {
        (0..n)
            .map(|i| row("2026-12-08", &format!("{tag}{i} {}", "w".repeat(900))))
            .collect()
    };
    let (all, later) = (rows("a", 24), rows("z", 2));
    put(
        "2026-12.md",
        &format!("{}{}\n", head("2026-12", 1), all.join("\n")),
    );
    assert_eq!(
        roll(&dir, "2026-12.md", "").unwrap(),
        ["2026-12.md", "2026-12-2.md"]
    );
    let held = |name: &str| {
        let text = std::fs::read_to_string(dir.join(name)).unwrap();
        assert!(text.len() <= CAP, "{name}: {}", text.len());
        let kept = text.lines().filter(|l| l.starts_with("| 2026"));
        kept.map(str::to_owned).collect::<Vec<_>>()
    };
    assert_eq!([held("2026-12.md"), held("2026-12-2.md")].concat(), all);
    // within the bar now: nothing to do, the file as it stands
    assert_eq!(roll(&dir, "2026-12.md", "").unwrap(), Vec::<String>::new());
    // a later part stands: the rows go after its own
    put(
        "2026-11.md",
        &format!(
            "{}{}\n",
            head("2026-11", 1),
            all.join("\n").replace("2026-12", "2026-11")
        ),
    );
    put(
        "2026-11-2.md",
        &format!(
            "{}{}\n",
            head("2026-11", 2),
            later.join("\n").replace("2026-12", "2026-11")
        ),
    );
    assert_eq!(
        roll(&dir, "2026-11.md", "").unwrap(),
        ["2026-11.md", "2026-11-2.md"]
    );
    let second = held("2026-11-2.md");
    let after = second[0].contains("z0 ") && second[1].contains("z1 ") && second[2].contains(" a");
    assert!(after, "{second:?}");
    assert_eq!(held("2026-11.md").len() + second.len(), 26);
}

// Asserts MARKDOWN_SIZE_CAPPED.ledger_rolled_at_merge.
#[test]
fn a_part_with_no_row_to_move_stands_as_it_is() {
    let tmp = TempDir::new("ledger-folder-roll-none");
    let dir = tmp.path().join(DIR);
    std::fs::create_dir_all(&dir).unwrap();
    let wide = "w".repeat(CAP);
    // one row alone, a last line that is no row, one line, a file that is no month's
    for (name, text) in [
        (
            "2026-12.md",
            format!("{}{}\n", head("2026-12", 1), row("2026-12-08", &wide)),
        ),
        (
            "2026-12-2.md",
            format!("{}{}\n{wide}\n", head("2026-12", 2), row("2026-12-08", "x")),
        ),
        ("2026-12-3.md", wide.clone()),
        ("README.md", format!("| a |\n| {wide} |\n")),
    ] {
        std::fs::write(dir.join(name), &text).unwrap();
        let wrote = roll(&dir, name, "").unwrap();
        assert!(wrote.is_empty(), "{name}: {wrote:?}");
        assert_eq!(std::fs::read_to_string(dir.join(name)).unwrap(), text);
    }
    assert!(roll(&dir, "2026-10.md", "").is_err());
}

// Catches a roll-over that moves another commit's rows out of the part they stand in while rows that commit lacks could go: the second
// tree's rows stand above, and they are the ones moved, a line both hold twice counted twice.
// Asserts MARKDOWN_SIZE_CAPPED.ledger_rolled_at_merge.
#[test]
fn the_rows_the_held_text_lacks_move_first() {
    let tmp = TempDir::new("ledger-folder-roll-held");
    let dir = tmp.path().join(DIR);
    std::fs::create_dir_all(&dir).unwrap();
    let wide = "w".repeat(900);
    let rows = |tag: &str, n: usize| -> String {
        (0..n)
            .map(|i| row("2026-12-08", &format!("{tag}{i} {wide}")) + "\n")
            .collect()
    };
    let (top, theirs) = (head("2026-12", 1), rows("s", 15));
    let held = format!("{top}{theirs}");
    let text = format!("{top}{}{theirs}{}", rows("t", 8), rows("s", 1));
    std::fs::write(dir.join("2026-12.md"), text).unwrap();
    let wrote = roll(&dir, "2026-12.md", &held).unwrap();
    assert_eq!(wrote, ["2026-12.md", "2026-12-2.md"]);
    let at = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap();
    let (first, second) = (at("2026-12.md"), at("2026-12-2.md"));
    assert!(first.len() <= CAP && first.contains(&theirs), "{first}");
    let tags = |t: &str| {
        let of = |l: &&str| l.contains(" t") || l.contains(" s0 ");
        t.lines()
            .filter(|l| l.starts_with("| 2026"))
            .filter(of)
            .count()
    };
    assert!(!second.contains(" s1 "), "{second}");
    assert_eq!(tags(&first) + tags(&second), 8 + 2);
}
