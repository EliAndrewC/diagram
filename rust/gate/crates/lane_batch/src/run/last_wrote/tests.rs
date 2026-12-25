// Which change a failing line's file is left with, given its last writer.

use super::*;
use crate::run::fixup::tests::{reds, row, strings};

// Two changes, both holding `a/x.md`, read against a row failing there whose last writer is `sha`: the indices of those that still
// hold it.
fn blamed(sha: &str, on_develop: bool) -> Vec<usize> {
    let change = |other: &str| Change {
        files: strings(&["a/x.md", other]),
        tasks: Vec::new(),
    };
    let changes = [change("a/one.md"), change("a/two.md")];
    let read = reds(&[], &row("push-checks: a/x.md:3: found wrong"));
    let out = by_writer(&read, &changes, &["c1", "c2"], &|file| {
        assert_eq!(file, "a/x.md");
        (sha.to_owned(), on_develop)
    });
    assert!(out[0].files.contains(&"a/one.md".to_owned()));
    let holds = |i: &usize| out[*i].files.contains(&"a/x.md".to_owned());
    (0..out.len()).filter(holds).collect()
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.failing_line_names_change.
#[test]
fn a_failing_file_is_left_with_its_last_writer_alone_and_with_none_where_a_filing_wrote_it() {
    assert_eq!(blamed("c1", true), [0]);
    assert_eq!(blamed("c2", true), [1]);
    assert!(blamed("a filing's", true).is_empty());
    // a pick of the batch's own, or no writer read: the last change that holds the file keeps it
    assert_eq!(blamed("a pick's", false), [1]);
    assert_eq!(blamed("", false), [1]);
}
