//! The re-file's BY THE POOL'S HOLD rule (feature 471 T13): a pool tree's `Phase` line moved to the log of the feature its tree's
//! holder was held for, its task the holder's - the shapes of 2026-11-27: diagram-backlog-b1's lines the writer filed under no feature
//! before 451 T529 (`_unassigned.jsonl`, marked `fallback`), and diagram-backlog-t269's lines in 451's log under its stale `T285`
//! while the tree was held for 461 T08.

use std::path::Path;

use serde_json::Value;

use l7r_shared::env::Rooted;

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn rows(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .map(|e| {
            format!(
                "{}:{}:{}",
                e["step"].as_str().unwrap_or("-"),
                e["task"].as_str().unwrap_or("-"),
                e.get("fallback").is_some()
            )
        })
        .collect()
}

fn phase(tree: &str, t0: &str, step: &str, task: Option<&str>, fallback: bool) -> String {
    let task = task.map_or(String::new(), |t| format!(",\"task\":\"{t}\""));
    let fell = if fallback { ",\"fallback\":true" } else { "" };
    format!(
        "{{\"ev\":\"Phase\",\"step\":\"{step}\",\"t0\":\"{t0}\",\"t\":\"{t0}\",\"make\":\"rust-test\",\"clone\":\"/c/.clones/{tree}\",\"sid\":\"s\"{task}{fell}}}\n"
    )
}

fn world(d: &Path) {
    put(
        &d.join("specs/451-a/tasks.md"),
        "- [ ] T285 x\n- [ ] T274 y\n",
    );
    put(
        &d.join("specs/461-b/tasks.md"),
        "- [ ] T08 x\n- [ ] T43 y\n- [ ] T44 z\n",
    );
    put(
        &d.join(".git/builder-pool.log"),
        concat!(
            "{\"utc\":\"2026-11-26T20:38:58Z\",\"event\":\"make\",\"tree\":\"/c/.clones/b1\",\"detail\":\"451 T274\"}\n",
            "{\"utc\":\"2026-11-26T21:38:22Z\",\"event\":\"release\",\"tree\":\"/c/.clones/b1\",\"detail\":\"451 T274\"}\n",
            "{\"utc\":\"2026-11-27T19:17:43Z\",\"event\":\"take\",\"tree\":\"/c/.clones/t269\",\"detail\":\"461 T08\"}\n",
            "{\"utc\":\"2026-11-27T19:29:25Z\",\"event\":\"release\",\"tree\":\"/c/.clones/t269\",\"detail\":\"461 T08\"}\n",
            "{\"utc\":\"2026-11-27T19:30:44Z\",\"event\":\"take\",\"tree\":\"/c/.clones/t269\",\"detail\":\"461 T43,T44\"}\n",
            "{\"utc\":\"2026-11-27T19:41:11Z\",\"event\":\"release\",\"tree\":\"/c/.clones/t269\",\"detail\":\"461 T43,T44\"}\n",
            "{\"utc\":\"2026-11-27T19:50:00Z\",\"event\":\"take\",\"tree\":\"/c/.clones/t269\",\"detail\":\"999 T01\"}\n",
        ),
    );
}

#[test]
fn a_pool_tree_s_phase_line_moves_to_its_holder_s_feature_once() {
    let d = crate::checks::scratch("measure-refile-hold");
    world(&d);
    let ev = d.join("events");
    let unfiled = [
        phase("b1", "2026-11-26T21:20:32Z", "build", None, true),
        // kept: before the hold; a tree the log does not know; another event than a Phase
        phase("b1", "2026-11-26T20:00:00Z", "early", None, true),
        phase("check", "2026-11-26T21:20:32Z", "notpool", None, true),
        "{\"ev\":\"Stop\",\"t\":\"2026-11-26T21:20:32Z\",\"clone\":\"/c/.clones/b1\"}\n".to_owned(),
    ]
    .concat();
    let stale = [
        phase("t269", "2026-11-27T19:23:56Z", "test", Some("T285"), false),
        // a bundle: a task of the holder's own kept, another the holder's first
        phase("t269", "2026-11-27T19:36:26Z", "own", Some("T44"), false),
        phase("t269", "2026-11-27T19:36:50Z", "slot", Some("T285"), false),
        // kept: a tree held for a feature with no spec directory here; a line its own log's holder already holds
        phase(
            "t269",
            "2026-11-27T19:55:00Z",
            "nospec",
            Some("T285"),
            false,
        ),
        phase("b1", "2026-11-26T21:30:00Z", "home", Some("T285"), false),
    ]
    .concat();
    put(&ev.join("_unassigned.jsonl"), &unfiled);
    put(&ev.join("451-a.jsonl"), &stale);
    let root = d.display().to_string();
    let dir = ev.display().to_string();
    let projects = d.join("projects").display().to_string();
    let run = |extra: &[&str]| {
        let mut a = vec![
            "--root",
            root.as_str(),
            "--dir",
            &dir,
            "--projects",
            &projects,
        ];
        a.extend_from_slice(extra);
        let a: Vec<String> = a.iter().map(|s| (*s).to_owned()).collect();
        super::cli_in(&a, Rooted::with(".", &[]).reader())
    };
    let dry = run(&["--dry-run"]);
    assert_eq!(dry.code, 0, "{}", dry.stderr);
    for want in [
        "refile: _unassigned -> 451-a: 1 lines (0 by brief, 0 by task id, 1 by the pool's hold)\n",
        "refile: 451-a -> 461-b: 3 lines (0 by brief, 0 by task id, 3 by the pool's hold)\n",
        "refile: 4 lines moved (dry run: nothing written)\n",
    ] {
        assert!(dry.stdout.contains(want), "{want:?} in {}", dry.stdout);
    }
    let r = run(&[]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        rows(&ev.join("_unassigned.jsonl")),
        ["early:-:true", "notpool:-:true", "-:-:false"]
    );
    assert_eq!(
        rows(&ev.join("451-a.jsonl")),
        ["nospec:T285:false", "home:T285:false", "build:T274:false"]
    );
    assert_eq!(
        rows(&ev.join("461-b.jsonl")),
        ["test:T08:false", "own:T44:false", "slot:T43:false"]
    );
    let again = run(&[]);
    assert!(
        again.stdout.contains("refile: 0 lines moved\n"),
        "{}",
        again.stdout
    );
}
