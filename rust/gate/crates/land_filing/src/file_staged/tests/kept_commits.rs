// The tools' commits a refused filing leaves, or a checkout takes the clone off: each filed alone, its ref dropped (526 T37).

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_reviews::reviews::clone_kept::{every, keep, under, LEFT};

use super::super::super::branches::STAGING;
use super::super::file_committed;
use super::{at_tip, World, UNSET};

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
    let w = World::new("kept-alone", UNSET);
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
    let w = World::new("kept-orphan", UNSET);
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
    let w = World::new("kept-along", UNSET);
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
    let w = World::new("kept-stops", UNSET);
    let sha = by_tool(&w, "rust/lib.rs", "fn mine() {}\n");
    w.hand_in(&[("rust/lib.rs", "fn theirs() {}\n")]);
    let said = file_committed(&w.root, None);
    assert!(said.stderr.contains("STOPPED"), "{}", said.stderr);
    assert!(!said.stderr.contains("a tool's commit"), "{}", said.stderr);
    assert_eq!(every(&w.root), [sha.as_str()]);
    git(&w.root, &["checkout", "-q", "--detach", STAGING]);
    let said = file_committed(&w.root, None);
    let drop = format!("git update-ref -d refs/karo/unfiled/{sha}");
    assert!(said.stderr.contains(&drop), "{}", said.stderr);
    assert!(said.stderr.contains("rust/lib.rs"), "{}", said.stderr);
    assert_eq!(every(&w.root), [sha]);
}

// A commit whose feature directory a filing holds back (its spec not reviewed) is not on `staging`, so it stays kept; one that a check
// of the whole tree stops stays too.
#[test]
fn a_tool_s_commit_held_back_alone_stays_kept() {
    let w = World::new("kept-held", UNSET);
    let spec = "# Feature\n\n**Status**: Draft\n**Affects**: tooling\n";
    let sha = by_tool(&w, "specs/open/features/452-y/spec.md", spec);
    git(&w.root, &["checkout", "-q", "--detach", STAGING]);
    let was = w.rev(STAGING);
    let said = file_committed(&w.root, None);
    assert!(said.stderr.contains("held back"), "{}", said.stderr);
    assert_eq!((w.rev(STAGING), every(&w.root)), (was, vec![sha]));
}

// A commit by hand that a checkout took the clone off, kept as `scripts/git-hooks/post-checkout` keeps it, `n` telling it from others.
fn left_by_hand(w: &World, n: usize) -> String {
    put(&w.root, &format!("rust/left-{n}.rs"), "fn left() {}\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", &format!("left {n}")]);
    let sha = w.rev("HEAD");
    git(&w.root, &["update-ref", &format!("{LEFT}{sha}"), &sha]);
    git(&w.root, &["checkout", "-q", "--detach", STAGING]);
    sha
}

// Would catch a left commit filed unasked, passed over in silence, or named still once `staging` holds its change.
// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.left_commit_kept.
#[test]
fn a_commit_a_checkout_left_is_named_by_each_filing_until_staging_holds_it() {
    let w = World::new("left-named", UNSET);
    let was = w.rev(STAGING);
    let first = left_by_hand(&w, 0);
    let said = file_committed(&w.root, None);
    assert_eq!((said.code, w.rev(STAGING)), (0, was));
    let named = format!("1 commit(s) a checkout left that refs/heads/staging lacks, kept under refs/karo/left/ and NOT filed: {first} (left 0) - wanted:");
    assert!(said.stderr.contains(&named), "{}", said.stderr);
    for n in 1..4 {
        left_by_hand(&w, n);
    }
    let said = file_committed(&w.root, None);
    assert!(said.stderr.contains("; and 1 more - "), "{}", said.stderr);
    for n in 0..4 {
        w.hand_in(&[(&format!("rust/left-{n}.rs"), "fn left() {}\n")]);
    }
    let said = file_committed(&w.root, None);
    assert!(!said.stderr.contains("a checkout left"), "{}", said.stderr);
    assert!(under(&w.root, LEFT).is_empty());
}

// The tree put back on the commit: a filing that takes it lets it go; one that stops says so itself, the commit kept and not named twice.
// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.left_commit_kept.
#[test]
fn a_left_commit_the_tree_stands_on_again_is_the_filing_s_own() {
    let w = World::new("left-again", UNSET);
    let sha = by_tool(&w, "rust/lib.rs", "fn mine() {}\n");
    git(&w.root, &["update-ref", &format!("{LEFT}{sha}"), &sha]);
    w.hand_in(&[("rust/lib.rs", "fn theirs() {}\n")]);
    let said = file_committed(&w.root, None);
    assert!(said.stderr.contains("STOPPED"), "{}", said.stderr);
    assert!(!said.stderr.contains("a checkout left"), "{}", said.stderr);
    assert_eq!(under(&w.root, LEFT), [sha]);
    let w = World::new("left-taken", UNSET);
    let sha = by_tool(&w, ROWS, "{}\n");
    git(&w.root, &["update-ref", &format!("{LEFT}{sha}"), &sha]);
    assert_eq!(file_committed(&w.root, None).code, 0);
    assert!(under(&w.root, LEFT).is_empty());
}
