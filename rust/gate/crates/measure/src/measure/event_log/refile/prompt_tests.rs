//! The lines 471 T25's rules still left (471 T26; `make events-refile DRY=1` on the mirror's logs, 2026-12-03: 86 lines), each read
//! at its source: a brief naming its feature by a bare number no task-start ever worked (`463 plan amendment (#105)`, `spec-cycle:
//! 463 SC ...`, `spec-fidelity: 358 plan review`: the staged tiers start no task, so 463 and 358 had none); a brief naming no task
//! whose prompt names it with its feature (`escalation-check: trial 2 ...`, its prompt `462 T591`; `Fix-up for lane-115`, its prompt
//! `BUILDER-BRIEF 470 T50,T63`); a prompt naming the task bare, which one feature has (`T607, T630, T631`); and a prompt naming only
//! a scratch file whose text names it with its feature (`message-check T129's rewording`, its file `463 T129`).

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

/// The features' task lists, the two scratch notes and the eight subagents' briefs and prompts the test's lines name.
fn world(d: &Path) {
    put(
        &d.join("specs/463-c/tasks.md"),
        "- [ ] T79 x\n- [ ] T129 y\n",
    );
    put(
        &d.join("specs/468-h/tasks.md"),
        "- [ ] T79 x\n- [ ] T129 y\n- [ ] T50 z\n",
    );
    put(&d.join("specs/470-j/tasks.md"), "- [ ] T50 x\n");
    put(
        &d.join("specs/462-e/tasks.md"),
        "- [ ] T591 x\n- [ ] T607 y\n",
    );
    put(&d.join("specs/475-g/tasks.md"), "- [ ] T01 x\n");
    let note = d.join("scratchpad/msg-t129.md");
    put(&note, "Two reworded guard messages from 463 T129.");
    let elsewhere = d.join("notes/msg-t129.md");
    put(&elsewhere, "Two reworded guard messages from 463 T129.");
    let subagents = d.join("projects/p/s/subagents");
    let note = note.display().to_string();
    let elsewhere = elsewhere.display().to_string();
    for (aid, description, prompt) in [
        ("B1", "463 plan amendment (#105)", "Amend the plan."),
        ("B2", "Draft plan.md Q1 restatement", "Restate Q1."),
        (
            "B3",
            "escalation-check: trial 2",
            "One item (462 T591, the trial).",
        ),
        (
            "B4",
            "Fix-up for lane-115",
            "BUILDER-BRIEF 470 T50,T63 KIND=fixup",
        ),
        (
            "B5",
            "Draft 466 first spec",
            "its in-flight tasks T607, T630 land",
        ),
        (
            "B6",
            "message-check T129's rewording",
            &format!("Judge {note}: two keys."),
        ),
        (
            "B7",
            "message-check T129 again",
            &format!("Judge {elsewhere}: two keys."),
        ),
        ("B8", "Audit 470 lines", "Audit."),
    ] {
        put(
            &subagents.join(format!("agent-{aid}.meta.json")),
            &format!("{{\"description\":\"{description}\",\"toolUseId\":\"tu-{aid}\"}}"),
        );
        put(
            &subagents.join(format!("agent-{aid}.jsonl")),
            &format!(
                "{{\"type\":\"user\",\"message\":{{\"role\":\"user\",\"content\":[{{\"type\":\"text\",\"text\":\"{prompt}\"}}]}}}}\n"
            ),
        );
    }
}

#[test]
fn the_lines_t25_left_are_placed_by_their_source() {
    let d = crate::checks::scratch("measure-refile-prompt");
    world(&d);
    let ev = d.join("events");
    put(
        &ev.join("475-g.jsonl"),
        &[
            // a bare number no start worked, whose feature has the task: the agent's own line and its dispatch of another
            line("own", "B1", "T79", ""),
            line("sub", "B1", "T79", ",\"tool\":\"Agent\",\"aid\":\"B2\""),
            // the prompt names the task with its feature; then bare, one feature having it; then by the scratch file it names
            line("esc", "B3", "T591", ""),
            line("tu-B4", "", "T50", ",\"tool\":\"Agent\""),
            line("spec", "B5", "T607", ""),
            line("msg", "B6", "T129", ""),
            // kept: a file outside a scratchpad is not read; a bare number whose feature lacks the task; the log's own task
            line("far", "B7", "T129", ""),
            line("lacks", "B8", "T591", ""),
            line("home", "B1", "T01", ""),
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
    assert_eq!(dry.code, 0, "{}", dry.stderr);
    for want in [
        "refile: 475-g -> 463-c: 3 lines (2 by brief, 0 by task id, 1 by a bare id)\n",
        "refile: 475-g -> 462-e: 2 lines (0 by brief, 0 by task id, 2 by a bare id)\n",
        "refile: 475-g -> 470-j: 1 lines (0 by brief, 0 by task id, 1 by a bare id)\n",
        "refile: left in 475-g: 2 lines by task - T129 1, T591 1\n",
    ] {
        assert!(dry.stdout.contains(want), "{want:?} in {}", dry.stdout);
    }
    let r = run(&[]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        rows(&ev.join("475-g.jsonl")),
        ["far:T129", "lacks:T591", "home:T01"]
    );
    assert_eq!(
        rows(&ev.join("463-c.jsonl")),
        ["own:T79", "sub:T79", "msg:T129"]
    );
    assert_eq!(rows(&ev.join("462-e.jsonl")), ["esc:T591", "spec:T607"]);
    assert_eq!(rows(&ev.join("470-j.jsonl")), ["tu-B4:T50"]);
    let again = run(&[]).stdout;
    assert!(again.contains("refile: 0 lines moved\n"), "{again}");
}
