// At `staged` the clone files onto `staging` and not main. A clone ahead of `origin/main` by filings that `staging` holds is no
// refusal. One holding commits `staging` lacks is refused, naming `make file-staged`, off a `develop` start, and is handed a tree
// all the same at one. A `staging` the clone cannot read is refused, naming `make tiers-init`.

use l7r_gate_core::ci::fixtures::{commit, git};

use super::develop::at_develop;
use super::{common_of, env, layout_world, pool_of, words};
use crate::builder_tree::run;

const STAGING: &str = "refs/heads/staging";

// A take handed out with the clone's HEAD filed, or nothing to file: no line saying it was left.
fn handed_filed(said: &l7r_gate_core::Reply) {
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        !said.stderr.contains("is not filed onto staging"),
        "{}",
        said.stderr
    );
}

// A `develop` take handed out at the tip with the clone's HEAD left unfiled, because a commit of its own changes a file that no
// handout files; it is named with the one command.
fn handed_unfiled(said: &l7r_gate_core::Reply) {
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stderr
            .contains("commit(s) of its own changing a file no handout files")
            && said
                .stderr
                .contains("file them: make file-staged MSG=\"<subject>\" in "),
        "{}",
        said.stderr
    );
}

#[test]
fn at_staged_a_handout_waits_on_staging_not_on_origin_main() {
    let (dir, root) = layout_world("pool-filed");
    let mut e = env(&dir);
    e.origin = true;
    e.staged = true;
    // the world's guard-wrapper commit is the clone's own, origin/main lacks it - and so does staging, made at origin/main
    git(&root, &["update-ref", STAGING, "refs/remotes/origin/main"]);
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(
        said.stderr
            .contains("the clone's HEAD holds 1 commit(s) refs/heads/staging lacks")
            && said
                .stderr
                .contains("file them: make file-staged MSG=\"<subject>\" in "),
        "{}",
        said.stderr
    );
    assert!(pool_of(&root).is_empty());
    // the refusal is every take's, so it is recorded against staging's and origin/main's tips for the pool-idle Stop
    let common = common_of(&root);
    let kept = l7r_lane::clone_refused::standing(&common).unwrap();
    assert!(kept.said.contains("make file-staged"), "{kept:?}");
    // filed onto staging (as make file-staged leaves it): ahead of origin/main, and handed out all the same
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    handed_filed(&said);
    // the take that passed the check cleared the record
    assert!(!l7r_lane::clone_refused::path(&common).exists());
    // no staging to read
    git(&root, &["update-ref", "-d", STAGING]);
    let said = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(said.code, 2);
    assert!(
        said.stderr.contains("refs/heads/staging cannot be read in")
            && said.stderr.contains("make tiers-init in the clone"),
        "{}",
        said.stderr
    );
}

// A `sync-in` merges `origin/main` into the clone as a commit `staging` lacks. At a `develop` start such a merge is no refusal, or
// every brief would wait on a `make file-staged` run by hand: the tree is handed out and the clone's HEAD filed onto `staging` from
// it (`land --file-onto-staging`, the stand-in here). A commit of the clone's own leaves the HEAD unfiled, named with `make
// file-staged`, and the tree is handed out all the same.
#[test]
fn at_staged_the_sync_s_merge_of_main_is_filed_by_the_handout_not_refused() {
    let (dir, root) = layout_world("pool-sync-merge");
    let e = crate::builder_tree::Env {
        origin: true,
        staged: true,
        ..at_develop(&dir)
    };
    // staging at the clone's HEAD, develop with it; main gains a tick and staging a hand-in; the sync merges main into the clone
    let filed = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/heads/develop", &filed]);
    commit(&root, "scripts/ticked.py", "ticked = 1\n");
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&root, &["reset", "-q", "--hard", &filed]);
    commit(&root, "scripts/handed.py", "handed = 1\n");
    git(&root, &["update-ref", STAGING, "HEAD"]);
    git(
        &root,
        &["merge", "-q", "--no-edit", "refs/remotes/origin/main"],
    );
    let synced = git(&root, &["rev-parse", "HEAD"]);
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    handed_filed(&said);
    assert!(
        said.stderr
            .contains(&format!("file-staged: filed {synced}")),
        "{}",
        said.stderr
    );
    assert_eq!(git(&root, &["rev-parse", STAGING]), synced);
    // a commit of the clone's own under the sync's merge: handed out at the tip, one commit named, nothing filed
    commit(&root, "scripts/own.py", "own = 1\n");
    let said = run(&words(&["take", "T02", "9001"]), &root, &e);
    handed_unfiled(&said);
    assert!(said.stderr.contains("scripts/own.py"), "{}", said.stderr);
    assert!(!l7r_lane::clone_refused::path(&super::common_of(&root)).exists());
    assert_eq!(git(&root, &["rev-parse", STAGING]), synced);
}

// The tiers allow `start-base` `develop` with `hand-in-base` `clone`, and there the clone's HEAD is routinely not under `staging`.
// The filing is for `staged` alone, so the handout neither files nor asks the door, which refuses off `staged` and would so refuse
// every handout in that setting.
#[test]
fn a_develop_start_off_staged_files_nothing_onto_staging() {
    let (dir, root) = layout_world("pool-develop-clone");
    let mut e = at_develop(&dir);
    // the real door's refusal off `staged`; the other doors the stand-in's
    let refusing = dir.join("land-doors-refusing");
    l7r_gate_core::write_executable(
        &refusing,
        &format!(
            "#!/bin/sh\n[ \"$2\" = --file-onto-staging ] && {{ echo 'file-staged: refused - hand-in-base is not staged' >&2; exit 2; }}\nexec \"{}\" \"$@\"\n",
            e.land[0]
        ),
    );
    e.land[0] = refusing.to_string_lossy().into_owned();
    // main at the start; staging there too; the clone's HEAD a commit past them, as a clone handing in from itself stands
    let main = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/remotes/origin/main", &main]);
    git(&root, &["update-ref", "refs/heads/develop", &main]);
    git(&root, &["update-ref", STAGING, &main]);
    commit(&root, "scripts/own.py", "own = 1\n");
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    handed_filed(&said);
    assert!(!said.stderr.contains("file-staged"), "{}", said.stderr);
    assert_eq!(git(&root, &["rev-parse", STAGING]), main);
}

// At `staged`, a sync merge that the door refuses to file stops the handout, naming `make file-staged`, with `staging` unmoved.
#[test]
fn at_staged_a_sync_merge_the_door_refuses_to_file_stops_the_handout() {
    let (dir, root) = layout_world("pool-sync-refused");
    let mut e = crate::builder_tree::Env {
        origin: true,
        staged: true,
        ..at_develop(&dir)
    };
    let refusing = dir.join("land-doors-refusing");
    l7r_gate_core::write_executable(
        &refusing,
        &format!(
            "#!/bin/sh\n[ \"$2\" = --file-onto-staging ] && {{ echo 'file-staged: STOPPED' >&2; exit 1; }}\nexec \"{}\" \"$@\"\n",
            e.land[0]
        ),
    );
    e.land[0] = refusing.to_string_lossy().into_owned();
    let filed = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", "refs/heads/develop", &filed]);
    commit(&root, "scripts/ticked.py", "ticked = 1\n");
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&root, &["reset", "-q", "--hard", &filed]);
    commit(&root, "scripts/handed.py", "handed = 1\n");
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let handed = git(&root, &["rev-parse", "HEAD"]);
    git(
        &root,
        &["merge", "-q", "--no-edit", "refs/remotes/origin/main"],
    );
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(said.code, 2);
    assert!(said
        .stderr
        .contains("the clone's sync merge could not be filed onto staging"));
    assert!(said.stderr.contains("file-staged: STOPPED"));
    // the sync merge is not filed, staging where it stood
    let synced = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(git(&root, &["rev-parse", STAGING]), handed);
    assert_ne!(handed, synced);
}

// At a `develop` start, the clone's own commits that change only spec and coordinator files (file-staged's path set), such as a
// spec cycle's, are filed by the handout with its HEAD and said in one line, so that no brief waits on a command run by hand. One
// that changes anything else leaves the HEAD unfiled, named with the one command, and refuses no handout.
#[test]
fn at_staged_the_clone_s_spec_cycle_commits_are_filed_by_the_handout_not_refused() {
    let (dir, root) = layout_world("pool-spec-cycle");
    let e = crate::builder_tree::Env {
        origin: true,
        staged: true,
        ..at_develop(&dir)
    };
    let filed = git(&root, &["rev-parse", "HEAD"]);
    for r in ["refs/heads/develop", STAGING, "refs/remotes/origin/main"] {
        git(&root, &["update-ref", r, &filed]);
    }
    // a spec-amend's spec, a plan round's plan, the session's ledger row and task line: the clone's own, staging lacks them
    commit(&root, "specs/358-x/spec.md", "# 358\n");
    commit(&root, "specs/463-y/plan.md", "# 463\n");
    commit(&root, "docs/records/review-ledger/2026-11.md", "| row |\n");
    commit(&root, "specs/463-y/tasks.md", "- [ ] T01 x\n");
    let head = git(&root, &["rev-parse", "HEAD"]);
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    handed_filed(&said);
    let line: Vec<&str> = said
        .stderr
        .lines()
        .filter(|l| l.contains("4 commit(s) of the clone's own"))
        .collect();
    assert_eq!(line.len(), 1, "{}", said.stderr);
    assert!(
        line[0].contains("spec and coordinator files only")
            && line[0].contains(&format!("file-staged: filed {head}")),
        "{}",
        said.stderr
    );
    assert_eq!(git(&root, &["rev-parse", STAGING]), head);
    // a code commit among them: handed out at the tip, nothing filed, the commit named with the one command
    commit(&root, "specs/358-x/plan.md", "# 358 plan\n");
    commit(&root, "rust/own.rs", "fn own() {}\n");
    let code = git(&root, &["rev-parse", "--short=10", "HEAD"]);
    let said = run(&words(&["take", "T02", "9001"]), &root, &e);
    handed_unfiled(&said);
    assert!(
        said.stderr.contains(&code)
            && said.stderr.contains("rust/own.rs")
            && said
                .stderr
                .contains("make file-staged MSG=\"<subject>\" in "),
        "{}",
        said.stderr
    );
    assert_eq!(git(&root, &["rev-parse", STAGING]), head);
}

// While a spec draft is held back, a filing gives `staging` a commit of its own (its tree the filing's, less the held directory)
// and leaves the clone's HEAD where it stood, ahead of `staging` by design. Every other commit of the clone's under the draft then
// stays unreachable from `staging`, though its change was filed there. So a commit counts only where `staging` lacks its change,
// compared by content.
#[test]
fn at_staged_a_held_spec_draft_refuses_no_brief_for_what_staging_already_holds() {
    let (dir, root) = layout_world("pool-held-draft");
    let mut e = crate::builder_tree::Env {
        origin: true,
        staged: true,
        ..at_develop(&dir)
    };
    // the real doors with origin/main already under staging and every new change held: staging unmoved, exit 0
    let holding = dir.join("land-doors-holding");
    l7r_gate_core::write_executable(
        &holding,
        &format!(
            "#!/bin/sh\n[ \"$2\" = --file-onto-staging ] && {{ echo 'file-staged: nothing new: every change it holds is held back'; exit 0; }}\nexec \"{}\" \"$@\"\n",
            e.land[0]
        ),
    );
    e.land[0] = holding.to_string_lossy().into_owned();
    let base = git(&root, &["rev-parse", "HEAD"]);
    for r in ["refs/heads/develop", "refs/remotes/origin/main"] {
        git(&root, &["update-ref", r, &base]);
    }
    // staging as a holding filing left it: the clone's tooling commit filed, the draft held - a commit of staging's own
    commit(&root, "scripts/tool.py", "tool = 1\n");
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let filed = git(&root, &["rev-parse", "HEAD"]);
    // the clone: the held draft, then the same tooling change as the clone made it (staging lacks both commits, not the tool)
    git(&root, &["reset", "-q", "--hard", &base]);
    commit(&root, "specs/467-held/spec.md", "# 467 draft\n");
    // the held draft alone and one brief: handed out
    let said = run(&words(&["take", "T00", "9001"]), &root, &e);
    handed_filed(&said);
    commit(&root, "scripts/tool.py", "tool = 1\n");
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    handed_filed(&said);
    assert_eq!(git(&root, &["rev-parse", STAGING]), filed);
    // a change staging truly lacks is still not filed, and is named (the tree handed out all the same, once one is free)
    assert_eq!(run(&words(&["release", "T00", "9001"]), &root, &e).code, 0);
    commit(&root, "scripts/tool.py", "tool = 2\n");
    let code = git(&root, &["rev-parse", "--short=10", "HEAD"]);
    let said = run(&words(&["take", "T02", "9001"]), &root, &e);
    handed_unfiled(&said);
    assert!(
        said.stderr.contains(&code) && said.stderr.contains("scripts/tool.py"),
        "{}",
        said.stderr
    );
}

// Under a held spec draft, a commit of the clone's own that appended to a file `staging` has grown since, such as a log.
// `staging`'s copy will never again equal the commit's snapshot, though it holds the commit's lines. So the added lines are what is
// compared: where each is in `staging`'s copy the change is held, while a replaced line still counts.
#[test]
fn at_staged_a_held_spec_draft_refuses_no_handout_for_lines_staging_grew_past() {
    let (dir, root) = layout_world("pool-held-append");
    let mut e = crate::builder_tree::Env {
        origin: true,
        staged: true,
        ..at_develop(&dir)
    };
    let holding = dir.join("land-doors-holding");
    l7r_gate_core::write_executable(
        &holding,
        &format!(
            "#!/bin/sh\n[ \"$2\" = --file-onto-staging ] && {{ echo 'file-staged: nothing new: every change it holds is held back'; exit 0; }}\nexec \"{}\" \"$@\"\n",
            e.land[0]
        ),
    );
    e.land[0] = holding.to_string_lossy().into_owned();
    commit(&root, "research/log.jsonl", "a\n");
    let base = git(&root, &["rev-parse", "HEAD"]);
    for r in ["refs/heads/develop", "refs/remotes/origin/main"] {
        git(&root, &["update-ref", r, &base]);
    }
    // staging: the clone's appended line filed, then a page session's line after it
    commit(&root, "research/log.jsonl", "a\nb\nc\n");
    git(&root, &["update-ref", STAGING, "HEAD"]);
    // the clone: the held draft, then its own append of `b` - staging holds `b`, its copy longer
    git(&root, &["reset", "-q", "--hard", &base]);
    commit(&root, "specs/467-held/spec.md", "# 467 draft\n");
    commit(&root, "research/log.jsonl", "a\nb\n");
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    handed_filed(&said);
}

// A commit filed onto `staging` by content and not by hash, one of whose added lines a later `staging` commit rewrote, is held:
// `staging` held the commit's very blob and moved past it. By its added lines alone it would count for good, and the clone's HEAD
// would never be filed.
#[test]
fn at_staged_a_commit_whose_blob_staging_held_and_moved_past_refuses_no_handout() {
    let (dir, root) = layout_world("pool-held-moved-past");
    let mut e = crate::builder_tree::Env {
        origin: true,
        staged: true,
        ..at_develop(&dir)
    };
    let holding = dir.join("land-doors-holding");
    l7r_gate_core::write_executable(
        &holding,
        &format!(
            "#!/bin/sh\n[ \"$2\" = --file-onto-staging ] && {{ echo 'file-staged: nothing new: every change it holds is held back'; exit 0; }}\nexec \"{}\" \"$@\"\n",
            e.land[0]
        ),
    );
    e.land[0] = holding.to_string_lossy().into_owned();
    commit(&root, "rust/x.rs", "a\n");
    let base = git(&root, &["rev-parse", "HEAD"]);
    for r in ["refs/heads/develop", "refs/remotes/origin/main"] {
        git(&root, &["update-ref", r, &base]);
    }
    // staging: the clone's change filed by content, then a later commit rewriting its added line
    commit(&root, "rust/x.rs", "a\nb\n");
    commit(&root, "rust/x.rs", "a\nB\n");
    git(&root, &["update-ref", STAGING, "HEAD"]);
    // the clone: the held draft, then its own commit adding `b`, unreachable from staging
    git(&root, &["reset", "-q", "--hard", &base]);
    commit(&root, "specs/467-held/spec.md", "# 467 draft\n");
    commit(&root, "rust/x.rs", "a\nb\n");
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    handed_filed(&said);
}

// A clone commit whose added lines staging holds, but under the name staging later moved the file to, is held: the check follows
// staging's rename records to the newest name.
#[test]
fn at_staged_a_commit_to_a_file_staging_moved_refuses_no_handout() {
    let (dir, root) = layout_world("pool-held-renamed");
    let mut e = crate::builder_tree::Env {
        origin: true,
        staged: true,
        ..at_develop(&dir)
    };
    let holding = dir.join("land-doors-holding");
    l7r_gate_core::write_executable(
        &holding,
        &format!(
            "#!/bin/sh\n[ \"$2\" = --file-onto-staging ] && {{ echo 'file-staged: nothing new: every change it holds is held back'; exit 0; }}\nexec \"{}\" \"$@\"\n",
            e.land[0]
        ),
    );
    e.land[0] = holding.to_string_lossy().into_owned();
    commit(&root, "dev/ledger.md", "row 1\n");
    let base = git(&root, &["rev-parse", "HEAD"]);
    for r in ["refs/heads/develop", "refs/remotes/origin/main"] {
        git(&root, &["update-ref", r, &base]);
    }
    // staging: the clone's row filed by content, another row beside it, then the file moved
    commit(&root, "dev/ledger.md", "row 1\nrow 2\nrow 0\n");
    git(&root, &["mv", "dev/ledger.md", "docs/ledger.md"]);
    git(&root, &["commit", "-q", "-m", "move the ledger"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    // the clone: the held draft, then its own commit adding `row 2` under the old name
    git(&root, &["reset", "-q", "--hard", &base]);
    commit(&root, "specs/467-held/spec.md", "# 467 draft\n");
    commit(&root, "dev/ledger.md", "row 1\nrow 2\n");
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    handed_filed(&said);
}

// Staging moved a file, a clone commit added a row to it under its new name, and then staging put the file back under the old one.
// Staging holds the row there, so where the new name is gone the check follows a rename back to the name staging holds.
#[test]
fn at_staged_a_commit_to_a_moved_name_staging_moved_back_refuses_no_handout() {
    let (dir, root) = layout_world("pool-held-moved-back");
    let mut e = crate::builder_tree::Env {
        origin: true,
        staged: true,
        ..at_develop(&dir)
    };
    let holding = dir.join("land-doors-holding");
    l7r_gate_core::write_executable(
        &holding,
        &format!(
            "#!/bin/sh\n[ \"$2\" = --file-onto-staging ] && {{ echo 'file-staged: nothing new: every change it holds is held back'; exit 0; }}\nexec \"{}\" \"$@\"\n",
            e.land[0]
        ),
    );
    e.land[0] = holding.to_string_lossy().into_owned();
    commit(&root, "dev/ledger.md", "row 1\n");
    // staging: the file moved to docs/, dropped there, then put back at dev/ holding the clone's row beside another
    git(&root, &["mv", "dev/ledger.md", "docs/ledger.md"]);
    git(&root, &["commit", "-q", "-m", "move the ledger"]);
    let moved = git(&root, &["rev-parse", "HEAD"]);
    for r in ["refs/heads/develop", "refs/remotes/origin/main"] {
        git(&root, &["update-ref", r, &moved]);
    }
    git(&root, &["rm", "-q", "docs/ledger.md"]);
    git(
        &root,
        &["commit", "-q", "-m", "the eject drops the moved ledger"],
    );
    commit(&root, "dev/ledger.md", "row 1\nrow 2\nrow 0\n");
    git(&root, &["update-ref", STAGING, "HEAD"]);
    // the clone: at the move, the held draft, then its own commit adding `row 2` under the moved name
    git(&root, &["reset", "-q", "--hard", &moved]);
    commit(&root, "specs/467-held/spec.md", "# 467 draft\n");
    commit(&root, "docs/ledger.md", "row 1\nrow 2\n");
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    handed_filed(&said);
}

// The world of a split: staging took the clone's `row 2` by content, moved `dev/ledger.md` to `docs/ledger.md`, then deleted it and
// split its lines into a folder of month files. The clone holds the held draft and its own commit adding `added` under the old
// name.
fn split_world(
    name: &str,
    added: &str,
) -> (
    l7r_base::tempdir::TempDir,
    crate::builder_tree::Env,
    std::path::PathBuf,
) {
    let (dir, root) = layout_world(name);
    let mut e = crate::builder_tree::Env {
        origin: true,
        staged: true,
        ..at_develop(&dir)
    };
    let holding = dir.join("land-doors-holding");
    l7r_gate_core::write_executable(
        &holding,
        &format!(
            "#!/bin/sh\n[ \"$2\" = --file-onto-staging ] && {{ echo 'file-staged: nothing new: every change it holds is held back'; exit 0; }}\nexec \"{}\" \"$@\"\n",
            e.land[0]
        ),
    );
    e.land[0] = holding.to_string_lossy().into_owned();
    commit(&root, "dev/ledger.md", "row 1\n");
    let base = git(&root, &["rev-parse", "HEAD"]);
    for r in ["refs/heads/develop", "refs/remotes/origin/main"] {
        git(&root, &["update-ref", r, &base]);
    }
    commit(&root, "dev/ledger.md", "row 1\nrow 2\nrow 0\n");
    git(&root, &["mv", "dev/ledger.md", "docs/ledger.md"]);
    git(&root, &["commit", "-q", "-m", "move the ledger"]);
    git(&root, &["rm", "-q", "docs/ledger.md"]);
    commit(&root, "docs/ledger/2026-11.md", "row 1\n");
    commit(&root, "docs/ledger/2026-12.md", "row 2\nrow 0\n");
    git(&root, &["update-ref", STAGING, "HEAD"]);
    git(&root, &["reset", "-q", "--hard", &base]);
    commit(&root, "specs/467-held/spec.md", "# 467 draft\n");
    commit(&root, "dev/ledger.md", &format!("row 1\n{added}"));
    (dir, e, root)
}

// Where staging deleted a file and split its lines among others, no rename record says where they went. So where the rename chain
// ends at a path staging does not hold, the change is held when every non-blank line it adds is a whole line of some file of
// staging's tip.
#[test]
fn at_staged_a_commit_to_a_file_staging_split_refuses_no_handout() {
    let (_dir, e, root) = split_world("pool-held-split", "row 2\n");
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    handed_filed(&said);
}

// The other side of a split: one added line that staging's tip holds nowhere leaves the commit unfiled, though the handout is not
// refused for it.
#[test]
fn at_staged_a_split_file_missing_an_added_line_still_refuses() {
    let (_dir, e, root) = split_world("pool-held-split-missing", "row 2\nrow 9\n");
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    handed_unfiled(&said);
}

// The world of a superseded edit: the clone commits `x.md` three times (lines added, then replaced, then cut), so the lines the
// first two added are not all in its last copy. `staged` is what staging holds at `x.md` (None: no file there).
fn superseded_world(
    name: &str,
    staged: Option<&str>,
) -> (
    l7r_base::tempdir::TempDir,
    crate::builder_tree::Env,
    std::path::PathBuf,
) {
    let (dir, root) = layout_world(name);
    let mut e = crate::builder_tree::Env {
        origin: true,
        staged: true,
        ..at_develop(&dir)
    };
    let holding = dir.join("land-doors-holding");
    l7r_gate_core::write_executable(
        &holding,
        &format!(
            "#!/bin/sh\n[ \"$2\" = --file-onto-staging ] && {{ echo 'file-staged: nothing new: every change it holds is held back'; exit 0; }}\nexec \"{}\" \"$@\"\n",
            e.land[0]
        ),
    );
    e.land[0] = holding.to_string_lossy().into_owned();
    let base = git(&root, &["rev-parse", "HEAD"]);
    for r in ["refs/heads/develop", "refs/remotes/origin/main"] {
        git(&root, &["update-ref", r, &base]);
    }
    if let Some(text) = staged {
        commit(&root, "x.md", text);
    }
    git(&root, &["update-ref", STAGING, "HEAD"]);
    git(&root, &["reset", "-q", "--hard", &base]);
    commit(&root, "specs/467-held/spec.md", "# 467 draft\n");
    commit(&root, "x.md", "# Tasks\n- [ ] T7 filed\n- [ ] T9 filed\n");
    commit(
        &root,
        "x.md",
        "# Tasks\n- [ ] T7 filed\n- [ ] T10 filed\nend\n",
    );
    commit(&root, "x.md", "# Tasks\n- [ ] T7 filed\n");
    (dir, e, root)
}

// Clone commits that edited one file in turn are held where staging has the clone tip's very copy. Judged by its own added lines,
// each earlier commit would be missing the lines that a later one replaced, and would leave the clone's HEAD unfiled.
#[test]
fn at_staged_superseded_edits_of_a_file_staging_holds_as_the_tip_refuse_no_handout() {
    let (_dir, e, root) =
        superseded_world("pool-held-superseded", Some("# Tasks\n- [ ] T7 filed\n"));
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    handed_filed(&said);
}

// The other side of superseded edits: staging's copy differs from the clone tip's, so the edits are not filed, though the handout
// is not refused for them.
#[test]
fn at_staged_superseded_edits_staging_lacks_still_refuse() {
    let (_dir, e, root) = superseded_world("pool-held-superseded-differs", Some("# Tasks\n"));
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    handed_unfiled(&said);
}

// At `hand-in-base` `staged` with `start-base` `origin`, a setting that `make tiers` allows, a held spec draft, which `make
// file-staged` cannot file, would refuse every handout until its review ends. So a commit wholly inside spec directories is left
// out of the count, while a merge and any other commit still count.
#[test]
fn at_staged_from_origin_a_held_spec_draft_refuses_no_handout() {
    let (dir, root) = layout_world("pool-held-origin");
    let mut e = env(&dir);
    e.origin = true;
    e.staged = true;
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let filed = git(&root, &["rev-parse", "HEAD"]);
    // the held draft alone: handed out
    commit(&root, "specs/467-held/spec.md", "# 467 draft\n");
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    handed_filed(&said);
    // a second draft on a side line merged in: the merge counts, both drafts do not
    let draft = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["reset", "-q", "--hard", &filed]);
    commit(&root, "specs/468-held/spec.md", "# 468 draft\n");
    let side = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["reset", "-q", "--hard", &draft]);
    git(&root, &["merge", "-q", "--no-edit", &side]);
    let said = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(
        said.stderr
            .contains("the clone's HEAD holds 1 commit(s) refs/heads/staging lacks"),
        "{}",
        said.stderr
    );
    // a tooling commit beside the draft counts, the draft still left out
    git(&root, &["reset", "-q", "--hard", &draft]);
    commit(&root, "scripts/tool.py", "tool = 1\n");
    let said = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(
        said.stderr
            .contains("the clone's HEAD holds 1 commit(s) refs/heads/staging lacks"),
        "{}",
        said.stderr
    );
}

// At a `develop` start, where the clone's own commits cannot be read (`origin/main` gone), the HEAD is not filed, since nothing
// says what it would carry, and the tree is handed out at the tip all the same, the one command named.
#[test]
fn at_staged_a_develop_start_whose_own_commits_cannot_be_read_files_nothing_and_hands_out() {
    let (dir, root) = layout_world("pool-own-unread");
    let e = crate::builder_tree::Env {
        origin: true,
        staged: true,
        ..at_develop(&dir)
    };
    let base = git(&root, &["rev-parse", "HEAD"]);
    for r in ["refs/heads/develop", STAGING] {
        git(&root, &["update-ref", r, &base]);
    }
    git(&root, &["update-ref", "-d", "refs/remotes/origin/main"]);
    commit(&root, "rust/own.rs", "fn own() {}\n");
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stderr
            .contains("the clone's HEAD is not filed onto staging: its own commits cannot be read; the tree stands at the tip")
            && said.stderr.contains("make file-staged MSG=\"<subject>\" in "),
        "{}",
        said.stderr
    );
    assert_eq!(git(&root, &["rev-parse", STAGING]), base);
}
