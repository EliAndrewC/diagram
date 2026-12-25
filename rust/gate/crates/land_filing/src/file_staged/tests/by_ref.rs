// The coordinator's commits are taken onto `staging` by ref, as a hand-in's are laid on, and its tree has no merge or reset run in it, so
// another agent that commits there while a filing runs loses nothing. Its one move is a plain checkout onto the tip it filed, made only
// where its HEAD still stands where the filing read it: a checkout at any other time can leave the other agent's commits on no branch.

use std::cell::Cell;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::{file, file_committed};
use super::{with_task, World, STAGED, TASKS_MD};

// The tree's HEAD reflog actions newer than `since` entries back from now - each entry's first word (`commit`, `checkout`, `merge`,
// `reset`), newest first.
fn actions(w: &World, since: usize) -> Vec<String> {
    let log = git(&w.root, &["reflog", "--format=%gs", "HEAD"]);
    let all: Vec<&str> = log.lines().collect();
    all[..all.len() - since]
        .iter()
        .map(|l| l.split(':').next().unwrap_or_default().trim().to_owned())
        .collect()
}

fn reflog_len(w: &World) -> usize {
    git(&w.root, &["reflog", "--format=%gs", "HEAD"])
        .lines()
        .count()
}

// Another agent's commit in the coordinator's tree, made on whatever HEAD the tree stands at.
fn their_commit(w: &World, rel: &str) {
    put(&w.root, rel, "# their draft\n");
    git(&w.root, &["add", "--", rel]);
    git(&w.root, &["commit", "-qm", "483: the spec-cycle's commit"]);
}

// Asserts FILING_REPLAYED_NEVER_MERGED.moved_by_one_checkout.
// Asserts FILING_REPLAYED_NEVER_MERGED.own_commits_replayed.
// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.hand_commit_unheld.
#[test]
fn a_filing_replaying_onto_a_moved_tip_leaves_the_coordinator_s_tree_where_a_commit_made_meanwhile_stands(
) {
    let w = World::new("file-staged-by-ref", STAGED);
    let handed = w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    put(&w.root, TASKS_MD, &with_task("T10"));
    let before = reflog_len(&w);
    let made = Cell::new(false);
    let agent = || {
        if !made.replace(true) {
            their_commit(&w, "docs/their-draft.md");
        }
    };
    let said = file(&w.root, "451: T10 filed", &[], Some(&agent));
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("(replayed, 1 commit(s))"),
        "{}",
        said.stdout
    );
    // the other agent's commit moved HEAD under the filing: the clone left there, never checked out
    assert!(
        said.stdout
            .contains("the clone's HEAD moved under the filing"),
        "{}",
        said.stdout
    );
    // the tree moved only by the two commits made in it: the filing's own, and the other agent's on it
    assert_eq!(actions(&w, before), ["commit", "commit"]);
    let theirs = w.rev("HEAD");
    let own = w.rev("HEAD^");
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s", &own]),
        "451: T10 filed"
    );
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s", &theirs]),
        "483: the spec-cycle's commit"
    );
    // the hand-in's file is staging's alone: the tree's files never took the tip
    assert!(!w.root.join("rust/handed.rs").exists());
    assert_eq!(git(&w.root, &["status", "--porcelain"]), "");
    // staging holds the filing's own commit replayed on the hand-in, never the other agent's commit, which the next filing takes
    let tip = w.rev(STAGING);
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s", &tip]),
        "451: T10 filed"
    );
    assert_eq!(w.rev(&format!("{tip}^")), handed);
    let under = |c: &str, of: &str| {
        crate::held::asked(&w.root, &["merge-base", "--is-ancestor", c, of])
            .status
            .success()
    };
    assert!(!under(&theirs, &tip));
    // the next filing replays the other agent's commit alone - the filing's own is on staging by its change - and moves the clone
    // onto the tip by one checkout
    let before = reflog_len(&w);
    let said = file_committed(&w.root, None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout.contains("(replayed, 1 commit(s))"),
        "{}",
        said.stdout
    );
    let tip = w.rev(STAGING);
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s", &tip]),
        "483: the spec-cycle's commit"
    );
    assert_eq!(w.rev("HEAD"), tip);
    assert_eq!(actions(&w, before), ["checkout"]);
}

// The kept ref's three cases: none, or one HEAD already holds, files HEAD itself; one HEAD does not hold files HEAD merged with it;
// one that does not merge cleanly with HEAD files HEAD, the filing's own merge saying what stops.
// Asserts FILING_REPLAYED_NEVER_MERGED.held_place_by_ref.
#[test]
fn a_filing_files_head_merged_with_the_kept_ref_only_where_head_lacks_it_and_it_merges() {
    use super::super::kept_ref::{from, set, REF};
    let w = World::new("file-staged-kept-ref", STAGED);
    let head = w.rev("HEAD");
    assert_eq!(from(&w.root, &head).unwrap(), head);
    // a ref HEAD holds
    set(&w.root, Some(&head)).unwrap();
    put(&w.root, "docs/a.md", "a\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "a"]);
    let a = w.rev("HEAD");
    assert_eq!(from(&w.root, &a).unwrap(), a);
    // a ref beside HEAD that merges: HEAD merged with it, both its parents
    git(&w.root, &["checkout", "-q", "--detach", &head]);
    put(&w.root, "docs/b.md", "b\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "b"]);
    set(&w.root, Some(&w.rev("HEAD"))).unwrap();
    let kept = w.rev(REF);
    git(&w.root, &["checkout", "-q", "--detach", &a]);
    let merged = from(&w.root, &a).unwrap();
    assert_eq!(w.rev(&format!("{merged}^1")), a);
    assert_eq!(w.rev(&format!("{merged}^2")), kept);
    // a ref that conflicts with HEAD: HEAD itself
    put(&w.root, "docs/b.md", "not b\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "not b"]);
    let c = w.rev("HEAD");
    assert_eq!(from(&w.root, &c).unwrap(), c);
    // dropped, and dropping none is no error
    set(&w.root, None).unwrap();
    set(&w.root, None).unwrap();
    assert_eq!(from(&w.root, &c).unwrap(), c);
}

// A filing that held nothing back drops the clone's kept ref only where the clone still stands at the head it filed: a clone that moved on
// keeps it for its next filing.
// Asserts FILING_REPLAYED_NEVER_MERGED.held_place_by_ref.
#[test]
fn a_filing_holding_nothing_keeps_the_ref_of_a_clone_that_moved_on() {
    use super::super::kept_ref::{beside, set, REF};
    use super::super::Done;
    let w = World::new("file-staged-kept-moved", STAGED);
    let head = w.rev("HEAD");
    set(&w.root, Some(&head)).unwrap();
    let d = Done {
        from: head.clone(),
        to: head.clone(),
        how: String::new(),
        held: Vec::new(),
        track: super::super::super::fast_track::Track::Silent,
        clone_at: None,
        settled: String::new(),
        told: String::new(),
    };
    let said = beside(&w.root, &w.root, "not-the-head", &head, &d).unwrap();
    assert_eq!(said, "the clone itself untouched");
    assert_eq!(w.rev(REF), head);
    // at the head it filed, the ref is dropped
    beside(&w.root, &w.root, &head, &head, &d).unwrap();
    assert!(!git(&w.root, &["for-each-ref", REF]).contains(REF));
}

// A clone whose HEAD holds `staging`'s tip only as the second parent of a hand merge (`git merge --no-edit staging`, as a stopped filing's
// words say) is filed by a merge that keeps `staging`'s tip first. A fast-forward to that HEAD would make the clone's line `staging`'s
// first-parent line, and the correctness tier, which follows that line from `develop`, would run over commits that lack `develop`'s own.
// Asserts FILING_REPLAYED_NEVER_MERGED.own_merge_taken.
#[test]
fn a_clone_holding_staging_off_its_first_parent_line_is_filed_by_a_merge_keeping_staging_first() {
    let w = World::new("file-staged-second-parent", STAGED);
    let handed = w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    put(&w.root, TASKS_MD, &with_task("T10"));
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the clone's own"]);
    git(&w.root, &["merge", "-q", "--no-edit", STAGING]);
    let head = w.rev("HEAD");
    assert_eq!(w.rev("HEAD^2"), handed);
    let said = file(&w.root, "", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let tip = w.rev(STAGING);
    assert_eq!(w.rev(&format!("{tip}^1")), handed, "{}", said.stdout);
    assert_eq!(w.rev(&format!("{tip}^2")), head);
    assert_eq!(w.rev(&format!("{tip}^{{tree}}")), w.rev("HEAD^{tree}"));
    assert!(
        said.stdout.contains("(merged, staging's tip kept first)"),
        "{}",
        said.stdout
    );
    // a clone whose first-parent line holds the tip is still a fast-forward
    let filed = w.rev(STAGING);
    git(&w.root, &["checkout", "-q", "--detach", STAGING]);
    put(&w.root, "docs/later.md", "later\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "later"]);
    let said = file(&w.root, "", &[], None);
    assert!(said.stdout.contains("(a fast-forward)"), "{}", said.stdout);
    assert_eq!(w.rev(&format!("{STAGING}^1")), filed);
}
