// The open tasks' roll-over over scratch feature directories.

use super::*;
use crate::features::archive::MD_BOUND;
use l7r_os::tempdir::TempDir;

// Task `n`'s block of about `bytes`: its box, a long title and its indented lines.
fn task(n: usize, bytes: usize) -> String {
    format!(
        "- [ ] T{n:02} a finding {}\n      research: rendering\n",
        "word ".repeat(bytes / 5)
    )
}

// A tasks.md of `count` tasks of `bytes` each under its head, a phase heading between, the GM's box last.
fn tasks(count: usize, bytes: usize) -> String {
    let mut t = String::from("# Tasks - feature 999\n\n## Occasions\n\n- none\n\n## Tasks\n\n");
    for n in 1..=count {
        if n == 3 {
            t += "\n## Phase 2\n\n";
        }
        t += &task(n, bytes);
    }
    t + "- [ ] GM review (make gm-reviewed F=999) [lands-open]\n      research: rendering\n"
}

fn scratch(tag: &str, text: &str) -> (TempDir, PathBuf) {
    let t = TempDir::new(&format!("tasks-parts-{tag}"));
    let d = t.join("999-scratch");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join(OPEN), text).unwrap();
    (t, d)
}

#[test]
fn a_tasks_md_within_the_bar_or_without_tasks_stands() {
    assert!(split("999-scratch", &tasks(2, 100)).is_none());
    assert!(split("999-scratch", &"word ".repeat(MD_BOUND)).is_none());
    let (_t, d) = scratch("within", &tasks(2, 100));
    assert!(write(&d).unwrap().is_empty());
    assert_eq!(full(&d), tasks(2, 100));
    assert_eq!(files(&d), vec![d.join(OPEN)]);
    assert_eq!(holding(&d, "T1"), d.join(OPEN));
    assert!(!tidy(&d).unwrap());
}

// Asserts MARKDOWN_SIZE_CAPPED.units_moved_whole.
#[test]
fn a_tasks_md_past_the_bar_moves_its_oldest_tasks_whole_keeps_the_gm_box_and_reads_back_byte_for_byte(
) {
    let text = tasks(30, 900);
    let (_t, d) = scratch("first", &text);
    let written = write(&d).unwrap();
    assert!(written.len() >= 2, "{written:?}");
    assert!(written[0].starts_with("tasks/01-t01-to-t"), "{written:?}");
    for p in &written {
        let part = std::fs::read_to_string(d.join(p)).unwrap();
        assert!(part.len() <= MD_BOUND / 2, "{p}: {}", part.len());
        assert!(part.starts_with("<!-- Part "), "{p}");
        assert!(!part.contains("GM review"), "{p}");
    }
    let now = std::fs::read_to_string(d.join(OPEN)).unwrap();
    assert!(now.len() <= MD_BOUND / 2, "{}", now.len());
    let ok = now.starts_with(
        "# Tasks - feature 999\n\n## Occasions\n\n- none\n\n## Tasks\n\n<!-- tasks split",
    );
    assert!(ok, "{now}");
    let ok = now.ends_with(
        "- [ ] GM review (make gm-reviewed F=999) [lands-open]\n      research: rendering\n",
    );
    assert!(ok, "{now}");
    assert_eq!(listed(&now), written);
    assert_eq!(full(&d), text);
    // a task in a part is held there; a task in tasks.md, or none, by tasks.md
    assert_eq!(holding(&d, "T1"), d.join(&written[0]));
    assert_eq!(holding(&d, "T30"), d.join(OPEN));
    assert_eq!(holding(&d, "T99"), d.join(OPEN));
    assert_eq!(files(&d).len(), written.len() + 1);
    // a second roll-over numbers on, and the whole reads back
    let more: String = (31..=50).map(|n| task(n, 900)).collect();
    let grown = now.replace("- [ ] GM review", &format!("{more}- [ ] GM review"));
    std::fs::write(d.join(OPEN), &grown).unwrap();
    let second = write(&d).unwrap();
    let ok = second[0].starts_with(&format!("tasks/{:02}-", written.len() + 1));
    assert!(ok, "{second:?}");
    let whole = text.replace("- [ ] GM review", &format!("{more}- [ ] GM review"));
    assert_eq!(full(&d), whole);
    assert!(is_part(&format!(
        "specs/open/features/999-scratch/{}",
        second[0]
    )));
    assert!(!is_part("specs/open/features/999-scratch/plan/01-t1.md"));
    // a task's own file beside the parts is none, in either layout
    for task in [
        "specs/open/features/498-x/tasks/F498.T06.md",
        "specs/open/features/498-x/tasks/F498.T06.md",
        "specs/open/features/498-x/tasks/closed/F498.T01.md",
    ] {
        assert!(!is_part(task), "{task}");
    }
}

// A task line inside a code fence is no task block's start, and a split asked to leave room for a box to come moves tasks where
// that box would carry tasks.md past the bar, though tasks.md stands within it now.
#[test]
fn a_fenced_task_line_is_no_cut_and_a_box_to_come_makes_room() {
    let fence = "```\n- [ ] T77 quoted in a fence\n```\n";
    let text = tasks(2, 100).replace("## Tasks\n\n", &format!("## Tasks\n\n{fence}"));
    assert!(cuts(&text, 0)
        .iter()
        .all(|at| !text[*at..].starts_with("- [ ] T77")));
    let text = tasks(15, 900);
    assert!(text.len() <= MD_BOUND, "{}", text.len());
    let (_t, d) = scratch("room", &text);
    assert!(write(&d).unwrap().is_empty());
    let written = write_room(&d, MD_BOUND - text.len() + 1).unwrap();
    assert!(!written.is_empty());
    assert_eq!(full(&d), text);
}

#[test]
fn an_emptied_part_is_dropped_and_the_list_with_the_last() {
    let text = tasks(30, 900);
    let (_t, d) = scratch("tidy", &text);
    let written = write(&d).unwrap();
    for p in &written {
        std::fs::write(d.join(p), "<!-- Part 1 -->\n\n\n").unwrap();
    }
    assert!(tidy(&d).unwrap());
    let now = std::fs::read_to_string(d.join(OPEN)).unwrap();
    assert!(!now.contains("<!--"), "{now}");
    assert!(!d.join(&written[0]).exists());
}
