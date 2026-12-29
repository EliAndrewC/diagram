// Only runs that did the work, and like with like.

use std::path::Path;

use serde_json::json;

use super::{cli, median_seconds, run_count};

fn put(root: &Path, name: &str, row: &serde_json::Value) {
    let path = root.join(".git/karo-records/run-log").join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, row.to_string()).unwrap();
}

// Asserts GUARD_FIRINGS_LOGGED.no_typed_duration.
// Asserts TARGET_TIME_RATCHETED.done_on_the_median.
// Asserts TARGET_TIME_RATCHETED.full_runs_only.
#[test]
fn the_median_ignores_short_circuits_failures_and_other_scopes() {
    let root = crate::checks::scratch("gatecost");
    let rows = [
        ("green", "reference", 100, 3, false),
        ("already-verified", "reference", 0, 9, false),
        ("failed:test", "reference", 4, 3, false),
        ("green", "full", 900, 3, false),
        ("green", "reference", 30, 5, true),
    ];
    let mut n = 0;
    for (result, scope, seconds, times, incremental) in rows {
        for _ in 0..times {
            let mut row = json!({"utc": format!("2026-08-30T{n:02}:00:00Z"), "target": "done", "scope": scope, "seconds": seconds, "result": result});
            if incremental {
                row["mode"] = json!("incremental");
            }
            put(&root, &format!("{n}.json"), &row);
            n += 1;
        }
    }
    put(&root, "broken.json", &json!(null));
    std::fs::write(root.join(".git/karo-records/run-log/notjson.json"), "x").unwrap();
    assert_eq!(median_seconds(&root, "done", Some("reference")), Some(100));
    assert_eq!(median_seconds(&root, "nothing", None), None);
}

// `tree` a worktree whose git directory is `<common>/worktrees/<role>`: its `.git` is a file, not a directory.
fn worktree(tree: &Path, common: &Path, role: &str) {
    let gitdir = common.join("worktrees").join(role);
    std::fs::create_dir_all(&gitdir).unwrap();
    std::fs::write(gitdir.join("commondir"), "../..\n").unwrap();
    std::fs::create_dir_all(tree).unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", gitdir.display())).unwrap();
}

// Every tree (`<checkout>/.worktrees/<role>`) writes to the one store of the common directory it shares with the main checkout, so
// a builder's tree and the checkout read the same runs, the last 25 only.
// Asserts GUARD_FIRINGS_LOGGED.no_typed_duration.
// Asserts TARGET_TIME_RATCHETED.done_on_the_median.
#[test]
fn a_tree_and_the_main_checkout_read_the_one_store_and_only_the_last_25() {
    let main = crate::checks::scratch("gatecost-layouts");
    let row =
        |s: i64, utc: &str| json!({"target": "done", "result": "green", "seconds": s, "utc": utc});
    put(&main, "m.json", &row(10, "2026-01-01"));
    let common = main.join(".git");
    let coordinator = crate::layout_world::coordinator_of(&main);
    worktree(&coordinator, &common, "coordinator");
    let tree = main.join(".worktrees/b1");
    worktree(&tree, &common, "b1");
    assert_eq!(run_count(&tree, "done", None), 1);
    assert_eq!(median_seconds(&tree, "done", None), Some(10));
    assert_eq!(run_count(&main, "done", None), 1);
    for n in 0..30 {
        put(
            &main,
            &format!("{n}.json"),
            &row(n, &format!("2026-02-{n:02}")),
        );
    }
    assert_eq!(run_count(&tree, "done", None), 25);
    assert_eq!(median_seconds(&tree, "done", None), Some(17));
}

fn ask(root: &Path, words: &[&str]) -> String {
    let owned: Vec<String> = words.iter().map(|s| (*s).to_owned()).collect();
    cli(&owned, root).stdout
}

// Asserts GUARD_FIRINGS_LOGGED.no_typed_duration.
// Asserts TARGET_TIME_RATCHETED.few_runs_on_the_run.
#[test]
fn the_command_line_prints_the_figure_or_nothing() {
    let root = crate::checks::scratch("gatecost-cli");
    put(
        &root,
        "0.json",
        &json!({"target": "done", "result": "green", "seconds": 7, "scope": "reference", "utc": "u"}),
    );
    assert_eq!(ask(&root, &["done"]), "7\n");
    assert_eq!(ask(&root, &[]), "");
    assert_eq!(ask(&root, &["nothing"]), "");
    assert_eq!(ask(&root, &["--count", "done", "reference"]), "1\n");
    assert_eq!(ask(&root, &["--count", "done", "full"]), "0\n");
}
