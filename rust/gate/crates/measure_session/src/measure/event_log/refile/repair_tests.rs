// The re-file's BY THE LANE'S REPAIR rule: a line of a repair's work is moved to the feature its entry in `l7r-lane/repairs.jsonl` names.
// Two shapes are tried: a repair builder's lines, filed by feature.json's fallback with the bare task its brief names (`Repair r56:
// T605's sha256 reds`), and the hand-in's own `Phase` lines, booked to the repair's id.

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

// An agent's tool line of agent `by` (none: the main session's), booked to `task`, marked as the writer's fallback.
fn line(id: &str, by: &str, task: &str, make: &str) -> String {
    let by = if by.is_empty() {
        String::new()
    } else {
        format!(",\"by\":\"{by}\"")
    };
    let make = if make.is_empty() {
        String::new()
    } else {
        format!(",\"make\":\"{make}\"")
    };
    format!(
        "{{\"id\":\"{id}\",\"ev\":\"PreToolUse\",\"t\":\"2026-12-01T10:00:00Z\",\"sid\":\"s\",\"task\":\"{task}\",\"fallback\":true{by}{make}}}\n"
    )
}

fn world(d: &Path) {
    put(
        &d.join("specs/open/features/462-e/tasks.md"),
        "- [ ] T605 x\n",
    );
    put(
        &d.join("specs/open/features/461-b/tasks-done.md"),
        "- [x] T191 x\n- [x] T203 y\n",
    );
    put(
        &d.join("specs/open/features/464-d/tasks.md"),
        "- [ ] T62 x\n",
    );
    put(
        &d.join(".git/l7r-lane/repairs.jsonl"),
        concat!(
            "{\"repair\":\"r56\",\"feature\":\"462-e\",\"tasks\":[\"T605\"],\"kind\":\"fix\",\"why\":\"red\"}\n",
            "{\"repair\":\"r73\",\"feature\":\"461-b\",\"tasks\":[\"T203\",\"461:T191\"],\"kind\":\"fix\",\"why\":\"red\"}\n",
            "{\"repair\":\"r87\",\"feature\":\"464-d\",\"tasks\":[],\"kind\":\"integrate\",\"why\":\"main\"}\n",
            "{\"repair\":\"r104\",\"feature\":\"\",\"tasks\":[],\"kind\":\"integrate\",\"why\":\"main\"}\n",
            "{\"repair\":\"r9\",\"feature\":\"999-gone\",\"tasks\":[\"T1\"],\"kind\":\"fix\",\"why\":\"red\"}\n",
            "torn",
        ),
    );
    let subagents = d.join("projects/p/s/subagents");
    for (aid, description) in [
        ("A1", "Repair r56: T605's sha256 reds"),
        ("A2", "repair r73: T203+T191 review findings"),
        ("A3", "Repair r999: an entry nobody filed"),
    ] {
        put(
            &subagents.join(format!("agent-{aid}.meta.json")),
            &format!("{{\"description\":\"{description}\"}}"),
        );
    }
}

#[test]
fn a_repair_s_lines_move_to_its_entry_s_feature_once() {
    let d = l7r_gate_core::ci::fixtures::no_repo("measure-refile-repair");
    world(&d);
    let ev = d.join("events");
    let in_464 = [
        line("605", "A1", "T605", ""),
        line("191", "A2", "T191", ""),
        // a task of the log's own, in the repair's dispatch: the entry's first task
        line("first", "A2", "T62", ""),
        // kept: a `T=` the line carries of its log's feature; a brief naming no entry filed; the entry's own feature's log
        line("tick", "A1", "T62", "tick"),
        line("unknown", "A3", "T605", ""),
        line("home", "", "r87", ""),
    ]
    .concat();
    let in_461 = [
        // the hand-in's own lines, booked to the repair's id: its entry's feature, the id kept where the entry names no task
        line("r87", "", "r87", ""),
        // kept: the taking of main's, whose owner this clone lacks; an entry whose feature has no spec directory here
        line("r104", "", "r104", ""),
        line("r9", "", "r9", ""),
    ]
    .concat();
    put(&ev.join("464-d.jsonl"), &in_464);
    put(&ev.join("461-b.jsonl"), &in_461);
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
        "refile: 461-b -> 464-d: 1 lines (0 by brief, 0 by task id, 1 by the lane's repair)\n",
        "refile: 464-d -> 461-b: 2 lines (0 by brief, 0 by task id, 2 by the lane's repair)\n",
        "refile: 464-d -> 462-e: 1 lines (0 by brief, 0 by task id, 1 by the lane's repair)\n",
        "refile: 4 lines moved (dry run: nothing written)\n",
        "refile: left in 461-b: 2 lines by task - r104 1, r9 1\n",
    ] {
        assert!(dry.stdout.contains(want), "{want:?} in {}", dry.stdout);
    }
    let r = run(&[]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        rows(&ev.join("464-d.jsonl")),
        [
            "tick:T62:true",
            "unknown:T605:true",
            "home:r87:true",
            "r87:r87:false"
        ]
    );
    assert_eq!(
        rows(&ev.join("461-b.jsonl")),
        [
            "r104:r104:true",
            "r9:r9:true",
            "191:T191:false",
            "first:T203:false"
        ]
    );
    assert_eq!(rows(&ev.join("462-e.jsonl")), ["605:T605:false"]);
    let again = run(&[]);
    assert!(
        again.stdout.contains("refile: 0 lines moved\n"),
        "{}",
        again.stdout
    );
}

#[test]
fn a_clone_with_no_repairs_file_places_nothing_by_repair() {
    let d = l7r_gate_core::ci::fixtures::no_repo("measure-refile-repair-none");
    put(
        &d.join("specs/open/features/464-d/tasks.md"),
        "- [ ] T62 x\n",
    );
    let ev = d.join("events");
    put(&ev.join("464-d.jsonl"), &line("r87", "", "r87", ""));
    let a: Vec<String> = [
        "--root",
        &d.display().to_string(),
        "--dir",
        &ev.display().to_string(),
        "--projects",
        &d.join("projects").display().to_string(),
        "--dry-run",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    let r = super::cli_in(&a, Rooted::with(".", &[]).reader());
    assert!(
        r.stdout
            .contains("refile: left in 464-d: 1 lines by task - r87 1\n"),
        "{}",
        r.stdout
    );
}
