// The queue's command lines, reached from their own crate.

// The queue's command lines, reached from their own crate (the `task` crate's dispatch test reaches them only through its `cli`):
// catches one asked outside any repository answering with a file's error or as done.
// Asserts POOL_TREES_KEPT_BUSY.next_named.
#[test]
fn a_queue_command_line_outside_any_repository_is_refused_under_its_verb() {
    let said = super::super::cli("queue", &[], std::path::Path::new("/"));
    assert_eq!(said.code, 2);
    assert!(said.stderr.starts_with("queue: "), "{}", said.stderr);
}
