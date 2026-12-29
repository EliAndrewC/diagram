// The supervisor over a real child killed by a signal, and the work it reads from a real repository.

use super::*;

// A stand-in runner for the supervisor's real child. It takes the lane's lock and writes its pid and a `start` line. The first time
// it then sleeps, to be killed; the second time it writes an `idle` stop and exits.
fn fake_runner(dir: &Path) -> PathBuf {
    let exe = dir.join("fake-runner.sh");
    karo_gate_core::write_executable(
        &exe,
        "#!/bin/sh\n\
         d=\"$3/karo-lane\"; mkdir -p \"$d\"\n\
         again=; [ -e \"$0.ran\" ] && again=1; touch \"$0.ran\"\n\
         exec 9<>\"$d/lane.lock\"; flock -w 1 9 || exit 0\n\
         echo $$ > \"$d/lane.lock\"\n\
         echo \"{\\\"utc\\\":\\\"2026-12-13T10:00:00Z\\\",\\\"event\\\":\\\"start\\\",\\\"pid\\\":$$}\" >> \"$d/lane.jsonl\"\n\
         if [ -n \"$again\" ]; then\n\
           echo \"{\\\"utc\\\":\\\"2026-12-13T10:00:01Z\\\",\\\"event\\\":\\\"stop\\\",\\\"pid\\\":$$,\\\"why\\\":\\\"idle\\\"}\" >> \"$d/lane.jsonl\"; exit 0\n\
         fi\n\
         exec sleep 60\n",
    );
    exe
}

// Asserts DEAD_RUNNER_RESTARTS_ITSELF.restarted_with_work_waiting.
#[test]
fn sc_007_a_real_runner_killed_with_no_session_and_no_hand_in_is_started_again() {
    let dir = repo("supervise-real");
    let common = dir.path().join(".git");
    let exe = fake_runner(dir.path());
    put(
        &common,
        "batch",
        &json!({"batch": "lane-1", "changes": ["abc"]}),
    );
    let env = |k: &str| (k == "LANE_DEAD_GRACE_S").then(|| "0.2".to_owned());
    let (c, e) = (common.clone(), exe.clone());
    let sup = std::thread::spawn(move || supervise_cli(Which::Lane, &e, &c, &env));
    let first =
        wait_for(|| crate::locks::holder(&common)).expect("the first runner holds its lock");
    assert!(held(&common, Which::Lane));
    assert_eq!(holder(&common, Which::Lane), Some(std::process::id()));
    let killed = Instant::now();
    crate::dispatch::builder::signal(
        &[crate::dispatch::builder::Target::Group(first)],
        crate::dispatch::builder::SIGKILL,
    );
    let done = sup.join().unwrap();
    assert_eq!(
        (done.code, done.stdout.as_str()),
        (
            0,
            "lane: the lane's runner's supervisor ended (it stopped by design (idle))\n"
        )
    );
    // It was restarted within `restart-s`, and its one `restart` line names the pid that was killed.
    assert!(killed.elapsed() < Duration::from_secs(300));
    let restarts = events(&common, RESTART);
    assert_eq!(restarts.len(), 1);
    assert_eq!(restarts[0]["died"].as_u64(), Some(u64::from(first)));
    assert_eq!(events(&common, "start").len(), 2);
    assert!(!held(&common, Which::Lane));
}

// A hand-in waiting or `develop` ahead of `origin/main` is work for the lane's runner too, and a change on `staging` not promoted
// to `develop` is work for the tier's.
// Asserts DEAD_RUNNER_RESTARTS_ITSELF.restarted_with_work_waiting.
#[test]
fn the_lane_s_work_is_a_waiting_hand_in_or_develop_ahead_and_the_tier_s_staging_ahead() {
    use karo_gate_core::ci::fixtures::git;
    // Real git: `lane_work` counts `develop`'s commits by a `rev-list` that the described repository does not answer.
    let dir = karo_gate_core::ci::fixtures::repo("supervise-work-ahead");
    let common = dir.path().join(".git");
    git(
        dir.path(),
        &["commit", "-q", "--allow-empty", "-m", "the base"],
    );
    let base = git(dir.path(), &["rev-parse", "HEAD"]);
    git(
        dir.path(),
        &["update-ref", "refs/remotes/origin/main", &base],
    );
    git(dir.path(), &["update-ref", "refs/heads/develop", &base]);
    git(dir.path(), &["update-ref", "refs/heads/staging", &base]);
    // `develop` is at `origin/main` and `staging` at `develop`: nothing waits.
    assert_eq!(lane_work(&common), None);
    assert_eq!(check_work(&common), None);
    git(
        dir.path(),
        &["commit", "-q", "--allow-empty", "-m", "486 T12: one"],
    );
    let one = git(dir.path(), &["rev-parse", "HEAD"]);
    git(dir.path(), &["update-ref", "refs/heads/develop", &one]);
    git(dir.path(), &["update-ref", "refs/heads/staging", &one]);
    assert_eq!(
        lane_work(&common),
        Some("develop 1 commit(s) ahead of origin/main".to_owned())
    );
    git(
        dir.path(),
        &["commit", "-q", "--allow-empty", "-m", "486 T12: two"],
    );
    let two = git(dir.path(), &["rev-parse", "HEAD"]);
    git(dir.path(), &["update-ref", "refs/heads/staging", &two]);
    assert_eq!(
        check_work(&common),
        Some("1 change(s) on staging not promoted".to_owned())
    );
    // A hand-in waits on the lane, told by its done ref and its line in the pool's log.
    git(dir.path(), &["update-ref", "refs/karo/done/486-T12", &two]);
    let done = json!({"event": "done", "handed_in": true, "detail": "486 T12", "commit": two, "utc": "2026-12-14T04:00:00Z"});
    std::fs::write(common.join("builder-pool.log"), format!("{done}\n")).unwrap();
    assert_eq!(lane_work(&common), Some("1 hand-in(s) waiting".to_owned()));
}
