use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

use super::{beside_binary, TempDir};

#[test]
fn a_new_directory_is_named_by_its_tag_and_this_process() {
    let dir = TempDir::new("tempdir-name");
    let name = dir
        .path()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    assert!(name.starts_with(&format!("l7r-tempdir-name-p{}-", std::process::id())));
    assert!(dir.is_dir());
    assert_eq!(AsRef::<Path>::as_ref(&dir), dir.path());
    assert!(format!("{dir:?}").contains("tempdir-name"));
}

// The whole temp directory is listed once a process, whatever the number of `TempDir`s and tags (feature 451 T370: one listing a
// call was 14 to 16 ms under a `/tmp` of 5,443 entries, 509 of them in a run of the guard crate's tests).
#[test]
fn the_temp_directory_is_listed_once_a_process() {
    let made = [
        TempDir::new("tempdir-once"),
        TempDir::new("tempdir-once-b"),
        TempDir::new("tempdir-once"),
    ];
    assert!(made.iter().all(|d| d.is_dir()));
    let listings = super::SWEEPS.load(std::sync::atomic::Ordering::Relaxed);
    assert_eq!(listings, 1);
}

// A process stopped by a signal leaves its directories (no `Drop` runs): the next process's sweep removes those of a gone pid,
// whatever their tag (feature 451 T370), and keeps a live process's, a file, a name not of the form, a hook suite's directory and a
// directory the checks left before T101.
#[test]
fn a_gone_process_s_directories_go_with_the_next_process_of_any_tag() {
    use super::sweep_dead;
    let parent = TempDir::new("tempdir-sweep");
    let proc = TempDir::new("tempdir-sweep-proc");
    std::fs::create_dir_all(proc.join("77")).unwrap();
    let hours_ago = SystemTime::now() - Duration::from_secs(4 * 3600);
    let make = |n: &str| {
        std::fs::create_dir_all(parent.join(n).join("inside")).unwrap();
        File::open(parent.join(n))
            .unwrap()
            .set_modified(hours_ago)
            .unwrap();
    };
    std::fs::create_dir_all(parent.join("l7r-t-p99999993-0")).unwrap(); // gone, but changed within the hours: kept
    make("l7r-t-p99999991-0"); // gone: removed
    make("l7r-t-p77-3"); // live: kept
    make("l7r-u-p99999991-0"); // another tag, gone: removed
    make("l7r-gate-ci-stop-handler-p99999991-71"); // a tag with hyphens, gone: removed
    make("l7r-a-p5-p99999991-2"); // a tag that ends as a pid would, gone: removed
    make("l7r-a-p5-p77-2"); // the same tag, live: kept
    make("l7r-t-99999991-0"); // the form before T101, the GM's pile: kept
    make("l7r-gate-check-p5-99999991-0"); // that form under a tag ending `-p5`: kept
    make("l7r-gate-check-99999991-0-name"); // that form with its name: kept
    make("l7r-hooks-suite-x-hooks.sh-p99999991.AbCdEf"); // a hook suite's directory, its runner's to remove: kept
    make("l7r-p99999991-0"); // no tag: kept
    make("l7r-test-scratch"); // what a test process shares: kept
    make("other-t-p99999991-0"); // not the helper's: kept
    make("l7r-t-px-0"); // not a pid: kept
    make("l7r-t-p99999991-x"); // not a sequence: kept
    make("l7r-t-p99999991"); // no sequence: kept
    std::fs::write(parent.join("l7r-t-p99999992-0"), "a file").unwrap(); // kept
    let three_hours_ago = SystemTime::now() - Duration::from_secs(3 * 3600);
    sweep_dead(&parent, &proc, three_hours_ago);
    let mut left: Vec<String> = std::fs::read_dir(&*parent)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    left.sort();
    assert_eq!(
        left,
        [
            "l7r-a-p5-p77-2",
            "l7r-gate-check-99999991-0-name",
            "l7r-gate-check-p5-99999991-0",
            "l7r-hooks-suite-x-hooks.sh-p99999991.AbCdEf",
            "l7r-p99999991-0",
            "l7r-t-99999991-0",
            "l7r-t-p77-3",
            "l7r-t-p99999991",
            "l7r-t-p99999991-x",
            "l7r-t-p99999992-0",
            "l7r-t-p99999993-0",
            "l7r-t-px-0",
            "l7r-test-scratch",
            "other-t-p99999991-0"
        ]
    );
    sweep_dead(&parent.join("missing"), &proc, three_hours_ago);
}

// The step a signaled test process runs before its exit: the signal's number beside its note.
fn note_the_signal(signum: i32) {
    if let Some(note) = std::env::var_os("L7R_TEMPDIR_SIGNALED") {
        let _ = std::fs::write(
            format!("{}.before", Path::new(&note).display()),
            signum.to_string(),
        );
    }
}

// INT and TERM end a process through its handler, which removes every `TempDir` it holds and exits as the signal would (128 + its
// number): this test runs itself as that process, which makes one and waits to be stopped.
#[test]
fn an_int_or_a_term_removes_the_process_s_directories() {
    if let Some(note) = std::env::var_os("L7R_TEMPDIR_SIGNALED") {
        super::before_exit(note_the_signal);
        let dir = TempDir::new("tempdir-signaled");
        let kept = TempDir::new("tempdir-signaled-kept").keep();
        std::fs::write(note, format!("{}\n{}", dir.display(), kept.display())).unwrap();
        // it waits for its signal only while its parent lives: a parent killed or panicked before it sent one would otherwise leave
        // it looping for good (469 T03); its return drops `dir`
        let parent = std::env::var("L7R_TEMPDIR_PARENT")
            .ok()
            .and_then(|p| p.parse().ok());
        while parent == Some(std::os::unix::process::parent_id()) {
            std::thread::sleep(Duration::from_millis(20));
        }
        return;
    }
    // a process started with INT ignored (a background job's) passes that on, and an ignored INT stays ignored: then only TERM is sent
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let ignored = status
        .lines()
        .find_map(|l| l.strip_prefix("SigIgn:"))
        .and_then(|m| u64::from_str_radix(m.trim(), 16).ok())
        .unwrap();
    let all = [("TERM", 15), ("INT", 2)];
    let sent_ints = usize::from(ignored & 2 == 0);
    for &(name, number) in &all[..=sent_ints] {
        let note_dir = TempDir::new("tempdir-signal-note");
        let note = note_dir.join("note");
        let mut child = Reaped(
            Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "tempdir::tests::an_int_or_a_term_removes_the_process_s_directories",
                ])
                .env("L7R_TEMPDIR_SIGNALED", &note)
                .env("L7R_TEMPDIR_PARENT", std::process::id().to_string())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        );
        // polled every 2 ms, the ceiling still 10 s: at 25 ms the two children's four waits rounded up to 0.1 s against FR-008's tenth
        // of a second (feature 449 T167)
        let said = (0..5000)
            .find_map(|_| {
                std::thread::sleep(Duration::from_millis(2));
                std::fs::read_to_string(&note)
                    .ok()
                    .filter(|t| t.contains('\n'))
            })
            .unwrap();
        let (held, kept) = said.split_once('\n').unwrap();
        assert!(Path::new(held).is_dir(), "{name}");
        let before = note_dir.join("note.before");
        let sent = Command::new("kill")
            .args([format!("-{name}"), child.0.id().to_string()])
            .status()
            .unwrap();
        assert!(sent.success());
        // the ending's ceiling 30 s: under the lane's coverage run at load 20 the instrumented child outlived 10 s (lane-570, r607)
        let ended = (0..15000).find_map(|_| {
            std::thread::sleep(Duration::from_millis(2));
            child.0.try_wait().unwrap()
        });
        assert_eq!(ended.and_then(|s| s.code()), Some(128 + number), "{name}");
        assert!(!Path::new(held).exists(), "{name}: held, removed");
        // the process's own step ran first, with the signal's number (feature 449 T121)
        assert_eq!(
            std::fs::read_to_string(&before).ok(),
            Some(number.to_string())
        );
        // one kept is no longer the process's to remove
        assert!(Path::new(kept).is_dir(), "{name}: the kept one stays");
        std::fs::remove_dir_all(kept).unwrap();
    }
}

// A child killed and reaped when it goes, so a test that panics or returns early leaves no process of its own behind; one already
// reaped is not signaled again, its pid perhaps another's by then.
struct Reaped(std::process::Child);

impl Drop for Reaped {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

// A pid not this process's child killed (KILL) when it goes, unless it has ended first.
struct KillOnDrop(u32);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        if has_ended(self.0) {
            return;
        }
        let _ = Command::new("kill")
            .args(["-KILL", &self.0.to_string()])
            .stderr(Stdio::null())
            .status();
    }
}

// Whether a pid has ended: gone, or a zombie its new parent has yet to reap.
fn has_ended(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat"))
        .ok()
        .is_none_or(|s| s.rsplit_once(") ").is_some_and(|(_, r)| r.starts_with('Z')))
}

// THE WAITING CHILD ENDS WITH ITS PARENT (feature 469 T03): a test process of this crate killed while the signal test's child
// waited left that child looping for good - pid 3826180, alive 66 minutes on 2026-11-26, its parent reparented to 1 - since only
// the parent ever stops it. Here its parent is a shell, killed once the child is waiting; the child must end on its own.
#[test]
fn a_waiting_child_ends_with_its_parent() {
    let note_dir = TempDir::new("tempdir-orphan-note");
    let note = note_dir.join("note");
    let mut shell = Reaped(Command::new("sh")
        .args([
            "-c",
            "L7R_TEMPDIR_PARENT=$$ \"$0\" --exact tempdir::tests::an_int_or_a_term_removes_the_process_s_directories \
             >/dev/null 2>&1 & echo $!; read _",
        ])
        .arg(std::env::current_exe().unwrap())
        .env("L7R_TEMPDIR_SIGNALED", &note)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap());
    let mut line = String::new();
    std::io::BufRead::read_line(
        &mut std::io::BufReader::new(shell.0.stdout.take().unwrap()),
        &mut line,
    )
    .unwrap();
    let pid: u32 = line.trim().parse().unwrap();
    let _child = KillOnDrop(pid);
    let said = (0..5000).find_map(|_| {
        std::thread::sleep(Duration::from_millis(2));
        std::fs::read_to_string(&note)
            .ok()
            .filter(|t| t.contains('\n'))
    });
    let (held, kept) = said.as_deref().unwrap().split_once('\n').unwrap();
    std::fs::remove_dir_all(kept).unwrap();
    shell.0.kill().unwrap();
    shell.0.wait().unwrap();
    // polled every 2 ms, the ceiling 30 s: the child's exit under a coverage build on a loaded machine (its profile written at exit)
    // outlasted 5 s (lane-531, 2026-12-16), and a child that never ends still fails here
    let ended = (0..15_000).any(|_| {
        std::thread::sleep(Duration::from_millis(2));
        has_ended(pid)
    });
    assert!(ended, "the child {pid} outlived its killed parent by 30 s");
    // it ended through its own return, so its directory went with it
    assert!(!Path::new(held).exists());
}

#[test]
fn two_of_one_tag_are_two_directories() {
    let (a, b) = (TempDir::new("tempdir-two"), TempDir::new("tempdir-two"));
    assert_ne!(a.path(), b.path());
}

#[test]
fn it_is_gone_when_dropped_with_what_it_holds() {
    let dir = TempDir::new("tempdir-drop");
    std::fs::create_dir_all(dir.join("a/b")).unwrap();
    std::fs::write(dir.join("a/b/c"), "x").unwrap();
    let at: PathBuf = dir.to_path_buf();
    drop(dir);
    assert!(!at.exists());
}

#[test]
fn it_is_gone_after_a_panic_inside_catch_unwind() {
    let at = std::sync::Mutex::new(None::<PathBuf>);
    let result = std::panic::catch_unwind(|| {
        let dir = TempDir::new("tempdir-panic");
        std::fs::write(dir.join("f"), "x").unwrap();
        *at.lock().unwrap() = Some(dir.to_path_buf());
        panic!("a failing test");
    });
    assert!(result.is_err());
    let at = at.lock().unwrap().clone().unwrap();
    assert!(!at.exists());
}

#[test]
fn a_kept_directory_outlives_it() {
    let at = TempDir::new("tempdir-keep").keep();
    assert!(at.is_dir());
    std::fs::remove_dir_all(&at).unwrap();
    assert!(!Path::new(&at).exists());
}

#[test]
fn a_held_value_keeps_its_directory_until_it_goes() {
    let dir = TempDir::new("tempdir-held");
    let root = dir.to_path_buf();
    let inner = dir.join("a");
    let held = dir.hold(inner.clone());
    std::fs::create_dir_all(&*held).unwrap();
    assert_eq!(AsRef::<Path>::as_ref(&held), inner.as_path());
    assert!(format!("{held:?}").contains("tempdir-held"));
    drop(held);
    assert!(!root.exists());
    let mut text = TempDir::new("tempdir-text").hold("a".to_owned());
    let kept = TempDir::new("tempdir-map");
    let at = kept.to_path_buf();
    let mapped = kept.hold(1).map(|n| n + 1);
    assert!(*mapped == 2 && at.is_dir());
    drop(mapped);
    assert!(!at.exists());
    let named = TempDir::new("tempdir-json");
    assert_eq!(serde_json::json!({"d": named, "t": text})["t"], "a");
    assert_eq!(std::path::Path::new(&text), Path::new("a"));
    assert_eq!(std::path::Path::new(&named), named.path());
    text.push('b');
    assert_eq!(format!("{text}"), "ab");
}

#[test]
fn a_directory_beside_the_binary_is_emptied_for_each_process() {
    let dir = beside_binary("tempdir-beside");
    std::fs::write(dir.join("old"), "x").unwrap();
    let again = beside_binary("tempdir-beside");
    assert_eq!(dir, again);
    assert!(again.is_dir() && !again.join("old").exists());
    // under the temp directory, which `make rust-test` makes the run's own and removes whole when the run ends
    // the process's own (464 T48)
    let own = format!(
        "l7r-test-scratch/l7r-tempdir-beside-p{}-0",
        std::process::id()
    );
    assert_eq!(again, std::env::temp_dir().join(own));
    std::fs::remove_dir_all(&again).unwrap();
}

// THE HELPER'S OWN SUBDIRECTORY (feature 462 T371, lever B of 451 T365): a process's directories go under `<temp dir>/l7r-tmp`, and its
// sweep lists that alone - so a dead process's leftover there goes and one at the temp directory's top level is never read. Measured
// 2026-11-26: a listing of a `/tmp` of 5,443 entries was 14 to 16 ms, of a directory that never grew 0.06 ms
// (`docs/records/measurements/2026-11-26/tmp-clutter/t365-results.md`). The sweep runs once a process (T370), so a child process shows it.
#[test]
fn its_directories_and_its_sweep_stay_in_one_subdirectory() {
    if let Some(note) = std::env::var_os("L7R_TEMPDIR_SUBDIR") {
        let made = TempDir::new("tempdir-subdir").keep();
        std::fs::write(note, made.display().to_string()).unwrap();
        return;
    }
    let fixture = TempDir::new("tempdir-subdir-fixture");
    let hours_ago = SystemTime::now() - Duration::from_secs(4 * 3600);
    for gone in ["l7r-t-p99999991-0", "l7r-tmp/l7r-t-p99999991-0"] {
        std::fs::create_dir_all(fixture.join(gone)).unwrap();
        File::open(fixture.join(gone))
            .unwrap()
            .set_modified(hours_ago)
            .unwrap();
    }
    let note = fixture.join("note");
    let ran = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "tempdir::tests::its_directories_and_its_sweep_stay_in_one_subdirectory",
        ])
        .env("TMPDIR", &*fixture)
        .env("L7R_TEMPDIR_SUBDIR", &note)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(ran.success());
    let made = PathBuf::from(std::fs::read_to_string(&note).unwrap());
    assert_eq!(made.parent(), Some(fixture.join("l7r-tmp").as_path()));
    assert!(made.is_dir());
    // the top level is not listed: its leftover waits for the scratch sweep's /tmp rule (451 T374), not this one
    assert!(fixture.join("l7r-t-p99999991-0").is_dir());
    assert!(!fixture.join("l7r-tmp/l7r-t-p99999991-0").exists());
}

// The two guards' own kills: a process still running when its guard goes is killed (468 T22: reached by no test before).
#[test]
fn a_guard_kills_its_process_still_running_when_it_goes() {
    let child = Command::new("sleep").arg("30").spawn().unwrap();
    let pid = child.id();
    drop(Reaped(child));
    assert!(has_ended(pid));
    let mut other = Command::new("sleep").arg("30").spawn().unwrap();
    assert!(!has_ended(other.id()));
    drop(KillOnDrop(other.id()));
    assert!(!other.wait().unwrap().success());
}
