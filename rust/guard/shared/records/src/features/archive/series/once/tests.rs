// A unit a rolled plan holds twice, kept once (477 T465), over scratch feature directories. `GUARD_EDIT_OK`: 477 T465 its own
// tests.

use std::path::{Path, PathBuf};

use crate::features::archive::plan_parts::{full, listed, once, END, MARK, PLAN};
use l7r_base::plan_text::STUB_TITLE;
use l7r_base::tempdir::TempDir;

const MARKER: &str =
    "<!-- plan-archive: T9 to T9 moved to plan-done.md, 2026-12-13 (feature 375 FR-044) -->\n";

// Task `n`'s section saying `words`.
fn unit(n: u32, words: &str) -> String {
    format!(
        "### T{n} (a finding)\n\n{words}\n\n### T{n} Approach (checklist part A)\n\n1. a place\n\n"
    )
}

// A feature directory whose plan.md lists `parts` (each its name and body) and holds `tail` after the list's end.
fn world(tag: &str, parts: &[(&str, String)], tail: &str) -> (TempDir, PathBuf) {
    let t = TempDir::new(&format!("plan-once-{tag}"));
    let d = t.join("999-scratch");
    std::fs::create_dir_all(d.join("plan")).unwrap();
    let mut list = String::new();
    for (k, (name, body)) in parts.iter().enumerate() {
        list.push_str("- `plan/");
        list.push_str(name);
        list.push_str(".md`\n");
        let head = format!("<!-- Part {} of specs/999-scratch/plan.md -->\n\n", k + 1);
        std::fs::write(d.join(format!("plan/{name}.md")), format!("{head}{body}")).unwrap();
    }
    std::fs::write(
        d.join(PLAN),
        format!("# Plan\n\n{MARK}\n{list}{END}\n\n{tail}"),
    )
    .unwrap();
    (t, d)
}

fn read(d: &Path, rel: &str) -> String {
    std::fs::read_to_string(d.join(rel)).unwrap()
}

#[test]
fn a_unit_two_parts_hold_with_the_same_words_is_kept_in_the_first_its_markers_left() {
    let (one, two) = (unit(1, "one"), unit(2, "two"));
    let (_t, d) = world(
        "parts",
        &[
            ("01-t1-to-t2", format!("{one}{two}{MARKER}")),
            ("02-t2", format!("{two}\n")),
            ("03-t2-to-t3", format!("{two}{MARKER}{}", unit(3, "three"))),
        ],
        "",
    );
    let changed = once(&d).unwrap();
    assert_eq!(changed, ["plan/02-t2.md", "plan/03-t2-to-t3.md", "plan.md"]);
    let whole = full(&d);
    for head in ["### T1 (", "### T2 (", "### T2 Approach", "### T3 ("] {
        assert_eq!(whole.matches(head).count(), 1, "{head}:\n{whole}");
    }
    // the emptied part is gone with its line; the other keeps the dropped copy's marker where it stood
    assert!(!d.join("plan/02-t2.md").exists());
    assert_eq!(
        listed(&read(&d, PLAN)),
        ["plan/01-t1-to-t2.md", "plan/03-t2-to-t3.md"]
    );
    // GUARD_EDIT_OK: 477 T465 its own test, the assert on one line
    let (third, want) = (
        read(&d, "plan/03-t2-to-t3.md"),
        format!("\n\n{MARKER}{}", unit(3, "three")),
    );
    assert!(third.ends_with(&want), "{third}");
    // once more, nothing is left to change
    assert!(once(&d).unwrap().is_empty());
}

#[test]
fn a_tail_unit_a_part_holds_is_taken_out_of_the_plan_and_differing_copies_stand() {
    let (one, filled) = (unit(1, "one"), unit(2, "two, filled"));
    let (_t, d) = world(
        "tail",
        &[("01-t1-to-t2", format!("{one}{filled}"))],
        &format!("{}{}", unit(1, "one"), unit(2, "two")),
    );
    assert_eq!(once(&d).unwrap(), ["plan.md"]);
    let whole = full(&d);
    assert_eq!(whole.matches("### T1 (").count(), 1, "{whole}");
    // two filled copies whose words differ: which plan to keep no file says, so both stand
    assert_eq!(whole.matches("### T2 (").count(), 2, "{whole}");
    assert!(read(&d, PLAN).ends_with(&format!("{END}\n\n{}", unit(2, "two"))));
}

// GUARD_EDIT_OK: 477 T465 its own test (the plan review's stub-beside-filled case)
#[test]
fn an_unfilled_stub_beside_its_filled_copy_is_taken_out_wherever_it_stands() {
    let stub = |n: u32| format!("### T{n} {STUB_TITLE}\n\n- **Approach**: <what changes>\n\n");
    let (_t, d) = world(
        "stub",
        &[
            (
                "01-t1-to-t2",
                format!("{}{}{MARKER}", unit(1, "one"), stub(2)),
            ),
            (
                "02-t2-to-t3",
                format!("{}{}", unit(2, "two, filled"), stub(3)),
            ),
        ],
        &stub(4),
    );
    assert_eq!(once(&d).unwrap(), ["plan/01-t1-to-t2.md"]);
    let whole = full(&d);
    assert_eq!(whole.matches("### T2 (").count(), 1, "{whole}");
    assert!(whole.contains("two, filled"), "{whole}");
    // a stub with no filled copy stands, and the dropped stub's marker stays where it stood
    // GUARD_EDIT_OK: 477 T465 its own test, the assert on one line
    let (first, want) = (
        read(&d, "plan/01-t1-to-t2.md"),
        format!("{}{MARKER}", unit(1, "one")),
    );
    assert!(first.ends_with(&want), "{first}");
    assert_eq!(whole.matches(STUB_TITLE).count(), 2, "{whole}");
}

#[test]
fn a_plan_not_split_missing_or_listing_a_missing_part_changes_nothing() {
    let t = TempDir::new("plan-once-none");
    let d = t.join("999-scratch");
    std::fs::create_dir_all(&d).unwrap();
    assert!(once(&d).unwrap().is_empty());
    let twice = format!("{}{}", unit(1, "one"), unit(1, "one"));
    std::fs::write(d.join(PLAN), &twice).unwrap();
    assert!(once(&d).unwrap().is_empty());
    assert_eq!(read(&d, PLAN), twice);
    let (_t, d) = world("gone", &[("01-t1", unit(1, "one"))], &unit(2, "two"));
    std::fs::remove_file(d.join("plan/01-t1.md")).unwrap();
    assert!(once(&d).unwrap().is_empty());
}
