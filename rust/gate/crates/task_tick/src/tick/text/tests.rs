// The tick's text: each refusal, the verify note replaced or added, the boxes under it kept and ticked, the block it reads, and Python's line
// boundaries.

use std::path::Path;

use super::{block, is_boxes_line, lines_kept, tick, Refused};
use crate::project::boxes;

const TASKS: &str = "# Tasks\n\n- [ ] T01 the first\n      research: rendering\n      verify: old\n        wrapped\n      - [ ] research pass\n- [ ] T02 no verify\n\n\n## Next\n\n- [x] T09 done\n- [ ] T10 last";

#[test]
fn a_tick_replaces_the_verify_text_and_keeps_the_boxes() {
    let (new, line) = tick(TASKS, "T01", "  checked  ", None).unwrap();
    assert_eq!(line, "- [x] T01 the first");
    assert!(new.contains("- [x] T01 the first\n      research: rendering\n      verify: DONE. checked\n      - [ ] research pass\n- [ ] T02"));
    assert!(!new.contains("wrapped"));
    // the boxes ticked with it
    let own = boxes(Path::new("/"), TASKS, "T01").unwrap();
    let (boxed, _) = tick(TASKS, "T01", "n", Some(&own)).unwrap();
    assert!(boxed.contains("      - [x] research pass\n"));
}

#[test]
fn a_task_with_no_verify_line_gets_one_before_the_blank_lines() {
    let (new, _) = tick(TASKS, "T02", "n", None).unwrap();
    assert!(new.contains("- [x] T02 no verify\n      verify: DONE. n\n\n\n## Next"));
    // a last line with no newline gets one
    let (end, _) = tick(TASKS, "T10", "n", None).unwrap();
    assert!(end.ends_with("- [x] T10 last\n      verify: DONE. n\n"));
    // a `###` heading ends the task too, and the prose under it is not the task's
    let phased =
        "- [ ] T01 one\n      research: rendering\n\n### Phase 2\n\nprose\n- [ ] T02 two\n";
    let (new, _) = tick(phased, "T01", "n", None).unwrap();
    assert_eq!(new, "- [x] T01 one\n      research: rendering\n      verify: DONE. n\n\n### Phase 2\n\nprose\n- [ ] T02 two\n");
}

#[test]
fn each_refusal_is_said() {
    let refused = |t: &str, note: &str, ticks: bool| {
        let own = ticks.then(|| boxes(Path::new("/"), TASKS, t).unwrap());
        tick(TASKS, t, note, own.as_ref()).unwrap_err()
    };
    assert_eq!(
        refused("T01", "  ", false),
        Refused::Value("the verify note is empty - say what was verified (NOTE=...)".to_owned())
    );
    assert_eq!(
        refused("T09", "n", false),
        Refused::Value("T09 is already ticked".to_owned())
    );
    assert_eq!(
        refused("T99", "n", false),
        Refused::Value("no open task T99".to_owned())
    );
    assert_eq!(
        refused("T0", "n", false),
        Refused::Value("no open task T0".to_owned())
    );
    assert_eq!(
        refused("T02", "n", true),
        Refused::Exit("--boxes: no research-box line found in '- [x] T02 no verify' - is this a `research: physical` task?".to_owned())
    );
}

#[test]
fn python_s_line_boundaries_and_whitespace_hold() {
    assert_eq!(
        lines_kept("a\r\nb\x0cc\u{2028}d"),
        vec!["a\r\n", "b\x0c", "c\u{2028}", "d"]
    );
    assert_eq!(lines_kept(""), Vec::<&str>::new());
    assert!(is_boxes_line("\x1c- [ ] x"));
    assert!(!is_boxes_line("- [ ] x"));
    assert!(!is_boxes_line(""));
    // a verify line ending in a form feed is replaced with a newline
    let (new, _) = tick("- [ ] T01 a\n  verify: x\x0cy\n", "T01", "n", None).unwrap();
    assert_eq!(new, "- [x] T01 a\n  verify: DONE. n\n");
}

// Catches a box of the next task, or one under a heading, read as this task's.
#[test]
fn a_task_s_block_ends_at_the_next_task_or_a_heading() {
    assert_eq!(block(TASKS, "T01").len(), 5);
    assert_eq!(block(TASKS, "T09"), ["- [x] T09 done"]);
    let headed = "- [ ] T04 q\n      - [x] a\n# end\n      - [ ] after the heading\n";
    assert_eq!(block(headed, "T04"), ["- [ ] T04 q", "      - [x] a"]);
    assert!(block(TASKS, "T99").is_empty());
}
