//! A REPAIR'S HANDOUT AT `staged` (feature 464 T139, found by repair r77's builder): the lane ejected a change `develop` holds
//! committed and `staging`, the hand-in base, holds reverted. Handed out at `develop`'s tip, the tree held the change committed, so
//! the hand-in carried only the fix onto `staging`, where it did not build. The tree stands at `staging`'s tip instead, the ejected
//! change applied there uncommitted, as the brief's REPAIR line says - so the hand-in carries the whole change and its fix.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git, put};
use l7r_gate_core::write_executable;

use super::{common_of, env, layout_world, words};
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
    let lane = common_of(&root).join("l7r-lane");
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
    let (dir, root) = layout_world("pool-repair-staged");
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
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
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
    let (dir, root) = layout_world("pool-repair-clone");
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

/// The gate binary's doors as r116's world asks them: [`doors`]' and the keep's `resolve` form, which here resolves every unmerged
/// path under `specs/` by the change's side (standing in for the carry's rules) and names the rest, exit 3 while any stands.
fn resolving_doors(dir: &Path) -> Vec<String> {
    let script = dir.join("land-doors-resolve");
    write_executable(
        &script,
        "#!/bin/sh\ncase \"$2\" in\n--take-main) echo \"take-main: nothing to take\"; exit 0;;\n--merge-main) git checkout -q -f --detach \"$3\" || exit 2; git rev-parse HEAD; echo \"merge-main: held\" >&2; exit 0;;\n--keep) [ \"$3\" = resolve ] || exit 2\n  for p in $(git diff --name-only --diff-filter=U); do case \"$p\" in specs/*) git checkout -q --theirs -- \"$p\" && git add -- \"$p\";; esac; done\n  left=$(git diff --name-only --diff-filter=U)\n  [ -z \"$left\" ] && { echo \"keep: resolved\" >&2; exit 0; }\n  echo \"$left\"; echo \"keep: $4 applied uncommitted, IN CONFLICT - left unmerged: $left\" >&2; exit 3;;\nesac\nexit 2\n",
    );
    vec![script.to_string_lossy().into_owned(), "land".to_owned()]
}

/// r116's shape: the change C (a script and its feature's plan) ejected, `staging` holding C, its revert and then a later commit
/// to its plan and, with `script`, its script - so C no longer applies cleanly onto `staging`'s tip; with `then`, a second ejected
/// change D after C. The ejected changes and `staging`'s tip.
fn ejected_then_moved(root: &Path, script: bool, then: bool) -> (Vec<String>, String) {
    git(root, &["update-ref", MAIN, "HEAD"]);
    put(root, "specs/9001-x/plan.md", "change\n");
    commit(root, "scripts/n.py", "n = 1\n");
    let mut ejected = vec![git(root, &["rev-parse", "HEAD"])];
    if then {
        commit(root, "scripts/m.py", "m = 1\n");
        ejected.push(git(root, &["rev-parse", "HEAD"]));
    }
    git(root, &["update-ref", DEVELOP, "HEAD"]);
    let reverts = ejected.len().to_string();
    git(
        root,
        &["revert", "--no-edit", &format!("HEAD~{reverts}..HEAD")],
    );
    if script {
        put(root, "scripts/n.py", "n = 2\n");
    }
    commit(root, "specs/9001-x/plan.md", "later\n");
    let staging = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", STAGING, &staging]);
    git(root, &["reset", "-q", "--hard", MAIN]);
    let list = ejected
        .iter()
        .map(|c| format!("\"{c}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let lane = common_of(&root).join("l7r-lane");
    put(&lane, "repairs.jsonl", &format!("{{\"utc\": \"2026-12-02T10:46:44Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"fix\", \"ejected\": [{list}], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [\"review f1 edge\"], \"attempt\": \"/c/.git/l7r-lane/attempts/lane-1-1.log\"}}\n"));
    let ejects = ejected.iter().fold(String::new(), |all, c| all + &format!("{{\"utc\": \"2026-12-02T10:46:44Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"{c}\", \"repair\": \"r1\", \"why\": \"red\", \"revert\": \"{staging}\"}}\n"));
    put(&lane, "lane.jsonl", &ejects);
    (ejected, staging)
}

/// r1's brief asked in `root` under `e`: the reply and the tree T01 holds, if any.
fn briefed(root: &Path, e: &Env) -> (l7r_gate_core::Reply, Option<PathBuf>) {
    let r = crate::builder_brief::run(
        &words(&["T01", "9001", "fix", "", "", "", "", "", "", "r1"]),
        root,
        e,
        "",
    );
    let tree = super::pool_of(root)
        .into_iter()
        .find(|t| t.tasks == ["T01"])
        .map(|t| t.tree);
    (r, tree)
}

#[test]
fn a_staged_repair_whose_change_conflicts_is_handed_out_with_what_no_rule_resolves_left_unmerged() {
    // RED FIRST (468 T51, r116 for 463 T069, 2026-12-02): the apply's conflict refused the handout, so no repair could be briefed
    let (dir, root) = layout_world("pool-repair-conflict");
    let (ejected, staging) = ejected_then_moved(&root, true, false);
    let change = &ejected[0];
    let e = Env {
        land: resolving_doors(&dir),
        ..staged(&dir)
    };
    let (r, tree) = briefed(&root, &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tree = tree.unwrap();
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), staging, "{}", r.stderr);
    // the plan resolved by its rule and staged, the script left unmerged for the builder, and both said
    assert_eq!(
        git(&tree, &["diff", "--name-only", "--diff-filter=U"]),
        "scripts/n.py"
    );
    assert_eq!(
        std::fs::read_to_string(tree.join("specs/9001-x/plan.md")).unwrap(),
        "change\n"
    );
    assert!(
        r.stderr.contains(&format!(
            "builder-tree: it builds on the lane's ejected {} (\"c\"): applied onto the tree's start uncommitted, IN CONFLICT - its rules resolved what they cover; left unmerged for the builder: scripts/n.py (resolve each, `git add` it; the builder's done hands it in whole with the fix)",
            &change[..10]
        )),
        "{}",
        r.stderr
    );
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(
        log.lines()
            .any(|l| l.contains("\"event\":\"builds-on\"") && l.contains(change.as_str())),
        "{log}"
    );
}

/// A conflict its rules resolve whole is handed out with nothing left; a resolve door that fails still refuses, the tree put back.
#[test]
fn a_staged_repair_s_conflict_its_rules_resolve_whole_is_handed_out_and_a_failing_door_refuses() {
    let (dir, root) = layout_world("pool-repair-resolved");
    let (ejected, _) = ejected_then_moved(&root, false, false);
    let e = Env {
        land: resolving_doors(&dir),
        ..staged(&dir)
    };
    let (r, tree) = briefed(&root, &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tree = tree.unwrap();
    let said = format!("builder-tree: it builds on the lane's ejected {} (\"c\"): applied onto the tree's start uncommitted, its conflict resolved by its rules - ", &ejected[0][..10]);
    assert!(r.stderr.contains(&said), "{}", r.stderr);
    assert_eq!(git(&tree, &["diff", "--name-only", "--diff-filter=U"]), "");
    crate::builder_tree::run(&words(&["release", "T01", "9001"]), &root, &e);
    git(&tree, &["reset", "-q", "--hard"]);
    let failing = Env {
        land: vec!["false".to_owned()],
        ..staged(&dir)
    };
    let (no, _) = briefed(&root, &failing);
    assert_eq!(no.code, 2, "{}", no.stderr);
    let words = "its conflict's rules could not be asked (land --keep resolve)";
    assert!(no.stderr.contains(words), "{}", no.stderr);
    assert_eq!(git(&tree, &["status", "--porcelain"]), "");
}

/// A conflict in the first of two ejected changes: the second is not applied but logged and named in the tree's rest.
#[test]
fn a_staged_repair_s_later_change_after_a_kept_conflict_is_named_in_the_rest() {
    let (dir, root) = layout_world("pool-repair-rest");
    let (ejected, _) = ejected_then_moved(&root, true, true);
    let e = Env {
        land: resolving_doors(&dir),
        ..staged(&dir)
    };
    let (r, tree) = briefed(&root, &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tree = tree.unwrap();
    let rest = std::fs::read_to_string(crate::builder_done::rest::path(&tree).unwrap()).unwrap();
    assert_eq!(rest, format!("make carry-stacked COMMIT={}\n", ejected[1]));
    assert!(!tree.join("scripts/m.py").exists());
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let logged = log
        .lines()
        .any(|l| l.contains("\"event\":\"builds-on\"") && l.contains(ejected[1].as_str()));
    assert!(logged, "{log}");
}
