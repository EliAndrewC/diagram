// Only runs that did the work, and like with like.

use std::path::Path;

use serde_json::json;

use super::{class_count, cli, median_seconds};

fn put(root: &Path, name: &str, row: &serde_json::Value) {
    let path = root.join(".git/l7r-records/run-log").join(name);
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
    std::fs::write(root.join(".git/l7r-records/run-log/notjson.json"), "x").unwrap();
    assert_eq!(
        median_seconds(&root, "done", Some("reference"), None),
        Some(100)
    );
    assert_eq!(median_seconds(&root, "nothing", None, None), None);
}

// Asserts TARGET_TIME_RATCHETED.warm_and_cold_apart.
#[test]
fn a_class_median_excludes_entries_that_carry_no_class() {
    let root = crate::checks::scratch("gatecost-class");
    let base = |seconds: i64, utc: &str, cache: Option<&str>| {
        let mut r = json!({"target": "done", "scope": "reference", "result": "green", "seconds": seconds, "utc": utc});
        if let Some(c) = cache {
            r["cache"] = json!(c);
        }
        r
    };
    put(&root, "0.json", &base(900, "2026-01-01", None));
    put(&root, "1.json", &base(100, "2026-01-02", Some("warm")));
    put(&root, "2.json", &base(700, "2026-01-03", Some("cold")));
    assert_eq!(
        median_seconds(&root, "done", Some("reference"), Some("warm")),
        Some(100)
    );
    assert_eq!(
        median_seconds(&root, "done", Some("reference"), Some("cold")),
        Some(700)
    );
    assert_eq!(
        class_count(&root, "done", Some("reference"), Some("warm")),
        1
    );
    assert_eq!(
        median_seconds(&root, "done", Some("reference"), None),
        Some(700)
    );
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
    assert_eq!(class_count(&tree, "done", None, None), 1);
    assert_eq!(median_seconds(&tree, "done", None, None), Some(10));
    assert_eq!(class_count(&main, "done", None, None), 1);
    for n in 0..30 {
        put(
            &main,
            &format!("{n}.json"),
            &row(n, &format!("2026-02-{n:02}")),
        );
    }
    assert_eq!(class_count(&tree, "done", None, None), 25);
    assert_eq!(median_seconds(&tree, "done", None, None), Some(17));
}

fn ask(root: &Path, words: &[&str]) -> String {
    let owned: Vec<String> = words.iter().map(|s| (*s).to_owned()).collect();
    cli(&owned, root).stdout
}

// Asserts GUARD_FIRINGS_LOGGED.no_typed_duration.
#[test]
fn the_command_line_prints_the_figure_or_nothing() {
    let root = crate::checks::scratch("gatecost-cli");
    put(
        &root,
        "0.json",
        &json!({"target": "done", "result": "green", "seconds": 7, "scope": "reference", "utc": "u", "cache": "warm"}),
    );
    assert_eq!(ask(&root, &["done"]), "7\n");
    assert_eq!(ask(&root, &[]), "");
    assert_eq!(ask(&root, &["nothing"]), "");
    assert_eq!(ask(&root, &["--count", "done", "reference", ""]), "1\n");
    assert_eq!(ask(&root, &["--count", "done", "reference", "cold"]), "0\n");
}

// Asserts TARGET_TIME_RATCHETED.warm_and_cold_apart.
#[test]
fn a_class_in_the_third_word_filters_the_median() {
    let root = crate::checks::scratch("gatecost-third");
    let row = |s: i64, cache: &str| json!({"target": "done", "result": "green", "scope": "reference", "seconds": s, "utc": "u", "cache": cache});
    put(&root, "0.json", &row(100, "warm"));
    put(&root, "1.json", &row(700, "cold"));
    assert_eq!(ask(&root, &["done", "reference", "warm"]), "100\n");
    assert_eq!(ask(&root, &["done", "reference", "cold"]), "700\n");
    assert_eq!(ask(&root, &["done", "reference", ""]), "400\n");
}
