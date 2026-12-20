// RED FIRST (477 T163): `make queue-add` read a task's box from the clone's own `tasks.md` alone, while at `hand-in-base` `staged`
// the ranking (`make builder-next`) reads it where the coordinator files it, `staging` (464 T154). So on 2026-12-08 `make queue-add
// F=484 T=T11 KIND=fix WAITS="T10"` in the coordinator's tree, which syncs from main alone, was refused "T11 has no box" while
// builder-next offered 484 T10-T13, filed onto develop by 484 T01's hand-in, and the coordinator held T11-T13 by `make pool-hold`
// instead. A box, open or archived, on the clone or on `staging` at `staged`, now counts for the entry's tasks and its waits alike.

use l7r_gate_core::ci::fixtures::{git, put};

use super::ask;
use crate::world::layout_world;

// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn at_staged_a_box_staging_holds_and_the_clone_lacks_is_queued() {
    let (_dir, root) = layout_world("queue-add-staged");
    let tasks = root.join("specs/9001-x/tasks.md");
    let was = std::fs::read_to_string(&tasks).unwrap();
    // staging holds T10 and T11 open and T12 archived; the clone's own files hold none of them
    put(
        &root,
        "specs/9001-x/tasks.md",
        &format!("{was}- [ ] T10 move the first\n- [ ] T11 move the second\n"),
    );
    put(&root, "specs/9001-x/tasks-done.md", "- [x] T12 landed\n");
    git(&root, &["add", "-A"]);
    git(
        &root,
        &["commit", "-qm", "484 T01's hand-in, its boxes filed"],
    );
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    git(&root, &["reset", "-q", "--hard", "HEAD~1"]);
    assert_eq!(std::fs::read_to_string(&tasks).unwrap(), was);
    // not staged: the clone's own file alone, as before
    let said = ask("queue-add", &["T11", "9001", "fix"], &root);
    assert_eq!(said.code, 2);
    assert!(said
        .stderr
        .contains("T11 has no box in specs/9001-x/tasks.md"));
    // staged: staging's box is the queue's, its waits' too
    put(
        &root,
        "docs/settings/switches.json",
        r#"{"hand-in-base": {"state": "staged", "why": "a test"}}"#,
    );
    let said = ask(
        "queue-add",
        &["T11", "9001", "fix", "", "", "", "", "T10,T12"],
        &root,
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said
        .stdout
        .starts_with("queue-add: specs/9001-x/queue.txt line "));
    assert!(said
        .stdout
        .contains(": T11 fix crates=- files=- waits=T10,T12\n"));
    // a task neither holds is refused still, the file as it was
    let before = std::fs::read_to_string(root.join("specs/9001-x/queue.txt")).unwrap();
    let said = ask("queue-add", &["T13", "9001", "fix"], &root);
    assert!(said
        .stderr
        .contains("T13 has no box in specs/9001-x/tasks.md"));
    let said = ask(
        "queue-add",
        &["T10", "9001", "fix", "", "", "", "", "T14"],
        &root,
    );
    assert!(said.stderr.contains("waits=T14: T14 has no box"));
    assert_eq!(
        std::fs::read_to_string(root.join("specs/9001-x/queue.txt")).unwrap(),
        before
    );
}

// RED FIRST (477 T164): T163 read the boxes from `staging` but found the feature's directory in the clone's `specs/` alone, so a
// feature filed onto `staging` whose `specs/<feature>-*` the coordinator's tree (synced from main) lacked was refused "no
// specs/<key>-* directory" by `make queue-add` and `make queue F=`. At `staged` the directory `staging` holds is the queue's.
// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn at_staged_a_feature_directory_staging_alone_holds_is_queued_and_listed() {
    let (_dir, root) = layout_world("queue-add-staged-dir");
    put(
        &root,
        "specs/9002-y/tasks.md",
        "# Tasks\n\n- [ ] T01 the first\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "9002 filed onto staging"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    git(&root, &["reset", "-q", "--hard", "HEAD~1"]);
    assert!(!root.join("specs/9002-y").exists());
    // not staged: the clone's specs/ alone, as before
    let said = ask("queue-add", &["T01", "9002", "fix"], &root);
    assert!(said.stderr.contains("no feature 9002 in this tree ("));
    put(
        &root,
        "docs/settings/switches.json",
        r#"{"hand-in-base": {"state": "staged", "why": "a test"}}"#,
    );
    let said = ask("queue-add", &["T01", "9002", "fix"], &root);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said
        .stdout
        .starts_with("queue-add: specs/9002-y/queue.txt line "));
    let listed = ask("queue", &["9002"], &root);
    assert!(listed.stdout.contains("specs/9002-y/queue.txt"));
    assert!(!listed.stderr.contains("directory"), "{}", listed.stderr);
    // a key neither holds is refused still
    let said = ask("queue-add", &["T01", "9003", "fix"], &root);
    let (err, want) = (
        &said.stderr,
        "no feature 9003 in this tree; no feature 9003 at refs/heads/staging (",
    );
    assert!(err.contains(want), "{err}");
}

// At `staged` with no `staging` to read, the feature's place is the clone's own, and a box the clone lacks is still refused.
// Asserts POOL_TREES_KEPT_BUSY.queue_file.
#[test]
fn at_staged_with_no_staging_the_clone_s_place_is_read() {
    let (_dir, root) = layout_world("queue-add-staged-none");
    put(
        &root,
        "docs/settings/switches.json",
        r#"{"hand-in-base": {"state": "staged", "why": "a test"}}"#,
    );
    let said = ask("queue-add", &["T11", "9001", "fix"], &root);
    assert_eq!(said.code, 2);
    assert!(
        said.stderr
            .contains("T11 has no box in specs/9001-x/tasks.md"),
        "{}",
        said.stderr
    );
}
