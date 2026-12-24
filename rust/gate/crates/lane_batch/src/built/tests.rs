// The runner's tool build: what builds nothing, a launcher that cannot start, one whose build has no id, the lines a build leaves
// on the lane's log, and `make lane`'s line of the running build.

use std::os::unix::fs::PermissionsExt as _;

use l7r_gate_core::ci::fixtures::{put, scratch};
use serde_json::{json, Value};

use super::*;

const OWN: &str = r#"{"commit": "aaaaaaaaaaaa1111"}"#;
const THEIRS: &str = r#"{"commit": "bbbbbbbbbbbb2222"}"#;

#[test]
fn a_program_that_is_no_launcher_builds_nothing() {
    assert_eq!(prebuild(Path::new("/no/such/l7r-gate")), Ok(()));
}

// The launcher is run before the spawn: a build that passes starts the runner, one that fails is refused with its exit and its words.
#[test]
fn the_launcher_s_build_passes_or_is_refused_with_its_exit_and_words() {
    let dir = scratch("lane-prebuild");
    let launcher = dir.path().join(LAUNCHER);
    l7r_gate_core::write_executable(&launcher, "#!/bin/sh\nexit 0\n");
    assert_eq!(prebuild(&launcher), Ok(()));
    l7r_gate_core::write_executable(&launcher, "#!/bin/sh\necho 'error[E0425]' >&2\nexit 3\n");
    let why = prebuild(&launcher).unwrap_err();
    assert!(why.contains("could not be built (exit 3)"), "{why}");
    assert!(why.contains("error[E0425]"), "{why}");
}

// The tree's launcher a script that prints `<tree>/tool`, whose id the case writes beside it.
#[test]
fn a_tool_with_no_id_is_unmoved_a_new_one_moved_and_a_launcher_that_cannot_start_an_error() {
    let dir = scratch("lane-built-moved");
    let tree = dir.path();
    let common = tree.join(".git");
    let launcher = tree.join("scripts/gates").join(LAUNCHER);
    let script = format!("#!/bin/sh\necho '{}/tool'\n", tree.display());
    put(tree, "scripts/gates/l7r-gate.sh", "");
    // asked with no id handed down, nothing is built and no line written
    assert_eq!(
        tool_moved_said(&common, tree, None, Some("check")),
        Ok(None)
    );
    assert!(log::read(&common).is_empty());

    l7r_gate_core::write_executable(&launcher, &script);
    assert_eq!(tool_moved(&common, tree, Some(OWN)), Ok(None));
    put(tree, "tool.build.json", &format!("{OWN}\n"));
    assert_eq!(tool_moved(&common, tree, Some(OWN)), Ok(None));
    put(tree, "tool.build.json", THEIRS);
    let moved = tool_moved_said(&common, tree, Some(OWN), Some("check"));
    let moved = moved.unwrap().unwrap();
    assert_eq!(moved.launcher, launcher);
    assert!(moved
        .why
        .contains("aaaaaaaaaa, the tree's tool now of bbbbbbbbbb"));
    let lines = log::read(&common);
    let said: Vec<(&Value, &Value)> = lines.iter().map(|l| (&l["event"], &l["tier"])).collect();
    let tier = json!("check");
    assert_eq!(
        said,
        [(&json!("rebuild"), &tier), (&json!("rebuilt"), &tier)]
    );
    assert_eq!(lines[1]["moved"], true);

    // a build that failed: its exit, its words kept
    l7r_gate_core::write_executable(&launcher, "#!/bin/sh\necho 'error[E0425]' >&2\nexit 3\n");
    let why = tool_moved(&common, tree, Some(OWN)).unwrap_err();
    assert!(why.contains("did not build (exit 3)"), "{why}");
    let kept = std::fs::read_to_string(common.join(log::DIR).join(BUILD_LOG)).unwrap();
    assert!(kept.contains("error[E0425]"), "{kept}");

    std::fs::set_permissions(&launcher, std::fs::Permissions::from_mode(0o644)).unwrap();
    let why = tool_moved(&common, tree, Some(OWN)).unwrap_err();
    assert!(why.contains("did not build (exit -1)"), "{why}");
    let kept = std::fs::read_to_string(common.join(log::DIR).join(BUILD_LOG)).unwrap();
    assert!(kept.contains("Permission denied"), "{kept}");
}

// Catches a runner sent back to the start of its step by every filing: a build that differs in its commit alone is the runner's own,
// its new id taken, and one whose program differs is a move from that id.
#[test]
fn a_build_of_another_commit_whose_program_is_the_running_one_is_taken_as_the_runner_s_own() {
    let dir = scratch("lane-built-same");
    let tree = dir.path();
    let common = tree.join(".git");
    let own = r#"{"commit": "same-program-1", "dirty": {}}"#;
    let next = r#"{"commit": "same-program-2", "dirty": {}}"#;
    let script = format!("#!/bin/sh\necho '{}/tool'\n", tree.display());
    put(tree, "scripts/gates/l7r-gate.sh", "");
    l7r_gate_core::write_executable(&tree.join("scripts/gates").join(LAUNCHER), &script);
    std::os::unix::fs::symlink(std::env::current_exe().unwrap(), tree.join("tool")).unwrap();
    put(tree, "tool.build.json", next);
    assert_eq!(own_id(own), own);
    let asked = || tool_moved_said(&common, tree, Some(own), None);
    assert_eq!(asked(), Ok(None));
    assert_eq!(own_id(own), next);
    assert_eq!(log::read(&common)[1]["built"], "same-program-2");
    // the same build asked again
    assert_eq!(asked(), Ok(None));

    std::fs::remove_file(tree.join("tool")).unwrap();
    put(tree, "tool", "another program");
    put(tree, "tool.build.json", THEIRS);
    let why = asked().unwrap().unwrap().why;
    assert!(
        why.contains("same-progr, the tree's tool now of bbbbbbbbbb"),
        "{why}"
    );
    assert_eq!(own_id(own), next);
}

// Catches validation taken along when promotion stopped waiting: its query, its log lines and its start's build carry no word that they
// go on without the refresh, and promotion's do. Promotion's answer says what is owed, and writes no line until that is settled.
#[test]
fn validation_s_query_still_waits_for_the_refresh_and_promotion_s_goes_on_with_what_it_owes() {
    let dir = scratch("lane-built-ahead");
    let tree = dir.path();
    let common = tree.join(".git");
    let launcher = tree.join("scripts/gates").join(LAUNCHER);
    let script = format!(
        "#!/bin/sh\necho \"${{L7R_GATE_TOOLS_AHEAD:-waits}}\" >> '{0}/asked'\necho '{0}/tool'\n[ -z \"$L7R_GATE_TOOLS_AHEAD\" ] || [ ! -e '{0}/owed' ] || echo owed\n",
        tree.display()
    );
    put(tree, "scripts/gates/l7r-gate.sh", "");
    l7r_gate_core::write_executable(&launcher, &script);
    put(tree, "tool.build.json", OWN);
    put(tree, "owed", "");
    assert_eq!(tool_moved_said(&common, tree, Some(OWN), None), Ok(None));
    assert_eq!(prebuild(&launcher), Ok(()));
    assert_eq!(prebuild_ahead(&launcher), Ok(()));
    let events = || -> Vec<String> {
        let said = log::read(&common);
        said.iter()
            .map(|l| l["event"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(events(), ["rebuild", "rebuilt"]);
    let ahead = || tool_moved_ahead(&common, tree, Some(OWN), "check");
    assert_eq!(ahead(), Ok((None, true)));
    assert_eq!(events().len(), 2);
    let asked = std::fs::read_to_string(tree.join("asked")).unwrap();
    assert_eq!(asked, "waits\nwaits\n1\n1\n");
    // a newer kept build, the tip's own still owed
    put(tree, "tool.build.json", THEIRS);
    let (moved, owed) = ahead().unwrap();
    assert_eq!((moved.is_some(), owed), (true, true));
    std::fs::remove_file(tree.join("owed")).unwrap();
    put(tree, "tool.build.json", OWN);
    assert_eq!(ahead(), Ok((None, false)));
    let last = log::read(&common).last().unwrap().clone();
    assert_eq!(
        (&last["event"], &last["tier"]),
        (&json!("rebuilt"), &json!("check"))
    );
    assert_eq!(events().len(), 4);
    // no id handed down: nothing asked, nothing owed, no line
    assert_eq!(
        tool_moved_ahead(&common, tree, None, "check"),
        Ok((None, false))
    );
    l7r_gate_core::write_executable(&launcher, "#!/bin/sh\nexit 3\n");
    assert!(ahead().unwrap_err().contains("did not build (exit 3)"));
    assert_eq!(log::read(&common).last().unwrap()["ok"], false);
    assert_eq!(events().len(), 5);
}

#[test]
fn two_files_are_one_program_by_inode_else_by_size_and_bytes() {
    let dir = scratch("lane-built-bytes");
    let at = |name: &str| dir.path().join(name);
    let long = "x".repeat(70_000);
    put(dir.path(), "a", &long);
    put(dir.path(), "copy", &long);
    put(dir.path(), "shorter", "x");
    put(dir.path(), "other", &format!("{}y", &long[1..]));
    std::fs::hard_link(at("a"), at("link")).unwrap();
    let same = |b: &str| same_program(&at("a"), &at(b));
    assert!(same("link"));
    assert!(same("copy"));
    assert!(!same("shorter"));
    assert!(!same("other"));
    assert!(!same("none"));
}

#[test]
fn make_lane_s_line_names_the_live_runner_s_build_where_the_tip_is_another() {
    let dir = scratch("lane-built-line-own");
    let common = dir.path();
    let pid = std::process::id();
    let lane = [json!({"event": "start", "pid": pid, "built": "aaaaaaaaaaaa1111"})];
    let line = |tip: &str| built_line(common, &lane, "develop", Some(tip));
    // no runner
    assert_eq!(line("bbbbbbbbbbbb2222"), "");
    let path = crate::locks::lock_path(common);
    let lock = l7r_base::tool::flock_within(&path, 5.0).unwrap();
    assert!(lock.is_some());
    std::fs::write(&path, pid.to_string()).unwrap();
    let said = line("bbbbbbbbbbbb2222");
    let want = format!(
        "lane: the runner (pid {pid}) is the build of aaaaaaaaaa; develop is at bbbbbbbbbb - "
    );
    assert!(said.starts_with(&want), "{said}");
    assert_eq!(line("aaaaaaaaaaaa1111"), "");
    // the runner took a later commit's build as its own
    let took = json!({"event": "rebuilt", "pid": pid, "built": "bbbbbbbbbbbb2222"});
    let lane = [lane[0].clone(), took];
    assert_eq!(
        built_line(common, &lane, "develop", Some("bbbbbbbbbbbb2222")),
        ""
    );
    drop(lock);
}

#[test]
fn the_tools_follow_develop_under_the_staged_setting_and_origin_main_otherwise() {
    let dir = scratch("lane-built-tools-ref");
    let common = dir.path().join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let unset = r#"{"hand-in-base": {"state": "origin"}}"#;
    put(dir.path(), "docs/settings/switches.json", unset);
    assert_eq!(tools_ref(&common), ("origin/main", "origin/main"));
    let staged = r#"{"hand-in-base": {"state": "staged"}}"#;
    put(dir.path(), "docs/settings/switches.json", staged);
    assert_eq!(tools_ref(&common), ("develop", "refs/heads/develop"));
}

// Catches a runner started from the tree of a tier that is switched off, which stood three days back and went on running the
// scripts of that day. The lane's tree starts the runners only where the tools are its own.
#[test]
fn the_runners_launcher_is_the_lane_s_tree_s_but_never_at_the_staged_base() {
    let dir = scratch("lane-launcher-tree");
    let clone = dir.path().join("repo");
    let common = clone.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    assert_eq!(launcher_tree(&common), None);
    let held = |role: &str, by: &str| l7r_base::builder_pool::Tree {
        tree: clone.join(".worktrees").join(role),
        feature: String::new(),
        tasks: vec![by.to_owned()],
        since: String::new(),
    };
    let land = held("land", l7r_base::builder_pool::LANE);
    let home = held("coordinator", l7r_base::builder_pool::COORDINATOR);
    l7r_base::builder_pool::write(&common, &[land.clone(), home.clone()]).unwrap();
    assert_eq!(launcher_tree(&common), Some(land.tree));
    let by = l7r_lane::tiers::By {
        why: "t",
        who: "t",
        utc: "2026-12-24T00:00:00Z",
    };
    l7r_lane::tiers::set(
        &home.tree,
        l7r_lane_facts::knobs::HAND_IN_BASE,
        "staged",
        by,
    )
    .unwrap();
    assert_eq!(launcher_tree(&common), Some(home.tree));
}
