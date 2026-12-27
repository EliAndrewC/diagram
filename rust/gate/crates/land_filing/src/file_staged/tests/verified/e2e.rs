// The replay's end on the real git, where a hook of the clone's is the second writer: the repository in memory runs none.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::super::branches::STAGING;
use super::super::super::file_committed;
use super::super::{World, STAGED};
use super::LEDGER;

// A clone whose own commits `staging` lacks (a new feature's draft, held back where filed, and a filing), `staging` moved past
// its base by a hand-in so the filing replays, and a post-commit hook running `hook` once the replay commits the clone's filing -
// the second writer, in the scratch tree the replay runs in.
fn raced(tag: &str, hook: &str) -> (World, String, String) {
    let w = World::on_git(tag, STAGED);
    put(&w.root, LEDGER, "# Ledger\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the ledger"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    put(
        &w.root,
        "specs/open/features/481-new/request.md",
        "# Request\n",
    );
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "481: request.md"]);
    put(&w.root, "rust/filed.rs", "fn f() {}\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "477: T103 filed"]);
    w.answered();
    let head = w.rev("HEAD");
    let handed = w.hand_in(&[("rust/handed.rs", "fn h() {}\n")]);
    let hooks = w.dir.join("hooks");
    let once = "[ \"$(git log -1 --format=%s)\" = '477: T103 filed' ] || exit 0";
    put(
        &hooks,
        "post-commit",
        &format!("#!/bin/sh\n{once}\n{hook}\n"),
    );
    chmod(&hooks.join("post-commit"));
    let at = hooks.to_string_lossy().into_owned();
    git(&w.root, &["config", "core.hooksPath", &at]);
    (w, head, handed)
}

fn chmod(path: &Path) {
    use std::os::unix::fs::PermissionsExt as _;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

// The refusal ends with both ways on: a filing stopped here with neither leaves its reader to look them up in the decision's card.
fn ways_on(err: &str) {
    let ways = " - where another writer was in the scratch tree, file again: make file-staged COMMITTED=1; for a dropped change, merge staging in the clone by hand (git merge --no-edit refs/heads/staging), then make file-staged COMMITTED=1\n";
    assert!(err.ends_with(ways), "{err}");
}

// The ledger's rows written while the replay runs: NOT VERIFIED, `staging` unmoved, the clone untouched at its commits and its ledger as it
// stands.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
// Asserts FILING_REPLAYED_NEVER_MERGED.end_verified.
#[test]
fn an_unverified_replay_s_end_files_nothing_and_leaves_the_clone_as_it_stands() {
    let (w, head, handed) = raced(
        "file-staged-unverified",
        &format!("echo 'a row' >> {LEDGER}"),
    );
    let said = file_committed(&w.root, None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    ways_on(&said.stderr);
    assert!(said.stderr.contains("NOT VERIFIED"), "{}", said.stderr);
    assert!(
        said.stderr
            .contains("the tree holds staged or changed files after the replay"),
        "{}",
        said.stderr
    );
    assert_eq!(w.rev(STAGING), handed);
    assert_eq!(w.rev("HEAD"), head);
    let ledger = std::fs::read_to_string(w.root.join(LEDGER)).unwrap();
    assert_eq!(ledger, "# Ledger\n");
}

// A commit of the ledger's rows made on the replay while it runs: NOT VERIFIED on the replay's line, the clone untouched at its own
// commits.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
// Asserts FILING_REPLAYED_NEVER_MERGED.end_verified.
#[test]
fn a_commit_made_on_the_replay_under_the_filing_files_nothing() {
    let hook = format!("echo 'a row' >> {LEDGER} && git commit -qam 'the ledger row'");
    let (w, head, handed) = raced("file-staged-unverified-commit", &hook);
    let said = file_committed(&w.root, None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    ways_on(&said.stderr);
    assert!(
        said.stderr.contains("NOT VERIFIED")
            && said.stderr.contains("is not the replay's own line"),
        "{}",
        said.stderr
    );
    assert_eq!(w.rev(STAGING), handed);
    assert_eq!(w.rev("HEAD"), head);
}

// A writer that moves the scratch tree back off the clone's filing while the replay runs - the replay's end lost the clone's own file, its
// line short - files nothing, the file named, the clone at its own commit; the next filing, no writer, files it.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.filings_own_files.
// Asserts FILING_REPLAYED_NEVER_MERGED.end_verified.
#[test]
fn a_replay_that_lost_a_file_is_never_filed_and_the_next_filing_files_it() {
    let (w, head, handed) = raced(
        "file-staged-unverified-lost",
        "git checkout -q --detach HEAD^",
    );
    let said = file_committed(&w.root, None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    ways_on(&said.stderr);
    assert!(
        said.stderr
            .contains("HEAD does not hold the clone's rust/filed.rs"),
        "{}",
        said.stderr
    );
    assert_eq!(w.rev(STAGING), handed);
    assert_eq!(w.rev("HEAD"), head);
    git(&w.root, &["config", "--unset", "core.hooksPath"]);
    let again = file_committed(&w.root, None);
    assert_eq!(again.code, 0, "{}", again.stderr);
    let files = git(&w.root, &["ls-tree", "-r", "--name-only", STAGING]);
    assert!(files.lines().any(|f| f == "rust/filed.rs"), "{files}");
}
