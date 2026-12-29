use super::{ident_dir, rolled, split, write, MD_BOUND};

// Entry `n`, of about `size` bytes.
fn entry(n: usize, size: usize) -> String {
    format!("## Entry {n}\n\n- **Taken**: {}\n", "x".repeat(size))
}

// A history of entries 1 to `n`, 3,000 bytes each.
fn history(n: usize) -> String {
    let entries: Vec<String> = (1..=n).map(|n| entry(n, 3_000)).collect();
    entries.join("\n")
}

// Would catch an entry cut or lost, the newest moved, or a history left so near the bar that the next entry rolls it again.
// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_history_past_the_bar_keeps_its_newest_entries_and_its_oldest_move_whole() {
    let text = history(7);
    let (kept, parts) = split(&text).unwrap();
    assert!(kept.starts_with("## Entry 5\n"), "{kept}");
    assert!(kept.len() <= MD_BOUND / 2);
    assert_eq!(parts.len(), 1);
    assert_eq!(format!("{}\n{kept}", parts[0]), text);
    // within the bar nothing moves
    assert_eq!(split(&history(6)), None);
}

// Would catch a part written past the bar, a head moved with the entries, and an entry no part can hold moved into one.
// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_long_history_fills_several_parts_and_one_that_cannot_be_cut_stands() {
    let text = format!("A head.\n\n{}", history(12));
    let (kept, parts) = split(&text).unwrap();
    assert!(kept.starts_with("A head.\n\n## Entry 10\n"), "{kept}");
    assert_eq!(parts.len(), 2);
    assert!(parts.iter().all(|p| p.len() <= MD_BOUND));
    assert_eq!(split(&entry(1, MD_BOUND)), None);
    let long_first = format!("{}\n{}", entry(1, MD_BOUND), entry(2, 10));
    assert_eq!(split(&long_first), None);
    assert_eq!(split(&"x".repeat(MD_BOUND + 1)), None);
}

// Asserts MARKDOWN_SIZE_CAPPED.one_writer_rolls.
#[test]
fn only_a_decision_s_own_history_is_one() {
    assert_eq!(
        ident_dir("docs/process/A_B/history.md"),
        Some("docs/process/A_B")
    );
    for other in [
        "docs/process/A_B/history/01.md",
        "docs/process/A_B/x/history.md",
        "docs/process/A_B/old-history.md",
        "docs/history.md",
    ] {
        assert_eq!(ident_dir(other), None, "{other}");
    }
}

// Would catch a new part written over an old one, and a history named by a change that deleted it stopping the hand-in.
// Asserts MARKDOWN_SIZE_CAPPED.one_writer_rolls.
#[test]
fn a_part_takes_the_next_number_and_a_history_gone_is_passed_over() {
    let root = std::env::temp_dir().join(format!("karo-history-parts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let d = root.join("docs/process/A_B");
    std::fs::create_dir_all(d.join("history")).unwrap();
    std::fs::write(d.join("history/03.md"), "old\n").unwrap();
    std::fs::write(d.join("history/notes.txt"), "").unwrap();
    std::fs::write(d.join("history.md"), history(7)).unwrap();
    let paths = [
        "docs/process/GONE/history.md",
        "docs/process/A_B/history.md",
    ];
    let said = rolled(&root, paths.into_iter()).unwrap();
    assert_eq!(said, ["docs/process/A_B/history.md was past the 20000-byte md-size bar, so it rolled over: its oldest entries moved whole into docs/process/A_B/history/04.md"]);
    assert_eq!(
        std::fs::read_to_string(d.join("history/03.md")).unwrap(),
        "old\n"
    );
    assert_eq!(write(&d), Ok(Vec::new()));
    assert!(rolled(&root, paths.into_iter()).unwrap().is_empty());
    std::fs::remove_dir_all(&root).unwrap();
}
