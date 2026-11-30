//! A REPAIR'S HANDOUT AT `staged` (feature 464 T139, found by repair r77's builder): the lane ejected a change `develop` holds
//! committed and `staging`, the hand-in base, holds reverted. Handed out at `develop`'s tip, the tree held the change committed, so
//! the hand-in carried only the fix onto `staging`, where it did not build. The tree stands at `staging`'s tip instead, the ejected
//! change applied there uncommitted, as the brief's REPAIR line says - so the hand-in carries the whole change and its fix.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git, put};
use l7r_gate_core::write_executable;

use super::{env, words, world};
use crate::builder_tree::Env;

const MAIN: &str = "refs/remotes/origin/main";
const DEVELOP: &str = "refs/heads/develop";
const STAGING: &str = "refs/heads/staging";

/// The gate binary's `land` doors as r77's world asks them: main already taken, `origin/main` already in `develop`.
fn doors(dir: &Path) -> Vec<String> {
    let script = dir.join("land-doors");
    write_executable(
        &script,
        "#!/bin/sh\ncase \"$2\" in\n--take-main) echo \"take-main: nothing to take\"; exit 0;;\n--merge-main) git checkout -q -f --detach \"$3\" || exit 2; git rev-parse HEAD; echo \"merge-main: held\" >&2; exit 0;;\nesac\nexit 2\n",
    );
    vec![script.to_string_lossy().into_owned(), "land".to_owned()]
}

/// The no-commit carry's door (`land --carry --no-commit [--stacked] "" <sha>`): `git cherry-pick -n` of its last word, its words
/// written beside it.
fn apply(dir: &Path) -> Vec<String> {
    let script = dir.join("apply.sh");
    write_executable(
        &script,
        "#!/bin/sh\nprintf '%s\\n' \"$@\" >> \"$0.args\"\neval last=\\${$#}\nexec git cherry-pick -n \"$last\"\n",
    );
    [&*script.to_string_lossy(), "land", "--carry", "--no-commit"]
        .map(str::to_owned)
        .to_vec()
}

/// r77's shape: the change C committed on `develop`, `staging` holding C and the lane's revert of it, the clone's HEAD and
/// `origin/main` before C; the lane's repair entry ejecting C. C's sha and `staging`'s tip.
fn ejected_on_staging(root: &Path) -> (String, String) {
    git(root, &["update-ref", MAIN, "HEAD"]);
    commit(root, "scripts/n.py", "n = 1\n");
    let change = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", DEVELOP, &change]);
    git(root, &["revert", "--no-edit", "HEAD"]);
    let staging = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", STAGING, &staging]);
    git(root, &["reset", "-q", "--hard", "HEAD~2"]);
    let lane = root.join(".git/l7r-lane");
    put(&lane, "repairs.jsonl", &format!("{{\"utc\": \"2026-11-30T10:46:44Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"fix\", \"ejected\": [\"{change}\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [\"review f1 edge\"], \"attempt\": \"/c/.git/l7r-lane/attempts/lane-1-1.log\"}}\n"));
    put(&lane, "lane.jsonl", &format!("{{\"utc\": \"2026-11-30T10:46:44Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"{change}\", \"repair\": \"r1\", \"why\": \"red\", \"revert\": \"{staging}\"}}\n"));
    (change, staging)
}

fn staged(dir: &Path) -> Env {
    Env {
        origin: true,
        staged: true,
        develop: true,
        prewarm: false,
        land: doors(dir),
        apply: apply(dir),
        ..env(dir)
    }
}

#[test]
fn a_staged_repair_s_tree_stands_at_staging_with_the_ejected_change_applied_uncommitted() {
    // RED FIRST (r77, 2026-11-30): the tree stood at develop's tip, the change committed and nothing applied
    let (dir, root) = world("pool-repair-staged");
    let (change, staging) = ejected_on_staging(&root);
    let e = staged(&dir);
    let r = crate::builder_brief::run(
        &words(&["T01", "9001", "fix", "", "", "", "", "", "", "r1"]),
        &root,
        &e,
        "",
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let line = format!(
        "REPAIR r1 (batch lane-1, red): the lane ejected {}, applied in your tree uncommitted - fix it on top.",
        &change[..10]
    );
    assert!(r.stdout.contains(&line), "{}", r.stdout);
    let tree = PathBuf::from(
        r.stdout
            .lines()
            .find_map(|l| l.strip_prefix("BUILDER-BRIEF "))
            .and_then(|l| l.split("TREE=").nth(1))
            .unwrap(),
    );
    // at the hand-in base, the change standing whole in the tree uncommitted: a hand-in carries it and the fix together
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), staging, "{}", r.stderr);
    assert_eq!(git(&tree, &["status", "--porcelain"]), "A  scripts/n.py");
    assert!(
        r.stderr.contains(&format!(
            "builder-tree: it builds on the lane's ejected {} (",
            &change[..10]
        )),
        "{}",
        r.stderr
    );
    // the builds-on line logged, so the done supersedes any ref of the change
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap();
    assert!(
        log.lines()
            .any(|l| l.contains("\"event\":\"builds-on\"") && l.contains(&change)),
        "{log}"
    );
    // warm, an apply that does not end verified: refused, the tree put back clean and the hold released
    crate::builder_tree::run(&words(&["release", "T01", "9001"]), &root, &e);
    git(&tree, &["reset", "-q", "--hard"]);
    let failing = Env {
        apply: vec!["false".to_owned()],
        ..staged(&dir)
    };
    let no = crate::builder_brief::run(
        &words(&["T01", "9001", "fix", "", "", "", "", "", "", "r1"]),
        &root,
        &failing,
        "",
    );
    assert_eq!(no.code, 2, "{}", no.stderr);
    assert!(
        no.stderr.contains(&format!(
            "builder-tree: refused - no tree handed out: the lane's ejected {} (",
            &change[..10]
        )),
        "{}",
        no.stderr
    );
    assert_eq!(git(&tree, &["status", "--porcelain"]), "");
    assert!(super::pool_of(&root)
        .iter()
        .all(l7r_shared::builder_pool::Tree::free));
}

/// The same entry outside the staged setting is handed out as before: at the clone's HEAD, building on the task's done commits.
#[test]
fn a_repair_outside_staged_is_handed_out_at_its_start_as_before() {
    let (dir, root) = world("pool-repair-clone");
    let (_, staging) = ejected_on_staging(&root);
    let head = git(&root, &["rev-parse", "HEAD"]);
    let e = Env {
        prewarm: false,
        apply: apply(&dir),
        ..env(&dir)
    };
    let r = crate::builder_brief::run(
        &words(&["T01", "9001", "fix", "", "", "", "", "", "", "r1"]),
        &root,
        &e,
        "",
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tree = super::pool_of(&root)
        .into_iter()
        .find(|t| t.tasks == ["T01"])
        .unwrap()
        .tree;
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    assert_ne!(head, staging);
    assert!(!r.stderr.contains("the lane's ejected"), "{}", r.stderr);
}
