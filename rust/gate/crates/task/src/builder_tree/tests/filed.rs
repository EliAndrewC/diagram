//! AT `staged` THE CLONE FILES ONTO `staging`, NOT MAIN (464 T61; the GM 2026-11-29, evening): a clone ahead of `origin/main` by
//! filings `staging` holds is no refusal; one holding commits `staging` lacks is refused naming `make file-staged`; a `staging` the
//! clone cannot read is refused naming `make tiers-init`.

use l7r_gate_core::ci::fixtures::{commit, git};

use super::develop::at_develop;
use super::{env, pool_of, words, world};
use crate::builder_tree::run;

const STAGING: &str = "refs/heads/staging";

#[test]
fn at_staged_a_handout_waits_on_staging_not_on_origin_main() {
    let (dir, root) = world("pool-filed");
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
    // filed onto staging (as make file-staged leaves it): ahead of origin/main, and handed out all the same
    git(&root, &["update-ref", STAGING, "HEAD"]);
    let said = run(&words(&["take", "T01", "9001"]), &root, &e);
    assert_eq!(said.code, 0, "{}", said.stderr);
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

/// 464 T130, RED FIRST: the prompt hook's `sync-in` merged `origin/main` into the clone as a commit `staging` lacks, and every
/// `make builder-brief` refused until `make file-staged` was run by hand (2026-11-30, three times). At a `develop` start the sync's
/// merges are no refusal: the tree is handed out and the clone's HEAD filed onto `staging` from it (`land --file-onto-staging`,
/// the stand-in here); a commit of the clone's own is still refused, naming `make file-staged`.
#[test]
fn at_staged_the_sync_s_merge_of_main_is_filed_by_the_handout_not_refused() {
    let (dir, root) = world("pool-sync-merge");
    let e = crate::builder_tree::Env {
        origin: true,
        staged: true,
        ..at_develop(&dir, 0)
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
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stderr
            .contains(&format!("file-staged: filed {synced}")),
        "{}",
        said.stderr
    );
    assert_eq!(git(&root, &["rev-parse", STAGING]), synced);
    // a commit of the clone's own under the sync's merge: refused, one commit counted, nothing filed
    commit(&root, "scripts/own.py", "own = 1\n");
    let said = run(&words(&["take", "T02", "9001"]), &root, &e);
    assert_eq!(said.code, 2, "{}", said.stderr);
    assert!(
        said.stderr
            .contains("the clone's HEAD holds 1 commit(s) refs/heads/staging lacks"),
        "{}",
        said.stderr
    );
    assert_eq!(git(&root, &["rev-parse", STAGING]), synced);
}

/// lane-40 f69, RED FIRST: `start-base` `develop` with `hand-in-base` `clone` is a setting the tiers allow, and there the clone's
/// HEAD is routinely not under `staging`; the filing is `staged`'s alone, so the handout neither files nor asks the door, whose
/// real one refuses off `staged` ("hand-in-base is not staged") and would refuse every handout in that setting.
#[test]
fn a_develop_start_off_staged_files_nothing_onto_staging() {
    let (dir, root) = world("pool-develop-clone");
    let mut e = at_develop(&dir, 0);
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
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stderr.contains("file-staged"), "{}", said.stderr);
    assert_eq!(git(&root, &["rev-parse", STAGING]), main);
}

/// 464 T155: at `staged`, a sync merge the door refuses to file stops the handout naming `make file-staged`, `staging` unmoved.
#[test]
fn at_staged_a_sync_merge_the_door_refuses_to_file_stops_the_handout() {
    let (dir, root) = world("pool-sync-refused");
    let mut e = crate::builder_tree::Env {
        origin: true,
        staged: true,
        ..at_develop(&dir, 0)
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
    // the sync merge is not filed (the take of main moved staging on its own)
    let synced = git(&root, &["rev-parse", "HEAD"]);
    assert_ne!(git(&root, &["rev-parse", STAGING]), synced);
    assert_ne!(handed, synced);
}
