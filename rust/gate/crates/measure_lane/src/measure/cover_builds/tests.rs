// `make cover-builds` over a fixture event log, sample files and memwatch notices: which `cover-build` lines are workspace builds, the peak
// in each and in the window, the OOM kills from the samples' counter and memguard's kill notices - each figure worked by hand below.

use super::{cli, report, Dirs};
use karo_check_rounds::checks::arbiter::epoch_iso;
use std::path::Path;

// Two logs: workspace build A (12 crates, 25 compiled, 10:10:00 to 10:12:00, the lane's tree) in both - counted once; build B
// (10 crates, 20 compiled - at both bounds, 10:30:00 to 10:31:30, a pool tree); a one-crate build, a 10-crate one that compiled 5,
// a workspace build at 09:00 (before the window), a `Phase` line of another step, a `cover-build` line of another event and lines
// that are not JSON - none counted; and build C (10 crates, 20 compiled, 10:56:00 to 10:57:00, after the last sample: peak `-`).
const LOG_A: &str = r#"{"ev":"Phase","step":"cover-build","t0":"2026-12-01T10:10:00.000Z","t1":"2026-12-01T10:12:00.000Z","clone":"/t/land","crates":["c1","c2","c3","c4","c5","c6","c7","c8","c9","c10","c11","c12"],"compiled":25}
{"ev":"Phase","step":"cover-build","t0":"2026-12-01T10:20:00.000Z","t1":"2026-12-01T10:20:30.000Z","clone":"/t/b2","crates":["c1"],"compiled":1}
{"ev":"Phase","step":"cover-build","t0":"2026-12-01T09:00:00.000Z","t1":"2026-12-01T09:02:00.000Z","clone":"/t/land","crates":["c1","c2","c3","c4","c5","c6","c7","c8","c9","c10"],"compiled":30}
not json
"#;
const LOG_B: &str = r#"{"ev":"Phase","step":"cover-build","t0":"2026-12-01T10:10:00.000Z","t1":"2026-12-01T10:12:00.000Z","clone":"/t/land","crates":["c1","c2","c3","c4","c5","c6","c7","c8","c9","c10","c11","c12"],"compiled":25}
{"ev":"Phase","step":"cover-build","t0":"2026-12-01T10:30:00.000Z","t1":"2026-12-01T10:31:30.000Z","clone":"/t/b1","crates":["c1","c2","c3","c4","c5","c6","c7","c8","c9","c10"],"compiled":20}
{"ev":"Phase","step":"cover-build","t0":"2026-12-01T10:35:00.000Z","t1":"2026-12-01T10:36:00.000Z","clone":"/t/b1","crates":["c1","c2","c3","c4","c5","c6","c7","c8","c9","c10"],"compiled":5}
{"ev":"Phase","step":"cover-run","t0":"2026-12-01T10:40:00.000Z","t1":"2026-12-01T10:45:00.000Z","clone":"/t/b1","crates":["c1","c2","c3","c4","c5","c6","c7","c8","c9","c10"],"compiled":20}
{"ev":"Slot","step":"cover-build","t0":"2026-12-01T10:41:00.000Z","t1":"2026-12-01T10:45:00.000Z","clone":"/t/b1","crates":["c1","c2","c3","c4","c5","c6","c7","c8","c9","c10"],"compiled":20}
not json "cover-build"
{"ev":"Phase","step":"cover-build","t0":"2026-12-01T10:56:00.000Z","t1":"2026-12-01T10:57:00.000Z","clone":"/t/b2","crates":["c1","c2","c3","c4","c5","c6","c7","c8","c9","c10"],"compiled":20}
"#;

const GIB: u64 = 1_073_741_824;

fn sample(utc: &str, used_gib_x10: u64, oom: u64) -> String {
    format!(
        "{{\"utc\":\"{utc}\",\"anon\":1,\"oom_kill\":{oom},\"shared\":{{\"used\":{}}}}}\n",
        used_gib_x10 * GIB / 10
    )
}

// The older file then the newer: 09:59 (9.5 GiB, before the window), 10:05 (5.0), 10:11 (7.5, inside A), 10:20 (6.0, the counter
// up 1), 10:30:30 (8.0, inside B - the window's peak), 10:40 (the counter fell to 0: the cgroup was made again, no kill), 10:50
// (the counter up 2), and one line with no `shared` (no memory reading, its counter 2 again - no rise). Six samples with a
// reading in the window; OOM kills 1 + 2 = 3.
fn samples(dir: &Path) {
    let s = dir.join("samples");
    std::fs::create_dir_all(&s).unwrap();
    let old = [
        sample("2026-12-01T09:59:00Z", 95, 0),
        sample("2026-12-01T10:05:00Z", 50, 0),
        sample("2026-12-01T10:11:00Z", 75, 0),
    ]
    .concat();
    let new = [
        sample("2026-12-01T10:20:00Z", 60, 1),
        sample("2026-12-01T10:30:30Z", 80, 1),
        sample("2026-12-01T10:40:00Z", 40, 0),
        sample("2026-12-01T10:50:00Z", 45, 2),
        "{\"utc\":\"2026-12-01T10:55:00Z\",\"anon\":1,\"oom_kill\":2}\n".to_owned(),
    ]
    .concat();
    std::fs::write(s.join("mem-samples.1.jsonl"), old).unwrap();
    std::fs::write(s.join("mem-samples.jsonl"), new).unwrap();
}

// memwatch's notices, each at its file's time: 1.txt a kill at 10:15; 2.txt a warning at 10:20 (no kill); 3.txt a kill at 08:00 (before the
// window); 4.txt a kill at 10:45; 1.mine.txt the killed session's own copy (not the notice - never counted).
fn memwatch(dir: &Path) {
    let e = dir.join("events");
    std::fs::create_dir_all(&e).unwrap();
    let at = |name: &str, body: &str, utc: &str| {
        let path = e.join(name);
        std::fs::write(&path, body).unwrap();
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a fixture's epoch seconds"
        )]
        let when = std::time::UNIX_EPOCH + std::time::Duration::from_secs(epoch_iso(utc) as u64);
        std::fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(when)
            .unwrap();
    };
    at("1.txt", "MEMGUARD at 05:15: the Claude containers were stalled at their shared 10.0 GB memory cap, so memguard killed karo-gate in the karo container (1.6 GB), which belongs to another Claude session.", "2026-12-01T10:15:00Z");
    at(
        "2.txt",
        "LOW MEMORY WARNING at 05:20: ... Nothing has been killed yet.",
        "2026-12-01T10:20:00Z",
    );
    at(
        "3.txt",
        "MEMGUARD at 03:00: ... so memguard killed rustc in the karo container (1.1 GB), which ...",
        "2026-12-01T08:00:00Z",
    );
    at(
        "4.txt",
        "MEMGUARD at 05:45: ... so memguard killed cargo in the karo container (2.0 GB), which ...",
        "2026-12-01T10:45:00Z",
    );
    at(
        "1.mine.txt",
        "MEMGUARD KILLED ONE OF YOUR PROCESSES at 05:15: karo-gate ... memguard killed x (1 GB)",
        "2026-12-01T10:15:00Z",
    );
}

fn fixture(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("470-t73-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let events = dir.join("karo-events");
    std::fs::create_dir_all(&events).unwrap();
    std::fs::write(events.join("470-a.jsonl"), LOG_A).unwrap();
    std::fs::write(events.join("471-b.jsonl"), LOG_B).unwrap();
    samples(&events);
    memwatch(&dir.join("memwatch"));
    dir
}

fn window() -> (f64, f64) {
    (
        epoch_iso("2026-12-01T10:00:00Z"),
        epoch_iso("2026-12-01T11:00:00Z"),
    )
}

#[test]
fn the_workspace_builds_their_peaks_and_the_kills_are_counted() {
    let dir = fixture("report");
    let dirs = Dirs {
        events: dir.join("karo-events"),
        memwatch: dir.join("memwatch"),
    };
    let out = report(&dirs, window());
    assert_eq!(
        out,
        "workspace coverage builds 2026-12-01T10:00:00Z..2026-12-01T11:00:00Z (a cover-build Phase line, 10 or more crates and 20 or more compiled: 470 T51's definition): 3\n\
         \x20 t0                         wall s  peak GiB  tree\n\
         \x20 2026-12-01T10:10:00.000Z    120.0      7.50  land\n\
         \x20 2026-12-01T10:30:00.000Z     90.0      8.00  b1\n\
         \x20 2026-12-01T10:56:00.000Z     60.0         -  b2\n\
         wall time: median 90.0 s, range 60.0-120.0 s\n\
         peak memory (the samples' shared.used, memguard's reading): 8.00 GiB at 2026-12-01T10:30:30Z, over 6 samples\n\
         OOM kills (the samples' oom_kill counter's rises): 3\n\
         memguard kills (memwatch's notices, by their files' times): 2\n\
         \x20 2026-12-01T10:15:00Z  karo-gate in the karo container (1.6 GB)\n\
         \x20 2026-12-01T10:45:00Z  cargo in the karo container (2.0 GB)\n"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_empty_window_says_so_and_a_missing_memwatch_reads_as_none() {
    let dir = fixture("empty");
    let dirs = Dirs {
        events: dir.join("karo-events"),
        memwatch: dir.join("no-memwatch"),
    };
    let out = report(
        &dirs,
        (
            epoch_iso("2026-12-02T10:00:00Z"),
            epoch_iso("2026-12-02T11:00:00Z"),
        ),
    );
    assert_eq!(
        out,
        "workspace coverage builds 2026-12-02T10:00:00Z..2026-12-02T11:00:00Z (a cover-build Phase line, 10 or more crates and 20 or more compiled: 470 T51's definition): 0\n\
         peak memory (the samples' shared.used, memguard's reading): no sample in the window\n\
         OOM kills (the samples' oom_kill counter's rises): 0\n\
         memguard kills (memwatch's notices, by their files' times): 0\n"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_cli_reads_its_window_and_refuses_a_bad_one() {
    let dir = fixture("cli");
    let args = |extra: &[&str]| {
        let mut a: Vec<String> = vec![
            "--events".into(),
            dir.join("karo-events").display().to_string(),
            "--memwatch".into(),
            dir.join("memwatch").display().to_string(),
        ];
        a.extend(extra.iter().map(|s| (*s).to_owned()));
        a
    };
    let r = cli(
        &args(&[
            "--since",
            "2026-12-01T10:00:00Z",
            "--until",
            "2026-12-01T11:00:00Z",
        ]),
        0.0,
    );
    assert_eq!(r.code, 0);
    assert!(r.stdout.contains("): 3\n"), "{}", r.stdout);
    // the default window opens at its fixed start and ends now: the fixture's builds are all before it
    let r = cli(&args(&[]), epoch_iso("2026-12-03T00:00:00Z"));
    assert!(
        r.stdout
            .starts_with("workspace coverage builds 2026-12-02T11:00:52Z..2026-12-03T00:00:00Z"),
        "{}",
        r.stdout
    );
    assert_eq!(
        cli(
            &args(&[
                "--since",
                "2026-12-01T11:00:00Z",
                "--until",
                "2026-12-01T10:00:00Z"
            ]),
            0.0
        )
        .code,
        2
    );
    assert_eq!(cli(&["--since".to_owned()], 0.0).code, 2);
    assert_eq!(cli(&[], 0.0).code, 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_events_directory_that_is_none_is_refused_naming_it() {
    let args = ["--events", "/no/such/events"].map(str::to_owned);
    let r = cli(&args, 1e12);
    assert_eq!(r.code, 2);
    assert!(r
        .stderr
        .contains("--events /no/such/events: not a directory"));
}
