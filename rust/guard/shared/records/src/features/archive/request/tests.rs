// The request's cut over scratch feature directories.

use super::*;
use karo_os::tempdir::TempDir;

// A dated section of `bytes` or so: its heading, a `### ` subsection and prose.
fn section(n: usize, bytes: usize) -> String {
    format!(
        "## The GM's words, part {n} (2026-12-0{})\n\nHe wrote: {}\n\n### The session's answer {n}\n\nThe color stays.\n\n",
        n % 9 + 1,
        "word ".repeat(bytes / 5)
    )
}

// A request of `count` sections of `bytes` each under its title.
fn request(count: usize, bytes: usize) -> String {
    let mut t = String::from("# 999 - a scratch feature\n\n");
    for n in 1..=count {
        t += &section(n, bytes);
    }
    t
}

fn scratch(tag: &str, text: &str) -> (TempDir, PathBuf) {
    let t = TempDir::new(&format!("request-{tag}"));
    let d = t.join("999-scratch");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join(REQUEST), text).unwrap();
    (t, d)
}

#[test]
fn a_request_within_the_bar_or_without_sections_stands() {
    assert!(split("999-scratch", &request(2, 100), 0).is_none());
    assert!(split("999-scratch", &"word ".repeat(MD_BOUND), 0).is_none());
    let (_t, d) = scratch("within", &request(2, 100));
    assert!(write(&d).unwrap().is_empty());
    assert_eq!(full(&d), request(2, 100));
}

// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_request_past_the_bar_moves_whole_sections_to_parts_and_reads_back_whole() {
    let text = request(8, 4_000);
    let (_t, d) = scratch("first", &text);
    let written = write(&d).unwrap();
    assert!(written.len() >= 2, "{written:?}");
    assert_eq!(written[0], "request/01-the-gm-s-words-part-1-2026-12-02.md");
    for p in &written {
        let part = std::fs::read_to_string(d.join(p)).unwrap();
        assert!(part.len() <= MD_BOUND, "{p}: {}", part.len());
        assert!(part.starts_with("<!-- Part "), "{p}");
        // every part holds whole sections: each `## ` has its `### ` beside it
        let opened = |at: &str| part.lines().filter(|l| l.starts_with(at)).count();
        assert_eq!(opened("## "), opened("### "), "{p}");
    }
    let index = std::fs::read_to_string(d.join(REQUEST)).unwrap();
    assert!(index.len() <= MD_BOUND && index.starts_with("# 999 - a scratch feature\n\n"));
    assert!(index.contains("Load this file when:") && index.contains(END));
    assert!(index.contains("  - The GM's words, part 8 (2026-12-09)"));
    assert_eq!(full(&d), text);
}

// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_request_appended_past_the_bar_again_moves_only_what_is_new() {
    let (_t, d) = scratch("again", &request(8, 4_000));
    let first = write(&d).unwrap();
    let before = full(&d);
    let mut index = std::fs::read_to_string(d.join(REQUEST)).unwrap();
    index += "\n";
    for n in 9..=13 {
        index += &section(n, 4_000);
    }
    std::fs::write(d.join(REQUEST), &index).unwrap();
    let whole = full(&d);
    assert_eq!(
        whole,
        format!(
            "{before}\n{}",
            &index[index.find(END).unwrap() + END.len() + 2..]
        )
    );
    let second = write(&d).unwrap();
    let next = format!("request/{:02}-the-gm-s-words-part-9", first.len() + 1);
    assert!(second[0].starts_with(&next), "{second:?}");
    assert_eq!(full(&d), whole);
    let index = std::fs::read_to_string(d.join(REQUEST)).unwrap();
    assert!(index.len() <= MD_BOUND && index.trim_end().ends_with(END));
    assert_eq!(index.matches(END).count(), 1);
    assert_eq!(index.matches(MARK).count(), 1);
}

// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_section_past_the_bar_stands_alone_and_a_fenced_heading_is_no_section() {
    let mut text = request(1, 100);
    text += "## A long one (2026-12-08)\n\n```\n## not a section\n```\n\n";
    text += &"word ".repeat(MD_BOUND / 4);
    text += "\n";
    text += &section(3, 100);
    let (index, parts) = split("999-scratch", &text, 0).unwrap();
    assert_eq!(parts.len(), 3, "{index}");
    assert!(parts[1].1.len() > MD_BOUND && parts[1].1.contains("## not a section"));
    assert!(!index.contains("  - not a section"));
}

#[test]
fn the_helpers_read_what_is_no_part_as_it_stands() {
    assert_eq!(body("## a\n"), "## a\n");
    assert_eq!(body("<!-- Part 1 -->"), "");
    assert_eq!(number("notes.md"), None);
    assert_eq!(number("01-x.txt"), None);
    assert_eq!(number("07-x.md"), Some(7));
    let t = TempDir::new("request-none");
    assert!(write(&t.join("absent")).unwrap_err().contains("request.md"));
    assert!(parts(&t.join("absent")).is_empty());
}

// A part a session wrote by hand has no index's marks in `request.md`, only a sentence naming it (529's): its words are the request's
// all the same, after `request.md`'s own, and still are once the tool splits that request.
// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_part_written_by_hand_is_read_after_a_request_with_no_index() {
    let text =
        "# 999\n\n## 2026-12-25\n\n> one\n\n## 2026-12-26\n\nHis words stand in `request/01-a.md`.";
    let (_t, d) = scratch("by-hand", text);
    std::fs::create_dir_all(d.join(DIR)).unwrap();
    std::fs::write(d.join("request/01-a.md"), "# The day\n\n> two").unwrap();
    std::fs::write(d.join("request/02-b.md"), "> three\n").unwrap();
    assert_eq!(
        full(&d),
        format!("{text}\n\n# The day\n\n> two\n\n> three\n")
    );
    std::fs::write(d.join(REQUEST), request(8, 4_000)).unwrap();
    assert!(write(&d).unwrap()[0].starts_with("request/03-"));
    let whole = full(&d);
    assert!(whole.contains("> two") && whole.contains("> three") && whole.contains("part 8"));
}
