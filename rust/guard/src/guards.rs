// The guards, one module each, in the fixed order `lib::guards` runs them (plan D2): each ported from its shell guard by its own
// task (feature 449 T006-T049), its suite replayed against `l7r-guard --only <guard>` before its shell is deleted (D3, D4).

pub mod agent_model_hooks;
pub mod agent_prefix_hooks;
pub mod agent_stall_hooks;
pub mod archive_first_hooks;
pub mod batching_hooks;
pub mod blocked_fetch_hooks;
pub mod budget_change_hooks;
// GUARD_EDIT_OK: feature 451 T334 - adding a guard, the builder brief's
pub mod builder_brief_hooks;
// GUARD_EDIT_OK: feature 470 T06 - adding a guard, the builder confinement
pub mod builder_confine_hooks;
// GUARD_EDIT_OK: feature 451 T285 - adding a guard, the builder pool's
pub mod builder_pool_hooks;
pub mod check_bundle_hooks;
pub mod checks_hooks;
// Write an executable a test will run, the file written by a child process.
//
// A thread that forks in another test copies every open descriptor until its child execs, so a
// script this process has just written can still be open for writing in that child and running
// it fails with "Text file busy". `install` holds the only descriptor that writes the file, and
// it has exited by the time this returns.
#[cfg(test)]
pub(crate) fn write_executable(path: &std::path::Path, text: &str) {
    let draft = path.with_extension("draft");
    std::fs::write(&draft, text).unwrap();
    let done = std::process::Command::new("install")
        .args(["-m", "755"])
        .arg(&draft)
        .arg(path)
        .status();
    assert!(done.unwrap().success());
    std::fs::remove_file(&draft).unwrap();
}

// A real clone at `<base>/clone` and a linked worktree of it at `<base>/tree` (`git worktree add`, as a builder's pool tree is), both
// canonical (451 T441): the tree's `.git` is a FILE, so a guard that joins its state onto `<tree>/.git` loses it.
#[cfg(test)]
pub(crate) fn linked_worktree(base: &std::path::Path) -> (std::path::PathBuf, std::path::PathBuf) {
    let (clone, tree) = (base.join("clone"), base.join("tree"));
    std::fs::create_dir_all(&clone).unwrap();
    let git = |args: &[&std::ffi::OsStr]| {
        let done = std::process::Command::new("git")
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .output()
            .unwrap();
        assert!(done.status.success());
    };
    git(&["init".as_ref(), "-q".as_ref(), clone.as_os_str()]);
    git(&[
        "-C".as_ref(),
        clone.as_os_str(),
        "commit".as_ref(),
        "-q".as_ref(),
        "--allow-empty".as_ref(),
        "-m".as_ref(),
        "x".as_ref(),
    ]);
    git(&[
        "-C".as_ref(),
        clone.as_os_str(),
        "worktree".as_ref(),
        "add".as_ref(),
        "-q".as_ref(),
        "--detach".as_ref(),
        tree.as_os_str(),
    ]);
    (clone.canonicalize().unwrap(), tree.canonicalize().unwrap())
}

// A hang pin's deadline (451 T103's form, T113): the test `name` (its path in this crate) run again as a child with `var` set, which
// does the work and prints its answer; whether it passed within `secs`, and what it printed. A search that never ends is killed at
// the deadline and fails its test, rather than holding the run.
#[cfg(test)]
pub(crate) fn passes_in_time(name: &str, var: &str, secs: u64) -> (bool, String) {
    use std::time::{Duration, Instant};
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env(var, "1")
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(secs);
    let done = loop {
        let status = child.try_wait().unwrap();
        if status.is_some() || Instant::now() > deadline {
            break status;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let _ = child.kill();
    let out = child.wait_with_output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    (done.is_some_and(|s| s.success()), said)
}

// Every text of up to `most` of `pieces`, the empty text first: a differential test's inputs, a scan held to the pattern it replaced
// on each (451 T103's form, T113).
#[cfg(test)]
pub(crate) fn texts_of(pieces: &[&str], most: usize) -> Vec<String> {
    let mut texts = vec![String::new()];
    let mut longest = vec![String::new()];
    for _ in 0..most {
        longest = longest
            .iter()
            .flat_map(|t| pieces.iter().map(move |p| format!("{t}{p}")))
            .collect();
        texts.extend(longest.iter().cloned());
    }
    texts
}

pub mod builder_stop_hooks;
// GUARD_EDIT_OK: 489 T86 - adding a guard, a slow check asked again answered from its last output
#[cfg(test)]
mod case_tables;
pub mod claims_file_hooks;
pub mod clone_sync_hooks;
pub mod last_run_hooks;
pub use l7r_shared::guards::conflict_marker_hooks;
pub mod context_cap_hooks;
// GUARD_EDIT_OK: feature 461 T129 - adding a guard, the thin coordinator's
pub mod coordinator_hooks;
pub mod discard_hooks;
pub mod download_copy_hooks;
pub mod engine_freeze_hooks;
pub mod escalation_hooks;
pub use l7r_shared::guards::event_log_hooks;
pub use l7r_shared::guards::feature_approval_hooks;
pub mod finished_run_hooks;
pub mod gate_hooks;
pub mod gate_write_hooks;
pub mod gm_tree_hooks;
pub mod guard_file_hooks;
pub use l7r_shared::guards::house_style_hooks;
pub mod idle_tests_hooks;
pub mod ledger_hooks;
pub mod main_tree_hooks;
pub mod make_only_hooks;
pub mod measure_hooks;
pub mod new_file_hooks;
pub mod no_branch_hooks;
pub mod no_poll_hooks;
pub mod pair_hooks;
pub mod phase_source_hooks;
// GUARD_EDIT_OK: feature 451 T313 - adding a guard, the pool-idle Stop check
pub mod pool_idle_hooks;
pub mod readme_hooks;
pub mod record_edit_gate;
pub mod record_edit_hooks;
pub mod repo_safety_hooks;
pub mod research_switch_hooks;
pub mod review_round_hooks;
pub mod scratch_sweep_hooks;
pub use l7r_shared::guards::set_down_hooks;
pub mod shell_check_hooks;
pub mod source_block_hooks;
// GUARD_EDIT_OK: 467 T32 - adding a guard, the spec agents' own-paths commit
pub mod spec_commit_hooks;
pub mod stall_watchdog_hooks;
pub mod static_runs_hooks;
// GUARD_EDIT_OK: feature 470 T60 - adding a guard, the coordinator's calls per wake
pub mod wake_calls_hooks;
pub mod wakeup_hooks;
pub mod workflow_hooks;
