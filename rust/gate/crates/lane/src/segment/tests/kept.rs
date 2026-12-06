//! 470 T162: the status line's redraw shows the line kept and never waits for one made (`segment/kept.rs`) - a fresh line shown with
//! no refresh, an older one shown with a refresh started, none past `STALE`, and the refresh making the line under its lock.

use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use l7r_gate_core::ci::fixtures::{put, repo, scratch};

use super::segment;
use crate::lane::tests::ask;
use crate::segment::kept;

const NO_EXE: &str = "/no/such/l7r-gate";

/// The kept line's file under the fixture's clone.
fn kept_file(root: &Path) -> std::path::PathBuf {
    kept::file(&root.join(".git"))
}

/// The line kept as `text`, `age` old.
fn keep(root: &Path, text: &str, age: Duration) {
    put(root, ".git/l7r-lane/segment.txt", text);
    std::fs::File::options()
        .write(true)
        .open(kept_file(root))
        .unwrap()
        .set_modified(SystemTime::now() - age)
        .unwrap();
}

/// A stand-in for this binary: its refresh writes `line` as the kept line and leaves a mark it ran.
fn refresher(dir: &Path, root: &Path, line: &str) -> std::path::PathBuf {
    let exe = dir.join("l7r-gate");
    let kept = kept_file(root);
    std::fs::create_dir_all(kept.parent().unwrap()).unwrap();
    l7r_gate_core::write_executable(
        &exe,
        &format!(
            "#!/bin/sh\n[ \"$*\" = 'lane segment --refresh' ] || exit 9\nprintf '{line}\\n' > '{}'\ntouch '{}/ran'\n",
            kept.display(),
            dir.display()
        ),
    );
    exe
}

/// Whether `mark` stands within 20 s.
fn appears(mark: &Path) -> bool {
    let until = Instant::now() + Duration::from_secs(20);
    while Instant::now() < until {
        if mark.exists() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

#[test]
fn outside_a_repository_neither_the_redraw_nor_the_refresh_says_anything() {
    let dir = scratch("lane-segment-kept-nowhere");
    for verb in ["--cached", "--refresh"] {
        let said = ask(&["segment", verb], dir.path());
        assert_eq!(
            (said.code, said.stdout.as_str(), said.stderr.as_str()),
            (0, "", "")
        );
    }
}

#[test]
fn a_fresh_line_is_shown_and_no_refresh_started() {
    let dir = repo("lane-segment-kept-fresh");
    let root = dir.path();
    let bin = scratch("lane-segment-kept-fresh-bin");
    let exe = refresher(bin.path(), root, "new");
    keep(root, "old\n", Duration::ZERO);
    let said = kept::cached(root, &exe, Instant::now());
    assert_eq!(said.stdout, "old\n");
    std::thread::sleep(Duration::from_millis(300));
    assert!(!bin.path().join("ran").exists());
    // the lane's own verb, its binary absent: the kept line all the same
    assert_eq!(ask(&["segment", "--cached"], root).stdout, "old\n");
}

#[test]
fn an_older_line_is_shown_at_once_and_a_refresh_started_beside_it() {
    let dir = repo("lane-segment-kept-older");
    let root = dir.path();
    let bin = scratch("lane-segment-kept-older-bin");
    let exe = refresher(bin.path(), root, "new");
    keep(root, "old\n", Duration::from_secs(30));
    assert_eq!(kept::cached(root, &exe, Instant::now()).stdout, "old\n");
    assert!(appears(&bin.path().join("ran")));
    assert_eq!(std::fs::read_to_string(kept_file(root)).unwrap(), "new\n");
}

#[test]
fn with_no_line_to_show_the_redraw_waits_for_its_refresh_and_past_stale_shows_none_without_one() {
    let dir = repo("lane-segment-kept-none");
    let root = dir.path();
    let bin = scratch("lane-segment-kept-none-bin");
    let exe = refresher(bin.path(), root, "made");
    let long = Duration::from_secs(20);
    // nothing kept: its refresh's line, where it ends in the wait
    assert_eq!(
        kept::shown(&kept_file(root), root, &exe, Instant::now(), long),
        "made\n"
    );
    // a line past STALE is never shown: none where no refresh can start, the new one where it ends in time
    keep(root, "ancient\n", Duration::from_secs(600));
    assert_eq!(
        kept::shown(
            &kept_file(root),
            root,
            Path::new(NO_EXE),
            Instant::now(),
            long
        ),
        ""
    );
    assert_eq!(
        kept::shown(&kept_file(root), root, &exe, Instant::now(), long),
        "made\n"
    );
    // a refresh that never ends in the wait: nothing
    keep(root, "ancient\n", Duration::from_secs(600));
    let slow = bin.path().join("slow");
    l7r_gate_core::write_executable(&slow, "#!/bin/sh\nexec sleep 2\n");
    assert_eq!(
        kept::shown(
            &kept_file(root),
            root,
            &slow,
            Instant::now(),
            Duration::from_millis(50)
        ),
        ""
    );
}

#[test]
fn the_refresh_keeps_the_line_as_made_and_makes_none_while_another_holds_its_lock() {
    let dir = repo("lane-segment-kept-refresh");
    let root = dir.path();
    let said = ask(&["segment", "--refresh"], root);
    assert_eq!(
        (said.code, said.stdout.as_str(), said.stderr.as_str()),
        (0, "", "")
    );
    let made = std::fs::read_to_string(kept_file(root)).unwrap();
    assert_eq!(made, ask(&["segment"], root).stdout);
    assert!(made.ends_with(&segment(root)));
    std::fs::remove_file(kept_file(root)).unwrap();
    let lock = root.join(".git/l7r-lane").join(kept::LOCK);
    let _held = l7r_shared::tool::flock_within(&lock, 5.0).unwrap().unwrap();
    assert!(!kept::made(&root.join(".git"), root));
    assert!(!kept_file(root).exists());
}
