// The memory of a report over a large log. On 2026-12-25 a report over a week had reached 3.8 GB when memguard ended it.
//
// PROCESS: TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few
// Nothing stands in for the programs started: the highest memory of a run is its whole process's, so the reading is a process of its own,
// and a git held in that process's memory would be counted with it.
//
// THE WORLD IS SMALL SO THAT THE READING IS SHORT (S2308): writing and committing it are a tenth of the test, and reading it back takes time
// by its bytes and lines. Files three times as long took 29 to 45 s of processor time, these 2 to 9 (measured 2026-12-28).

use std::io::Write as _;
use std::path::Path;

use super::*;

// Where the made world stands, in the run of this binary that reads it: that run's memory is the report's alone.
const WORLD: &str = "KARO_TEST_TASK_TIME_WORLD";

// The most the reading of the made world may raise what the run held at its highest over [`few`] of it, in MB: 2 as measured 2026-12-28. The
// program's own memory, 17 MB and more in a build made to count its lines, is in neither. GUESS, a knob: room for a report that holds
// more, and less than any one fault raises it by. Each was put into the code by itself and measured the same day: the log, its tests' names,
// the lane's log, the transcript or git's patch held whole, 20 to 24; the log's lines as JSON objects without the names, 19; a list kept
// for each wait ([`WAITS`]), 21. The code before S128 raises it by 103.
const MOST_MB: usize = 10;

// How many lines of each of three kinds the made log holds, two of them phases: as JSON objects they pass [`MOST_MB`]. GUESS, a knob.
const LINES: usize = 2_400;

// How many background runs the made world's waiting session starts, each followed by a stop on the same day: a list of them kept for each
// wait passes [`MOST_MB`]. Their time grows by their square. GUESS, a knob.
const WAITS: usize = 700;

// How many files of 1 MB the made world's commit adds: their patch passes [`MOST_MB`]. GUESS, a knob.
const NOTES: usize = 18;

// How many long results the transcript holds, and words the lane's log, 16 KB each. GUESS, a knob.
const RESULTS: usize = 1_250;

// How many times smaller the world is that is read first, so that the program's own memory is known.
const FEW: usize = 100;

// Each size of the world, `n` of them, `per` times fewer.
fn few(n: usize, per: usize) -> usize {
    n.div_ceil(per)
}

// A log of [`LINES`], one in three of them a phase that names every test it was held to, a transcript of long results, the lane's
// log and a commit under `specs/`: each, held whole, passes [`MOST_MB`]; a quarter of the days before the window. All `per` times fewer.
fn made(dir: &Path, per: usize) {
    let root = dir.join("root");
    let logs = root.join(".git/karo-events");
    std::fs::create_dir_all(&logs).unwrap();
    crate::layout_world::coordinator_of(&root);
    let file = |p: &Path| std::io::BufWriter::new(std::fs::File::create(p).unwrap());
    let mut log = file(&logs.join("451-x.jsonl"));
    let only = "measure::task_time::tests::one ".repeat(275);
    for i in 0..few(LINES, per) {
        let t = format!(
            "2026-12-{:02}T{:02}:{:02}:{:02}Z",
            16 + i / (few(LINES, per) / 4),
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
    for i in 0..few(WAITS, per) {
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
    for i in 0..few(RESULTS, per) {
        writeln!(said, "{{\"message\":{{\"content\":[{{\"type\":\"tool_use\",\"id\":\"b{i}\",\"name\":\"Bash\",\"input\":{{\"command\":\"ls\"}}}},{{\"text\":\"{result}\"}}]}}}}").unwrap();
    }
    std::fs::create_dir_all(root.join(".git/karo-lane")).unwrap();
    let mut lane = file(&root.join(".git/karo-lane/lane.jsonl"));
    for _ in 0..few(RESULTS, per) {
        writeln!(
            lane,
            "{{\"utc\":\"2026-12-18T01:00:00Z\",\"event\":\"said\",\"text\":\"{result}\"}}"
        )
        .unwrap();
    }
    committed(&root, few(NOTES, per));
}

// A real repository, since the run that reads it is a process of its own: one commit of the window, whose `notes_n` files are 1 MB each.
fn committed(root: &Path, notes_n: usize) {
    let notes = root.join("specs/open/features/451-x");
    std::fs::create_dir_all(&notes).unwrap();
    // lines of 1 KB: a patch is read by its lines, and short ones took most of that reading's time
    let line = format!("{}\n", "a line of prose that is no task's box ".repeat(27));
    let prose = line.repeat((1 << 20) / line.len());
    for i in 0..notes_n {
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

// The report over the world at `dir`, and the memory this process has held at its highest, printed.
fn read(dir: &Path) {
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
}

// Red if a log, the lane's log, git's patch log or a transcript were held whole, a line kept as a JSON object, the names of a run's tests kept with it, or all that a
// session started listed again for each of its waits.
#[test]
fn a_large_log_and_a_long_transcript_are_read_in_little_memory() {
    if let Some(dir) = std::env::var_os(WORLD) {
        let dir = Path::new(&dir);
        read(&dir.join("few"));
        read(dir);
        return;
    }
    let dir = karo_os::tempdir::TempDir::new("task-time-memory");
    made(&dir, 1);
    made(&dir.join("few"), FEW);
    for p in [
        "root/.git/karo-events/451-x.jsonl",
        "root/.git/karo-lane/lane.jsonl",
        "home/p/s.jsonl",
    ] {
        let long = std::fs::metadata(dir.join(p)).unwrap().len();
        assert!(long > (MOST_MB as u64) << 20, "{p}");
    }
    let name =
        "measure::task_time::e2e::a_large_log_and_a_long_transcript_are_read_in_little_memory";
    let ran = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture", "--test-threads=1"])
        .env(WORLD, dir.path())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stdout);
    let peaks: Vec<usize> = said
        .lines()
        .filter_map(|l| l.strip_prefix("VmHWM:")?.trim().strip_suffix(" kB"))
        .map(|kb| kb.trim().parse::<usize>().unwrap() / 1024)
        .collect();
    assert_eq!(peaks.len(), 2, "{said}");
    let rise = peaks[1] - peaks[0];
    assert!(rise <= MOST_MB, "{peaks:?} MB held at the highest");
}
