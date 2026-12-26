// The tier's runner replaced by its tree's new build in a process of its own, over a real repository: the same pid and the lock handed
// down by a real `exec`, which no answer in the test's process can show.

use super::*;

// [`world`] on a real repository, for a runner in a process of its own.
fn real_world(tag: &str) -> World {
    let dir = scratch(tag);
    let clone = dir.path().join("repo");
    std::fs::create_dir_all(&clone).unwrap();
    git(&clone, &["init", "-q", "-b", "main"]);
    made(Err(dir), &clone)
}

// Where the runner of the test below leaves what it said, should it ever return.
fn returned(common: &Path) -> PathBuf {
    common.with_extension("returned")
}

// The child of the test below: this test binary run again as the tier's runner, in the common directory that `T184_RUNNER_COMMON`
// names. Where the tree's tool moved it never returns, and one that does return writes a file that the test below looks for. When
// the harness runs this test on its own, the runner is given a directory that does not exist, which it refuses before it takes its
// lock.
#[test]
fn the_tier_s_runner_of_the_test_below() {
    let none = std::env::temp_dir().join(format!("t184-no-common-{}", std::process::id()));
    let named = std::env::var("T184_RUNNER_COMMON").ok();
    if named.is_some() {
        // the child stands in for the program, so it reads the environment it was given
        l7r_text::env::started();
    }
    let common = named.map_or(none, PathBuf::from);
    let done = crate::runner::check::work_cli(&common, &|k| std::env::var(k).ok());
    std::fs::write(returned(&common), done.stdout + &done.stderr).unwrap();
    let said = std::fs::read_to_string(returned(&common)).unwrap();
    std::fs::remove_file(returned(&common)).unwrap();
    assert_eq!(
        said,
        format!("lane: {} is no git directory\n", common.display())
    );
}

// The runner starts again on the lane tree's new build. It writes a `stop` line that says so and goes on as the tree's launcher
// under the same pid, the tier's lock held by the descriptor handed down, so `make lane-stop NOW=1` ends it and nothing comes up
// after.
#[test]
fn a_tier_runner_whose_lane_tree_s_tool_moved_goes_on_as_that_build_same_pid_lock_kept() {
    let w = real_world("check-work-moved");
    let mut child = std::process::Command::new("setsid")
        .arg(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "runner::check::moved::tests::e2e::the_tier_s_runner_of_the_test_below",
        ])
        .env("T184_RUNNER_COMMON", &w.common)
        // Allows this child its `exec`.
        .env(crate::runner::EXEC_CHILD, "1")
        .env("L7R_GATE_BUILD", OWN)
        .env("LANE_IDLE_S", "0")
        .env_remove("L7R_LANE_LOCK_FD")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let down = w.common.join("handed-down");
    // The stand-in's `echo >` makes the file before it writes the line, so the whole line is waited for.
    let _ = (0..1500).find(|_| {
        std::thread::sleep(Duration::from_millis(20));
        // Both are read at every poll. Behind a `||`, the second would be a line that no run reaches whenever the first holds at
        // once.
        let back = returned(&w.common).exists();
        std::fs::read_to_string(&down).is_ok_and(|s| s.ends_with('\n')) || back
    });
    let why = std::fs::read_to_string(returned(&w.common)).unwrap_or_default();
    assert!(!returned(&w.common).exists(), "{why}");
    assert!(down.exists());
    // The tree's launcher now runs as the tier's runner and was handed the tier's lock.
    let said = std::fs::read_to_string(&down).unwrap();
    let words = format!("lane --work --tier check {}", w.common.display());
    assert!(said.trim_end().ends_with(&words), "{said}");
    assert_eq!(holder(&w.common), Some(child.id()));
    let head = git(&w.land, &["rev-parse", "HEAD"]);
    let own = lines(&w.common);
    let events: Vec<&str> = own.iter().filter_map(|l| l["event"].as_str()).collect();
    // The old build ran no snapshot: there are its start, the build of the tool, and its stop naming the move.
    assert_eq!(events, ["start", "rebuild", "rebuilt", "stop"]);
    assert_eq!(own[3]["why"], json!(format!("the lane's tree's tool moved under this runner (its build is of aaaaaaaaaa, the tree's tool now of {}): the runner goes on as the tree's, the same pid (461 T153)", &head[..10])));
    let stopped = stop(&w.common, true, 5.0);
    assert_eq!(
        stopped.stdout,
        format!(
            "lane: the correctness tier's runner (pid {}) stopped at once (NOW=1)\n",
            child.id()
        )
    );
    assert!(!child.wait().unwrap().success());
    assert_eq!(holder(&w.common), None);
    assert!(!crate::locks::held_at(&lock_path(&w.common)));
}
