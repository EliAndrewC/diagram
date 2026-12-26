// The tools' commits a refused filing leaves, or a checkout takes the clone off: each filed alone, its ref dropped (526 T37).

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_reviews::reviews::clone_kept::{every, keep};

use super::super::super::branches::STAGING;
use super::super::file_committed;
use super::{at_tip, World, STAGED};

const ROWS: &str = "specs/open/features/451-x/arbiter.jsonl";

// `rel` written as `text`, committed on the clone's HEAD and kept, as a tool commits: the commit.
fn by_tool(w: &World, rel: &str, text: &str) -> String {
    put(&w.root, rel, text);
    git(&w.root, &["add", "--", rel]);
    git(&w.root, &["commit", "-qm", "a tool's row"]);
    keep(&w.root, "HEAD").unwrap();
    w.rev("HEAD")
}

// The clone's own unfiled commit and a hand-in on `staging` change one file two ways, which no rule merges.
fn blocked(w: &World) {
    put(&w.root, "rust/lib.rs", "fn mine() {}\n");
    git(&w.root, &["commit", "-qam", "the clone's own"]);
    w.hand_in(&[("rust/lib.rs", "fn theirs() {}\n")]);
}

// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.tool_commit_kept.
#[test]
fn a_tool_s_commit_is_filed_alone_where_the_clone_s_other_commit_stops_the_filing() {
    let w = World::new("kept-alone", STAGED);
    blocked(&w);
    by_tool(&w, ROWS, "{}\n");
    let said = file_committed(&w.root, None);
    assert!(
        said.stderr.contains("file-staged: STOPPED"),
        "{}",
        said.stderr
    );
    let alone = said.stdout.contains("(a tool's row) filed alone onto");
    assert!(alone && said.code == 1, "{}", said.stdout);
    assert_eq!(at_tip(&w, ROWS), "{}");
    assert_eq!(at_tip(&w, "rust/lib.rs"), "fn theirs() {}");
    assert!(every(&w.root).is_empty());
}

// The clone checked out at `staging` before the commit was filed, the way the two rulings were lost: the next filing files it. One
// filed already by another road is let go and nothing said.
// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.tool_commit_kept.
#[test]
fn a_tool_s_commit_the_clone_was_checked_out_off_is_filed_by_the_next_filing() {
    let w = World::new("kept-orphan", STAGED);
    by_tool(&w, ROWS, "{}\n");
    git(&w.root, &["checkout", "-q", "--detach", STAGING]);
    let said = file_committed(&w.root, None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("filed alone"), "{}", said.stdout);
    assert_eq!(at_tip(&w, ROWS), "{}");
    assert!(every(&w.root).is_empty());
    // the same change on staging by another commit
    git(&w.root, &["checkout", "-q", "--detach", STAGING]);
    by_tool(&w, "specs/open/features/451-x/other.jsonl", "{}\n");
    w.hand_in(&[("specs/open/features/451-x/other.jsonl", "{}\n")]);
    git(&w.root, &["checkout", "-q", "--detach", STAGING]);
    let said = file_committed(&w.root, None);
    assert!(!said.stdout.contains("filed alone"), "{}", said.stdout);
    assert!(every(&w.root).is_empty());
}

// A plain filing takes the commit along and lets its ref go.
#[test]
fn a_tool_s_commit_the_filing_takes_along_is_let_go() {
    let w = World::new("kept-along", STAGED);
    let sha = by_tool(&w, ROWS, "{}\n");
    let said = file_committed(&w.root, None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("filed alone"), "{}", said.stdout);
    assert_eq!(w.rev(STAGING), sha);
    assert!(every(&w.root).is_empty());
}

// A commit that stops alone too keeps its ref and is named, with the command that drops it; where it is all the clone has to file, the
// filing's own stop has said why and it is not tried twice.
// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.tool_commit_kept.
#[test]
fn a_tool_s_commit_that_stops_alone_stays_kept_and_is_named() {
    let w = World::new("kept-stops", STAGED);
    let sha = by_tool(&w, "rust/lib.rs", "fn mine() {}\n");
    w.hand_in(&[("rust/lib.rs", "fn theirs() {}\n")]);
    let said = file_committed(&w.root, None);
    assert!(said.stderr.contains("STOPPED"), "{}", said.stderr);
    assert!(!said.stderr.contains("a tool's commit"), "{}", said.stderr);
    assert_eq!(every(&w.root), [sha.as_str()]);
    git(&w.root, &["checkout", "-q", "--detach", STAGING]);
    let said = file_committed(&w.root, None);
    let drop = format!("git update-ref -d refs/l7r/unfiled/{sha}");
    assert!(said.stderr.contains(&drop), "{}", said.stderr);
    assert!(said.stderr.contains("rust/lib.rs"), "{}", said.stderr);
    assert_eq!(every(&w.root), [sha]);
}

// A commit whose feature directory a filing holds back (its spec not reviewed) is not on `staging`, so it stays kept; one that a check
// of the whole tree stops stays too.
#[test]
fn a_tool_s_commit_held_back_alone_stays_kept() {
    let w = World::new("kept-held", STAGED);
    let spec = "# Feature\n\n**Status**: Draft\n**Affects**: tooling\n";
    let sha = by_tool(&w, "specs/open/features/452-y/spec.md", spec);
    git(&w.root, &["checkout", "-q", "--detach", STAGING]);
    let was = w.rev(STAGING);
    let said = file_committed(&w.root, None);
    assert!(said.stderr.contains("held back"), "{}", said.stderr);
    assert_eq!((w.rev(STAGING), every(&w.root)), (was, vec![sha]));
}
