use super::{about, bug};

// Would catch: a bug of the status line missed by its title or its files, one of another thing taken for it by a detail, a tag's own colon
// read as the title's, and work on it that is no bug.
// Asserts BUILDER_SCHEDULING_POLICY.status_line_bug_next.
#[test]
fn a_bug_of_the_status_line_is_told_by_its_opening_clause_or_its_files() {
    for title in [
        "[bugfix] [severity: minor 2026-12-28] the status line's count of queued tasks takes in those that cannot start: on 2026-12-28",
        "[bugfix] The Status-Line calls a tree empty",
        "[touches: docs/a.md .settings/status-line.jinja] [bugfix] a word is wrong",
        "[touches: rust/gate/crates/lane/src/segment/waits.rs] [bugfix] a wait unsaid",
        "[bugfix] a count is one behind: NAMES in rust/gate/crates/lane/src/segment/format.rs",
    ] {
        assert!(bug(title), "{title}");
    }
    for title in [
        "[bugfix] a builder's question still reads as unanswered: the status line kept 'waiting for an answer'",
        "[touches: rust/gate/crates/lane/src/log.rs] [bugfix] a line is lost",
        "[bugfix] a slip",
    ] {
        assert!(!bug(title), "{title}");
    }
    let wish = "the status line names the day";
    assert!(about(wish) && !bug(wish));
}
