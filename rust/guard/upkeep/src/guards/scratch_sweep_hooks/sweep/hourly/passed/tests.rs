// What a sweep that freed next to nothing records of what it passed over.

use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use super::super::tests::{act, at, drop_held, hold, profile, put, world, written};
use crate::guards::scratch_sweep_hooks::Config;

// The last line of the sweep's record.
fn record(c: &Config) -> Value {
    let file = c.mirror.join(".git/karo-lane/disk-sweep.jsonl");
    let text = std::fs::read_to_string(file).unwrap();
    serde_json::from_str(text.lines().last().unwrap()).unwrap()
}

fn fill(path: &Path, bytes: usize) {
    put(path);
    std::fs::write(path, vec![7; bytes]).unwrap();
}

// Why `disk`'s record says that `folder` stayed; None where it does not name it.
fn why(line: &Value, disk: &str, folder: &str) -> Option<String> {
    let largest = line["passed"][disk]["largest"].as_array()?;
    let of = largest.iter().find(|f| f["folder"] == folder)?;
    Some(of["why"].as_str()?.to_owned())
}

// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn a_sweep_that_freed_little_records_the_largest_folders_it_passed_over_and_why() {
    let (_base, mut c) = world("passed");
    for (name, bytes) in [("b1", 900_000), ("b2", 600_000), ("coordinator", 300_000)] {
        fill(&c.cargo.join(name).join("debug/deps/big"), bytes);
        profile(&c.cargo.join(name).join("debug"));
    }
    put(&c.mirror.join(".git/karo-tmp-kept/top/x"));
    let build = hold(&c.cargo.join("b1/debug/deps"));
    act(&c, at(30));
    let line = record(&c);
    let said = |folder: &str| why(&line, "image", folder).unwrap();
    assert_eq!(said("b1"), "its own build runs");
    assert!(said("b2").contains("not past its age"));
    assert!(said("karo-tmp-kept").contains("after its days"));
    let sizes: Vec<u64> = line["passed"]["image"]["largest"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["bytes"].as_u64().unwrap())
        .collect();
    assert!(sizes[0] >= 900_000 && sizes.is_sorted_by(|a, b| a >= b));
    assert!(line["free_after"].is_u64() && line["tmp_free_after"].is_u64());
    // out of time: no tree is reached, and with no time to size none is sized
    c.hourly.within = Duration::ZERO;
    act(&c, at(30));
    assert!(why(&record(&c), "image", "b2").unwrap().contains("ran out"));
    c.hourly.sizing = Duration::ZERO;
    act(&c, at(30));
    drop_held(build);
    let line = record(&c);
    assert_eq!(line["passed"]["image"]["unsized"], 4);
    assert_eq!(line["passed"]["image"]["largest"], serde_json::json!([]));
    // a sweep that freed enough sizes nothing
    c.hourly.little = 0;
    act(&c, at(30));
    assert_eq!(record(&c)["passed"], serde_json::json!({}));
}

// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn each_folder_left_in_tmp_says_why() {
    let (_base, mut c) = world("passed-tmp");
    for f in ["used/x", "fresh/x", "claude-1/-p/s1/notes", "meets/x"] {
        put(&c.tmp.join(f));
    }
    let fifo = c.tmp.join("meets/pipe");
    let made = std::process::Command::new("mkfifo").arg(&fifo).status();
    assert!(made.unwrap().success());
    written(&c.tmp.join("fresh"), at(29));
    let held = hold(&c.tmp.join("used"));
    act(&c, at(30));
    let line = record(&c);
    let said = |folder: &str| why(&line, "tmp", folder).unwrap();
    assert!(said("used").contains("live process"));
    assert!(said("fresh").contains("lately"));
    assert!(said("meets").contains("pipe"));
    assert!(said("claude-1/-p/s1").contains("session's own"));
    // no room to move it to, then no time
    put(&c.tmp.join("work/x"));
    c.floor = u64::MAX / 2;
    act(&c, at(30));
    assert!(why(&record(&c), "tmp", "work").unwrap().contains("no room"));
    c.hourly.within = Duration::ZERO;
    act(&c, at(30));
    drop_held(held);
    assert!(why(&record(&c), "tmp", "work").unwrap().contains("ran out"));
}
