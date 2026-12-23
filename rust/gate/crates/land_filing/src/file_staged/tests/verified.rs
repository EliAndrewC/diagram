// A second writer that changes the tree a filing replays in while it runs, so that the replay's end does not verify: the filing files
// nothing. The replay runs in a scratch tree, so the clone's own commits stay at its HEAD whatever that end is.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::file_committed;
use super::{World, STAGED};

const LEDGER: &str = "docs/records/review-ledger/2026-11.md";

// A clone whose own commits `staging` lacks (a new feature's draft, held back where filed, and a filing), `staging` moved past
// its base by a hand-in so the filing replays, and a post-commit hook running `hook` once the replay commits the clone's filing -
// the second writer, in the scratch tree the replay runs in.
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

// The ledger's rows written while the replay runs: NOT VERIFIED, `staging` unmoved, the clone untouched at its commits and its ledger as it
// stands.
#[test]
fn an_unverified_replay_s_end_files_nothing_and_leaves_the_clone_as_it_stands() {
    let (w, head, handed) = raced(
        "file-staged-unverified",
        &format!("echo 'a row' >> {LEDGER}"),
    );
    let said = file_committed(&w.root, None);
    assert_eq!(said.code, 1, "{}", said.stdout);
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
#[test]
fn a_commit_made_on_the_replay_under_the_filing_files_nothing() {
    let hook = format!("echo 'a row' >> {LEDGER} && git commit -qam 'the ledger row'");
    let (w, head, handed) = raced("file-staged-unverified-commit", &hook);
    let said = file_committed(&w.root, None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(
        said.stderr.contains("NOT VERIFIED")
            && said.stderr.contains("is not the replay's own line"),
        "{}",
        said.stderr
    );
    assert_eq!(w.rev(STAGING), handed);
    assert_eq!(w.rev("HEAD"), head);
}

// A commit made in the clone while a filing runs aside of another agent's draft stays at the clone's HEAD, the reply saying so: the filing
// takes the clone by ref, and moves it onto the tip only where its HEAD still stands where the filing read it. A checkout made without
// asking would drop that commit.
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
        said.stdout
            .contains("the clone not moved onto it, said below")
            && said
                .stdout
                .contains("the clone's HEAD moved under the filing"),
        "{}",
        said.stdout
    );
}

// A swap lost to a hand-in while a commit was made in the clone: the next try runs in the filing's scratch tree from `staging`'s new tip
// and the filing's own commit, never over the clone, so it files, the commit made meanwhile at the clone's HEAD and left for the next
// filing.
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
    // the filing replayed on the tip that stands, the commit made meanwhile left at the clone's HEAD
    assert_eq!(
        git(&w.root, &["log", "-1", "--format=%s", &tip]),
        "451: T10 filed"
    );
    assert!(!under(&w.rev("HEAD")));
    assert!(git(&w.root, &["ls-tree", "-r", "--name-only", &tip]).contains("rust/second.rs"));
}

// The scratch tree a filing from `root` takes where no other runs.
fn standing(root: &Path) -> PathBuf {
    let common = std::fs::canonicalize(root.join(".git")).unwrap();
    super::super::super::scratch_tree::standing_at(&common, 0)
}

// A swap lost while the filing's own scratch tree took a commit: the next try never merges over it - the filing stops, `staging` as the
// hand-in left it, the clone untouched at its HEAD.
#[test]
fn a_lost_swap_with_a_commit_made_in_the_scratch_tree_stops_the_filing() {
    let w = World::new("file-staged-lost-aside", STAGED);
    put(&w.root, super::TASKS_MD, &super::with_task("T10"));
    let (tool, aside) = (w.tool.clone(), standing(&w.root));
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

// A writer that moves the scratch tree back off the clone's filing while the replay runs - the replay's end lost the clone's own file, its
// line short - files nothing, the file named, the clone at its own commit; the next filing, no writer, files it.
#[test]
fn a_replay_that_lost_a_file_is_never_filed_and_the_next_filing_files_it() {
    let (w, head, handed) = raced(
        "file-staged-unverified-lost",
        "git checkout -q --detach HEAD^",
    );
    let said = file_committed(&w.root, None);
    assert_eq!(said.code, 1, "{}", said.stdout);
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

// A filing's scratch tree stands after it, and its cargo target directory goes: what a make or an engine built there under the tree's name in the
// machine's build cache, which no later command uses.
#[test]
fn a_filing_s_scratch_tree_stands_and_its_build_directory_goes() {
    let w = World::new("file-staged-target", STAGED);
    put(&w.root, super::TASKS_MD, &super::with_task("T10"));
    let aside = standing(&w.root);
    let bin =
        l7r_base::tool::gate_binary_in(&aside.join("scripts/gates/l7r-gate.sh"), None).unwrap();
    let target = bin.parent().and_then(Path::parent).unwrap().to_path_buf();
    let left = target.clone();
    let between = move || put(&left, "tool/l7r-gate", "built");
    let said = super::super::file(&w.root, "451: T10 filed", &[], Some(&between));
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(aside.join(".git").is_file() && !target.exists());
    // the next filing works in the same tree, a file left there between them never filed
    put(&aside, "docs/left.md", "a killed filing's draft\n");
    put(&w.root, super::TASKS_MD, &super::with_task("T11"));
    let said = super::super::file(&w.root, "451: T11 filed", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!aside.join("docs/left.md").exists());
    let files = git(&w.root, &["ls-tree", "-r", "--name-only", STAGING]);
    assert!(!files.contains("docs/left.md"), "{files}");
    let trees = git(&w.root, &["worktree", "list"]);
    assert_eq!(
        trees.lines().filter(|l| l.contains("l7r-filing-")).count(),
        1,
        "{trees}"
    );
}
