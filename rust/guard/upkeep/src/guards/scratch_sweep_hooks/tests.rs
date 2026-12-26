// The sweep on a fixture tree: a root, its projects' transcripts, a state directory, and the clock set four days ahead so whatever
// the test does not freshen is idle.

use std::fs::File;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, SystemTime};

use serde_json::json;

use super::sweep::{plan, remove, Item};
use super::{cli, decide, judge, size, start, with, Config};
use l7r_hooks::protocol::Event;
use l7r_os::session::Session;
use l7r_os::tempdir::TempDir;
use l7r_os::tool::flock;

const DAY: u64 = 86_400;

fn now() -> SystemTime {
    SystemTime::now() + Duration::from_secs(4 * DAY)
}

fn world(tag: &str) -> (TempDir, Config) {
    l7r_os::log::quiet();
    let base = TempDir::new(&format!("guard-sweep-{tag}"));
    for d in ["root", "projects", "elsewhere", "sessions"] {
        std::fs::create_dir_all(base.join(d)).unwrap();
    }
    let mut c = Config::from_env(&|_| None, 4242);
    c.root = base.join("root");
    c.projects = base.join("projects");
    c.sessions = base.join("sessions");
    c.state = base.join("state");
    c.lock_wait = 60.0;
    // never the machine's own: a sweep here would remove a real clean scratch worktree and walk the real build cache
    c.cargo = base.join("cargo");
    c.clones = base.join("clones");
    c.mirror = base.join("diagram");
    c.tmp = base.join("tmp");
    c.exe = PathBuf::from("/bin/true");
    c.keep = "current".to_owned();
    // the disk well above the low-disk share: no prompt here starts an eviction
    c.space = Some((100, 100));
    (base, c)
}

fn put(path: &Path, fresh: bool) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "x").unwrap();
    if fresh {
        File::options()
            .write(true)
            .open(path)
            .unwrap()
            .set_modified(now())
            .unwrap();
    }
}

fn args(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

fn names(items: &[Item], c: &Config) -> Vec<String> {
    let root = std::fs::canonicalize(&c.root).unwrap();
    let mut v: Vec<String> = items
        .iter()
        .map(|i| {
            i.path
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    v.sort();
    v
}

fn hold(cwd: &Path, out: Option<&Path>) -> Child {
    Command::new("sleep")
        .arg("60")
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(out.map_or(Stdio::null(), |p| Stdio::from(File::create(p).unwrap())))
        .spawn()
        .unwrap()
}

// The child's `/proc/<pid>/<link>` names `path` already: `spawn` returns once the child has exec'd, its cwd and open files set.
fn shows(child: &Child, link: &str, path: &Path) {
    let at = std::fs::read_link(format!("/proc/{}/{link}", child.id())).ok();
    assert_eq!(at, Some(std::fs::canonicalize(path).unwrap()));
}

// Wait, up to 5 s, until no process but `holders` has its cwd or an open file under `base`.
fn only_held_by(base: &Path, holders: &[u32]) {
    let base = std::fs::canonicalize(base).unwrap();
    let others = || {
        std::fs::read_dir("/proc")
            .unwrap()
            .flatten()
            .filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok())
            .filter(|pid| !holders.contains(pid))
            .any(|pid| {
                let fds = std::fs::read_dir(format!("/proc/{pid}/fd"))
                    .into_iter()
                    .flatten()
                    .flatten();
                std::iter::once(std::path::PathBuf::from(format!("/proc/{pid}/cwd")))
                    .chain(fds.map(|e| e.path()))
                    .any(|l| std::fs::read_link(l).is_ok_and(|t| t.starts_with(&base)))
            })
    };
    assert!((0..5000).any(|_| {
        std::thread::sleep(Duration::from_millis(1));
        !others()
    }));
}

// The fixture every judgment is read from: one entry per rule.
fn plant(base: &Path, c: &Config) {
    let (r, p) = (&c.root, &c.projects);
    put(&r.join("-proj/idle/scratchpad/a"), false);
    put(&p.join("-proj/idle.jsonl"), false);
    // its transcript and scratch idle, but Claude Code records it running under this very process: kept; and a record whose pid was
    // reused (the start time differs) keeps nothing, so `idle` above still goes
    put(&r.join("-proj/running/scratchpad/a"), false);
    put(&p.join("-proj/running.jsonl"), false);
    let me = std::process::id();
    let stat = std::fs::read_to_string(format!("/proc/{me}/stat")).unwrap();
    let since = stat
        .rsplit_once(") ")
        .unwrap()
        .1
        .split_whitespace()
        .nth(19)
        .unwrap()
        .to_owned();
    let record = |file: &str, id: &str, start: &str| {
        let v = json!({ "pid": me, "sessionId": id, "procStart": start });
        std::fs::write(c.sessions.join(file), v.to_string()).unwrap();
    };
    record("1.json", "running", &since);
    record("2.json", "idle", "1");
    std::fs::write(c.sessions.join("3.json"), "not json").unwrap();
    let gone = json!({ "pid": 4_000_000_000_u64, "sessionId": "orphan-old", "procStart": "1" });
    std::fs::write(c.sessions.join("5.json"), gone.to_string()).unwrap();
    std::fs::write(c.sessions.join("4.key"), "x").unwrap();
    // its transcript idle, but a subagent wrote into its scratch since: kept
    put(&r.join("-proj/agent-wrote/scratchpad/fresh"), true);
    put(&p.join("-proj/agent-wrote.jsonl"), false);
    put(&r.join("-proj/recent/scratchpad/a"), false);
    put(&p.join("-proj/recent.jsonl"), true);
    put(&r.join("-proj/current/scratchpad/a"), false);
    put(&r.join("-proj/orphan-old/tasks/t.output"), false);
    put(&r.join("-proj/orphan-new/tasks/t.output"), true);
    put(&r.join("-proj/cwd-held/scratchpad/a"), false);
    put(&r.join("-proj/fd-held/tasks/b"), false);
    put(&r.join("old.log"), false);
    put(&r.join("-not-a-dir"), false);
    put(&r.join("trials/deep/x/y"), false);
    put(&r.join("w38/deep/fresh"), true);
    put(&r.join("locked/inner/a"), false);
    std::fs::set_permissions(
        r.join("locked/inner"),
        std::fs::Permissions::from_mode(0o000),
    )
    .unwrap();
    put(&base.join("elsewhere/precious"), false);
    std::os::unix::fs::symlink(base.join("elsewhere"), r.join("link-out")).unwrap();
    std::os::unix::fs::symlink(base.join("elsewhere"), r.join("trials/link-in")).unwrap();
    std::os::unix::fs::symlink(base.join("elsewhere"), r.join("-proj/link-session")).unwrap();
}

// Asserts DISK_SWEPT_BY_AGE.live_kept.
// Asserts DISK_SWEPT_BY_AGE.scratch_by_age.
#[test]
fn a_finished_sessions_scratch_goes_and_everything_live_stays() {
    let (base, mut c) = world("sweep");
    plant(&base, &c);
    let mut cwd = hold(&c.root.join("-proj/cwd-held/scratchpad"), None);
    let mut fd = hold(&base, Some(&c.root.join("-proj/fd-held/tasks/out")));
    // no fixed wait, but `/proc` asked that it shows what the two hold, and that nothing else holds a file of the fixture: a process
    // another test thread forks holds, until it execs, a copy of every file this thread had open - the planting's, a walk's - and the
    // sweep keeps what a live process holds, so without this the test fails now and then under load
    shows(&cwd, "cwd", &c.root.join("-proj/cwd-held/scratchpad"));
    shows(&fd, "fd/1", &c.root.join("-proj/fd-held/tasks/out"));
    only_held_by(&base, &[cwd.id(), fd.id()]);
    let dry = with(&args(&["dry"]), &mut c, now());
    let gone = [
        "-not-a-dir",
        "-proj/idle",
        "-proj/orphan-old",
        // its transcript recent, its process gone: its scratchpad's idle entry goes, the session stays; the running session's and the
        // prompting one's (`current`) are never judged
        "-proj/recent/scratchpad/a",
        "old.log",
        "trials",
    ];
    // and again before each judgment: the run before it walked the fixture, and a process another test thread forks meanwhile holds
    // what that walk had open until it execs
    only_held_by(&base, &[cwd.id(), fd.id()]);
    assert_eq!(names(&plan(&c, now(), 0), &c), gone);
    assert!(dry.stdout.contains("would remove") && dry.stdout.contains("6 entries"));
    // a dry run removes and stamps nothing
    assert!(c.root.join("trials").exists() && !c.state.join("stamp").exists());
    only_held_by(&base, &[cwd.id(), fd.id()]);
    let swept = with(&args(&["now", "--keep", "current"]), &mut c, now());
    assert!(
        swept.stdout.contains("6 entries") && swept.stdout.contains("removed"),
        "{}",
        swept.stdout
    );
    for g in gone {
        assert!(!c.root.join(g).exists(), "{g} swept");
    }
    for kept in [
        "-proj/recent",
        "-proj/agent-wrote/scratchpad/fresh",
        "-proj/running/scratchpad/a",
        "-proj/current/scratchpad/a",
        "-proj/orphan-new",
        "-proj/cwd-held",
        "-proj/fd-held",
        "w38",
        "locked",
        "link-out",
    ] {
        assert!(c.root.join(kept).symlink_metadata().is_ok(), "{kept} kept");
    }
    // no symlink followed
    assert!(base.join("elsewhere/precious").exists());
    assert!(c.state.join("stamp").exists());
    let logged = std::fs::read_dir(l7r_os::log::dir())
        .unwrap()
        .flatten()
        .any(|e| {
            std::fs::read_to_string(e.path())
                .is_ok_and(|t| t.contains("scratch-sweep") && t.contains("6 removed"))
        });
    assert!(logged, "the total is on the guard log");
    let _ = (cwd.kill(), fd.kill(), cwd.wait(), fd.wait());
    std::fs::set_permissions(
        c.root.join("locked/inner"),
        std::fs::Permissions::from_mode(0o755),
    )
    .unwrap();
}

// Asserts DISK_SWEPT_BY_AGE.swept_at_prompt.
#[test]
fn a_day_passes_between_sweeps_and_one_sweep_holds_the_lock() {
    let (base, mut c) = world("pace");
    put(&c.root.join("old.log"), false);
    let marker = base.join("spawned");
    let exe = base.join("sweeper");
    l7r_os::testkit::write_executable(
        &exe,
        &format!("#!/bin/sh\necho \"$@\" > {}\n", marker.display()),
    );
    c.exe = exe;
    let e = Event {
        name: "UserPromptSubmit".to_owned(),
        input: json!({"session_id": "sid"}),
    };
    // the dead builds' sweep, started a moment ago, starts no second process that writes the marker
    std::fs::create_dir_all(&c.state).unwrap();
    let swept = File::create(c.state.join("dead-stamp")).unwrap();
    swept.set_modified(now()).unwrap();
    assert!(judge(&e, &c, now()).is_empty());
    // polled every 2 ms, the 5 s ceiling kept: the detached sweeper is a shell's start away
    assert!((0..2500).any(|_| {
        std::thread::sleep(Duration::from_millis(2));
        // a session's first prompt: `now`, however recent the day's
        std::fs::read_to_string(&marker).is_ok_and(|t| t.contains("now --keep sid"))
    }));
    std::fs::remove_file(&marker).unwrap();
    let ran = with(&args(&["run"]), &mut c, now());
    assert!(ran.stdout.contains("1 entries") && !c.root.join("old.log").exists());
    put(&c.root.join("old.log"), false);
    assert!(judge(&e, &c, now()).is_empty());
    // a prompt within the day starts nothing: asked of the step itself, so that no sleep is needed to see that no marker appears
    assert!(!start(&e, &c, now()), "within the day");
    let again = with(&args(&["run"]), &mut c, now());
    // once a day
    assert!(again.stdout.contains("within the day") && c.root.join("old.log").exists());
    assert!(!marker.exists(), "a prompt within the day starts nothing");
    let tomorrow = now() + Duration::from_secs(DAY + 1);
    let held = File::create(c.state.join("lock")).unwrap();
    // waited for under a ceiling, never tried against a clock
    assert!(flock(&held, "-w60"));
    c.lock_wait = 0.0;
    let busy = with(&args(&["now"]), &mut c, tomorrow);
    // one sweep at a time
    assert!(busy.stdout.contains("holds the lock") && c.root.join("old.log").exists());
    assert!(flock(&held, "-u"));
    let off = Config {
        off: true,
        ..world("pace-off").1
    };
    assert!(judge(&e, &off, now()).is_empty());
    assert!(!start(&e, &off, now()), "switched off, no sweep starts");
    let back = now() - Duration::from_secs(10 * DAY);
    assert!(c.due(back), "a stamp from the future is a clock set back");
    // a new session's first prompt sweeps within the day; its second does not; a mark a month old goes with the sweep
    let e2 = Event {
        name: "UserPromptSubmit".to_owned(),
        input: json!({"session_id": "sid2"}),
    };
    assert!(start(&e2, &c, now()), "a session's first prompt");
    assert!(!start(&e2, &c, now()), "its second, within the day");
    let mark = c.state.join("seen/sid2");
    // its time set by path, with no descriptor of it open in this process: a child another test forks copies every open descriptor
    // until it execs, and the plan, reading `/proc`, keeps a file a live process holds
    let old = (now() - Duration::from_secs(40 * DAY))
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let touched = Command::new("touch")
        .args(["-m", "-d", &format!("@{old}")])
        .arg(&mark)
        .status();
    assert!(touched.unwrap().success());
    c.root = base.join("empty-root");
    std::fs::create_dir_all(&c.root).unwrap();
    assert!(plan(&c, now(), 0).iter().any(|i| i.path == mark));
}

// Asserts DISK_SWEPT_BY_AGE.live_kept.
#[test]
fn nothing_is_swept_where_the_tree_or_the_process_table_cannot_be_read() {
    let (base, mut c) = world("blind");
    put(&c.root.join("old.log"), false);
    // the running sessions cannot be listed: no session directory is judged, a loose entry still is
    put(&c.root.join("-proj/idle/scratchpad/a"), false);
    c.sessions = base.join("no-sessions");
    // no process another test thread forked still holding what the planting had open (see the test above)
    only_held_by(&base, &[]);
    assert_eq!(names(&plan(&c, now(), 0), &c), ["old.log"]);
    c.proc = base.join("no-proc");
    assert!(plan(&c, now(), 0).is_empty());
    c.proc = PathBuf::from("/proc");
    c.root = base.join("root/old.log");
    assert!(plan(&c, now(), 0).is_empty());
    let gone = Item {
        path: base.join("never"),
        bytes: 0,
        why: "",
    };
    assert!(!remove(&gone));
    for state in [
        PathBuf::from("/proc/nope/x"),
        base.join("lockdir"),
        base.join("stampdir"),
    ] {
        c.state = state;
        if c.state.ends_with("lockdir") {
            std::fs::create_dir_all(c.state.join("lock")).unwrap();
        }
        if c.state.ends_with("stampdir") {
            std::fs::create_dir_all(c.state.join("stamp")).unwrap();
        }
        assert!(with(&args(&["now"]), &mut c, now())
            .stdout
            .contains("holds the lock"));
    }
}

#[test]
fn the_environment_sets_the_paths_and_the_command_line_its_modes() {
    let c = Config::from_env(
        &|k| match k {
            "HOME" => Some("/h".to_owned()),
            "SCRATCH_SWEEP_DAYS" => Some("0.5".to_owned()),
            "CLAUDE_CODE_SESSION_ID" => Some("me".to_owned()),
            "L7R_SELF_CHECK" => Some("1".to_owned()),
            _ => None,
        },
        1234,
    );
    assert_eq!(
        (
            c.root.as_path(),
            c.projects.as_path(),
            c.state.as_path(),
            c.age,
            c.keep.as_str(),
            c.off
        ),
        (
            Path::new("/tmp/claude-1234"),
            Path::new("/h/.claude/projects"),
            Path::new("/h/.claude/scratch-sweep"),
            Duration::from_secs(DAY / 2),
            "me",
            true
        )
    );
    let set = Config::from_env(
        &|k| match k {
            "SCRATCH_SWEEP_ROOT" => Some("/r".to_owned()),
            "SCRATCH_SWEEP_PROJECTS" => Some("/p".to_owned()),
            "SCRATCH_SWEEP_STATE" => Some("/s".to_owned()),
            "SCRATCH_SWEEP_DAYS" => Some("-1".to_owned()),
            _ => None,
        },
        1,
    );
    assert!(
        set.root == Path::new("/r")
            && set.projects == Path::new("/p")
            && set.state == Path::new("/s")
    );
    assert!(set.age == Duration::from_secs(3 * DAY) && !set.off);
    assert_eq!(cli(&args(&["bogus"])).code, 2);
    // the tools' refresh runs this one, and a target that is not there or not named has nothing to take
    for asked in [&["replaced", "/nowhere/target"][..], &["replaced"]] {
        let said = cli(&args(asked));
        assert_eq!((said.code, &*said.stdout), (0, ""));
    }
    assert_eq!(size(12_345_678), "12.3 MB");
    l7r_text::env::set("L7R_SELF_CHECK", "1"); // the test thread's own
    let e = Event {
        name: "UserPromptSubmit".to_owned(),
        input: json!({}),
    };
    assert!(decide(&e, &Session::from_input(&e.input)).is_empty());
}

// A finished session's directory holding a pipe stays, its other scratchpad entries judged one by one; so does a loose entry of the root.
// Asserts DISK_SWEPT_BY_AGE.scratch_by_age.
#[test]
fn a_finished_session_s_scratch_holding_a_pipe_stays_and_the_rest_of_it_goes() {
    let (base, mut c) = world("piped");
    std::fs::create_dir_all(base.join("proc/1")).unwrap();
    c.proc = base.join("proc");
    super::sweep::fixture::pipe(&c.root.join("server/p"), 0);
    for session in ["with", "without"] {
        let pad = c.root.join("-proj").join(session).join("scratchpad");
        super::sweep::fixture::pipe(&pad.join("srv/p"), 0);
        put(&pad.join("old.txt"), false);
    }
    put(&c.projects.join("-proj/with.jsonl"), false);
    assert_eq!(
        names(&plan(&c, now(), 0), &c),
        [
            "-proj/with/scratchpad/old.txt",
            "-proj/without/scratchpad/old.txt"
        ]
    );
}

// Asserts DISK_SWEPT_BY_AGE.scratch_by_age.
#[test]
fn the_day_s_sweep_removes_a_clean_idle_scratch_worktree_and_a_live_session_s_idle_output() {
    let (base, mut c) = world("trees");
    let tree = super::sweep::fixture::clean(&c.clones, &base.join("tmp/t7/wt"), 9);
    // the current session is kept whole, but its idle task output goes
    put(&c.root.join("-proj/current/tasks/a.output"), false);
    // a stand-in process table with no build in it, so the cache's share is planned too whatever runs this test
    std::fs::create_dir_all(base.join("proc/1")).unwrap();
    std::fs::write(base.join("proc/1/comm"), "bash\n").unwrap();
    c.proc = base.join("proc");
    assert_eq!(
        names(&plan(&c, now(), 0), &c),
        ["-proj/current/tasks/a.output"]
    );
    let swept = with(&args(&["now", "--keep", "current"]), &mut c, now());
    assert_eq!(swept.code, 0);
    assert!(!tree.exists());
    // where the process table cannot be read, no worktree is removed
    let kept = super::sweep::fixture::clean(&c.clones, &base.join("tmp/t8/wt"), 9);
    c.proc = base.join("no-proc");
    assert!(super::sweep::clean_trees(&c, now()).is_empty() && kept.exists());
}

#[test]
fn a_moved_home_sweeps_its_own_fixture_never_the_machine_s_tmp() {
    // a hook suite runs in parts, each with a HOME of its own (`tests/hooks/parts.sh`), and sets no SCRATCH_SWEEP_ROOT or
    // SCRATCH_SWEEP_TMP; its sweep would otherwise judge the real /tmp, the real session root and the real clones by the fixture's
    // empty session registry. The account's home, from the password database, is the real one; any other HOME is a fixture's, and the
    // machine-wide paths go under it.
    let me = super::uid();
    let passwd = std::fs::read_to_string("/etc/passwd").unwrap();
    let real = passwd
        .lines()
        .map(|l| l.split(':').collect::<Vec<_>>())
        .find(|f| f.get(2) == Some(&me.to_string().as_str()))
        .and_then(|f| f.get(5).map(PathBuf::from))
        .expect("this account's row in /etc/passwd");
    let home = |h: &str| {
        let h = h.to_owned();
        move |k: &str| (k == "HOME").then(|| h.clone())
    };
    // a moved HOME's sweep reads its own fixture
    let moved = Config::from_env(&home("/h"), me);
    let got = [moved.root, moved.tmp, moved.clones, moved.mirror];
    let want = [
        format!("/h/tmp/claude-{me}"),
        "/h/tmp".into(),
        "/h/diagram/.clones".into(),
        "/h/diagram".into(),
    ];
    assert_eq!(got, want.map(PathBuf::from));
    // the knobs still win under a moved HOME (test-scratch-sweep-hooks.sh sets them)
    let set = Config::from_env(
        &|k| match k {
            "HOME" => Some("/h".to_owned()),
            "SCRATCH_SWEEP_TMP" => Some("/t".to_owned()),
            "SCRATCH_SWEEP_ROOT" => Some("/r".to_owned()),
            _ => None,
        },
        me,
    );
    assert!(set.tmp == Path::new("/t") && set.root == Path::new("/r"));
    // the account's own home, with a trailing slash or not, is the real one: the machine's paths
    for h in [real.clone(), real.join("")] {
        let c = Config::from_env(&home(&h.to_string_lossy()), me);
        assert_eq!(
            (c.root, c.tmp, c.mirror),
            (
                PathBuf::from(format!("/tmp/claude-{me}")),
                PathBuf::from("/tmp"),
                PathBuf::from("/diagram")
            )
        );
    }
}

// A process another thread forks holds a copy of the lock until its exec, so a sweep started the instant after another ended would
// meet it held and sweep nothing: both sweeps wait for the lock, as every other mode does.
// Asserts DISK_SWEPT_BY_AGE.swept_at_prompt.
#[test]
fn a_sweep_waits_for_a_lock_about_to_be_let_go() {
    for mode in ["now", "run"] {
        let (_base, mut c) = world("wait");
        put(&c.root.join("old.log"), false);
        std::fs::create_dir_all(&c.state).unwrap();
        let held = File::create(c.state.join("lock")).unwrap();
        assert!(flock(&held, "-w60"));
        let holder = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(20));
            drop(held);
        });
        let ran = with(&args(&[mode]), &mut c, now());
        holder.join().unwrap();
        assert!(ran.stdout.contains("1 entries"), "{mode}: {}", ran.stdout);
    }
}

// Would catch the cache's share planned whole while a build runs: with a cargo in the process table the age shares are planned as
// ever and the cache is read beside the build.
// Asserts DISK_SWEPT_BY_AGE.live_kept.
// Asserts DISK_SWEPT_BY_AGE.scratch_by_age.
#[test]
fn a_running_build_still_has_the_age_shares_planned() {
    let (base, mut c) = world("building");
    put(&c.root.join("old.log"), false);
    let proc = base.join("proc");
    std::fs::create_dir_all(proc.join("99")).unwrap();
    std::fs::write(proc.join("99/comm"), "cargo\n").unwrap();
    c.proc = proc;
    assert_eq!(super::sweep::building(&c.proc), Some("99 cargo".to_owned()));
    assert_eq!(names(&plan(&c, now(), 0), &c), ["old.log"]);
}
