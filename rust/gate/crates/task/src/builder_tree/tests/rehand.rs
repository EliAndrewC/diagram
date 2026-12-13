//! A REPAIR'S BRIEF ON A TREE A PLAIN BRIEF TOOK (477 T491): r498 (477 T464) was briefed into a tree its task already held from a
//! plain brief - taken at `develop`'s tip, no ejected change applied - and the take handed it back as it stood ("already holds
//! it"), so its builder re-based it on `staging` by hand and the hand-in then named `make carry` of the handout's `develop` commit.
//! A repair's take (`at=staging keep=...`) of a tree held from a take with no `at` hands it out again where it carries no work -
//! released and taken as the repair's handout, at `staging`'s tip with the ejected change applied - and refuses where it does.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git, put};
use l7r_gate_core::write_executable;

use super::{common_of, env, layout_world, pool_of, words};
use crate::builder_tree::Env;

const MAIN: &str = "refs/remotes/origin/main";
const DEVELOP: &str = "refs/heads/develop";
const STAGING: &str = "refs/heads/staging";

/// The gate binary's doors: main already taken, a merge of main a checkout of develop's tip.
fn doors(dir: &Path) -> Vec<String> {
    let script = dir.join("land-doors");
    write_executable(
        &script,
        "#!/bin/sh\ncase \"$2\" in\n--take-main) echo \"take-main: nothing to take\"; exit 0;;\n--merge-main) git checkout -q -f --detach \"$3\" || exit 2; git rev-parse HEAD; exit 0;;\nesac\nexit 2\n",
    );
    vec![script.to_string_lossy().into_owned(), "land".to_owned()]
}

/// The no-commit carry's door: `git cherry-pick -n` of its last word.
fn apply(dir: &Path) -> Vec<String> {
    let script = dir.join("apply.sh");
    write_executable(
        &script,
        "#!/bin/sh\neval last=\\${$#}\nexec git cherry-pick -n \"$last\"\n",
    );
    vec![script.to_string_lossy().into_owned()]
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

/// `make builder-brief T=T01 F=9001 KIND=fix [REPAIR=r1]` in `root` under `e`.
fn brief(root: &Path, repair: &str, e: &Env) -> l7r_gate_core::Reply {
    crate::builder_brief::run(
        &words(&["T01", "9001", "fix", "", "", "", "", "", "", repair]),
        root,
        e,
        "",
    )
}

/// C1 (T01) committed on `develop`, ejected on `staging` (reverted there) with repair r1 open for it, and T01 briefed PLAIN first:
/// its tree taken at `develop`'s tip, C1 committed under it. The world's dir, its root, the tree, C1 and `staging`'s tip.
fn plain_first(tag: &str) -> (l7r_shared::tempdir::TempDir, PathBuf, PathBuf, [String; 2]) {
    let (dir, root) = layout_world(tag);
    let back = git(&root, &["rev-parse", "--abbrev-ref", "HEAD"]);
    git(&root, &["update-ref", MAIN, "HEAD"]);
    commit(&root, "scripts/n.py", "n = 1\n");
    let c1 = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    git(&root, &["revert", "--no-edit", &c1]);
    let s1 = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["update-ref", STAGING, &s1]);
    git(&root, &["reset", "-q", "--hard", &c1]);
    git(&root, &["checkout", "-q", &back]);
    let lane = common_of(&root).join("l7r-lane");
    put(&lane, "repairs.jsonl", &format!("{{\"utc\": \"2026-12-13T14:00:00Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"fix\", \"ejected\": [\"{c1}\"], \"batch\": \"check-1\", \"why\": \"red\", \"units\": [\"a red\"], \"attempt\": \"a.log\"}}\n"));
    put(&lane, "lane.jsonl", &format!("{{\"utc\": \"2026-12-13T14:00:01Z\", \"event\": \"eject\", \"batch\": \"check-1\", \"change\": \"{c1}\", \"repair\": \"r1\", \"why\": \"red\"}}\n"));
    let r = brief(&root, "", &staged(&dir));
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tree = pool_of(&root)
        .into_iter()
        .find(|t| t.tasks == ["T01"])
        .unwrap()
        .tree;
    assert_ne!(git(&tree, &["rev-parse", "HEAD"]), s1);
    (dir, root, tree, [c1, s1])
}

#[test]
fn a_repair_s_brief_hands_a_clean_tree_a_plain_brief_took_out_again_at_staging_with_its_change_applied(
) {
    // RED FIRST: handed back as it stood ("already holds it"), at develop's tip with nothing applied
    let (dir, root, _tree, [c1, s1]) = plain_first("pool-rehand");
    let r = brief(&root, "r1", &staged(&dir));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(!r.stderr.contains("already holds it"), "{}", r.stderr);
    assert!(r.stderr.contains("handed out again"), "{}", r.stderr);
    let held = pool_of(&root)
        .into_iter()
        .find(|t| t.tasks == ["T01"])
        .unwrap()
        .tree;
    assert_eq!(git(&held, &["rev-parse", "HEAD"]), s1, "{}", r.stderr);
    assert_eq!(
        std::fs::read_to_string(held.join("scripts/n.py")).unwrap(),
        "n = 1\n"
    );
    assert!(
        git(&held, &["status", "--porcelain"]).contains("A  scripts/n.py"),
        "{}",
        r.stderr
    );
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(
        log.lines()
            .any(|l| l.contains("\"event\":\"builds-on\"") && l.contains(c1.as_str())),
        "{log}"
    );
    // its start recorded as the repair's (no develop start), so its hand-in reads the knob, not develop's rule
    let started = l7r_shared::builder_pool::started(&common_of(&root), &held).unwrap();
    assert_eq!(started.start, "origin");
    // asked again, the repair's own hold: handed back as it stands
    let again = brief(&root, "r1", &staged(&dir));
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert!(
        again.stderr.contains("already holds it"),
        "{}",
        again.stderr
    );
}

#[test]
fn a_repair_s_brief_on_a_plain_brief_s_tree_holding_work_is_refused_its_work_untouched() {
    let (dir, root, tree, [_, s1]) = plain_first("pool-rehand-work");
    std::fs::write(tree.join("scripts/n.py"), "n = 1\nfixed\n").unwrap();
    let was = git(&tree, &["rev-parse", "HEAD"]);
    let r = brief(&root, "r1", &staged(&dir));
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stderr.contains("carries work"), "{}", r.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), was);
    assert_ne!(was, s1);
    assert_eq!(
        std::fs::read_to_string(tree.join("scripts/n.py")).unwrap(),
        "n = 1\nfixed\n"
    );
    let held = || {
        pool_of(&root)
            .into_iter()
            .find(|t| t.tree == tree)
            .unwrap()
            .tasks
    };
    assert_eq!(held(), ["T01"]);
    // clean, but moved off its base by hand (r498's builder's way): refused too, where it stands
    git(&tree, &["checkout", "-q", "--", "scripts/n.py"]);
    git(&tree, &["checkout", "-q", "--detach", &s1]);
    let r = brief(&root, "r1", &staged(&dir));
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stderr.contains("moved off its base"), "{}", r.stderr);
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), s1);
    assert_eq!(held(), ["T01"]);
}
