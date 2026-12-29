// The status line's redraw shows the line kept and waits for one to be made only where it has none to show (`segment/kept.rs`): a
// fresh line is shown with no refresh, an older one with a refresh started, none past `STALE`, and the refresh makes the line
// under its lock.

use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use karo_gate_core::ci::fixtures::{put, scratch};

use super::segment;
use crate::asks::tests::{repo, Told};
use crate::lane::tests::ask;
use crate::segment::kept;

const NO_EXE: &str = "/no/such/karo-gate";

// The kept line's file under the fixture's clone.
fn kept_file(root: &Path) -> std::path::PathBuf {
    kept::file(&root.join(".git"))
}

// The line kept as `text`, `age` old.
fn keep(root: &Path, text: &str, age: Duration) {
    put(root, ".git/karo-lane/segment.txt", text);
    std::fs::File::options()
        .write(true)
        .open(kept_file(root))
        .unwrap()
        .set_modified(SystemTime::now() - age)
        .unwrap();
}

// A stand-in for this binary: its refresh writes `line` as the kept line, adds a line to `ran`, one a run, and lays `refreshed` last. A wait
// is for `refreshed`, never `ran`: the shell makes `ran` before it writes the line there, so a reader can find it empty.
fn refresher(dir: &Path, root: &Path, line: &str) -> std::path::PathBuf {
    let exe = dir.join("karo-gate");
    let kept = kept_file(root);
    std::fs::create_dir_all(kept.parent().unwrap()).unwrap();
    karo_gate_core::write_executable(
        &exe,
        &format!(
            "#!/bin/sh\n[ \"$*\" = 'lane segment --refresh' ] || exit 9\nprintf '{line}\\n' > '{0}'\necho ran >> '{1}/ran'\ntouch '{1}/refreshed'\n",
            kept.display(),
            dir.display()
        ),
    );
    exe
}

// A stand-in refresh that runs until [`ended`] stops it, or its test is gone.
fn slow(dir: &Path) -> std::path::PathBuf {
    let exe = dir.join("slow");
    let d = dir.display();
    let stands = karo_base::poll::stands(dir);
    karo_gate_core::write_executable(
        &exe,
        &format!("#!/bin/sh\nwhile [ ! -e '{d}/stop' ] && {stands}; do sleep 0.05; done\ntouch '{d}/gone'\n"),
    );
    exe
}

// The [`slow`] stand-in under `dir` stopped and gone.
fn ended(dir: &Path) {
    std::fs::write(dir.join("stop"), "").unwrap();
    assert!(appears(&dir.join("gone")));
}

// Whether `mark` stands within 20 s. It asks by `poll::until`, so that every line is covered whatever the timing.
fn appears(mark: &Path) -> bool {
    karo_base::poll::until(Duration::from_secs(20), Duration::from_millis(20), || {
        mark.exists()
    })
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

// Asserts STATUS_SEGMENT_KEPT.kept_line_shown.
// Asserts STATUS_SEGMENT_KEPT.refresh_beside.
#[test]
fn a_fresh_line_is_shown_with_no_refresh_and_an_older_one_at_once_with_one_beside_it() {
    let dir = repo("lane-segment-kept-older");
    let root = dir.path();
    let bin = scratch("lane-segment-kept-older-bin");
    let exe = refresher(bin.path(), root, "new");
    keep(root, "old\n", Duration::ZERO);
    assert_eq!(kept::cached(root, &exe, Instant::now()).stdout, "old\n");
    // the lane's own verb, its binary absent: the kept line all the same
    assert_eq!(ask(&["segment", "--cached"], root).stdout, "old\n");
    keep(root, "old\n", Duration::from_secs(30));
    assert_eq!(kept::cached(root, &exe, Instant::now()).stdout, "old\n");
    assert!(appears(&bin.path().join("refreshed")));
    assert_eq!(std::fs::read_to_string(kept_file(root)).unwrap(), "new\n");
    // the older line's refresh alone: a fresh one's, started before it, would have left its own line here
    assert_eq!(
        std::fs::read_to_string(bin.path().join("ran")).unwrap(),
        "ran\n"
    );
}

// Asserts STATUS_SEGMENT_KEPT.waits_when_empty.
// Asserts STATUS_SEGMENT_KEPT.stale_not_shown.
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
    assert_eq!(
        kept::shown(
            &kept_file(root),
            root,
            &slow(bin.path()),
            Instant::now(),
            Duration::from_millis(50)
        ),
        ""
    );
    ended(bin.path());
}

// Asserts STATUS_SEGMENT_KEPT.refresh_beside.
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
    // the line, then the second it was made, which the script reads the line's age from
    let (line, at) = made.split_once('\n').unwrap();
    assert_eq!(format!("{line}\n"), ask(&["segment"], root).stdout);
    assert!(format!("{line}\n").ends_with(&segment(root)));
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    let age = now.unwrap().as_secs() - at.trim_end().parse::<u64>().unwrap();
    assert!(age < 600, "{made}");
    // the time is never shown
    assert_eq!(
        ask(&["segment", "--cached"], root).stdout,
        format!("{line}\n")
    );
    std::fs::remove_file(kept_file(root)).unwrap();
    let lock = root.join(".git/karo-lane").join(kept::LOCK);
    let _held = karo_os::tool::flock_within(&lock, 5.0).unwrap().unwrap();
    assert_eq!(
        kept::made(&root.join(".git"), root, &Told(root)),
        kept::Made::Locked
    );
    assert!(!kept_file(root).exists());
}

// The blank log's lines under the fixture's clone, each without its time.
fn blanks(root: &Path) -> Vec<String> {
    std::fs::read_to_string(kept::blank_log(&kept_file(root)))
        .unwrap_or_default()
        .lines()
        .map(|l| l.split_once(' ').map_or(l, |(_, cause)| cause).to_owned())
        .collect()
}

// A cause line with the kept line's age put back to the 600 s it was kept at, once that age is at least 600 s and under 660 s.
// The age runs on the wall clock from `keep`, so a loaded machine reads a few seconds more.
fn aged(line: &str) -> String {
    let Some(rest) = line.strip_prefix("the line kept is ") else {
        return line.to_owned();
    };
    let (n, tail) = rest.split_once(" s old").unwrap();
    let n: u64 = n.parse().unwrap();
    assert!((600..660).contains(&n), "{line}");
    format!("the line kept is 600 s old{tail}")
}

// Asserts STATUS_SEGMENT_KEPT.blank_logged.
#[test]
fn a_blank_redraw_logs_its_cause_beside_the_kept_line() {
    // without this log a blank segment leaves no cause anywhere: `usage_cap.py` sees only an empty answer
    let dir = repo("lane-segment-kept-blank");
    let root = dir.path();
    let bin = scratch("lane-segment-kept-blank-bin");
    let wait = Duration::from_millis(50);
    let blank = |exe: &Path| kept::shown(&kept_file(root), root, exe, Instant::now(), wait);
    // nothing kept, no refresh can start
    assert_eq!(blank(Path::new(NO_EXE)), "");
    // a line past STALE, a refresh still running at the wait's end
    keep(root, "ancient\n", Duration::from_secs(600));
    assert_eq!(blank(&slow(bin.path())), "");
    ended(bin.path());
    // refreshes that end with no line kept: another holds the lock, the line not written, a panic
    for (end, said) in [
        ("exit 3", "another refresh holds the lock (exit 3)"),
        ("exit 4", "the line could not be written (exit 4)"),
        ("exit 101", ": exit 101"),
        ("exit 0", ": exit 0"),
        ("kill -9 $$", "killed by signal 9"),
    ] {
        let exe = bin.path().join(format!("ends-{}", end.len()));
        karo_gate_core::write_executable(&exe, &format!("#!/bin/sh\n{end}\n"));
        assert_eq!(
            kept::shown(
                &kept_file(root),
                root,
                &exe,
                Instant::now(),
                Duration::from_secs(20)
            ),
            ""
        );
        assert!(blanks(root).last().unwrap().contains(said), "{said}");
    }
    let got: Vec<String> = blanks(root).iter().map(|l| aged(l)).collect();
    assert_eq!(got.len(), 7);
    assert!(
        got[0].starts_with("no line kept; its refresh did not start: "),
        "{}",
        got[0]
    );
    assert!(
        got[1].starts_with(
            "the line kept is 600 s old (past 120 s); its refresh still running after "
        ),
        "{}",
        got[1]
    );
    assert!(got[1].ends_with(" ms"), "{}", got[1]);
    assert_eq!(got[2], "the line kept is 600 s old (past 120 s); its refresh ended with no line kept: another refresh holds the lock (exit 3)");
    // a shown line logs nothing
    keep(root, "now\n", Duration::ZERO);
    assert_eq!(blank(Path::new(NO_EXE)), "now\n");
    assert_eq!(blanks(root).len(), 7);
}

// Asserts STATUS_SEGMENT_KEPT.blank_logged.
#[test]
fn the_blank_log_is_rolled_over_past_its_bound() {
    let dir = repo("lane-segment-kept-blank-roll");
    let root = dir.path();
    let log = kept::blank_log(&kept_file(root));
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    std::fs::write(
        &log,
        "x".repeat(usize::try_from(kept::BLANK_LOG_BOUND).unwrap() + 1),
    )
    .unwrap();
    assert_eq!(
        kept::shown(
            &kept_file(root),
            root,
            Path::new(NO_EXE),
            Instant::now(),
            Duration::ZERO
        ),
        ""
    );
    assert_eq!(blanks(root).len(), 1);
    assert!(log.with_extension("log.old").exists());
}

// Asserts STATUS_SEGMENT_KEPT.blank_logged.
#[test]
fn the_refresh_says_by_its_exit_why_it_kept_no_line() {
    let dir = repo("lane-segment-kept-refresh-exit");
    let root = dir.path();
    let common = root.join(".git");
    let lock = common.join("karo-lane").join(kept::LOCK);
    // the kept line's place a directory: the rename fails, its draft removed
    std::fs::create_dir_all(kept_file(root).join("in-the-way")).unwrap();
    assert_eq!(ask(&["segment", "--refresh"], root).code, 4);
    let left = std::fs::read_dir(common.join("karo-lane")).unwrap().count();
    assert_eq!(left, 2, "the lock and the kept line's place alone");
    let _held = karo_os::tool::flock_within(&lock, 5.0).unwrap().unwrap();
    assert_eq!(ask(&["segment", "--refresh"], root).code, 3);
}
