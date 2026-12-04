//! The lines 471 T23's rules still left (471 T25; `make events-refile DRY=1` on the mirror's logs, 2026-12-03: 504 lines): the
//! taking of main's repairs, whose entries name no feature (r104, r106, r145, r170: 53 lines); a fix-up's brief naming its repair
//! (`Fix-up r154 for lane-104`); a later line whose brief names a feature that has its task and its log's lacks (`Build 474 T24`
//! in 475's log, and its own dispatches of agents whose briefs name none); a bare id several features have that the dispatch's prompt names with its feature (`Carry out the T144 ledger
//! ruling`, its prompt `ask:463-t144-land-ledger`: 231 lines in `_unassigned`); and a repair's own lines already in its feature's log.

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
                "{}:{}",
                e["id"].as_str().unwrap_or("-"),
                e["task"].as_str().unwrap_or("-")
            )
        })
        .collect()
}

/// A line written after 451 T56's writer, of agent `by` (none: the main session's), booked to `task`; `extra` its other fields.
fn line(id: &str, by: &str, task: &str, extra: &str) -> String {
    let by = if by.is_empty() {
        String::new()
    } else {
        format!(",\"by\":\"{by}\"")
    };
    format!(
        "{{\"id\":\"{id}\",\"ev\":\"PreToolUse\",\"t\":\"2026-12-02T21:00:00Z\",\"sid\":\"s\",\"task\":\"{task}\"{by}{extra}}}\n"
    )
}

fn world(d: &Path) {
    put(
        &d.join("specs/464-d/tasks.md"),
        "- [ ] T03 x\n- [ ] T62 y\n",
    );
    put(
        &d.join("specs/463-c/tasks-done.md"),
        "- [x] T127 x\n- [x] T144 y\n",
    );
    put(&d.join("specs/462-e/tasks.md"), "- [ ] T144 x\n");
    put(&d.join("specs/449-b/tasks.md"), "- [ ] T144 x\n");
    put(&d.join("specs/474-f/tasks.md"), "- [ ] T24 x\n");
    put(&d.join("specs/475-g/tasks.md"), "- [ ] T01 x\n");
    put(
        &d.join(".git/l7r-lane/repairs.jsonl"),
        concat!(
            "{\"repair\":\"r104\",\"feature\":\"\",\"tasks\":[],\"kind\":\"integrate\",\"why\":\"main\"}\n",
            "{\"repair\":\"r9\",\"feature\":\"\",\"tasks\":[],\"kind\":\"fix\",\"why\":\"red\"}\n",
            "{\"repair\":\"r123\",\"feature\":\"464-d\",\"tasks\":[],\"kind\":\"integrate\",\"why\":\"review\"}\n",
            "{\"repair\":\"r154\",\"feature\":\"463-c\",\"tasks\":[\"T127\"],\"kind\":\"fixup\",\"why\":\"fixup\"}\n",
        ),
    );
    let subagents = d.join("projects/p/s/subagents");
    for (aid, description, prompt) in [
        ("A1", "Fix-up r154 for lane-104", "Mend lane-104."),
        ("A2", "Build 474 T24: audit backfill", "BUILDER-BRIEF"),
        (
            "A3",
            "Carry out the T144 ledger ruling",
            "carries out the ruling on ask:463-t144-land-ledger.",
        ),
        ("A4", "Arbiter: T144 again", "462 T144 and 449 T144 both"),
        ("A5", "Arbiter: T144 once more", "no feature named"),
        ("A6", "Read agent files batch 1", "Read these."),
    ] {
        put(
            &subagents.join(format!("agent-{aid}.meta.json")),
            &format!("{{\"description\":\"{description}\",\"toolUseId\":\"tu-{aid}\"}}"),
        );
        put(
            &subagents.join(format!("agent-{aid}.jsonl")),
            &format!(
                "{{\"type\":\"user\",\"message\":{{\"role\":\"user\",\"content\":[{{\"type\":\"text\",\"text\":\"{prompt}\"}}]}}}}\n{{\"type\":\"x\"}}\n"
            ),
        );
    }
}

#[test]
fn the_lines_t23_left_are_placed_once() {
    let d = crate::checks::scratch("measure-refile-left");
    world(&d);
    let ev = d.join("events");
    put(
        &ev.join("_unassigned.jsonl"),
        &[
            // the taking of main's repair: its owner, 464 T03
            line("main", "", "r104", ""),
            // the bare id the prompt names with its feature, an agent's line and the session's own dispatch of it
            line("t144", "A3", "T144", ""),
            line("tu-A3", "", "T144", ",\"tool\":\"Agent\""),
            // kept: an entry naming no feature that is not the taking of main's; a prompt naming two features that have it; none
            line("r9", "", "r9", ""),
            line("two", "A4", "T144", ""),
            line("none", "A5", "T144", ""),
        ]
        .concat(),
    );
    put(
        &ev.join("475-g.jsonl"),
        &[
            // a fix-up's brief names its repair
            line("fix", "A1", "T127", ""),
            // a later line whose brief names a feature with its task, which its log's lacks
            line("build", "A2", "T24", ""),
            // the builder's own dispatch of an agent whose brief names no feature: its builder's brief
            line("sub", "A2", "T24", ",\"tool\":\"Agent\",\"aid\":\"A6\""),
            // kept: a later line of that brief booked to a task of its log's own
            line("own", "A2", "T01", ""),
        ]
        .concat(),
    );
    // a repair's own line in its entry's feature's log: home, not left
    put(&ev.join("464-d.jsonl"), &line("home", "", "r123", ""));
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
    assert_eq!(dry.code, 0, "{}", dry.stderr);
    for want in [
        "refile: _unassigned -> 463-c: 2 lines (0 by brief, 0 by task id, 2 by a bare id)\n",
        "refile: _unassigned -> 464-d: 1 lines (0 by brief, 0 by task id, 1 by the lane's repair)\n",
        "refile: 475-g -> 463-c: 1 lines (0 by brief, 0 by task id, 1 by the lane's repair)\n",
        "refile: 475-g -> 474-f: 2 lines (2 by brief, 0 by task id)\n",
        "refile: 3 lines left whose task",
        "refile: left in _unassigned: 3 lines by task - T144 2, r9 1\n",
    ] {
        assert!(dry.stdout.contains(want), "{want:?} in {}", dry.stdout);
    }
    assert!(!dry.stdout.contains("left in 464-d"), "{}", dry.stdout);
    let r = run(&[]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        rows(&ev.join("_unassigned.jsonl")),
        ["r9:r9", "two:T144", "none:T144"]
    );
    assert_eq!(rows(&ev.join("475-g.jsonl")), ["own:T01"]);
    assert_eq!(rows(&ev.join("464-d.jsonl")), ["home:r123", "main:T03"]);
    assert_eq!(
        rows(&ev.join("463-c.jsonl")),
        ["fix:T127", "t144:T144", "tu-A3:T144"]
    );
    assert_eq!(rows(&ev.join("474-f.jsonl")), ["build:T24", "sub:T24"]);
    let again = run(&[]).stdout;
    assert!(again.contains("refile: 0 lines moved\n"), "{again}");
}

/// 471 T25's dispatcher rule where its builder's brief names its feature by a bare number alone (`Audit for feature 474`): that
/// number counts for a feature some task-start worked or, since 471 T26, for one that has the line's task - with none started the
/// dispatch booked to 474's T24 moves there, and one booked to T03, which 474 lacks, stays; with 474's started the same.
#[test]
fn a_dispatchers_bare_number_counts_for_a_worked_feature_or_one_with_the_task() {
    let d = crate::checks::scratch("measure-refile-left-bare");
    world(&d);
    let subagents = d.join("projects/p/s/subagents");
    put(
        &subagents.join("agent-A7.meta.json"),
        "{\"description\":\"Audit for feature 474\",\"toolUseId\":\"tu-A7\"}",
    );
    put(
        &subagents.join("agent-A7.jsonl"),
        "{\"type\":\"user\",\"message\":{\"role\":\"user\",\"content\":[{\"type\":\"text\",\"text\":\"Audit.\"}]}}\n",
    );
    let ev = d.join("events");
    put(
        &ev.join("475-g.jsonl"),
        &[
            line("sub", "A7", "T24", ",\"tool\":\"Agent\",\"aid\":\"A6\""),
            line("lacks", "A7", "T03", ",\"tool\":\"Agent\",\"aid\":\"A6\""),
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
        "--dry-run",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    let run = || super::cli_in(&a, Rooted::with(".", &[]).reader());
    for started in [false, true] {
        if started {
            put(
                &d.join(".git/task-starts.jsonl"),
                "{\"feature\": \"474-f\", \"task\": \"T24\", \"utc\": \"2026-11-10T00:00:00Z\"}\n",
            );
        }
        let r = run();
        assert_eq!(r.code, 0, "{}", r.stderr);
        let moved = r
            .stdout
            .contains("refile: 475-g -> 474-f: 1 lines (1 by brief, 0 by task id)\n");
        assert!(moved, "{}", r.stdout);
        let left = r
            .stdout
            .contains("refile: left in 475-g: 1 lines by task - T03 1\n");
        assert!(left, "{}", r.stdout);
    }
}
