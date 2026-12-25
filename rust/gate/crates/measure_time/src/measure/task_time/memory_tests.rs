// The memory of a report over a large log. On 2026-12-25 a report over a week had reached 3.8 GB when memguard ended it.

use std::io::Write as _;
use std::path::Path;

use super::*;

// Where the made world stands, in the run of this binary that reads it: that run's memory is the report's alone.
const WORLD: &str = "L7R_TEST_TASK_TIME_WORLD";

// The most the reading run may hold at its highest, in MB, its own program included: 23 as measured 2026-12-25. The code before S128 took
// 310 over a copy of this world, run as the command, and a list kept for each wait ([`WAITS`]) takes it to 290 by itself. GUESS, a knob:
// room for a program that grows, and less than either file of the world is long.
const MOST_MB: usize = 45;

// How many background runs the made world's waiting session starts, each followed by a stop: a list of them kept for each wait would be
// over twice [`MOST_MB`]. GUESS, a knob.
const WAITS: usize = 2_400;

// How many files of 1 MB the made world's commit adds: their patch is longer than [`MOST_MB`]. GUESS, a knob.
const NOTES: usize = 52;

// `n` lines of a log, two in three of them phases that name every test they were held to, a transcript of long results, the lane's
// log and a commit under `specs/`: each longer than [`MOST_MB`], a quarter of the days before the window.
fn made(dir: &Path) {
    let root = dir.join("root");
    let logs = root.join(".git/l7r-events");
    std::fs::create_dir_all(&logs).unwrap();
    crate::layout_world::coordinator_of(&root);
    let file = |p: &Path| std::io::BufWriter::new(std::fs::File::create(p).unwrap());
    let mut log = file(&logs.join("451-x.jsonl"));
    let only = "measure::task_time::tests::one ".repeat(110);
    for i in 0..15_000 {
        let t = format!(
            "2026-12-{:02}T{:02}:{:02}:{:02}Z",
            16 + i / 3750,
            i / 157 % 24,
            i / 60 % 60,
            i % 60
        );
        writeln!(log, "{{\"t\":\"{t}\",\"sid\":\"s\",\"ev\":\"PreToolUse\",\"tool\":\"Read\",\"id\":\"r{i}\"}}").unwrap();
        for step in ["build", "test"] {
            let held = if step == "test" { only.as_str() } else { "" };
            writeln!(log, "{{\"t\":\"{t}\",\"sid\":\"s\",\"ev\":\"Phase\",\"src\":\"rust\",\"step\":\"{step}\",\"t0\":\"{t}\",\"t1\":\"{t}\",\"task\":\"T1\",\"code\":0,\"make\":\"rust-test\",\"run\":{i},\"clone\":\"/c/b1\",\"only\":\"{held}\"}}").unwrap();
        }
    }
    // a session that started WAITS background runs and stopped as often, each stop waiting on all of them: 16 bytes a run a stop
    for i in 0..WAITS {
        let t = format!(
            "2026-12-{:02}T{:02}:{:02}",
            16 + i / 1440,
            i / 60 % 24,
            i % 60
        );
        let id = format!("\"sid\":\"w\",\"tool\":\"Bash\",\"id\":\"w{i}\"");
        writeln!(log, "{{\"t\":\"{t}:01Z\",\"ev\":\"PreToolUse\",{id}}}").unwrap();
        writeln!(
            log,
            "{{\"t\":\"{t}:02Z\",\"ev\":\"PostToolUse\",{id},\"bg\":\"g{i}\"}}"
        )
        .unwrap();
        writeln!(log, "{{\"t\":\"{t}:03Z\",\"ev\":\"BgEnd\",\"sid\":\"w\",\"id\":\"w{i}\",\"bg\":\"g{i}\",\"exit\":0}}").unwrap();
        writeln!(log, "{{\"t\":\"{t}:04Z\",\"ev\":\"Stop\",\"sid\":\"w\"}}").unwrap();
    }
    let home = dir.join("home/p");
    std::fs::create_dir_all(&home).unwrap();
    let mut said = file(&home.join("s.jsonl"));
    let result = "0123456789abcdef".repeat(1000);
    for i in 0..3_200 {
        writeln!(said, "{{\"message\":{{\"content\":[{{\"type\":\"tool_use\",\"id\":\"b{i}\",\"name\":\"Bash\",\"input\":{{\"command\":\"ls\"}}}},{{\"text\":\"{result}\"}}]}}}}").unwrap();
    }
    std::fs::create_dir_all(root.join(".git/l7r-lane")).unwrap();
    let mut lane = file(&root.join(".git/l7r-lane/lane.jsonl"));
    for _ in 0..3_200 {
        writeln!(
            lane,
            "{{\"utc\":\"2026-12-18T01:00:00Z\",\"event\":\"said\",\"text\":\"{result}\"}}"
        )
        .unwrap();
    }
    committed(&root);
}

// A real repository, since the run that reads it is a process of its own: one commit of the window, whose [`NOTES`] files are 1 MB each.
fn committed(root: &Path) {
    let notes = root.join("specs/open/features/451-x");
    std::fs::create_dir_all(&notes).unwrap();
    let prose = "a line of prose that is no task's box\n".repeat((1 << 20) / 38);
    for i in 0..NOTES {
        std::fs::write(notes.join(format!("notes-{i}.md")), format!("{i}\n{prose}")).unwrap();
    }
    for words in [
        &["init", "-q", "-b", "main"][..],
        &["add", "specs"],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "-m",
            "x",
        ],
    ] {
        let mut git = std::process::Command::new("git");
        git.arg("-C").arg(root).args(words);
        git.env("GIT_AUTHOR_DATE", "2026-12-18T12:00:00Z");
        git.env("GIT_COMMITTER_DATE", "2026-12-18T12:00:00Z");
        assert!(git.status().unwrap().success(), "{words:?}");
    }
}

// Red if a log, the lane's log, git's patch log or a transcript were held whole, a line kept as a JSON object, the names of a run's tests kept with it, or all that a
// session started listed again for each of its waits.
#[test]
fn a_large_log_and_a_long_transcript_are_read_in_little_memory() {
    if let Some(dir) = std::env::var_os(WORLD) {
        let dir = Path::new(&dir);
        let root = dir.join("root").display().to_string();
        let window = ["2026-12-18T00:00:00Z", "2026-12-20T00:00:00Z"];
        let asked = ["--root", &root, "--since", window[0], "--until", window[1]];
        let r = cli(
            &tests::args(&asked),
            &dir.join("home"),
            ts(window[1]).unwrap(),
        );
        assert_eq!(r.code, 0, "{}", r.stderr);
        println!("{}", std::fs::read_to_string("/proc/self/status").unwrap());
        return;
    }
    let dir = l7r_os::tempdir::TempDir::new("task-time-memory");
    made(&dir);
    for p in [
        "root/.git/l7r-events/451-x.jsonl",
        "root/.git/l7r-lane/lane.jsonl",
        "home/p/s.jsonl",
    ] {
        let long = std::fs::metadata(dir.join(p)).unwrap().len();
        assert!(long > (MOST_MB as u64) << 20, "{p}");
    }
    let name = "measure::task_time::memory_tests::a_large_log_and_a_long_transcript_are_read_in_little_memory";
    let ran = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture", "--test-threads=1"])
        .env(WORLD, dir.path())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stdout);
    let peak = said.lines().find_map(|l| l.strip_prefix("VmHWM:"));
    let kb = peak.and_then(|l| l.trim().strip_suffix(" kB")?.trim().parse::<usize>().ok());
    let mb = kb.unwrap_or_else(|| panic!("{said}")) / 1024;
    assert!(mb <= MOST_MB, "{mb} MB held at the highest");
}
