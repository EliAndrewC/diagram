// What each kind of tree uses: the sample's sums by tree, and the report's lines over a window of them.

use std::os::unix::fs::symlink;
use std::path::Path;

use karo_text::layout::Layout;
use serde_json::{json, Map, Value};

use super::{put, world};
use crate::measure::sampler::kinds::{lines, pages};
use crate::measure::sampler::sample;

// A process `pid` of the fixture `/proc` working in `cwd`, of `kb` and with `ticks` in each of its four times.
fn process(proc: &Path, pid: &str, cwd: &Path, kb: u64, ticks: u64) {
    std::fs::create_dir_all(proc.join(pid)).unwrap();
    symlink(cwd, proc.join(pid).join("cwd")).unwrap();
    put(
        &proc.join(pid).join("smaps_rollup"),
        &format!("Pss: {kb} kB\n"),
    );
    // a name with a space and a bracket in it, and the eleven fields before the times
    put(
        &proc.join(pid).join("stat"),
        &format!("{pid} (a b) c) S 1 2 3 4 5 6 7 8 9 10 {ticks} {ticks} {ticks} {ticks} 20 0\n"),
    );
}

#[test]
fn a_sample_holds_each_tree_s_memory_and_processor_time_by_the_kind_of_its_work() {
    let (dir, mut env) = world("kinds");
    // the pages trees stand beside the clone, so the clone is one step down, inside the directory the test removes
    env.common = dir.join("clone/git");
    std::fs::create_dir(dir.join("clone")).unwrap();
    std::fs::rename(dir.join("git"), &env.common).unwrap();
    let queue = Layout::from_common(&env.common).role_tree("pages3");
    std::fs::create_dir_all(&queue).unwrap();
    assert_eq!(pages(&env.common), [queue.clone()]);
    process(&env.proc, "21", &dir.join("b1"), 100, 5);
    process(&env.proc, "22", &dir.join("b1/rust"), 50, 1);
    process(&env.proc, "23", &dir.join("light1"), 10, 2);
    process(&env.proc, "24", &queue, 30, 3);
    // the lane's own tree is no builder's
    process(&env.proc, "25", &dir.join("land"), 1000, 9);
    assert_eq!(
        sample(&env, 0)["kinds"],
        json!({
            "code": {"b1": [150 * 1024, 24]},
            "light": {"light1": [10 * 1024, 8]},
            "research": {"pages3": [30 * 1024, 12]},
        })
    );
}

#[test]
fn the_report_gives_each_kind_s_trees_memory_and_cores_over_the_pairs_that_are_no_gap() {
    let gib = 1_u64 << 30;
    let row = |v: Value| v.as_object().cloned().unwrap();
    let rows: Vec<(f64, Map<String, Value>)> = vec![
        (0.0, row(json!({"anon": 1}))),
        (
            10.0,
            row(json!({"kinds": {"light": {"light1": [gib, 1000]}}})),
        ),
        // one second of processor in ten, and a tree new to the window, whose time so far is not counted
        (
            20.0,
            row(json!({"kinds": {"light": {"light1": [gib, 1100], "light2": [2 * gib, 9000]}}})),
        ),
        // its next task's processes have used less: nothing
        (30.0, row(json!({"kinds": {"light": {"light1": [gib, 5]}}}))),
        // a gap
        (
            500.0,
            row(json!({"kinds": {"light": {"light1": [gib, 9000]}}})),
        ),
    ];
    let given: Vec<(f64, &Map<String, Value>)> = rows.iter().map(|(t, r)| (*t, r)).collect();
    let said = lines(&given, 120.0);
    assert!(
        said.contains("documentation | 1 / 2 | 1.00 / 2.00 | 1.00 / 3.00 | 0.05"),
        "{said}"
    );
    assert!(
        said.contains("research | 0 / 0 | 0.00 / 0.00 | 0.00 / 0.00 | 0.00"),
        "{said}"
    );
    // one sample has no seconds between, and samples from before the field have no lines
    assert!(lines(&given[1..2], 120.0).contains("1.00 / 1.00 | 0.00"));
    assert_eq!(lines(&given[..1], 120.0), "");
}
