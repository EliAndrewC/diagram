// 501 T68: a builder is at work in a tree by a live `claude` in it, or by an in-process builder's recent event-log line carrying it.
// GUARD_EDIT_OK: feature 501 T68 - the live builders' tests

use std::time::UNIX_EPOCH;

use super::*;
use l7r_base::tempdir::TempDir;

fn epoch(utc: &str) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs_f64(l7r_base::iso::parse(utc).unwrap())
}

fn hold(tree: &str) -> Tree {
    Tree {
        tree: PathBuf::from(tree),
        feature: "491".to_owned(),
        tasks: vec!["T35".to_owned()],
        since: "2026-12-22T01:00:00Z".to_owned(),
    }
}

// A process `pid` of a fake `/proc` with arguments `cmdline`, working in `cwd`.
fn process(proc: &Path, pid: &str, cmdline: &[u8], cwd: &str) {
    let p = proc.join(pid);
    std::fs::create_dir_all(&p).unwrap();
    std::fs::write(p.join("cmdline"), cmdline).unwrap();
    std::os::unix::fs::symlink(cwd, p.join("cwd")).unwrap();
}

// Catches a compile left in a tree, or a shell whose words name `claude`, read as the builder at work there.
#[test]
fn only_a_claude_process_s_directory_is_read() {
    let dir = TempDir::new("at-work-dirs");
    let proc = dir.path();
    process(proc, "10", b"claude\0-p\0", "/t/b1");
    process(
        proc,
        "11",
        b"/home/a/.local/share/claude/versions/2.1.354\0",
        "/t/b2",
    );
    process(proc, "12", b"/usr/bin/claude\0", "/t/b3/rust");
    process(proc, "13", b"rustc\0claude\0", "/t/b4");
    process(proc, "14", b"bash\0-c\0claude -p\0", "/t/b5");
    process(proc, "15", b"", "/t/b6");
    // one gone meanwhile: its arguments read, its directory not
    std::fs::create_dir_all(proc.join("16")).unwrap();
    std::fs::write(proc.join("16/cmdline"), b"claude\0").unwrap();
    let mut found = dirs(proc);
    found.sort();
    assert_eq!(found, ["/t/b1", "/t/b2", "/t/b3/rust"].map(PathBuf::from));
    assert!(dirs(&proc.join("none")).is_empty());
}

// Catches a tree counted for a line of its task elsewhere, an old line, or a builder whose end is recorded (the four trees of 03:52Z).
#[test]
fn a_tree_is_worked_in_by_its_process_or_a_recent_line_carrying_it() {
    let dir = TempDir::new("at-work-lines");
    let common = dir.path();
    let events = common.join("l7r-events");
    std::fs::create_dir_all(&events).unwrap();
    let line = |t: &str, tree: &str| format!("{{\"t\":\"{t}\",\"tree\":\"{tree}\"}}\n");
    let text = [
        line("2026-12-22T03:55:00Z", "/t/b2"),
        line("2026-12-22T03:00:00Z", "/t/b3"),
        line("2026-12-22T03:55:00Z", "/t/b4"),
        "{\"t\":\"2026-12-22T03:55:00Z\",\"clone\":\"/t/b5\",\"task\":\"491 T35\"}\n".to_owned(),
        "{\"tree\": cut\n".to_owned(),
    ];
    std::fs::write(events.join("a.jsonl"), text.concat()).unwrap();
    std::fs::write(
        events.join("notes.txt"),
        line("2026-12-22T03:55:00Z", "/t/b5"),
    )
    .unwrap();
    let held = ["/t/b1", "/t/b2", "/t/b3", "/t/b4", "/t/b5", "/t/b11"].map(hold);
    let names = |now: &str, dirs: &[&str]| {
        let dirs: Vec<PathBuf> = dirs.iter().map(PathBuf::from).collect();
        let ended = [PathBuf::from("/t/b4")];
        at_work(common, (&dirs, epoch(now)), &held, &ended)
            .iter()
            .map(|t| t.tree.display().to_string())
            .collect::<Vec<_>>()
    };
    let now = "2026-12-22T04:00:00Z";
    // the files' own clock is the real one, past any of these times
    assert_eq!(names(now, &["/t/b1/rust"]), ["/t/b1", "/t/b2"]);
    // a process in an ended builder's tree is a builder there again
    assert_eq!(names(now, &["/t/b4"]), ["/t/b2", "/t/b4"]);
    assert_eq!(names("2026-12-22T05:00:00Z", &[]), Vec::<String>::new());
    // every tree answered by its process or its end: no log is read
    let one = [hold("/t/b1")];
    let at = (&[PathBuf::from("/t/b1")][..], epoch(now));
    assert_eq!(at_work(common, at, &one, &[]).len(), 1);
}

// Catches a long log's end read from inside a line, or a missing file read as an empty one.
#[test]
fn a_long_file_is_read_by_its_end_from_a_whole_line() {
    let dir = TempDir::new("at-work-tail");
    let file = dir.path().join("a.jsonl");
    let mut text = "x".repeat(usize::try_from(TAIL).unwrap());
    text.push_str("\nlast\n");
    std::fs::write(&file, text).unwrap();
    assert_eq!(tail(&file).as_deref(), Some("last\n"));
    std::fs::write(&file, "one\n").unwrap();
    assert_eq!(tail(&file).as_deref(), Some("one\n"));
    assert_eq!(tail(&dir.path().join("none")), None);
}
