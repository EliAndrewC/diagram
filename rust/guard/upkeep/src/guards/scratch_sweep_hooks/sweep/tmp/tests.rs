// `/tmp`'s share and the task outputs' on a fixture: a stand-in `/tmp`, a root of session scratch, a clone with a scratch worktree,
// every entry's age set by hand.

use std::fs::File;
use std::os::fd::AsRawFd;
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::{idle_scratch, landed, outputs, scratch_name};
use crate::guards::scratch_sweep_hooks::sweep::fixture::pipe;
use crate::guards::scratch_sweep_hooks::Config;
use karo_os::tempdir::TempDir;

const HOUR: u64 = 3600;

fn put(path: &Path, h: u64) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "x").unwrap();
    let when = SystemTime::now() - Duration::from_secs(h * HOUR);
    File::open(path).unwrap().set_modified(when).unwrap();
}

fn world() -> (TempDir, Config) {
    let base = TempDir::new("guard-sweep-tmp");
    let mut c = Config::from_env(&|_| None, 4242);
    c.tmp = base.join("tmp");
    c.clones = base.join("clones");
    c.mirror = base.join("karo");
    std::fs::create_dir_all(&c.tmp).unwrap();
    c.uid = std::fs::metadata(&c.tmp).unwrap().uid();
    (base, c)
}

fn names(found: &[(PathBuf, &str)], top: &Path) -> Vec<String> {
    let mut v: Vec<String> = found
        .iter()
        .map(|(p, _)| p.strip_prefix(top).unwrap().display().to_string())
        .collect();
    v.sort();
    v
}

fn ago(h: u64) -> SystemTime {
    SystemTime::now() - Duration::from_secs(h * HOUR)
}

// Asserts DISK_SWEPT_BY_AGE.scratch_by_age.
#[test]
fn a_builder_s_scratch_and_a_mktemp_go_once_idle_a_day_but_one_holding_a_worktree_or_another_name_stays(
) {
    let (_base, c) = world();
    let t = &c.tmp;
    put(&t.join("t42/run.log"), 30);
    put(&t.join("t02-base.log"), 30);
    put(&t.join("tmp.Ab12/x"), 30);
    put(&t.join("t43/fresh"), 1);
    put(&t.join("karo-guard-x/old"), 30);
    put(&t.join("tea/old"), 30);
    // a registered worktree of the clone inside a scratch dir: kept, its owner's to remove
    put(&t.join("t33/wt/f"), 30);
    let admin = c.clones.join("clone/.git/worktrees/wt");
    std::fs::create_dir_all(&admin).unwrap();
    std::fs::write(
        admin.join("gitdir"),
        format!("{}/.git", t.join("t33/wt").display()),
    )
    .unwrap();
    // parents touched by the writes: set back
    for d in ["t42", "tmp.Ab12", "t33", "t33/wt"] {
        File::open(t.join(d))
            .unwrap()
            .set_modified(ago(30))
            .unwrap();
    }
    // a hand-named entry 30 hours idle is not yet past the sessions' threshold
    assert_eq!(
        names(&idle_scratch(&c, ago(24), ago(72)), t),
        ["t02-base.log", "t42", "tmp.Ab12"]
    );
    // another uid's entries are never judged
    let (_other_base, mut other) = world();
    other.uid = c.uid + 1;
    other.tmp = c.tmp.clone();
    assert!(idle_scratch(&other, ago(24), ago(0)).is_empty());
}

// Every other name of this uid's goes once idle past the sessions' threshold (four days here, past three), but the root, the
// directories later steps read, and an entry holding a socket or a pipe.
// Asserts DISK_SWEPT_BY_AGE.scratch_by_age.
#[test]
fn a_hand_named_entry_goes_once_idle_three_days_but_the_read_later_ones_the_root_and_a_socket_s_stay(
) {
    let (_base, mut c) = world();
    let t = c.tmp.clone();
    c.root = t.join("claude-4242");
    for n in [
        "s453/x",
        "probe309/x",
        "fb-mr5/x",
        "rh/CLAUDE.md",
        "guardlog-fixtures.Ab/x",
        "karo-gate-check-plan-123-4/x",
        "plan-verdict-7.json",
        "pymp-x/y",
        "claude-4242/-proj/s/x",
        "karo-check/b/bundle.md",
        "karo-pass/x",
        "karo-dl/x",
        "karo-archive-first/s.txt",
        "karo-guard-default/s.m",
        "claude-measure/s.measures",
        "claude-batching/s",
    ] {
        put(&t.join(n), 96);
    }
    put(&t.join("c12/fresh"), 48);
    let sock = t.join("tmux-4242/default");
    std::fs::create_dir_all(sock.parent().unwrap()).unwrap();
    // bound through its directory's descriptor: the fixture's own path grows with TMPDIR, the pid and the TempDir's sequence, and can
    // reach SUN_LEN (108 bytes), while `/proc/self/fd/N/default` stays short
    let dir = File::open(sock.parent().unwrap()).unwrap();
    let short = format!("/proc/self/fd/{}/default", dir.as_raw_fd());
    let _held = std::os::unix::net::UnixListener::bind(short).unwrap();
    assert!(std::fs::symlink_metadata(&sock)
        .unwrap()
        .file_type()
        .is_socket());
    let pipe = t.join("fifo-dir/p");
    std::fs::create_dir_all(pipe.parent().unwrap()).unwrap();
    // every directory set back here, the socket and the pipe below, so each is older than the rule and stays only by what it is
    for d in std::fs::read_dir(&t).unwrap().flatten() {
        File::open(d.path()).unwrap().set_modified(ago(96)).unwrap();
    }
    let made = std::process::Command::new("touch")
        .args(["-h", "-d", "4 days ago"])
        .arg(&sock)
        .status();
    assert!(made.is_ok_and(|s| s.success()));
    let made = std::process::Command::new("mkfifo").arg(&pipe).status();
    assert!(made.is_ok_and(|s| s.success()));
    crate::guards::scratch_sweep_hooks::sweep::fixture::pipe_at(&pipe, ago(96));
    File::open(pipe.parent().unwrap())
        .unwrap()
        .set_modified(ago(96))
        .unwrap();
    File::open(t.join("c12"))
        .unwrap()
        .set_modified(ago(48))
        .unwrap();
    assert_eq!(
        names(&idle_scratch(&c, ago(24), ago(72)), &t),
        [
            "fb-mr5",
            "guardlog-fixtures.Ab",
            "karo-gate-check-plan-123-4",
            "plan-verdict-7.json",
            "probe309",
            "pymp-x",
            "rh",
            "s453"
        ]
    );
    // a builder's own still goes at the scratch threshold, a hand-named one not before the sessions'
    put(&t.join("t9/x"), 30);
    File::open(t.join("t9"))
        .unwrap()
        .set_modified(ago(30))
        .unwrap();
    assert_eq!(names(&idle_scratch(&c, ago(24), ago(100)), &t), ["t9"]);
}

// Catches the socket or pipe asked only of the names no rule reads: a server's under a builder's `/tmp/t<N>` or a `mktemp -d`'s went at
// the scratch threshold while it listened (500 T80).
// Asserts DISK_SWEPT_BY_AGE.scratch_by_age.
#[test]
fn a_builder_s_scratch_or_a_mktemp_holding_a_pipe_stays_however_idle() {
    let (_base, c) = world();
    pipe(&c.tmp.join("t5/p"), 9);
    pipe(&c.tmp.join("tmp.Cd34/p"), 9);
    pipe(&c.tmp.join("t6/deep/p"), 9);
    put(&c.tmp.join("t7-x.log"), 30);
    File::open(c.tmp.join("t6"))
        .unwrap()
        .set_modified(ago(96))
        .unwrap();
    assert_eq!(
        names(&idle_scratch(&c, ago(24), ago(72)), &c.tmp),
        ["t7-x.log"]
    );
}

// Asserts DISK_SWEPT_BY_AGE.scratch_by_age.
#[test]
fn a_task_output_goes_once_idle_and_a_name_reads_as_its_task_number() {
    let (base, _c) = world();
    let root = base.join("root");
    put(&root.join("-proj/s1/tasks/a.output"), 30);
    put(&root.join("-proj/s1/tasks/b.output"), 1);
    put(&root.join("-proj/s1/tasks/c.txt"), 30);
    put(&root.join("-proj/s1/scratchpad/old.output"), 30);
    put(&root.join("loose.output"), 30);
    assert_eq!(
        names(&outputs(&root, ago(24)), &root),
        ["-proj/s1/tasks/a.output"]
    );
    assert_eq!(scratch_name("t216r"), Some(Some(216)));
    assert_eq!(scratch_name("t02-base.log"), Some(Some(2)));
    assert_eq!(scratch_name("tmp.x"), Some(None));
    assert_eq!(scratch_name("tea"), None);
    assert_eq!(scratch_name("other"), None);
}

// Asserts DISK_SWEPT_BY_AGE.landed_scratch.
#[test]
fn a_landed_task_s_own_scratch_goes_unless_another_feature_started_that_number_within_the_day() {
    let (base, c) = world();
    let t = &c.tmp;
    for n in [
        "t158/m.py",
        "t158r/x",
        "t1580/x",
        "t160/x",
        "t161/x",
        "tmp.Q/x",
    ] {
        put(&t.join(n), 0);
    }
    let starts = base.join("task-starts.jsonl");
    let now = SystemTime::now();
    // a start within the day (a stamp ahead of now passes) and one long past; the landing's own feature's start never counts
    let lines = [
        r#"{"feature": "451-time", "task": "T158", "utc": "2999-01-01T00:00:00Z"}"#,
        r#"{"feature": "449-rust", "task": "T160", "utc": "2999-01-01T00:00:00Z"}"#,
        r#"{"feature": "449-rust", "task": "T161", "utc": "2000-01-01T00:00:00Z"}"#,
        "not json",
    ];
    std::fs::write(&starts, lines.join("\n")).unwrap();
    let (gone, shared) = landed(&c, "451", &[158, 160, 161], &starts, now);
    assert_eq!(names(&gone, t), ["t158", "t158r", "t161"]);
    assert_eq!(shared, [160]);
    // no record at all: every landed number's own goes
    let (gone, shared) = landed(&c, "451", &[160], &base.join("none"), now);
    assert!(names(&gone, t) == ["t160"] && shared.is_empty());
    // a start undone (`make task-unstart`) is no start: the number is shared with nobody
    let undo = r#"{"unstart": {"feature": "449-rust", "task": "T160"}, "tree": "/t", "utc": "u"}"#;
    std::fs::write(&starts, format!("{}\n{undo}\n", lines[1])).unwrap();
    let (gone, shared) = landed(&c, "451", &[160], &starts, now);
    assert!(names(&gone, t) == ["t160"] && shared.is_empty());
}

// The place the builder's brief names. Catches a landed builder's scratch left behind, and another task's or feature's taken.
// Asserts DISK_SWEPT_BY_AGE.landed_scratch.
#[test]
fn a_landed_task_s_scratch_naming_its_feature_goes_whatever_another_feature_started() {
    let (base, c) = world();
    for n in [
        "497-t81-red.log",
        "497-t81-exp/x",
        "497-t810-x",
        "497-t82-x",
        "451-t81-x",
        "t81/x",
    ] {
        put(&c.tmp.join(n), 0);
    }
    let starts = base.join("task-starts.jsonl");
    let other = r#"{"feature": "451-time", "task": "T81", "utc": "2999-01-01T00:00:00Z"}"#;
    std::fs::write(&starts, other).unwrap();
    for feature in ["497", "497-lane-builder-followups-6"] {
        let (gone, shared) = landed(&c, feature, &[81], &starts, SystemTime::now());
        assert_eq!(names(&gone, &c.tmp), ["497-t81-exp", "497-t81-red.log"]);
        assert_eq!(shared, [81]);
    }
}

// Catches a landed task's builds and copies left in the large scratch until the age rule comes, or another task's taken with them.
// Asserts DISK_SWEPT_BY_AGE.landed_scratch.
#[test]
fn a_landed_task_s_large_scratch_goes_with_the_rest() {
    let (_base, c) = world();
    let git = c.mirror.join(".git");
    let kept = git.join("karo-tmp-kept/builders");
    for n in [
        "532-t92-target/x",
        "532-t92-copy/x",
        "532-t9-x",
        "standalone-s92-x",
    ] {
        put(&kept.join(n), 0);
    }
    let starts = git.join("task-starts.jsonl");
    let (gone, _) = landed(&c, "532", &[92], &starts, SystemTime::now());
    assert_eq!(names(&gone, &kept), ["532-t92-copy", "532-t92-target"]);
}

// Catches a standalone task's scratch left at its landing, and a feature's task of the same number taken for it, or the other way round.
// Asserts DISK_SWEPT_BY_AGE.landed_scratch.
#[test]
fn a_landed_standalone_task_s_scratch_goes_by_its_own_name_alone() {
    let (base, c) = world();
    for n in [
        "standalone-s2-x.log",
        "standalone-s20-x",
        "498-t2-x",
        "t2/x",
    ] {
        put(&c.tmp.join(n), 0);
    }
    let starts = base.join("task-starts.jsonl");
    // another feature's T2 started today holds nothing of S2's, so no number is said to be left
    let other = r#"{"feature": "451-time", "task": "T2", "utc": "2999-01-01T00:00:00Z"}"#;
    std::fs::write(&starts, other).unwrap();
    let (gone, shared) = landed(&c, "standalone", &[2], &starts, SystemTime::now());
    assert_eq!(names(&gone, &c.tmp), ["standalone-s2-x.log"]);
    assert!(shared.is_empty());
    let none = base.join("none");
    let (gone, _) = landed(&c, "498", &[2], &none, SystemTime::now());
    assert_eq!(names(&gone, &c.tmp), ["498-t2-x", "t2"]);
}
