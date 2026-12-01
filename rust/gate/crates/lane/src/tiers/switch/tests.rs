//! The switch on a real repository (464 T05): every ground refused together, nothing written; a record part-way met as it
//! stands; both directions, each knob's line on the lane's log in the order set; a log that cannot be written said, exit 1.

use l7r_gate_core::ci::fixtures::{commit, git, repo};
use l7r_shared::builder_pool::{self, Tree, CHECK, LANE};
use l7r_shared::lane_hold::{self, Hold};
use l7r_shared::tiers::{self, HAND_IN_BASE, START_BASE};
use serde_json::json;

use crate::lane::tests::ask;
use crate::log;

const NOW: &str = "2026-11-29T02:00:00Z";

fn reserved(dir: &std::path::Path, holder: &str) -> Tree {
    let tree = dir.join(format!("t-{holder}"));
    std::fs::create_dir_all(tree.join("scripts/gates")).unwrap();
    if holder == LANE {
        std::fs::write(tree.join("scripts/gates/l7r-gate.sh"), "").unwrap();
    }
    Tree {
        tree,
        feature: String::new(),
        tasks: vec![holder.to_owned()],
        since: NOW.to_owned(),
    }
}

/// A clone with both branches at origin/main and both tool trees in the pool: every ground of D24 standing.
fn ready(tag: &str) -> l7r_shared::tempdir::TempDir {
    let dir = repo(tag);
    git(dir.path(), &["config", "user.name", "Tester"]);
    for b in ["staging", "develop"] {
        git(
            dir.path(),
            &["update-ref", &format!("refs/heads/{b}"), "HEAD"],
        );
    }
    let common = dir.path().join(".git");
    let trees = [reserved(dir.path(), CHECK), reserved(dir.path(), LANE)];
    builder_pool::write(&common, &trees).unwrap();
    dir
}

fn knobs(common: &std::path::Path) -> Vec<(String, String)> {
    log::read(common)
        .iter()
        .filter(|l| l["event"] == "knob")
        .map(|l| {
            (
                l["knob"].as_str().unwrap().to_owned(),
                l["to"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn every_ground_that_does_not_stand_is_named_at_once_and_nothing_is_written() {
    let dir = repo("switch-grounds");
    let common = dir.path().join(".git");
    lane_hold::write(
        &common,
        &Hold {
            utc: NOW.to_owned(),
            reason: "by hand".to_owned(),
            who: "S".to_owned(),
        },
    )
    .unwrap();
    let said = super::staged(&common, dir.path(), "go", NOW);
    assert_eq!(said.code, 2);
    let e = &said.stderr;
    assert!(e.starts_with("tiers: refused - nothing written: the switch to staged waits on 5 grounds (461 plan D24):\n"), "{e}");
    assert!(e.contains("  - there is no staging branch - make tiers-init\n  - there is no develop branch - make tiers-init\n"), "{e}");
    assert!(e.contains("  - the correctness tier's tree is not in the pool - scripts/gates/l7r-gate.sh builder-tree check"), "{e}");
    assert!(e.contains("  - the lane's tree is not in the pool with its launcher, so its runner cannot start - make builder-tree-adopt TREE="), "{e}");
    assert!(e.contains("  - a hold stands on the lane ("), "{e}");
    let held = "by S: by hand), so its runner cannot start - make lane-release";
    assert!(e.contains(held), "{e}");
    assert!(!dir.path().join("dev/switches.json").exists());
    assert!(knobs(&common).is_empty());
    // no reason, and a tree that is not the clone: refused before the grounds are read
    let none = super::staged(&common, dir.path(), " ", NOW);
    assert!(
        none.stderr.contains("a reason is required"),
        "{}",
        none.stderr
    );
    let elsewhere = super::origin(&common, &dir.path().join(".git"), "go", NOW);
    assert_eq!(elsewhere.code, 2);
    assert!(
        elsewhere.stderr.contains("a knob is set in the clone"),
        "{}",
        elsewhere.stderr
    );
}

#[test]
fn branches_behind_main_and_no_main_are_refused_with_their_fixes() {
    let dir = ready("switch-behind");
    let common = dir.path().join(".git");
    commit(dir.path(), "a.txt", "a\n");
    git(
        dir.path(),
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    let said = super::staged(&common, dir.path(), "go", NOW);
    assert_eq!(said.code, 2);
    assert!(
        said.stderr.contains("waits on 2 grounds"),
        "{}",
        said.stderr
    );
    assert!(
        said.stderr.contains("does not hold origin/main"),
        "{}",
        said.stderr
    );
    assert!(said.stderr.contains("- the correctness tier takes main into staging at its next poll (make lane-start), then this again\n"), "{}", said.stderr);
    assert!(said.stderr.contains("- develop moves when the correctness tier runs staging green (make lane-start; make lane shows it), then this again\n"), "{}", said.stderr);
    git(
        dir.path(),
        &["update-ref", "-d", "refs/remotes/origin/main"],
    );
    let said = super::staged(&common, dir.path(), "go", NOW);
    assert!(
        said.stderr.contains("waits on 1 ground (461"),
        "{}",
        said.stderr
    );
    assert!(
        said.stderr
            .contains("  - origin/main names no commit - git fetch origin in the clone\n"),
        "{}",
        said.stderr
    );
}

#[test]
fn a_record_part_way_sets_only_the_other_knob_and_the_way_back_sets_both_in_order() {
    let dir = ready("switch-part-way");
    let common = dir.path().join(".git");
    let clone = dir.path();
    let by = tiers::By {
        why: "by hand",
        who: "GM",
        utc: NOW,
    };
    tiers::set(clone, HAND_IN_BASE, "staged", by).unwrap();
    let said = super::staged(&common, clone, " the switch ", NOW);
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert!(said.stdout.starts_with("tiers: hand-in-base is staged already - left as it is\ntiers: start-base origin -> develop\ntiers ("), "{}", said.stdout);
    assert!(said.stdout.ends_with("tiers: the lane's and the correctness tier's runners are not running - make lane-start\n"), "{}", said.stdout);
    assert_eq!(
        knobs(&common),
        [(START_BASE.to_owned(), "develop".to_owned())]
    );
    let line = log::read(&common).pop().unwrap();
    assert_eq!(
        line,
        json!({"utc": NOW, "event": "knob", "knob": "start-base", "from": "origin", "to": "develop", "why": "the switch", "who": "Tester"})
    );
    // both already: nothing to write
    let again = super::staged(&common, clone, "go", NOW);
    assert_eq!(again.code, 2);
    assert!(
        again
            .stderr
            .contains("both bases are staged already (hand-in-base, start-base)"),
        "{}",
        again.stderr
    );
    // the way back refuses nothing of the grounds: a hold stands, the branches gone
    for b in ["staging", "develop"] {
        git(clone, &["update-ref", "-d", &format!("refs/heads/{b}")]);
    }
    let back = ask(&["tiers", "origin", "--why", "back"], clone);
    assert_eq!((back.code, back.stderr.as_str()), (0, ""));
    assert!(
        back.stdout.starts_with(
            "tiers: start-base develop -> origin\ntiers: hand-in-base staged -> origin\n"
        ),
        "{}",
        back.stdout
    );
    assert!(
        back.stdout
            .contains("tiers: staging and develop stand; both tiers keep running until"),
        "{}",
        back.stdout
    );
    assert_eq!(
        knobs(&common)[1..],
        [
            (START_BASE.to_owned(), "origin".to_owned()),
            (HAND_IN_BASE.to_owned(), "origin".to_owned())
        ]
    );
    let again = super::origin(&common, clone, "go", NOW);
    assert!(
        again
            .stderr
            .contains("both bases are origin already (start-base, hand-in-base)"),
        "{}",
        again.stderr
    );
}

#[test]
fn from_the_defaults_both_are_set_through_the_command_line_and_a_log_that_cannot_be_written_is_exit_1(
) {
    let dir = ready("switch-both");
    let common = dir.path().join(".git");
    let said = ask(&["tiers", "staged", "--why", "go"], dir.path());
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert!(
        said.stdout.starts_with(
            "tiers: hand-in-base origin -> staged\ntiers: start-base origin -> develop\n"
        ),
        "{}",
        said.stdout
    );
    assert_eq!(tiers::start_base(&common), Ok(tiers::Start::Develop));
    std::fs::remove_dir_all(common.join(log::DIR)).unwrap();
    std::fs::write(common.join(log::DIR), "").unwrap();
    let back = super::origin(&common, dir.path(), "back", NOW);
    assert_eq!(back.code, 1);
    assert!(
        back.stdout.starts_with(
            "tiers: start-base develop -> origin\ntiers: hand-in-base staged -> origin\n"
        ),
        "{}",
        back.stdout
    );
    assert!(
        back.stderr.contains("no knob line for start-base"),
        "{}",
        back.stderr
    );
    assert!(
        back.stderr.contains("no knob line for hand-in-base"),
        "{}",
        back.stderr
    );
}

#[test]
fn a_record_that_does_not_read_and_a_set_that_fails_are_said() {
    let dir = ready("switch-malformed");
    let common = dir.path().join(".git");
    std::fs::create_dir_all(dir.path().join("dev")).unwrap();
    std::fs::write(
        dir.path().join("dev/switches.json"),
        r#"{"start-base": {"state": "nowhere"}}"#,
    )
    .unwrap();
    let said = super::staged(&common, dir.path(), "go", NOW);
    assert_eq!(said.code, 2);
    assert!(
        said.stderr
            .contains("start-base takes origin, develop, not \"nowhere\""),
        "{}",
        said.stderr
    );
    // a record that cannot be written once read: the first set fails, nothing written, said on stderr (exit 2)
    std::fs::write(dir.path().join("dev/switches.json"), "{}").unwrap();
    let ro = dir.path().join("dev/switches.json");
    let mut perm = std::fs::metadata(&ro).unwrap().permissions();
    perm.set_readonly(true);
    std::fs::set_permissions(&ro, perm).unwrap();
    let failed = super::staged(&common, dir.path(), "go", NOW);
    assert_eq!(failed.code, 2, "{failed:?}");
    assert!(
        failed
            .stderr
            .starts_with("tiers: hand-in-base was not set to staged:"),
        "{}",
        failed.stderr
    );
}

#[test]
fn with_both_runners_running_the_switch_names_none_to_start() {
    let dir = l7r_shared::tempdir::TempDir::new("tiers-both-run");
    let common = dir.join("common");
    std::fs::create_dir_all(common.join(log::DIR)).unwrap();
    // a stand-in holder of each runner's lock: the lock taken, its pid written
    let hold = |lock: std::path::PathBuf| {
        std::process::Command::new("sh")
            .args([
                "-c",
                "exec 9<>\"$0\"; flock -w 1 9 || exit 1; echo $$ > \"$0\"; exec sleep 30",
            ])
            .arg(&lock)
            .spawn()
            .unwrap()
    };
    let mut lane = hold(crate::runner::lock_path(&common));
    let mut check = hold(crate::runner::check::lock_path(&common));
    let up = crate::runner::within(5.0, || {
        crate::runner::holder(&common).is_some() && crate::runner::check::holder(&common).is_some()
    });
    let said = super::after(&common, "staged");
    for c in [&mut lane, &mut check] {
        let _ = c.kill();
        let _ = c.wait();
    }
    assert!(up);
    assert!(!said.contains("not running"), "{said}");
}

/// A main checkout in the develop branch layout (463 D2, D3): the coordinator's tree a worktree under `.worktrees/`, named in
/// the pool's registry, beside `extra` (the tool trees a test wants in the pool).
fn layout(dir: &std::path::Path, extra: &[Tree]) -> std::path::PathBuf {
    let coordinator = dir.join(".worktrees/coordinator");
    git(
        dir,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &coordinator.to_string_lossy(),
        ],
    );
    git(&coordinator, &["config", "user.name", "Tester"]);
    let mut trees = vec![Tree {
        tasks: vec![builder_pool::COORDINATOR.to_owned()],
        ..reserved(dir, CHECK)
    }];
    trees[0].tree.clone_from(&coordinator);
    trees.extend_from_slice(extra);
    builder_pool::write(&dir.join(".git"), &trees).unwrap();
    coordinator
}

#[test]
fn the_tool_trees_a_refusal_names_are_the_layout_s_own_in_both_shapes() {
    // today's: beside the clone, `<clone>-check` and `<clone>-land`
    let dir = repo("switch-roles");
    let said = super::blockers(&dir.path().join(".git")).join("\n");
    let clone = dir.path().display();
    let check = format!("in the clone, makes it at {clone}-check (its");
    assert!(said.contains(&check), "{said}");
    let land = format!("make builder-tree-adopt TREE={clone}-land");
    assert!(said.contains(&land), "{said}");
    // the develop branch layout: `<checkout>/.worktrees/check` and `.worktrees/land`, never beside the coordinator's tree
    let dir = repo("switch-roles-layout");
    let coordinator = layout(dir.path(), &[]);
    let said = super::blockers(&dir.path().join(".git")).join("\n");
    let check = format!(
        "makes it at {} (its",
        dir.path().join(".worktrees/check").display()
    );
    assert!(said.contains(&check), "{said}");
    let land = format!("TREE={}", dir.path().join(".worktrees/land").display());
    assert!(said.contains(&land), "{said}");
    let beside = format!("{}-", coordinator.display());
    assert!(!said.contains(&beside), "{said}");
}

#[test]
fn in_the_develop_branch_layout_the_switch_runs_in_the_coordinator_s_tree_and_writes_its_record() {
    let dir = repo("switch-layout");
    for b in ["staging", "develop"] {
        git(
            dir.path(),
            &["update-ref", &format!("refs/heads/{b}"), "HEAD"],
        );
    }
    let common = dir.path().join(".git");
    let tools = [reserved(dir.path(), CHECK), reserved(dir.path(), LANE)];
    let coordinator = layout(dir.path(), &tools);
    // the main checkout is no tree a knob is set from
    let checkout = super::staged(&common, dir.path(), "go", NOW);
    assert_eq!(checkout.code, 2);
    let e = &checkout.stderr;
    let run_there = format!(
        "and this tree is {} - run it in {}",
        dir.path().display(),
        coordinator.display()
    );
    assert!(e.contains(&run_there), "{e}");
    let said = super::staged(&common, &coordinator, "go", NOW);
    let got = (said.code, said.stderr.as_str());
    assert_eq!(got, (0, ""), "{}", said.stdout);
    assert!(coordinator.join("dev/switches.json").is_file());
    assert!(!dir.path().join("dev/switches.json").exists());
    assert_eq!(tiers::start_base(&common), Ok(tiers::Start::Develop));
    assert_eq!(
        knobs(&common),
        [
            (HAND_IN_BASE.to_owned(), "staged".to_owned()),
            (START_BASE.to_owned(), "develop".to_owned())
        ]
    );
}
