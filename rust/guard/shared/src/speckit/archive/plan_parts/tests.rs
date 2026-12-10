//! The open plan's roll-over (477 T238) over scratch feature directories. `GUARD_EDIT_OK`: 477 T238 the roll-over's own tests.

use super::*;
use crate::plan_text::task_sections;
use crate::tempdir::TempDir;

/// Task `n`'s section of about `bytes`: its heading, its Approach block and prose.
fn section(n: usize, bytes: usize) -> String {
    format!(
        "### T{n} (a finding)\n\n- **Approach**: {}\n\n### T{n} Approach (checklist part A)\n\n1. **The goal.** a place\n\n",
        "word ".repeat(bytes / 5)
    )
}

/// A plan of `count` sections of `bytes` each under its head.
fn plan(count: usize, bytes: usize) -> String {
    let mut t = String::from(
        "# Implementation Plan: 999\n\n## Summary\n\nA scratch plan.\n\n## Task sections\n\n",
    );
    for n in 1..=count {
        t += &section(n, bytes);
    }
    t
}

fn scratch(tag: &str, text: &str) -> (TempDir, PathBuf) {
    let t = TempDir::new(&format!("plan-parts-{tag}"));
    let d = t.join("999-scratch");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join(PLAN), text).unwrap();
    (t, d)
}

#[test]
fn a_plan_within_the_bar_or_without_task_sections_stands() {
    assert!(split("999-scratch", &plan(2, 100)).is_none());
    assert!(split("999-scratch", &"word ".repeat(MD_BOUND)).is_none());
    let (_t, d) = scratch("within", &plan(2, 100));
    assert!(write(&d).unwrap().is_empty());
    assert_eq!(full(&d), plan(2, 100));
    assert_eq!(files(&d), vec![d.join(PLAN)]);
    assert!(!tidy(&d).unwrap());
}

#[test]
fn a_plan_past_the_bar_moves_its_oldest_sections_whole_and_reads_back_byte_for_byte() {
    let text = plan(16, 2_400);
    let (_t, d) = scratch("first", &text);
    let written = write(&d).unwrap();
    assert!(written.len() >= 2, "{written:?}");
    assert!(written[0].starts_with("plan/01-t1-to-t"), "{written:?}");
    for p in &written {
        let part = std::fs::read_to_string(d.join(p)).unwrap();
        assert!(part.len() <= FILL, "{p}: {}", part.len());
        assert!(part.starts_with("<!-- Part "), "{p}");
        // a task's run stays whole: each section beside its Approach block
        let opened = |at: &str| {
            part.lines()
                .filter(|l| l.starts_with(at) && !l.contains("Approach"))
                .count()
        };
        let (heads, blocks) = (opened("### T"), part.matches("Approach (checklist").count());
        assert_eq!(heads, blocks);
    }
    let now = std::fs::read_to_string(d.join(PLAN)).unwrap();
    assert!(now.len() <= KEEP, "{}", now.len());
    assert!(
        now.starts_with("# Implementation Plan: 999\n")
            && now.contains("## Task sections\n\n<!-- plan split")
    );
    assert!(now.contains("### T16 (a finding)") && !now.contains("### T1 (a finding)"));
    assert_eq!(listed(&now), written);
    assert_eq!(full(&d), text);
    assert_eq!(task_sections(&full(&d)), task_sections(&text));
    assert_eq!(files(&d).len(), written.len() + 1);
}

#[test]
fn a_plan_appended_past_the_bar_again_moves_only_what_is_new_and_keeps_the_order() {
    let (_t, d) = scratch("again", &plan(16, 2_400));
    let first = write(&d).unwrap();
    let mut now = std::fs::read_to_string(d.join(PLAN)).unwrap();
    for n in 17..=26 {
        now += &section(n, 2_400);
    }
    std::fs::write(d.join(PLAN), &now).unwrap();
    let whole = full(&d);
    assert!(whole.ends_with(&section(26, 2_400)) && whole.starts_with(&plan(16, 2_400)[..200]));
    let second = write(&d).unwrap();
    let next = format!("plan/{:02}-", first.len() + 1);
    assert!(second[0].starts_with(&next));
    assert_eq!(full(&d), whole);
    let now = std::fs::read_to_string(d.join(PLAN)).unwrap();
    assert_eq!(
        (now.matches(MARK).count(), now.matches(END).count()),
        (1, 1)
    );
    assert_eq!(listed(&now).len(), first.len() + second.len());
}

#[test]
fn tidy_drops_an_emptied_part_and_the_list_with_the_last() {
    let text = plan(16, 2_400);
    let (_t, d) = scratch("tidy", &text);
    let written = write(&d).unwrap();
    // the tick's archive took the first part's sections, leaving its marker line
    let first = d.join(&written[0]);
    let head = std::fs::read_to_string(&first).unwrap();
    let head = head.split_once("\n\n").unwrap().0;
    std::fs::write(
        &first,
        format!("{head}\n\n<!-- plan-archive: T1 to T3 moved to plan-done.md, 2026-12-09 -->\n"),
    )
    .unwrap();
    assert!(tidy(&d).unwrap());
    assert!(!first.exists());
    let now = std::fs::read_to_string(d.join(PLAN)).unwrap();
    assert_eq!(listed(&now), written[1..].to_vec());
    for p in &written[1..] {
        std::fs::write(d.join(p), "").unwrap();
    }
    assert!(tidy(&d).unwrap());
    let now = std::fs::read_to_string(d.join(PLAN)).unwrap();
    assert!(!now.contains(MARK) && !now.contains(END) && now.contains("## Task sections\n\n### T"));
    assert!(!tidy(&d).unwrap());
}

/// Every listed part still holding its sections, tidy changes nothing; a listed part already gone from the tree is dropped from the
/// list, nothing removed for it; a plan past the bar holding one task's run alone moves nothing.
#[test]
fn tidy_drops_a_listed_part_already_gone_and_one_run_stays_whole() {
    let (_t, d) = scratch("gone", &plan(16, 2_400));
    let written = write(&d).unwrap();
    assert!(!tidy(&d).unwrap());
    std::fs::remove_file(d.join(&written[0])).unwrap();
    assert!(tidy(&d).unwrap());
    let now = std::fs::read_to_string(d.join(PLAN)).unwrap();
    assert_eq!(listed(&now), written[1..].to_vec());
    assert!(split("999-scratch", &plan(1, MD_BOUND + 100)).is_none());
}

#[test]
fn a_fenced_heading_cuts_nothing_and_the_helpers_read_what_is_no_part_as_it_stands() {
    let text = format!(
        "{}```\n### T99 inside a fence\n```\n{}",
        plan(1, 100),
        section(2, 100)
    );
    assert_eq!(cuts(&text, 0).len(), 2);
    assert_eq!(body("### a\n"), "### a\n");
    assert_eq!(body("<!-- Part 1 -->"), "");
    assert_eq!(number("plan/notes.md"), None);
    assert_eq!(number("plan/01-x.txt"), None);
    assert_eq!(number("plan/07-x.md"), Some(7));
    assert!(listed("no list").is_empty());
    let t = TempDir::new("plan-parts-none");
    assert!(write(&t.join("absent")).unwrap_err().contains("plan.md"));
    assert!(!tidy(&t.join("absent")).unwrap());
}

/// 477 T328: a writer about to append `adding` bytes rolls a plan within the bar over where the append would carry it past, and
/// leaves one with room for it standing.
#[test]
fn a_plan_the_append_would_carry_past_the_bar_rolls_over_first() {
    let text = plan(8, 2_200);
    let n = text.len();
    assert!(n < MD_BOUND && n + 3_000 > MD_BOUND, "{n}");
    let (_t, d) = scratch("room", &text);
    assert!(write_room(&d, 100).unwrap().is_empty());
    let written = write_room(&d, 3_000).unwrap();
    assert!(!written.is_empty(), "{written:?}");
    let now = std::fs::read_to_string(d.join(PLAN)).unwrap();
    assert!(now.len() + 3_000 <= MD_BOUND, "{}", now.len());
    assert_eq!(full(&d), text);
}

/// 477 T329: a part is `specs/<feature>/plan/<name>.md`, by any path to it; plan.md, another directory's `plan/` or a part's
/// non-Markdown file is none.
#[test]
fn a_part_is_a_markdown_file_under_a_feature_s_plan_directory() {
    assert!(is_part("specs/477-x/plan/01-t01-to-t31.md"));
    assert!(is_part("/c/specs/477-x/plan/02-t122.md"));
    for not in [
        "specs/477-x/plan.md",
        "docs/plan/01-x.md",
        "specs/477-x/plan/x.txt",
        "plan/01.md",
    ] {
        assert!(!is_part(not), "{not}");
    }
}

/// 477 T331: an offset of the whole plan is placed by its own file and line - plan.md's head, a part below its opening line,
/// plan.md's lines after the list's end - and a plan not split places nothing (the whole plan is plan.md); a listed part that
/// cannot be read holds nothing.
#[test]
fn an_offset_of_the_whole_plan_is_placed_by_its_file_and_line() {
    let head = format!(
        "# P\n\n{MARK}\n- `plan/01-a.md`\n- `plan/02-gone.md`\n{END}\n\n## T09 c\n\nlast\n"
    );
    let read = |rel: &str| match rel {
        PLAN => Some(head.clone()),
        "plan/01-a.md" => Some("<!-- Part 1 -->\n\n## T01 a\n\nx\n".to_owned()),
        _ => None,
    };
    let whole = full_with(&read);
    assert_eq!(whole, "# P\n\n## T01 a\n\nx\n## T09 c\n\nlast\n");
    let at = |s: &str| place_with(&read, whole.find(s).unwrap());
    assert_eq!(at("# P"), Some((PLAN.to_owned(), 1)));
    assert_eq!(at("x\n"), Some(("plan/01-a.md".to_owned(), 5)));
    assert_eq!(at("last"), Some((PLAN.to_owned(), 10)));
    let plain = |_: &str| Some("# P\n".to_owned());
    assert_eq!(place_with(&plain, 0), None);
}
