// The report over one small repository, its pool log, event log and usage log written by hand, then the parts read alone.

use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put, repo};

use super::{cli, holds};
use crate::Reply;

const NOW: &str = "2026-12-29T12:00:00Z";
const TREE: &str = "/t/.worktrees/b1";

fn ask(root: &Path, args: &[&str]) -> Reply {
    let mut words = vec!["--root".to_owned(), root.display().to_string()];
    words.extend(args.iter().map(|a| (*a).to_owned()));
    cli(&words, super::ts(NOW).unwrap())
}

fn pool(rows: &[(&str, &str, &str, &str)]) -> String {
    rows.iter()
        .map(|(at, event, detail, more)| {
            format!("{{\"utc\":\"2026-12-29T{at}Z\",\"event\":\"{event}\",\"tree\":\"{TREE}\",\"detail\":\"{detail}\"{more}}}\n")
        })
        .collect()
}

// A `Phase` line of the tree, from `a` to `b` past ten.
fn phase(src: &str, step: &str, (a, b): (&str, &str), more: &str) -> String {
    format!("{{\"ev\":\"Phase\",\"src\":\"{src}\",\"step\":\"{step}\",\"t0\":\"2026-12-29T10:{a}Z\",\"t1\":\"2026-12-29T10:{b}Z\",\"clone\":\"{TREE}\",\"make\":\"builder-checks\"{more}}}\n")
}

fn unit(name: &str, kind: &str, content: &str) -> String {
    format!("{{\"crate\":\"{name}\",\"kind\":\"{kind}\",\"content\":\"{content}\"}}")
}

fn compiled(run: u64, count: usize, units: &[String]) -> String {
    format!(
        ",\"run\":{run},\"compiled\":{count},\"units\":[{}]",
        units.join(",")
    )
}

// Three crates: `mid` builds on `low`, `far` on neither.
fn crates(root: &Path) {
    for (name, deps) in [
        ("low", ""),
        ("mid", "low = { path = \"../low\" }\n"),
        ("far", ""),
    ] {
        let text = format!("[package]\nname = \"karo_{name}\"\n[dependencies]\n{deps}");
        put(root, &format!("rust/{name}/Cargo.toml"), &text);
        put(root, &format!("rust/{name}/src/lib.rs"), "// one\n");
    }
    put(root, "rust/Cargo.toml", "[workspace]\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "the crates"]);
}

fn row<'a>(said: &'a Reply, task: &str) -> &'a str {
    let start = format!("| {task} |");
    said.stdout
        .lines()
        .find(|l| l.starts_with(&start))
        .unwrap_or_default()
}

// Catches a request counted once a compiler run or once a call that followed it, a compile's wait left out of its minutes, a crate built
// for a new base called expected, and a figure that could not be read printed as 0.
// Asserts GATE_TIME_ATTRIBUTED.compile_by_crate.
#[test]
fn a_row_holds_a_tasks_time_size_and_compiles() {
    let root = repo("builders-table");
    crates(&root);
    put(&root, "rust/low/src/lib.rs", "// two\n// three\n");
    put(&root, "rust/low/src/tests.rs", "// a test\n");
    put(&root, "rust/low/CLAUDE.md", "prose\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "S1: a change"]);
    let sha = git(&root, &["rev-parse", "HEAD"]).trim().to_owned();
    let common = root.join(".git");
    let done = format!(",\"commit\":\"{sha}\"");
    let log = pool(&[
        ("09:00:00", "take", "standalone S0", ""),
        ("09:30:00", "release", "standalone S0", ""),
        ("10:00:00", "take", "standalone S1", ""),
        ("10:50:00", "done", "standalone S1", &done),
        ("10:50:00", "release", "standalone S1", ""),
        ("11:30:00", "take", "standalone S2", ""),
    ]);
    std::fs::write(common.join(karo_text::names::POOL_LOG), log).unwrap();
    let base = [
        unit("karo_low", "lib", "a1"),
        unit("karo_mid", "lib", "b1"),
        unit("karo_far", "lib", "c1"),
        "{\"crate\":\"serde\",\"kind\":\"lib\"}".to_owned(),
    ];
    let twice = phase("rust", "build", ("02:00", "04:00"), &compiled(7, 4, &base));
    let lines = [
        phase("rust", "slot-wait", ("01:00", "01:58"), ",\"run\":7"),
        twice.clone(),
        // the same request's second run, a test alone built on what stands, then one with nothing to do
        phase("rust", "build", ("04:00", "05:00"), &compiled(7, 1, &[unit("karo_low", "test-lib", "a1")])),
        phase("rust", "build", ("05:00", "05:01"), &compiled(7, 0, &[])),
        // a second request: `low` changed, so `mid` is called for; `far` and an unchanged `low` built again are not
        phase("rust", "build", ("10:00", "11:00"), &compiled(8, 2, &[unit("karo_low", "lib", "a2"), unit("karo_mid", "lib", "b1")])),
        phase("rust", "check", ("12:00", "13:00"), &compiled(8, 2, &[unit("karo_low", "lib", "a2"), unit("karo_far", "lib", "c1")])),
        // a red run names what it built and gives no count
        phase("rust", "build", ("14:00", "15:00"), ",\"run\":9,\"code\":101,\"units\":[{\"crate\":\"karo_low\",\"kind\":\"lib\",\"made\":false}]"),
        phase("rust", "tool-build", ("20:00", "22:00"), ",\"name\":\"karo-gate\"").replace("builder-checks", "decide"),
        phase("rust", "slot-wait", ("30:00", "35:00"), ",\"scratch\":true"),
        phase("rust", "test", ("36:00", "37:00"), ""),
        phase("hand-in", "end", ("40:00", "41:30"), ""),
        phase("hand-in", "tick", ("40:00", "41:00"), ""),
        phase("gate", "end", ("40:00", "49:00"), ""),
        phase("rust", "build", ("55:00", "56:00"), &compiled(9, 1, &[])),
        "{\"ev\":\"Phase\" cut\n{\"ev\":\"Stop\"}\n".to_owned(),
    ];
    let events = common.join("karo-events");
    std::fs::create_dir_all(events.join("usage")).unwrap();
    std::fs::write(events.join("standalone-tasks.jsonl"), lines.concat()).unwrap();
    // the same line filed again, and a file that is no log
    std::fs::write(events.join("_unassigned.jsonl"), twice).unwrap();
    std::fs::write(events.join("notes.txt"), "").unwrap();
    std::fs::create_dir_all(events.join("folder.jsonl")).unwrap();
    std::fs::write(
        events.join("usage/usage.jsonl"),
        "{\"utc\":\"2026-12-29T10:50:00Z\",\"feature\":\"standalone\",\"tasks\":[\"S1\"],\"turns\":12,\"tokens\":{\"output\":3400}}\n",
    )
    .unwrap();

    let said = ask(&root, &["--since", "2026-12-29T09:45:00Z"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    // `low`: a line changed for two; compiles 01:00-05:01 joined, two of a minute, the red one and the tool's two; crates 3+1+2+2, of
    // them low and mid, low's test, low and mid again
    let want = "| standalone S1 | b1 | done | 50 | 12 | 3400 | 3 / 1 | 3 / 5 | 9.0 (3.0) | 1.0 | 8 / 5 | 2.0 | 1.5 |";
    assert_eq!(row(&said, "standalone S1"), want);
    let running = "| standalone S2 | b1 | running | 30 | - | - | - | 0 / 0 | 0.0 (0.0) | 0.0 | 0 / - | 0.0 | - |";
    assert_eq!(row(&said, "standalone S2"), running);
    // fails with: a hold over before the window
    assert_eq!(row(&said, "standalone S0"), "");
    assert!(said.stdout.contains("2 tasks: 3 compile requests made 5 compiler runs; where both crate counts are known, 8 rebuilt and 5 expected."), "{}", said.stdout);
    // the running one is not counted
    assert!(said.stdout.contains("\nDONE UNREAD 0 "));
    // a window that ends before a task's take leaves it out
    let early = ask(&root, &["--since", "4h", "--until", "2026-12-29T09:45:00Z"]);
    assert!(
        row(&early, "standalone S0").contains("| released | 30 |"),
        "{}",
        early.stdout
    );
    assert_eq!(row(&early, "standalone S1"), "");
}

// Catches the lines of 2026-12-23, which name neither their run nor their crates, counted a request a line, or their crates given as 0.
// Asserts GATE_TIME_ATTRIBUTED.compile_by_crate.
#[test]
fn a_day_before_the_lines_named_their_run_is_read_by_its_gaps() {
    let root = repo("builders-table-old");
    crates(&root);
    let common = root.join(".git");
    let log = pool(&[
        ("10:00:00", "take", "516 T19", ""),
        ("11:00:00", "done", "516 T19", ""),
    ]);
    std::fs::write(common.join(karo_text::names::POOL_LOG), log).unwrap();
    let lines = [
        phase("rust", "build", ("01:00", "02:00"), ",\"compiled\":3"),
        phase("rust", "build", ("02:15", "03:00"), ",\"compiled\":1"),
        phase("rust", "build", ("04:00", "05:00"), ",\"compiled\":1"),
    ];
    let events = common.join("karo-events");
    std::fs::create_dir_all(&events).unwrap();
    std::fs::write(events.join("516-x.jsonl"), lines.concat()).unwrap();
    let said = ask(&root, &[]);
    assert!(
        row(&said, "516 T19").contains("| - | - | - | 2 / 3 | 2.8 (1.0) | 0.0 | - / - |"),
        "{}",
        said.stdout
    );
    assert!(said.stdout.contains("\nDONE UNREAD 1 "));
}

// Catches a tree taken again with no release read as held by both, and a repair's second hold told as another task's.
#[test]
fn a_hold_ends_at_its_release_or_the_next_take() {
    let log = pool(&[
        ("10:00:00", "release", "standalone S1", ""),
        ("10:00:00", "done", "standalone S1", ""),
        ("10:00:00", "take", "standalone S1", ""),
        ("10:10:00", "brief", "standalone S1", ""),
        ("10:20:00", "rehold", "standalone S2", ""),
        (
            "10:30:00",
            "withdrawn",
            "standalone S2",
            ",\"commit\":\"abc\"",
        ),
        ("10:40:00", "release", "standalone S2", ""),
    ]);
    let got = holds(&format!("cut\n{{\"event\":\"take\"}}\n{log}"));
    let told: Vec<_> = got
        .iter()
        .map(|h| (h.task.as_str(), h.state.as_str(), h.to.map(|t| t - h.from)))
        .collect();
    let want = [
        ("standalone S1", "running", Some(1200.0)),
        ("standalone S2", "withdrawn", Some(1200.0)),
    ];
    assert_eq!(told, want);
    // fails with: the commit that had built it is another task's
    assert_eq!(got[1].commit, None);
}

#[test]
fn a_window_or_a_place_that_cannot_be_read_is_said() {
    let root = repo("builders-table-refused");
    let door = ["builders-table".to_owned(), "--nope".to_owned()];
    assert_eq!(crate::measure::cli(&door, &root).code, 2);
    let backwards = ask(&root, &["--until", "2026-12-01T00:00:00Z"]);
    assert_eq!(
        (backwards.code, backwards.stderr.as_str()),
        (1, "builders-table: SINCE is not before UNTIL\n")
    );
    assert!(ask(&root, &[]).stderr.contains("builder-pool.log"));
    let outside = karo_os::tempdir::TempDir::new("builders-table-outside");
    assert!(ask(&outside, &[]).stderr.contains("is in no repository"));
}
