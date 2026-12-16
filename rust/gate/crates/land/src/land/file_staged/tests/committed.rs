// 477 T143, RED FIRST: `make file-staged FILES=<paths>` whose paths were already committed in the clone (the session committed by
// hand, then filed naming them) failed as `git commit -q -m <MSG> failed: HEAD detached from <sha>`, hiding that nothing was left
// to commit. The named paths with nothing to add are said to be committed already, and the clone's HEAD is filed as a plain
// `make file-staged` files it.

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::file;
use super::{World, STAGED};

const NEW_MD: &str = "specs/451-x/new.md";

// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn files_already_committed_are_said_and_the_clone_s_head_is_filed() {
    let w = World::new("file-staged-committed", STAGED);
    put(&w.root, NEW_MD, "new\n");
    git(&w.root, &["add", "--", NEW_MD]);
    git(&w.root, &["commit", "-qm", "committed by hand"]);
    let head = w.rev("HEAD");
    let said = file(&w.root, "451: new.md filed", &[NEW_MD.to_owned()], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains(&format!("file-staged: FILES= names only paths already committed, so nothing was committed: {NEW_MD}")),
        "{}",
        said.stdout
    );
    assert!(
        said.stdout.contains("1 commit(s) of the clone filed onto"),
        "{}",
        said.stdout
    );
    assert_eq!(w.rev(STAGING), head);
    assert_eq!(w.rev("HEAD"), head);
    // again, staging holding it: nothing to file, the paths said, no MSG= asked
    let said = file(&w.root, "", &[NEW_MD.to_owned()], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("nothing to file"), "{}", said.stdout);
    assert!(said.stdout.contains("already committed"), "{}", said.stdout);
    // one named path changed beside one committed: the change is committed as MSG, as before
    put(&w.root, "specs/451-x/other.md", "other\n");
    let said = file(
        &w.root,
        "451: other.md filed",
        &[NEW_MD.to_owned(), "specs/451-x/other.md".to_owned()],
        None,
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("one just committed"),
        "{}",
        said.stdout
    );
    assert!(
        !said.stdout.contains("already committed"),
        "{}",
        said.stdout
    );
    assert_eq!(
        git(&w.root, &["show", "--format=", "--name-only", "HEAD"]),
        "specs/451-x/other.md"
    );
}

// 477 T149 (f367, RED FIRST): a named path whose deletion was committed by hand is in neither the index nor the tree, so `git ls-files`
// never listed it and its `git add` failed as `fatal: pathspec ... did not match any files`; it is said committed as the others are.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_deletion_already_committed_is_said_and_the_clone_s_head_is_filed() {
    let w = World::new("file-staged-deleted", STAGED);
    put(&w.root, NEW_MD, "new\n");
    git(&w.root, &["add", "--", NEW_MD]);
    git(&w.root, &["commit", "-qm", "added"]);
    git(&w.root, &["rm", "-q", "--", NEW_MD]);
    git(&w.root, &["commit", "-qm", "deleted by hand"]);
    let head = w.rev("HEAD");
    let said = file(&w.root, "451: new.md removed", &[NEW_MD.to_owned()], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains(&format!("file-staged: FILES= names only paths already committed, so nothing was committed: {NEW_MD}")),
        "{}",
        said.stdout
    );
    assert_eq!(w.rev(STAGING), head);
    // a named path that never existed still goes to git add, which says why
    let said = file(
        &w.root,
        "451: none",
        &["specs/451-x/never.md".to_owned()],
        None,
    );
    assert_ne!(said.code, 0, "{}", said.stdout);
    assert!(
        said.stderr.contains("did not match any files"),
        "{}",
        said.stderr
    );
}

const LOG: &str = "specs/451-x/arbiter.jsonl";
const OPEN: &str = "{\"trigger\":\"ask:a\",\"fix\":\"open\"}\n";
const DONE: &str = "{\"fix_of\":\"ask:a\",\"status\":\"done\",\"note\":\"n (landed with 451-x T9)\",\"test\":\"t\",\"utc\":\"u\"}\n";

// 477 T262 (RED FIRST): a landing that settles a fix whose home `make file-staged` held back writes its done row to the clone's log
// (477 T254), and step 2 left that log uncommitted as another agent's draft, so the hold the row lifts stood until the session
// committed it by hand. A feature's arbiter.jsonl whose only change from HEAD is done rows appended is the coordinator's, committed
// with the filing; one holding any other change is left and named as before.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
#[test]
fn a_held_home_s_done_row_is_committed_with_the_filing() {
    let w = World::new("file-staged-done-row", STAGED);
    put(&w.root, LOG, OPEN);
    git(&w.root, &["add", "--", LOG]);
    git(&w.root, &["commit", "-qm", "a ruling"]);
    put(&w.root, LOG, &format!("{OPEN}{DONE}"));
    let said = file(&w.root, "451: the done row filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(git(&w.root, &["status", "--porcelain", "--", LOG]), "");
    assert_eq!(
        git(&w.root, &["show", &format!("{STAGING}:{LOG}")]),
        format!("{OPEN}{DONE}").trim_end()
    );
    // a ruling's own line beside a done row is no landing's: left and named
    put(&w.root, LOG, &format!("{OPEN}{DONE}{OPEN}"));
    let said = file(&w.root, "451: none", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains(LOG), "{}", said.stdout);
    assert_ne!(git(&w.root, &["status", "--porcelain", "--", LOG]), "");
}
