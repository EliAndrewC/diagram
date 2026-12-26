// The re-file's BY A BARE ID rule: an agent's line whose task is no task of its log's feature, and whose dispatch's brief names that task
// bare, is moved to the one other feature that has it. The lines are a plan review's and an arbiter's, filed under a feature that has
// nothing to do with either.

use std::path::Path;

use serde_json::Value;

use l7r_text::env::Rooted;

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
                e["id"].as_str().unwrap_or("-"),
                e["task"].as_str().unwrap_or("-"),
                e.get("fallback").is_some()
            )
        })
        .collect()
}

fn line(id: &str, by: &str, task: &str, t: &str) -> String {
    format!(
        "{{\"id\":\"{id}\",\"ev\":\"PreToolUse\",\"t\":\"{t}\",\"sid\":\"s\",\"task\":\"{task}\",\"fallback\":true,\"by\":\"{by}\"}}\n"
    )
}

#[test]
fn a_bare_id_one_other_feature_has_moves_there_once() {
    let d = l7r_gate_core::ci::fixtures::no_repo("measure-refile-bare");
    put(
        &d.join("specs/open/features/461-b/tasks.md"),
        "- [ ] T01 x\n",
    );
    put(
        &d.join("specs/open/features/462-e/tasks.md"),
        "- [ ] T580 x\n- [ ] T03 y\n",
    );
    put(
        &d.join("specs/open/features/385-c/tasks.md"),
        "- [ ] T03 z\n",
    );
    let subagents = d.join("projects/p/s/subagents");
    for (aid, description) in [
        ("A1", "Plan review T580 section"),
        ("A2", "Plan review T03"),
        ("A3", "Plan review T5800"),
        ("A4", "Plan review T01"),
    ] {
        put(
            &subagents.join(format!("agent-{aid}.meta.json")),
            &format!("{{\"description\":\"{description}\"}}"),
        );
    }
    let ev = d.join("events");
    let late = "2026-12-01T10:00:00Z";
    put(
        &ev.join("461-b.jsonl"),
        &[
            line("580", "A1", "T580", late),
            // written before `WRITER_SINCE`: no start names it, so the bare id places it after the task-id and fallback rules
            line("old", "A1", "T580", "2026-11-01T10:00:00Z"),
            // kept: an id two other features have; a brief naming another id; a task of the log's own; no brief on disk
            line("two", "A2", "T03", late),
            line("other", "A3", "T580", late),
            line("own", "A4", "T01", late),
            line("none", "A9", "T580", late),
        ]
        .concat(),
    );
    let a: Vec<String> = [
        "--root",
        &d.display().to_string(),
        "--dir",
        &ev.display().to_string(),
        "--projects",
        &d.join("projects").display().to_string(),
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    let run = |extra: &[&str]| {
        let mut a = a.clone();
        a.extend(extra.iter().map(|s| (*s).to_owned()));
        super::cli_in(&a, Rooted::with(".", &[]).reader())
    };
    let dry = run(&["--dry-run"]);
    assert!(
        dry.stdout.contains(
            "refile: 461-b -> 462-e: 2 lines (0 by brief, 0 by task id, 2 by a bare id)\n"
        ),
        "{}",
        dry.stdout
    );
    let r = run(&[]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        rows(&ev.join("461-b.jsonl")),
        [
            "two:T03:true",
            "other:T580:true",
            "own:T01:true",
            "none:T580:true"
        ]
    );
    assert_eq!(
        rows(&ev.join("462-e.jsonl")),
        ["580:T580:false", "old:T580:false"]
    );
    let again = run(&[]).stdout;
    assert!(again.contains("refile: 0 lines moved\n"), "{again}");
}
