//! 477 T105, RED FIRST on 2026-12-07's drop (the coordinator's reflog, 09:46:29-30): `make file-staged` merged the clone's
//! 26d7e1fcd5 onto `staging`'s 4ad7e81852 (c56112a77b), the merge's end did not verify - a second writer in the clone, ledger-owed's
//! rows (467 T42), changed it in the same second - and the NOT VERIFIED end checked out `staging`'s tip: the clone's own commits
//! (481's request and spec, 477 T102 and T103's filings, a round-arbiter ruling) left HEAD, and the ledger's commit went onto that
//! tip. A filing's unverified end leaves the clone on a commit that holds its HEAD, never on `staging`'s tip.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::file_committed;
use super::{World, STAGED};

const LEDGER: &str = "docs/records/review-ledger/2026-11.md";

/// The merge made again as one that lost the clone's side, `staging`'s tree under both parents (as `-s ours` makes it).
const LOST: &str =
    "c=$(git commit-tree HEAD^1^{tree} -p HEAD^1 -p HEAD^2 -m lost) && git reset -q --hard $c";

/// A clone whose own commits `staging` lacks (a new feature's draft, held back where filed, and a filing), `staging` moved past
/// its base by a hand-in so the filing merges, and a post-merge hook in the clone running `hook` - the second writer.
fn raced(tag: &str, hook: &str) -> (World, String, String) {
    let w = World::new(tag, STAGED);
    put(&w.root, LEDGER, "# Ledger\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the ledger"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    put(&w.root, "specs/481-new/request.md", "# Request\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "481: request.md"]);
    put(&w.root, "rust/filed.rs", "fn f() {}\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "477: T103 filed"]);
    let head = w.rev("HEAD");
    let handed = w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    let hooks = w.dir.join("hooks");
    put(&hooks, "post-merge", &format!("#!/bin/sh\n{hook}\n"));
    chmod(&hooks.join("post-merge"));
    let at = hooks.to_string_lossy().into_owned();
    git(&w.root, &["config", "core.hooksPath", &at]);
    (w, head, handed)
}

fn chmod(path: &Path) {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// Whether the clone's HEAD holds `commit`.
fn holds(w: &World, commit: &str) -> bool {
    let at = ["merge-base", "--is-ancestor", commit, "HEAD"];
    l7r_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(&w.root)
            .args(at),
    )
    .unwrap()
    .status
    .success()
}

/// The ledger's rows written in the clone in the merge's second: NOT VERIFIED, `staging` unmoved, the clone's commits kept at HEAD
/// and the rows left as they stand.
#[test]
fn an_unverified_merge_s_end_keeps_the_clone_s_commits_at_its_head() {
    let (w, head, handed) = raced(
        "file-staged-unverified",
        &format!("echo 'a row' >> {LEDGER}"),
    );
    let said = file_committed(&w.root, None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(said.stderr.contains("NOT VERIFIED"), "{}", said.stderr);
    assert_eq!(w.rev(STAGING), handed);
    assert!(
        holds(&w, &head),
        "{}",
        git(&w.root, &["log", "--oneline", "-3"])
    );
    // the second writer wrote in the filing's scratch tree, where the merge runs since 477 T355: the clone untouched
    assert_eq!(w.rev("HEAD"), head);
    let ledger = std::fs::read_to_string(w.root.join(LEDGER)).unwrap();
    assert_eq!(ledger, "# Ledger\n");
    assert!(said.stderr.contains("the clone at "), "{}", said.stderr);
}

/// The ledger's own commit made on the merge in its second (ledger-owed's swap of HEAD): NOT VERIFIED on the merge's first parent,
/// and the clone keeps both its own commits and the ledger's.
#[test]
fn a_commit_made_on_the_merge_under_the_filing_is_kept_with_the_clone_s_commits() {
    let hook = format!("echo 'a row' >> {LEDGER} && git commit -qam 'the ledger row'");
    let (w, head, handed) = raced("file-staged-unverified-commit", &hook);
    let said = file_committed(&w.root, None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(said.stderr.contains("NOT VERIFIED"), "{}", said.stderr);
    assert_eq!(w.rev(STAGING), handed);
    assert!(
        holds(&w, &head),
        "{}",
        git(&w.root, &["log", "--oneline", "-3"])
    );
    // its commit was made in the filing's scratch tree (477 T355): the clone untouched at its own commit
    assert_eq!(w.rev("HEAD"), head);
}

/// 2026-12-07's second drop (the coordinator's reflog, 09:52:02-23): a filing run aside of a spec-amend's draft (462 T626) read the
/// clone's HEAD 9f4534b8a5, the spec-cycle committed its draft there as 2e9101c03d while the filing ran, and the filing's last
/// checkout moved the clone from 2e9101c03d to its own commit, dropping it. Since 477 T355 the filing takes the clone by ref and
/// never checks it out: a commit made in the clone under the filing stays at its HEAD, the reply saying the clone untouched.
#[test]
fn a_commit_made_in_the_clone_under_a_filing_run_aside_is_kept() {
    let w = super::with_a_foreign_draft("file-staged-aside-raced");
    w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    put(&w.root, super::TASKS_MD, &super::with_task("T10"));
    let root = w.root.clone();
    let spec_cycle = move || {
        git(
            &root,
            &[
                "commit",
                "-qm",
                "481: the spec-cycle's commit",
                "--",
                super::SPEC_MD,
            ],
        );
    };
    let said = super::super::file(&w.root, "451: T10 filed", &[], Some(&spec_cycle));
    assert_eq!(said.code, 0, "{}", said.stderr);
    let subject = git(&w.root, &["log", "-1", "--format=%s"]);
    assert_eq!(subject, "481: the spec-cycle's commit");
    assert!(
        said.stdout.contains("the clone untouched at its"),
        "{}",
        said.stdout
    );
}

/// A swap lost to a hand-in while a commit was made in the clone: the next try runs in the filing's scratch tree from `staging`'s
/// new tip and the filing's own commit, never over the clone (477 T355), so it files, the commit made meanwhile at the clone's HEAD
/// and left for the next filing.
#[test]
fn a_lost_swap_with_a_commit_made_under_it_files_and_keeps_the_commit() {
    let w = World::new("file-staged-lost-raced", STAGED);
    w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    put(&w.root, super::TASKS_MD, &super::with_task("T10"));
    let (root, tool) = (w.root.clone(), w.tool.clone());
    let once = std::cell::Cell::new(false);
    let both = move || {
        if once.replace(true) {
            return;
        }
        super::hand_in_at(&tool, &[("rust/second.rs", "fn s() {}\n")]);
        put(&root, LEDGER, "# Ledger\na row\n");
        git(&root, &["add", LEDGER]);
        git(&root, &["commit", "-qm", "the ledger row"]);
    };
    let said = super::super::file(&w.root, "451: T10 filed", &[], Some(&both));
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s"]),
        "the ledger row"
    );
    let filed = w.rev("HEAD^");
    let tip = w.rev(STAGING);
    let under = |c: &str| {
        let at = ["merge-base", "--is-ancestor", c, &tip];
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&w.root)
            .args(at)
            .status();
        out.unwrap().success()
    };
    assert!(under(&filed) && !under(&w.rev("HEAD")));
    assert!(git(&w.root, &["ls-tree", "-r", "--name-only", &tip]).contains("rust/second.rs"));
}

/// A swap lost while the filing's own scratch tree took a commit (477 T105's check kept by 477 T355, where the filing runs aside):
/// the next try never merges over it - the filing stops, `staging` as the hand-in left it, the clone untouched at its HEAD.
#[test]
fn a_lost_swap_with_a_commit_made_in_the_scratch_tree_stops_the_filing() {
    let w = World::new("file-staged-lost-aside", STAGED);
    put(&w.root, super::TASKS_MD, &super::with_task("T10"));
    let (tool, aside) = (
        w.tool.clone(),
        w.root
            .join(".git")
            .join(format!("l7r-file-staged-{}", std::process::id())),
    );
    let both = move || {
        super::hand_in_at(&tool, &[("rust/second.rs", "fn s() {}\n")]);
        put(&aside, "docs/late.md", "a late line\n");
        git(&aside, &["add", "-A"]);
        git(&aside, &["commit", "-qm", "a commit under the filing"]);
    };
    let said = super::super::file(&w.root, "451: T10 filed", &[], Some(&both));
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(
        said.stderr.contains(&format!(
            "the swap of {STAGING} was lost and the clone's HEAD moved under the filing"
        )),
        "{}",
        said.stderr
    );
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s"]),
        "451: T10 filed"
    );
}

/// A writer that moved the clone off the merge onto `staging`'s tip in its second: the clone goes back to its own commit, never left
/// at the tip, which lacks it.
#[test]
fn an_unverified_end_whose_head_lacks_the_clone_s_commit_goes_back_to_it() {
    let (w, head, handed) = raced(
        "file-staged-unverified-off",
        "git checkout -q --detach HEAD^1",
    );
    let said = file_committed(&w.root, None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(
        said.stderr.contains("the merge's first parent"),
        "{}",
        said.stderr
    );
    assert_eq!(w.rev(STAGING), handed);
    assert_eq!(w.rev("HEAD"), head);
}

/// 477 T114 (f350): a merge whose end fails on `carry::missing` - the resolved merge lost the clone's
/// own file, no other writer anywhere - leaves the clone at its own commit, never on that merge: else the next filing finds
/// `staging`'s tip under HEAD, fast-forwards and puts the unverified merge on `staging`.
#[test]
fn a_merge_that_lost_a_file_is_never_filed_by_the_next_filing() {
    let (w, head, handed) = raced("file-staged-unverified-lost", LOST);
    let said = file_committed(&w.root, None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(said.stderr.contains("rust/filed.rs"), "{}", said.stderr);
    assert_eq!(w.rev(STAGING), handed);
    assert_eq!(w.rev("HEAD"), head);
    git(&w.root, &["config", "--unset", "core.hooksPath"]);
    let again = file_committed(&w.root, None);
    assert_eq!(again.code, 0, "{}", again.stderr);
    let files = git(&w.root, &["ls-tree", "-r", "--name-only", STAGING]);
    assert!(files.lines().any(|f| f == "rust/filed.rs"), "{files}");
}

/// The checkout of the clone's own commit stopped by another writer's file in the way: the clone is left on the merge, the reply
/// naming the stop and that the merge is never to be filed.
#[test]
fn an_unverified_merge_whose_checkout_stops_is_named_never_to_be_filed() {
    let hook = format!("{LOST} && echo x > rust/filed.rs");
    let (w, head, handed) = raced("file-staged-unverified-stops", &hook);
    let said = file_committed(&w.root, None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(
        said.stderr.contains("never file this merge"),
        "{}",
        said.stderr
    );
    assert_eq!(w.rev(STAGING), handed);
    // the merge and its stopped checkout were the scratch tree's (477 T355): the clone untouched at its own commit
    assert_eq!(w.rev("HEAD"), head);
}
