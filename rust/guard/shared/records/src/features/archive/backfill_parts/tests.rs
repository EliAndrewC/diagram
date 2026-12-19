// The money backfill's roll-over (487 T08) over scratch feature directories. `GUARD_EDIT_OK`: 487 T08 the roll-over's own tests.

use std::fmt::Write as _;

use super::*;
use crate::features::archive::MD_BOUND;
use l7r_base::tempdir::TempDir;

// A backfill.md of `count` passed-over lines of about 600 bytes under its head, its second section's heading after the fifth, and a
// fenced example whose `- ` line is no unit.
fn backfill(count: usize) -> String {
    let mut t = String::from("# The passed-over amounts\n\n```\n- <stem> | <amount> | <reason>\n```\n\n## Each on its own line\n\n");
    for n in 1..=count {
        if n == 6 {
            t += "\n## Fragments judged whole\n\n";
        }
        let _ = writeln!(
            t,
            "- {n:04}-a-question | * | {}",
            "a reason it is passed over ".repeat(22)
        );
    }
    t
}

fn scratch(tag: &str, feature: &str, text: &str) -> (TempDir, std::path::PathBuf) {
    let t = TempDir::new(&format!("backfill-parts-{tag}"));
    let d = t.join(feature);
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join(FILE), text).unwrap();
    (t, d)
}

#[test]
fn a_backfill_past_the_bar_rolls_over_whole_and_reads_back_as_it_stood() {
    let whole = backfill(200);
    assert!(whole.len() > MD_BOUND * 5, "{}", whole.len());
    let (_t, d) = scratch("roll", FEATURE, &whole);
    let parts = write(&d).unwrap();
    assert!(parts.len() > 10, "{parts:?}");
    assert_eq!(parts[0], "backfill/01-0001-to-0015.md", "{parts:?}");
    let file = std::fs::read_to_string(d.join(FILE)).unwrap();
    assert!(file.len() <= MD_BOUND, "{}", file.len());
    let head = "# The passed-over amounts\n\n```\n- <stem>";
    assert!(file.starts_with(head));
    assert!(file.ends_with(&format!(
        "- 0200-a-question | * | {}\n",
        "a reason it is passed over ".repeat(22)
    )));
    for p in &parts {
        let part = std::fs::read_to_string(d.join(p)).unwrap();
        assert!(part.len() <= MD_BOUND, "{p}: {}", part.len());
        assert!(part.starts_with("<!-- Part "), "{part}");
    }
    assert_eq!(full(&d), whole);
    // within the bar, or another feature's backfill.md: nothing moves
    assert!(write(&d).unwrap().is_empty());
    let (_o, other) = scratch("other", "311-research-checks-owed", &whole);
    assert!(write(&other).unwrap().is_empty());
    assert_eq!(std::fs::read_to_string(other.join(FILE)).unwrap(), whole);
}

#[test]
fn a_line_with_no_question_number_names_its_part_line() {
    assert_eq!(name("- 0250-x | 1 yen | a rate\n"), "0250");
    assert_eq!(name("- a stray line\n"), "line");
    // a taken-out passed-over line leaves nothing behind: no line of a part counts as left over
    assert!(!(SERIES.left)("- 0250-x | 1 yen | a rate"));
}
