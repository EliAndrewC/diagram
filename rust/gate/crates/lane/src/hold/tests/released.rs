// The release over a repository held in memory, where a queued hand-in is what waits.

use std::cell::Cell;
use std::path::Path;

use karo_gate_core::ci::fixtures::{git, held_repo as repo};
use karo_gate_core::Reply;
use serde_json::json;

use super::super::release;
use super::{placed, waiting};

// A hand-in of `sha` on the pool's log with its done ref, as `make builder-done` leaves one.
fn hand_in(root: &Path, sha: &str) {
    git(root, &["update-ref", "refs/karo/done/461-T12", sha]);
    let done = json!({"event": "done", "handed_in": true, "detail": "461 T12", "commit": sha, "utc": "2026-11-28T19:05:00Z"});
    std::fs::write(root.join(".git/builder-pool.log"), format!("{done}\n")).unwrap();
}

// Asserts LANE_HOLD_RELEASED.release_starts_runner.
// A hand-in waits by its done ref and by what `origin/main` holds, both asked of `git`.
#[test]
fn a_release_starts_the_runner_where_a_hand_in_or_an_open_batch_waits_from_phase_2_s_base() {
    let dir = repo("lane-hold-release");
    let root = dir.path();
    let common = root.join(".git");
    // a commit `origin/main` does not hold: one it holds has landed and waits for nothing
    git(
        root,
        &["commit", "-q", "--allow-empty", "-m", "461 T12: one"],
    );
    let sha = git(root, &["rev-parse", "HEAD"]);
    let calls = Cell::new(0);
    let start = || {
        calls.set(calls.get() + 1);
        Reply {
            stdout: "lane: the runner started (pid 7)\n".to_owned(),
            stderr: "said\n".to_owned(),
            code: 3,
        }
    };
    // nothing queued: the release starts nothing
    placed(&common);
    let quiet = release(&common, &start);
    assert_eq!((quiet.code, calls.get()), (0, 0));
    assert!(quiet
        .stdout
        .ends_with("lane: no runner started: nothing waits for one\n"));
    // a hand-in queued under the hold: the release starts the runner, whose reply and exit are its own
    hand_in(root, &sha);
    placed(&common);
    let served = release(&common, &start);
    assert_eq!(
        (served.code, served.stderr.as_str(), calls.get()),
        (3, "said\n", 1)
    );
    assert!(served.stdout.starts_with("lane: released (held "));
    assert!(served
        .stdout
        .ends_with("lane: the runner started (pid 7)\n"));
    // an open batch with no hand-in waiting: started too
    git(root, &["update-ref", "-d", "refs/karo/done/461-T12"]);
    std::fs::remove_file(common.join("builder-pool.log")).unwrap();
    waiting(&common);
    placed(&common);
    assert_eq!(release(&common, &start).code, 3);
    assert_eq!(calls.get(), 2);
}
