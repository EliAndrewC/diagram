// The open plan's roll-over over scratch feature directories.

use std::fmt::Write as _;

use super::*;
use karo_os::plan_text::task_sections;
use karo_os::tempdir::TempDir;

// Task `n`'s section of about `bytes`: its heading, its Approach block and prose.
fn section(n: usize, bytes: usize) -> String {
    format!(
        "### T{n} (a finding)\n\n- **Approach**: {}\n\n### T{n} Approach (checklist part A)\n\n1. **The goal.** a place\n\n",
        "word ".repeat(bytes / 5)
    )
}

// A plan of `count` sections of `bytes` each under its head.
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
    // in no repository, by the git in memory: a roll asks git where its feature stands
    karo_os::testkit::git::run(&t.join(".held").to_string_lossy(), &["init", "-q"]);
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

// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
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

// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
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

// Every listed part still holding its sections, tidy changes nothing; a listed part already gone from the tree is dropped from the
// list, nothing removed for it; a plan past the bar holding one task's run alone moves nothing.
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

// A writer about to append `adding` bytes rolls a plan within the bar over where the append would carry it past, and
// leaves one with room for it standing.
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

// A part is `specs/<feature>/plan/<name>.md`, by any path to it; plan.md, another directory's `plan/` or a part's
// non-Markdown file is none.
#[test]
fn a_part_is_a_markdown_file_under_a_feature_s_plan_directory() {
    assert!(is_part("specs/open/features/477-x/plan/01-t01-to-t31.md"));
    assert!(is_part("/c/specs/open/features/477-x/plan/02-t122.md"));
    assert!(is_part("specs/open/features/477-x/plan/02-t122.md"));
    for not in [
        "specs/open/features/477-x/plan.md",
        "docs/plan/01-x.md",
        "specs/open/features/477-x/plan/x.txt",
        "plan/01.md",
    ] {
        assert!(!is_part(not), "{not}");
    }
}

// An offset of the whole plan is placed by its own file and line - plan.md's head, a part below its opening line,
// plan.md's lines after the list's end - and a plan not split places nothing (the whole plan is plan.md); a listed part that
// cannot be read holds nothing.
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

// A plan whose head alone is past the bar: about 4,200 bytes of summary and a `## Decisions` of 14 decisions of about 1,190
// bytes, with one part listed and one open section, an unfilled stub, after the list's end, so that no open section is left to
// move.
fn heavy() -> String {
    let mut t = format!(
        "# Implementation Plan: 999\n\n## Summary\n\n{}\n\n## Decisions\n\nThe plan's choices, in order.\n\n",
        "word ".repeat(800)
    );
    for n in 1..=14 {
        let _ = write!(t, "**D{n} - a choice.** {}\n\n", "word ".repeat(235));
        if n == 5 {
            // an amendment's paragraph stays with its decision
            t += "Amended 2026-12-10: a later word.\n\n";
        }
    }
    let _ = write!(
        t,
        "## Review history\n\nround 1 CLEAR\n\n{MARK}\n- `plan/01-t09.md`\n{END}\n\n{}",
        section(18, 2_450)
    );
    t
}

// [`heavy`] in a scratch feature directory, its one listed part written: (scratch, directory, the plan read whole).
fn heavy_scratch(tag: &str) -> (TempDir, PathBuf, String) {
    let (t, d) = scratch(tag, &heavy());
    std::fs::create_dir_all(d.join(DIR)).unwrap();
    std::fs::write(
        d.join("plan/01-t09.md"),
        format!("<!-- Part 1 of x -->\n\n{}", section(9, 2_400)),
    )
    .unwrap();
    let whole = full(&d);
    (t, d, whole)
}

// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_plan_whose_head_alone_is_past_the_bar_moves_its_oldest_decisions_into_parts() {
    let (_t, d, whole) = heavy_scratch("head");
    assert!(heavy().len() > MD_BOUND && whole.contains("**D1 - a choice.**"));
    let written = write(&d).unwrap();
    let all = written.iter().all(|p| p.starts_with("plan/decisions-"));
    assert!(!written.is_empty() && all, "{written:?}");
    let w = &written;
    assert!(w[0].starts_with("plan/decisions-01-d1-to-d"), "{w:?}");
    for p in &written {
        let part = std::fs::read_to_string(d.join(p)).unwrap();
        assert!(part.len() <= FILL && part.starts_with("<!-- Part "), "{p}");
    }
    let now = std::fs::read_to_string(d.join(PLAN)).unwrap();
    assert!(now.len() <= KEEP, "{}", now.len());
    // the head keeps its heading, its newest decision, what follows the section and the open section
    assert!(now.contains("## Decisions\n\nThe plan's choices, in order.\n\n<!-- "));
    assert!(now.contains("**D14 - a choice.**") && !now.contains("**D1 - a choice.**"));
    assert!(now.contains("## Review history") && now.contains("### T18 (a finding)"));
    // read back whole, byte for byte, the task parts' list as it was
    assert_eq!(full(&d), whole);
    assert_eq!(SERIES.listed(&now), vec!["plan/01-t09.md".to_owned()]);
    // an amendment stays beside its decision
    let first = std::fs::read_to_string(d.join(&written[0])).unwrap();
    assert!(first.contains("**D5 - a choice.**") && first.contains("Amended 2026-12-10"));
    // a second run has nothing to move
    assert!(write(&d).unwrap().is_empty());
    assert_eq!(full(&d), whole);
    // a decision is placed in the part holding it, the head and the task part as before
    let read = |rel: &str| std::fs::read_to_string(d.join(rel)).ok();
    let at = |s: &str| place_with(&read, whole.find(s).unwrap()).unwrap();
    assert_eq!(at("**D1 - a choice."), (written[0].clone(), 3));
    assert_eq!(at("# Implementation"), (PLAN.to_owned(), 1));
    let review = now[..now.find("## Review history").unwrap()]
        .matches('\n')
        .count()
        + 1;
    assert_eq!(at("## Review history"), (PLAN.to_owned(), review));
    assert_eq!(at("### T9 (a finding)"), ("plan/01-t09.md".to_owned(), 3));
    assert_eq!(at("### T18 (a finding)").0, PLAN.to_owned());
}

// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_head_rolled_again_moves_only_the_decisions_after_its_list_and_numbers_on() {
    let (_t, d, _) = heavy_scratch("head-again");
    let first = write(&d).unwrap();
    let mut now = std::fs::read_to_string(d.join(PLAN)).unwrap();
    // decisions D15 to D30 filed after D14, before the section's end
    let mut more = String::new();
    for n in 15..=30 {
        let _ = write!(more, "**D{n} - a choice.** {}\n\n", "word ".repeat(235));
    }
    now = now.replacen("## Review history", &format!("{more}## Review history"), 1);
    std::fs::write(d.join(PLAN), &now).unwrap();
    let whole = full(&d);
    let second = write(&d).unwrap();
    // numbered on after the first roll's parts, from the oldest decision it left
    let oldest = &now[now.find(HEAD_END).unwrap()..];
    let oldest = &oldest[oldest.find("**D").unwrap() + 2..];
    let id = oldest[..oldest.find(' ').unwrap()].to_ascii_lowercase();
    let next = format!("plan/decisions-{:02}-{id}-to-d", first.len() + 1);
    assert!(second[0].starts_with(&next), "{second:?} {next}");
    assert_eq!(full(&d), whole);
    let now = std::fs::read_to_string(d.join(PLAN)).unwrap();
    let (size, newest) = (now.len(), now.contains("**D30 - a choice.**"));
    assert!(size <= KEEP && newest, "{size}");
}

#[test]
fn a_head_with_no_decisions_section_or_one_decision_stands() {
    let lone = heavy().replace("## Decisions", "## Choices");
    let (_t, d) = scratch("no-decisions", &lone);
    assert!(write(&d).unwrap().is_empty());
    let one = format!(
        "# P\n\n## Decisions\n\n**D1 - a choice.** {}\n\n```\n**D2 - fenced.**\n```\n\n### T1 (a finding)\n\nx\n",
        "word ".repeat(MD_BOUND / 5)
    );
    assert!(split("999-scratch", &one).is_none());
}

#[test]
fn a_decision_is_a_bold_paragraph_or_a_heading_led_by_its_id_in_the_decisions_section() {
    assert_eq!(decision("### D3 - a heading\nx\n"), "D3");
    assert_eq!(decision("**D12 - a paragraph.** x"), "D12");
    for no in ["**Dx - none.**", "Decisions", "D4 bare", "### Done", ""] {
        assert_eq!(decision(no), "", "{no}");
    }
    // a task's heading naming decisions opens no decisions section; a heading-led decision cuts there
    let text = "# P\n\n## T05 decisions\n\n**D1 - no.**\n\n## Decisions\n\n### D2 - a\n\nx\n\n### D3 - b\n\n### T6 x\n\n**D4 - no.**\n";
    let cut: Vec<&str> = decision_cuts(text, 0)
        .iter()
        .map(|&a| &text[a..a + 6])
        .collect();
    assert_eq!(cut, vec!["### D2", "### D3"]);
}

// The head's decisions' parts leave no line behind a decision taken out: only a blank part is emptied, never one holding a task
// section's leftover archive comment.
#[test]
fn a_decisions_part_counts_no_line_as_a_taken_unit_s_remnant() {
    assert!(!(HEAD.left)("<!-- plan-archive: T1 -->"));
    assert!(!(HEAD.left)("**D3** a decision"));
    assert!((SERIES.left)("<!-- plan-archive: T1 -->"));
}

// A section appended by hand to a part carries the part past the bar; the roll-over moves its newest sections whole into a new
// part listed right after it, so every part stands within the bar and the plan reads back byte for byte.
// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_part_appended_past_the_bar_rolls_its_newest_sections_into_a_part_listed_after_it() {
    let (_t, d) = scratch("part-past", &plan(16, 2_400));
    let first = write(&d).unwrap();
    let grown = d.join(&first[0]);
    let mut part = std::fs::read_to_string(&grown).unwrap();
    for n in 90..=95 {
        part += &section(n, 2_400);
    }
    assert!(part.len() > MD_BOUND, "{}", part.len());
    std::fs::write(&grown, &part).unwrap();
    let whole = full(&d);
    let rolled = write(&d).unwrap();
    let moved = rolled.len();
    assert!(moved > 0);
    let now = std::fs::read_to_string(d.join(PLAN)).unwrap();
    let list = listed(&now);
    for p in &list {
        let len = std::fs::read_to_string(d.join(p)).unwrap().len();
        assert!(len <= MD_BOUND, "{p}: {len}");
    }
    // the new parts stand right after the part they came out of, numbered after every part listed
    assert_eq!(list[1..=rolled.len()].to_vec(), rolled);
    assert_eq!(list[0], first[0]);
    let next = format!("plan/{:02}-", first.len() + 1);
    assert!(rolled[0].starts_with(&next), "{rolled:?}");
    assert!(std::fs::read_to_string(d.join(&rolled[0]))
        .unwrap()
        .starts_with("<!-- Part "));
    assert_eq!(full(&d), whole);
    // a second run moves nothing
    assert!(write(&d).unwrap().is_empty());
}

// A part past the bar holding one section alone has nothing to move: it stands, for md-size to name.
// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_part_of_one_section_past_the_bar_stands() {
    let (_t, d) = scratch("part-one", &plan(16, 2_400));
    let first = write(&d).unwrap();
    let part = d.join(&first[0]);
    let head = std::fs::read_to_string(&part).unwrap();
    let head = head.split_once("\n\n").unwrap().0;
    std::fs::write(&part, format!("{head}\n\n{}", section(1, MD_BOUND + 100))).unwrap();
    let whole = full(&d);
    assert!(write(&d).unwrap().is_empty());
    assert_eq!(full(&d), whole);
}

// A session's own cut: its decisions linked from the head and no list mark. The parts are read in after the paragraph that names them,
// once each, and placed, listed and filed as marked ones are; a name in a fence, in a task's section, of another feature or of no
// number is none. A reader that asked for the mark would lose D1 and D2 from the plan.
// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_decisions_part_named_by_hand_is_read_in_after_the_paragraph_naming_it() {
    let one = "plan/decisions-01-d1.md";
    let two = "plan/decisions-02-d2.md";
    let head = format!(
        "# P\n\n```\n`plan/decisions-07-d7.md`\n```\n\n## Decisions\n\n- [`{one}`]({one}): D1,\n  the first.\n- D2: `{two}`\n\nAs \
         specs/1-x/plan/decisions-08-d8.md has it, `plan/decisions-x.md` too, plan/decisions-09\n## Tasks\n\n### T01 a\n\n\
         `plan/decisions-06-d6.md`\n"
    );
    let (_t, d) = scratch("by-hand", &head);
    std::fs::create_dir_all(d.join(DIR)).unwrap();
    std::fs::write(d.join(one), "<!-- Part 1 -->\n\n## D1 - a\n\nx\n").unwrap();
    std::fs::write(d.join(two), "## D2 - b\n\ny").unwrap();
    let whole = full(&d);
    let cut = head.find("As specs").unwrap();
    assert_eq!(
        whole,
        format!(
            "{}## D1 - a\n\nx\n\n## D2 - b\n\ny\n\n{}",
            &head[..cut],
            &head[cut..]
        )
    );
    assert_eq!(listed(&head), [one, two]);
    assert_eq!(files(&d), [d.join(PLAN), d.join(one), d.join(two)]);
    let read = |rel: &str| std::fs::read_to_string(d.join(rel)).ok();
    let at = |s: &str| place_with(&read, whole.find(s).unwrap());
    assert_eq!(at("x\n\n## D2"), Some((one.to_owned(), 5)));
    assert_eq!(at("## D2"), Some((two.to_owned(), 1)));
    assert_eq!(at("As specs"), Some((PLAN.to_owned(), 13)));
}

// A part named by hand before a heading, before the list's mark or on the last line is read in there, and one the list holds is not read
// twice; a roll-over after a hand cut numbers on, so it never writes over the hand's part.
// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_hand_named_part_stands_beside_the_list_and_a_roll_over_numbers_past_it() {
    let read_of = |head: String| {
        move |rel: &str| match rel {
            PLAN => Some(head.clone()),
            "plan/decisions-01-d1.md" => Some("## D1\n".to_owned()),
            "plan/decisions-02-d2.md" => Some("<!-- Part 2 -->\n\n## D2\n\n".to_owned()),
            _ => None,
        }
    };
    let beside = format!(
        "## Decisions\n\n`plan/decisions-01-d1.md`\n{HEAD_MARK}\n- `plan/decisions-02-d2.md`\n{HEAD_END}\n\nsee plan/decisions-02-d2.md\n"
    );
    assert_eq!(
        full_with(&read_of(beside)),
        "## Decisions\n\n`plan/decisions-01-d1.md`\n## D1\n\n## D2\n\nsee plan/decisions-02-d2.md\n"
    );
    let before = "`plan/decisions-01-d1.md`\n## Next\n".to_owned();
    assert_eq!(
        full_with(&read_of(before)),
        "`plan/decisions-01-d1.md`\n## D1\n\n## Next\n"
    );
    let last = "`plan/decisions-01-d1.md`\n".to_owned();
    assert_eq!(
        full_with(&read_of(last)),
        "`plan/decisions-01-d1.md`\n## D1\n\n"
    );
    let grown = heavy().replace(
        "The plan's choices, in order.",
        "Older: `plan/decisions-01-d0.md`.",
    );
    let (_, parts) = split("999-x", &grown).unwrap();
    assert!(parts[0].0.starts_with("plan/decisions-02-"), "{parts:?}");
}
