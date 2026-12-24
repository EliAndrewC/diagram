// The compilers outside the token pool, named by their cargo in a sample past the pool's count.

use std::path::Path;

use serde_json::json;

use super::{put, world};
use crate::measure::sampler::sample;

// A process `pid` of the fixture `/proc` under `parent`, with its words and its environment.
fn process(
    proc: &Path,
    (pid, parent): (u32, u32),
    comm: &str,
    args: &[&str],
    env: &[(&str, &str)],
) {
    let dir = proc.join(pid.to_string());
    let env: Vec<String> = env.iter().map(|(k, v)| format!("{k}={v}")).collect();
    put(&dir.join("comm"), &format!("{comm}\n"));
    put(
        &dir.join("status"),
        &format!("Name:\t{comm}\nPPid:\t{parent}\n"),
    );
    put(&dir.join("cmdline"), &format!("{}\0", args.join("\0")));
    put(&dir.join("environ"), &format!("{}\0", env.join("\0")));
}

const PIPE: (&str, &str) = (
    "CARGO_MAKEFLAGS",
    "-j --jobserver-fds=8,9 --jobserver-auth=8,9",
);

// Catches: a cargo outside the pool left unnamed, one in it named, a rustc gone since the count read as one with no jobserver, and a
// rustc whose cargo stands behind a wrapper, is not there, or has no target directory in its environment, given no owner or place.
#[test]
fn a_sample_past_the_pool_s_count_names_each_cargo_whose_rustc_are_outside_it() {
    let (_dir, env) = world("off-pool");
    put(&env.slots.join("compiler-places"), "3\n");
    let proc = &env.proc;
    let ours = format!(
        "-j --jobserver-auth=fifo:{}/jobserver-7-1",
        env.slots.display()
    );
    let ours = ("CARGO_MAKEFLAGS", ours.as_str());
    // the fixture's own two rustc have no environment: gone since they were counted
    // in the pool
    process(proc, (100, 1), "cargo", &["cargo", "build"], &[ours]);
    process(proc, (101, 100), "rustc", &["rustc"], &[ours]);
    // outside it: two of one cargo, the second under a wrapper
    let target = ("CARGO_TARGET_DIR", "/tmp/split/target");
    let args = ["cargo", "test", "-j", "3"];
    process(proc, (200, 50), "cargo", &args, &[target]);
    process(proc, (201, 200), "rustc", &["rustc"], &[PIPE, target]);
    process(proc, (202, 200), "time", &["time", "rustc"], &[PIPE]);
    process(proc, (203, 202), "rustc", &["rustc"], &[PIPE]);
    // no target directory in the environment, and another pool's fifo
    let other = ("CARGO_MAKEFLAGS", "--jobserver-auth=fifo:/elsewhere/js");
    let out = ["rustc", "--out-dir", "/w/target/debug/deps"];
    process(proc, (300, 1), "cargo", &["cargo", "check"], &[("A", "b")]);
    process(proc, (301, 300), "rustc", &out, &[other]);
    // no cargo above: the parent, and the rustc itself where that is gone
    process(proc, (400, 1), "bash", &["bash", "x.sh"], &[("A", "b")]);
    process(proc, (401, 400), "rustc", &["rustc", "a.rs"], &[("A", "b")]);
    process(proc, (501, 499), "rustc", &["rustc", "b.rs"], &[("A", "b")]);
    let row = sample(&env, 0);
    assert_eq!(row["rustc"], 8);
    assert_eq!(
        row["off_pool"],
        json!([
            {"pid": 200, "comm": "cargo", "rustc": 2, "args": "cargo test -j 3", "target": "/tmp/split/target", "jobserver": "8,9"},
            {"pid": 300, "comm": "cargo", "rustc": 1, "args": "cargo check", "target": "/w/target/debug/deps", "jobserver": "fifo:/elsewhere/js"},
            {"pid": 400, "comm": "bash", "rustc": 1, "args": "bash x.sh", "target": "", "jobserver": "none"},
            {"pid": 501, "comm": "rustc", "rustc": 1, "args": "rustc b.rs", "target": "", "jobserver": "none"},
        ])
    );
}

// Catches: the field written at the count, or for a pool's own rustc past it, and a count that does not follow the setting or the
// memory limit the builds follow.
#[test]
fn nothing_is_named_up_to_the_count_the_builds_read_or_where_every_rustc_is_in_the_pool() {
    let (_dir, env) = world("off-pool-count");
    process(&env.proc, (201, 1), "rustc", &["rustc"], &[PIPE]);
    let named = || sample(&env, 0).get("off_pool").is_some();
    // three rustc: under the default, at the setting, past it
    assert!(!named());
    put(&env.slots.join("compiler-places"), "3\n");
    assert!(!named());
    put(&env.slots.join("compiler-places"), "2\n");
    assert!(named());
    // a low memory limit lowers the setting's count
    put(&env.slots.join("compiler-places"), "3\n");
    put(&env.cgroup.join("memory.max"), "4294967296\n");
    assert!(named());
    let flags = format!(
        "--jobserver-auth=fifo:{}/jobserver-7-1",
        env.slots.display()
    );
    let ours = ("CARGO_MAKEFLAGS", flags.as_str());
    process(&env.proc, (201, 1), "rustc", &["rustc"], &[ours]);
    assert!(!named());
}
