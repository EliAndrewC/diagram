// A repair's handout. The lane ejected a change that `develop` holds committed and that `staging`, the hand-in base,
// holds reverted. A tree handed out at `develop`'s tip would hold the change committed, so its hand-in would carry only the fix
// onto `staging`, where the fix alone does not build. The tree stands at `staging`'s tip instead, the ejected change applied there
// uncommitted, so that the hand-in carries the whole change and its fix. Asked of the take itself here; `task_brief`'s
// `tree_tests/repair.rs` asks the same through the brief.

use std::path::{Path, PathBuf};

use karo_gate_core::ci::fixtures::{commit, git, put};

use crate::builder_tree::Env;
use crate::told::{doors, layout_world, staged};
use crate::world::{common_of, env, words};

const MAIN: &str = "refs/remotes/origin/main";
const DEVELOP: &str = "refs/heads/develop";
const STAGING: &str = "refs/heads/staging";

// The world of an ejected change: C committed on `develop`, `staging` holding C and the lane's revert of it, the clone's HEAD and
// `origin/main` before C, and the lane's repair entry ejecting C. C's sha and `staging`'s tip.
fn ejected_on_staging(root: &Path) -> (String, String) {
    git(root, &["update-ref", MAIN, "HEAD"]);
    commit(root, "scripts/n.py", "n = 1\n");
    let change = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", DEVELOP, &change]);
    git(root, &["revert", "--no-edit", "HEAD"]);
    let staging = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", STAGING, &staging]);
    git(root, &["reset", "-q", "--hard", "HEAD~2"]);
    let lane = common_of(root).join("karo-lane");
    put(&lane, "repairs.jsonl", &format!("{{\"utc\": \"2026-11-30T10:46:44Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"fix\", \"ejected\": [\"{change}\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [\"review f1 edge\"], \"attempt\": \"/c/.git/karo-lane/attempts/lane-1-1.log\"}}\n"));
    put(&lane, "lane.jsonl", &format!("{{\"utc\": \"2026-11-30T10:46:44Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"{change}\", \"repair\": \"r1\", \"why\": \"red\", \"revert\": \"{staging}\"}}\n"));
    (change, staging)
}

// The take r1's brief (`make builder-brief T=T01 F=9001 KIND=fix REPAIR=r1`) asks in `root` under `e` (`task_brief`'s
// `builder_brief.rs`'s `take`): staged, at `staging`'s tip with each change the lane's log ejected picked; else plain.
fn take(root: &Path, e: &Env) -> karo_gate_core::Reply {
    if !e.staged {
        return crate::builder_tree::run(&words(&["take", "T01", "9001"]), root, e);
    }
    let log =
        std::fs::read_to_string(common_of(root).join("karo-lane").join("lane.jsonl")).unwrap();
    let changes: Vec<String> = log
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| v["change"].as_str().map(str::to_owned))
        .collect();
    let keep = format!("keep=pick:{}", changes.join(","));
    crate::builder_tree::run(
        &words(&["take", "T01", "9001", "at=refs/heads/staging", &keep]),
        root,
        e,
    )
}

// Asserts REPAIR_TREE_AT_ITS_REF.change_applied_at_staging.
#[test]
fn a_staged_repair_s_tree_stands_at_staging_with_the_ejected_change_applied_uncommitted() {
    let (dir, root) = layout_world("pool-repair-staged");
    let (change, staging) = ejected_on_staging(&root);
    let e = staged(&dir);
    let r = take(&root, &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tree = PathBuf::from(r.stdout.trim());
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
    let holds = log
        .lines()
        .any(|l| l.contains("\"event\":\"builds-on\"") && l.contains(&change));
    assert!(holds, "{log}");
    // warm, an apply that does not end verified: refused, the tree put back clean and the hold released
    crate::builder_tree::run(&words(&["release", "T01", "9001"]), &root, &e);
    git(&tree, &["reset", "-q", "--hard"]);
    let failing = Env {
        apply: vec!["false".to_owned()],
        ..staged(&dir)
    };
    let no = take(&root, &failing);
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
    assert!(crate::world::pool_of(&root)
        .iter()
        .all(karo_text::builder_pool::Tree::free));
}

// The same entry outside the staged setting is handed out at `develop`'s tip, with no ejected change applied.
// Asserts REPAIR_TREE_AT_ITS_REF.change_applied_at_staging.
#[test]
fn a_repair_outside_staged_is_handed_out_at_its_start_as_before() {
    let (dir, root) = layout_world("pool-repair-clone");
    let (_, staging) = ejected_on_staging(&root);
    let head = git(&root, &["rev-parse", "refs/heads/develop"]);
    let e = Env {
        apply: staged(&dir).apply,
        ..env(&dir)
    };
    let r = take(&root, &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tree = crate::world::pool_of(&root)
        .into_iter()
        .find(|t| t.tasks == ["T01"])
        .unwrap()
        .tree;
    assert_eq!(git(&tree, &["rev-parse", "HEAD"]), head);
    assert_ne!(head, staging);
    assert!(!r.stderr.contains("the lane's ejected"), "{}", r.stderr);
}

// A world whose ejected change no longer applies cleanly: C (a script and its feature's plan) ejected, `staging` holding C, its
// revert and then a later commit to its plan and, with `script`, its script; with `then`, a second ejected change D after C. The
// ejected changes and `staging`'s tip.
fn ejected_then_moved(root: &Path, script: bool, then: bool) -> (Vec<String>, String) {
    git(root, &["update-ref", MAIN, "HEAD"]);
    put(root, "specs/open/features/9001-x/plan.md", "change\n");
    commit(root, "scripts/n.py", "n = 1\n");
    let mut ejected = vec![git(root, &["rev-parse", "HEAD"])];
    if then {
        commit(root, "scripts/m.py", "m = 1\n");
        ejected.push(git(root, &["rev-parse", "HEAD"]));
    }
    git(root, &["update-ref", DEVELOP, "HEAD"]);
    for c in ejected.iter().rev() {
        git(root, &["revert", "--no-edit", c]);
    }
    if script {
        put(root, "scripts/n.py", "n = 2\n");
    }
    commit(root, "specs/open/features/9001-x/plan.md", "later\n");
    let staging = git(root, &["rev-parse", "HEAD"]);
    git(root, &["update-ref", STAGING, &staging]);
    git(root, &["reset", "-q", "--hard", MAIN]);
    let list = ejected
        .iter()
        .map(|c| format!("\"{c}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let lane = common_of(root).join("karo-lane");
    put(&lane, "repairs.jsonl", &format!("{{\"utc\": \"2026-12-02T10:46:44Z\", \"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"T01\"], \"kind\": \"fix\", \"ejected\": [{list}], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [\"review f1 edge\"], \"attempt\": \"/c/.git/karo-lane/attempts/lane-1-1.log\"}}\n"));
    let ejects = ejected.iter().fold(String::new(), |all, c| all + &format!("{{\"utc\": \"2026-12-02T10:46:44Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"{c}\", \"repair\": \"r1\", \"why\": \"red\", \"revert\": \"{staging}\"}}\n"));
    put(&lane, "lane.jsonl", &ejects);
    (ejected, staging)
}

// r1's take asked in `root` under `e`: the reply and the tree T01 holds, if any.
fn briefed(root: &Path, e: &Env) -> (karo_gate_core::Reply, Option<PathBuf>) {
    let r = take(root, e);
    let tree = crate::world::pool_of(root)
        .into_iter()
        .find(|t| t.tasks == ["T01"])
        .map(|t| t.tree);
    (r, tree)
}

// Asserts REPAIR_TREE_AT_ITS_REF.conflict_handed_out.
#[test]
fn a_staged_repair_whose_change_conflicts_is_handed_out_with_what_no_rule_resolves_left_unmerged() {
    let (dir, root) = layout_world("pool-repair-conflict");
    let (ejected, staging) = ejected_then_moved(&root, true, false);
    let change = &ejected[0];
    let e = Env {
        // the plan resolved by its rule, a script by none
        land: doors("specs/"),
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
        std::fs::read_to_string(tree.join("specs/open/features/9001-x/plan.md")).unwrap(),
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
    let holds = log
        .lines()
        .any(|l| l.contains("\"event\":\"builds-on\"") && l.contains(change.as_str()));
    assert!(holds, "{log}");
}

// Catches the rest of a tree's hold before this one left standing by a repair whose changes all apply (S1207): the hand-in is then
// refused for a change that is not this repair's.
// Asserts REPAIR_TREE_AT_ITS_REF.conflict_handed_out.
#[test]
fn a_repair_handed_a_freed_tree_clears_the_rest_its_last_hold_left() {
    use karo_gate_task_tree::dones::rest;
    let (dir, root) = layout_world("pool-repair-stale-rest");
    let (ejected, _) = ejected_then_moved(&root, false, false);
    let e = Env {
        land: doors("specs/"),
        ..staged(&dir)
    };
    let tree = briefed(&root, &e).1.unwrap();
    crate::builder_tree::run(&words(&["release", "T01", "9001"]), &root, &e);
    git(&tree, &["reset", "-q", "--hard"]);
    let _ = rest::write(&tree, &ejected);
    assert!(rest::unapplied(&tree, &[]).is_some());
    let (r, again) = briefed(&root, &e);
    assert_eq!((r.code, again.as_ref()), (0, Some(&tree)), "{}", r.stderr);
    assert!(rest::standing(&tree).is_empty());
    assert_eq!(rest::unapplied(&tree, &[]), None);
}

// A conflict its rules resolve whole is handed out with nothing left; a resolve door that fails still refuses, the tree put back.
// Asserts REPAIR_TREE_AT_ITS_REF.conflict_handed_out.
#[test]
fn a_staged_repair_s_conflict_its_rules_resolve_whole_is_handed_out_and_a_failing_door_refuses() {
    let (dir, root) = layout_world("pool-repair-resolved");
    let (ejected, _) = ejected_then_moved(&root, false, false);
    let e = Env {
        // the plan resolved by its rule, a script by none
        land: doors("specs/"),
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

// A conflict in the first of two ejected changes: the second is not applied but logged and named in the tree's rest.
// Asserts REPAIR_TREE_AT_ITS_REF.conflict_handed_out.
#[test]
fn a_staged_repair_s_later_change_after_a_kept_conflict_is_named_in_the_rest() {
    let (dir, root) = layout_world("pool-repair-rest");
    let (ejected, _) = ejected_then_moved(&root, true, true);
    let e = Env {
        // the plan resolved by its rule, a script by none
        land: doors("specs/"),
        ..staged(&dir)
    };
    let (r, tree) = briefed(&root, &e);
    assert_eq!(r.code, 0, "{}", r.stderr);
    let tree = tree.unwrap();
    // the tree freed with an older rest in it: the next handout's names its own changes alone
    crate::builder_tree::run(&words(&["release", "T01", "9001"]), &root, &e);
    git(&tree, &["reset", "-q", "--hard"]);
    let _ = karo_gate_task_tree::dones::rest::write(&tree, &["abc123".to_owned()]);
    let (r, again) = briefed(&root, &e);
    assert_eq!((r.code, again.as_ref()), (0, Some(&tree)), "{}", r.stderr);
    let rest =
        std::fs::read_to_string(karo_gate_task_tree::dones::rest::path(&tree).unwrap()).unwrap();
    assert_eq!(rest, format!("make carry-stacked COMMIT={}\n", ejected[1]));
    assert!(!tree.join("scripts/m.py").exists());
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let logged = log
        .lines()
        .any(|l| l.contains("\"event\":\"builds-on\"") && l.contains(ejected[1].as_str()));
    assert!(logged, "{log}");
}
