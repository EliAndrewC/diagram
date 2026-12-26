// A page-session queue's mark: held and taken down, and read as running only where its pid's argv holds its run log.

use std::path::Path;

use super::{ask_stop, hold, mark, marker, occupied, running, stop_asked, Running, MARKER};

// Asserts PAGES_TREE_FILED_AT_QUEUE_END.running_queue_held.
#[test]
fn a_mark_names_a_running_queue_only_where_its_process_holds_its_run_log() {
    let d = crate::ci::fixtures::scratch("page-queue");
    let tree = d.join("tree");
    std::fs::create_dir_all(tree.join(".git")).unwrap();
    let proc = d.join("proc");
    std::fs::create_dir_all(proc.join("42")).unwrap();
    std::fs::write(
        proc.join("42/cmdline"),
        b"l7r-gate\0page-session\0--work\0/r/run-1.log\0",
    )
    .unwrap();
    assert_eq!(marker(&tree), tree.join(".git").join(MARKER));
    assert_eq!(running(&tree, &proc), None);
    {
        // the launch's mark, which the queue's own hold then finds
        assert_eq!(mark(&tree, 42, "/r/run-1.log").unwrap(), marker(&tree));
        let _held = hold(&tree, 42, "/r/run-1.log").unwrap();
        assert_eq!(
            std::fs::read_to_string(marker(&tree)).unwrap(),
            "42 /r/run-1.log\n"
        );
        assert_eq!(
            running(&tree, &proc),
            Some(Running {
                pid: 42,
                run_log: "/r/run-1.log".to_owned()
            })
        );
    }
    // dropped: taken down
    assert!(!marker(&tree).exists());
    // a pid gone, or reused by a process that holds no such log, or a mark that cannot be read as one: nothing runs
    for text in [
        "43 /r/run-1.log\n",
        "42 /r/run-2.log\n",
        "x /r/run-1.log\n",
        "42\n",
    ] {
        std::fs::write(marker(&tree), text).unwrap();
        assert_eq!(running(&tree, &proc), None, "{text}");
    }
    // a tree with no git directory to hold it: said
    let err = hold(Path::new("/no/such/tree"), 42, "/r/run-1.log").unwrap_err();
    let said = err.starts_with("/no/such/tree/.git/page-queue.running: ");
    assert!(said, "{err}");
}

// A tree is worked by its queue, or by any session that stands in it; another program there, or a session elsewhere, works nothing.
#[test]
fn a_tree_is_occupied_by_its_queue_or_by_a_session_standing_in_it() {
    let d = crate::ci::fixtures::scratch("page-queue-occupied");
    let (tree, proc) = (d.join("tree"), d.join("proc"));
    std::fs::create_dir_all(tree.join(".git")).unwrap();
    let process = |pid: &str, comm: &str, cwd: &Path| {
        std::fs::create_dir_all(proc.join(pid)).unwrap();
        std::fs::write(proc.join(pid).join("comm"), comm).unwrap();
        std::os::unix::fs::symlink(cwd, proc.join(pid).join("cwd")).unwrap();
    };
    assert!(!occupied(&tree, &proc));
    process("1", "bash\n", &tree);
    process("2", "claude\n", &d);
    assert!(!occupied(&tree, &proc));
    std::fs::write(proc.join("1/cmdline"), b"l7r-gate\0/r/run-1.log\0").unwrap();
    let marked = hold(&tree, 1, "/r/run-1.log").unwrap();
    assert!(occupied(&tree, &proc));
    drop(marked);
    process("3", "claude\n", &tree);
    assert!(occupied(&tree, &proc));
}

// Catches a request left behind that stops the tree's next queue.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.stopped_by_command.
#[test]
fn a_stop_is_asked_of_the_queue_of_one_run_log() {
    let d = crate::ci::fixtures::scratch("page-queue-stop");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    assert_eq!(stop_asked(&d, "/r/run-1.log"), None);
    ask_stop(&d, "/r/run-1.log", "a tenth").unwrap();
    assert_eq!(stop_asked(&d, "/r/run-1.log").as_deref(), Some("a tenth"));
    assert_eq!(stop_asked(&d, "/r/run-2.log"), None);
    let err = ask_stop(Path::new("/no/such/tree"), "/r/run-1.log", "x").unwrap_err();
    assert!(err.contains("page-queue.stop: "), "{err}");
}
