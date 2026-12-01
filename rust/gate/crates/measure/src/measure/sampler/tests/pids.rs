//! The process slots (463 T108): each sample's `pids` (the cgroup's `pids.current` and `pids.max`) and `pid_top`, the command
//! names holding the most tasks - at 2026-12-01 17:24Z the container reached its 2,048 and five hook suites failed to fork, and no
//! sample said what filled it.

use serde_json::json;

use super::{put, world};
use crate::measure::sampler::sample;

#[test]
fn a_sample_records_the_process_slots_and_the_names_that_hold_them() {
    let (_dir, env) = world("pids");
    put(&env.cgroup.join("pids.current"), "1900\n");
    put(&env.cgroup.join("pids.max"), "2048\n");
    // threads are tasks: one `node` of 40 threads outweighs two single-threaded `rustc`
    put(&env.proc.join("21/comm"), "node\n");
    put(&env.proc.join("21/status"), "Name:\tnode\nThreads:\t40\n");
    put(&env.proc.join("11/status"), "Name:\trustc\nThreads:\t3\n");
    let row = sample(&env, 0);
    assert_eq!(row["pids"], json!({"current": 1900, "max": 2048}));
    assert_eq!(
        row["pid_top"],
        json!([
            {"comm": "node", "procs": 1, "threads": 40},
            {"comm": "rustc", "procs": 2, "threads": 4},
            {"comm": "cargo", "procs": 1, "threads": 1}
        ])
    );
    // no limit (`max`): the count kept, the limit left out
    put(&env.cgroup.join("pids.max"), "max\n");
    assert_eq!(sample(&env, 0)["pids"], json!({"current": 1900}));
    // no pids controller: nothing said of it
    std::fs::remove_file(env.cgroup.join("pids.current")).unwrap();
    assert!(sample(&env, 0).get("pids").is_none());
}
