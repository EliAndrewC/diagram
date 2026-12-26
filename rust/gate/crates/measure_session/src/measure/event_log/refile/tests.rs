// The re-filing on a scratch clone: two features' logs, the misfiled lines each rule moves, the lines it leaves, the counts, a dry run, a
// second run moving nothing, and the source written back with a hook's late line kept.

use std::path::Path;

use serde_json::Value;

use super::write_back;
use l7r_text::env::Rooted;

// Each test reads its own environment, never the session's exports: this `cli` shadows the module's.
fn cli(args: &[String]) -> crate::Reply {
    super::cli_in(args, Rooted::with(".", &[]).reader())
}

fn given(args: &[String]) -> Option<super::Given> {
    super::given(args, Rooted::with(".", &[]).reader())
}

#[test]
fn the_process_reader_answers_the_usage_as_its_own() {
    assert_eq!(super::cli(&args(&[])).code, cli(&args(&[])).code);
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn lines(path: &Path) -> Vec<Value> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

fn ids(path: &Path) -> Vec<String> {
    lines(path)
        .iter()
        .map(|e| {
            format!(
                "{}:{}",
                e["id"].as_str().unwrap_or("-"),
                e["task"].as_str().unwrap_or("-")
            )
        })
        .collect()
}

// A clone working 449-b and 451-a; 385-c also has a `T03`, never started here.
fn world(d: &Path) {
    put(
        &d.join("specs/open/features/449-b/tasks.md"),
        "- [ ] T226 x\n- [ ] T236 y\n",
    );
    put(
        &d.join("specs/open/features/451-a/tasks.md"),
        "- [x] T03 x\n- [ ] T26 y\n",
    );
    put(
        &d.join("specs/open/features/451-a/tasks-done.md"),
        "- [x] T01 z\n",
    );
    put(
        &d.join("specs/open/features/385-c/tasks.md"),
        "- [ ] T03 old\n- [ ] T99 old\n",
    );
    put(
        &d.join(".git/task-starts.jsonl"),
        concat!(
            "{\"feature\": \"385-c\", \"task\": \"T03\", \"utc\": \"2026-10-01T00:00:00Z\"}\n",
            "{\"feature\": \"449-b\", \"task\": \"T226\", \"utc\": \"2026-11-20T05:00:00Z\"}\n",
            "not json\n",
            "{\"feature\": \"451-a\", \"task\": \"T03\", \"utc\": \"2026-11-20T07:00:00Z\"}\n",
            "{\"feature\": \"451-a\", \"task\": \"T26\", \"utc\": \"2026-11-20T08:00:00Z\"}\n",
            "{\"feature\": \"449-b\", \"task\": \"T236\", \"utc\": \"2026-11-20T08:00:01Z\"}\n",
            "{\"feature\": \"385-c\", \"task\": \"T50\", \"utc\": \"2026-11-20T08:00:02Z\"}\n",
            "{\"feature\": \"449-b\", \"task\": \"T88\", \"utc\": \"2026-11-20T08:00:03Z\"}\n",
            "{\"feature\": \"449-b\"}\n",
        ),
    );
    let sub = d.join("projects/p/s1/subagents");
    put(
        &sub.join("agent-a451.meta.json"),
        r#"{"description":"451 T26: each line","toolUseId":"tu451"}"#,
    );
    put(
        &sub.join("agent-afeat.meta.json"),
        r#"{"description":"spec-fidelity round 2 on 451"}"#,
    );
    put(
        &sub.join("agent-a449.meta.json"),
        r#"{"description":"449 T236: the reed strip","toolUseId":"tu449"}"#,
    );
    put(&sub.join("agent-bad.meta.json"), "not json");
    put(&sub.join("notes.txt"), "");
}

const LOG449: &str = concat!(
    // by brief: a 451 builder's lines, their task from the brief
    "{\"t\":\"2026-11-20T08:01:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"b1\",\"by\":\"a451\",\"task\":\"T236\"}\n",
    "{\"t\":\"2026-11-20T08:02:00Z\",\"sid\":\"s1\",\"ev\":\"SubagentStop\",\"id\":\"b2\",\"aid\":\"a451\"}\n",
    // the dispatch's own lines: by its agent id, by its tool-use id
    "{\"t\":\"2026-11-20T08:00:30Z\",\"sid\":\"s1\",\"ev\":\"PostToolUse\",\"tool\":\"Agent\",\"id\":\"b3\",\"aid\":\"a451\"}\n",
    "{\"t\":\"2026-11-20T08:00:30Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"tool\":\"Agent\",\"id\":\"tu451\"}\n",
    // a brief naming the feature, no task: a task of 451 kept; else 451's start in force; else none
    "{\"t\":\"2026-11-20T08:03:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"b4\",\"by\":\"afeat\",\"task\":\"T01\"}\n",
    "{\"t\":\"2026-11-20T08:03:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"b5\",\"by\":\"afeat\",\"task\":\"T236\"}\n",
    "{\"t\":\"2026-11-20T06:00:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"b6\",\"by\":\"afeat\"}\n",
    // a 451 builder's own T= of 449 stays
    "{\"t\":\"2026-11-20T08:04:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"k1\",\"by\":\"a451\",\"make\":\"tick\",\"task\":\"T236\"}\n",
    // a 451 builder's own T= of 451 moves with it, its task kept over the brief's
    "{\"t\":\"2026-11-20T08:04:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"o1\",\"by\":\"a451\",\"make\":\"land\",\"task\":\"T03\"}\n",
    // by task id: the start in force at the line's time (the start's own PreToolUse just before its row)
    "{\"t\":\"2026-11-20T07:59:59.500Z\",\"sid\":\"m\",\"ev\":\"PreToolUse\",\"id\":\"i1\",\"make\":\"task-start\",\"task\":\"T26\"}\n",
    "{\"t\":\"2026-11-20T07:30:00Z\",\"sid\":\"m\",\"ev\":\"PreToolUse\",\"id\":\"i2\",\"task\":\"T03\"}\n",
    // kept: a 449 task, no task, a task no start names by then, one whose starter does not have it, a bad line, no time
    "{\"t\":\"2026-11-20T08:05:00Z\",\"sid\":\"m\",\"ev\":\"Stop\",\"id\":\"k2\",\"task\":\"T236\"}\n",
    "{\"t\":\"2026-11-20T08:05:00Z\",\"sid\":\"m\",\"ev\":\"Stop\",\"id\":\"k3\"}\n",
    "{\"t\":\"2026-09-01T00:00:00Z\",\"sid\":\"m\",\"ev\":\"Stop\",\"id\":\"k4\",\"task\":\"T03\"}\n",
    "{\"t\":\"2026-11-20T08:05:00Z\",\"ev\":\"Stop\",\"id\":\"k5\",\"by\":\"a451\",\"task\":\"T99\"}\n",
    "not json\n",
    "{\"sid\":\"m\",\"ev\":\"Stop\",\"id\":\"k6\"}\n",
    "{\"t\":\"2026-11-20T08:05:00Z\",\"sid\":\"none\",\"ev\":\"Stop\",\"id\":\"k7\",\"by\":\"bad\"}\n",
    // a task started by a feature that does not have it; a task whose start in force is the log's own feature's
    "{\"t\":\"2026-11-20T08:05:00Z\",\"sid\":\"m\",\"ev\":\"Stop\",\"id\":\"k8\",\"task\":\"T50\"}\n",
    "{\"t\":\"2026-11-20T08:05:00Z\",\"sid\":\"m\",\"ev\":\"Stop\",\"id\":\"k9\",\"task\":\"T88\"}\n",
);

const LOG451: &str = concat!(
    "{\"t\":\"2026-11-20T08:06:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"c1\",\"by\":\"a449\"}\n",
    "{\"t\":\"2026-11-20T05:30:00Z\",\"sid\":\"m\",\"ev\":\"PreToolUse\",\"id\":\"c2\",\"make\":\"task-start\",\"task\":\"T226\"}\n",
    "{\"t\":\"2026-11-20T08:06:00Z\",\"sid\":\"m\",\"ev\":\"PreToolUse\",\"id\":\"c3\",\"task\":\"T26\"}\n",
);

#[test]
fn each_misfiled_line_moves_to_the_feature_of_its_task_once() {
    let d = l7r_gate_core::ci::fixtures::no_repo("measure-refile");
    world(&d);
    let ev = d.join("events");
    put(&ev.join("449-b.jsonl"), LOG449);
    put(&ev.join("451-a.jsonl"), LOG451);
    let root = d.display().to_string();
    let dir = ev.display().to_string();
    let projects = d.join("projects").display().to_string();
    let run = |extra: &[&str]| {
        let mut a = vec!["--root", &root, "--dir", &dir, "--projects", &projects];
        a.extend_from_slice(extra);
        cli(&args(&a))
    };
    // a dry run counts and writes nothing
    let dry = run(&["--dry-run"]);
    assert_eq!(dry.code, 0, "{}", dry.stderr);
    assert!(
        dry.stdout
            .contains("refile: 449-b -> 451-a: 10 lines (8 by brief, 2 by task id)\n"),
        "{}",
        dry.stdout
    );
    assert!(
        dry.stdout
            .contains("refile: 451-a -> 449-b: 2 lines (1 by brief, 1 by task id)\n"),
        "{}",
        dry.stdout
    );
    assert!(
        dry.stdout
            .contains("refile: 12 lines moved (dry run: nothing written)\n"),
        "{}",
        dry.stdout
    );
    assert!(
        dry.stdout.contains("refile: 4 lines left whose task"),
        "{}",
        dry.stdout
    );
    // where the left lines come from, by log and task id
    assert!(
        dry.stdout
            .contains("refile: left in 449-b: 4 lines by task - T03 1, T50 1, T88 1, T99 1\n"),
        "{}",
        dry.stdout
    );
    assert_eq!(
        std::fs::read_to_string(ev.join("449-b.jsonl")).unwrap(),
        LOG449
    );
    // one moved line already in its target (a run cut short) is not appended twice
    let first = LOG449.lines().next().unwrap().replace("T236", "T26");
    put(&ev.join("451-a.jsonl"), &format!("{LOG451}{first}\n"));
    let r = run(&[]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.contains("refile: 12 lines moved\n"),
        "{}",
        r.stdout
    );
    assert_eq!(
        ids(&ev.join("449-b.jsonl")),
        [
            "k1:T236", "k2:T236", "k3:-", "k4:T03", "k5:T99", "k6:-", "k7:-", "k8:T50", "k9:T88",
            "c1:T236", "c2:T226"
        ]
    );
    assert_eq!(
        ids(&ev.join("451-a.jsonl")),
        [
            "c3:T26",
            "b1:T26",
            "b2:T26",
            "b3:T26",
            "tu451:T26",
            "b4:T01",
            "b5:T26",
            "b6:-",
            "o1:T03",
            "i1:T26",
            "i2:T03"
        ]
    );
    assert!(std::fs::read_to_string(ev.join("449-b.jsonl"))
        .unwrap()
        .contains("not json\n"));
    // idempotent: the second run moves nothing
    let again = run(&[]);
    assert!(
        again.stdout.contains("refile: 0 lines moved\n"),
        "{}",
        again.stdout
    );
}

// A builder of 451's T47 dispatches a review, briefed `T47 plan review`, and the lines stand in 385's log because 385 had started a T47 a
// month before. 385's tasks.md lists no T47 now, 451's archive does, and 451's T45 was the clone's last start before them, so
// feature.json named 451 then.
fn stale_world(d: &Path) {
    put(
        &d.join("specs/open/features/385-c/tasks.md"),
        "- [ ] T03 old\n",
    );
    put(
        &d.join("specs/open/features/449-b/tasks.md"),
        "- [ ] T236 y\n",
    );
    put(
        &d.join("specs/open/features/451-a/tasks.md"),
        "- [ ] T56 y\n",
    );
    put(
        &d.join("specs/open/features/451-a/tasks-done.md"),
        "- [x] T47 flake\n",
    );
    put(
        &d.join(".git/task-starts.jsonl"),
        concat!(
            "{\"feature\": \"385-c\", \"task\": \"T47\", \"utc\": \"2026-10-18T17:01:28Z\"}\n",
            "{\"feature\": \"449-b\", \"task\": \"T236\", \"utc\": \"2026-11-20T10:00:00Z\"}\n",
            "{\"feature\": \"451-a\", \"task\": \"T45\", \"utc\": \"2026-11-20T23:36:12Z\"}\n",
            "{\"feature\": \"385-c\", \"task\": \"T03\", \"utc\": \"2026-11-21T01:00:00Z\"}\n",
        ),
    );
    let sub = d.join("projects/p/s1/subagents");
    put(
        &sub.join("agent-abld.meta.json"),
        r#"{"description":"451 T47: the pages coverage flake","toolUseId":"tubld"}"#,
    );
    put(
        &sub.join("agent-asf.meta.json"),
        r#"{"description":"T47 plan review","toolUseId":"tusf","parentAgentId":"abld"}"#,
    );
}

const LOG385: &str = concat!(
    // the builder's dispatch of its review (its brief by the call's tool-use id) and the review's own line: no fresh start names T47,
    // so the writer's fallback, the clone's last start before the line (451-a's T45: feature.json then), which has T47
    "{\"t\":\"2026-11-20T23:56:18.017Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"tool\":\"Agent\",\"id\":\"tusf\",\"by\":\"abld\",\"task\":\"T47\"}\n",
    "{\"t\":\"2026-11-20T23:56:24.813Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"tool\":\"Bash\",\"id\":\"f2\",\"by\":\"asf\",\"task\":\"T47\"}\n",
    // a fresh start still wins: 449-b's T236 of 10:00
    "{\"t\":\"2026-11-20T11:00:00Z\",\"sid\":\"m\",\"ev\":\"Stop\",\"id\":\"i3\",\"task\":\"T236\"}\n",
    // kept: no start at all before the line; the fallback (449-b) without the task; the fallback the log's own feature
    "{\"t\":\"2026-10-01T00:00:00Z\",\"sid\":\"m\",\"ev\":\"Stop\",\"id\":\"k10\",\"task\":\"T47\"}\n",
    "{\"t\":\"2026-11-20T11:00:00Z\",\"sid\":\"m\",\"ev\":\"Stop\",\"id\":\"k11\",\"task\":\"T47\"}\n",
    "{\"t\":\"2026-11-21T01:05:00Z\",\"sid\":\"m\",\"ev\":\"Stop\",\"id\":\"k12\",\"task\":\"T47\"}\n",
);

#[test]
fn a_task_whose_only_start_is_stale_falls_to_the_feature_of_the_last_start() {
    let d = l7r_gate_core::ci::fixtures::no_repo("measure-refile-stale");
    stale_world(&d);
    let ev = d.join("events");
    put(&ev.join("385-c.jsonl"), LOG385);
    let root = d.display().to_string();
    let dir = ev.display().to_string();
    let projects = d.join("projects").display().to_string();
    let run = |extra: &[&str]| {
        let mut a = vec!["--root", &root, "--dir", &dir, "--projects", &projects];
        a.extend_from_slice(extra);
        cli(&args(&a))
    };
    let dry = run(&["--dry-run"]);
    assert_eq!(dry.code, 0, "{}", dry.stderr);
    for want in [
        "refile: 385-c -> 451-a: 2 lines (0 by brief, 0 by task id, 2 by the fallback)\n",
        "refile: 385-c -> 449-b: 1 lines (0 by brief, 1 by task id)\n",
        "refile: 3 lines moved (dry run: nothing written)\n",
        "refile: 3 lines left whose task",
    ] {
        assert!(dry.stdout.contains(want), "{want:?} in {}", dry.stdout);
    }
    let r = run(&[]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        ids(&ev.join("385-c.jsonl")),
        ["k10:T47", "k11:T47", "k12:T47"]
    );
    assert_eq!(ids(&ev.join("449-b.jsonl")), ["i3:T236"]);
    let moved = lines(&ev.join("451-a.jsonl"));
    assert_eq!(
        moved
            .iter()
            .map(|e| format!("{}:{}:{}", e["id"], e["task"], e["fallback"]))
            .collect::<Vec<_>>(),
        ["\"tusf\":\"T47\":true", "\"f2\":\"T47\":true"]
    );
    // the task-id move is no fallback; a second run moves nothing
    assert!(lines(&ev.join("449-b.jsonl"))[0].get("fallback").is_none());
    let again = run(&[]);
    assert!(
        again.stdout.contains("refile: 0 lines moved\n"),
        "{}",
        again.stdout
    );
}

// A second directory's log, such as the mirror's `_unassigned.jsonl`, re-filed into the clone's logs (`--from`): each moved line is
// appended there once, one already there in its re-filed form not twice; the source is kept of only what no rule places, with nothing
// created beside it; and the clone's own logs are not re-filed by the run.
#[test]
fn a_second_directorys_log_is_refiled_into_the_clones_logs() {
    let d = l7r_gate_core::ci::fixtures::no_repo("measure-refile-from");
    world(&d);
    let ev = d.join("events");
    let mirror = d.join("mirror");
    let merged = "{\"t\":\"2026-11-20T08:01:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"m1\",\"by\":\"a451\",\"task\":\"T26\"}";
    put(&ev.join("451-a.jsonl"), &format!("{LOG451}{merged}\n"));
    let kept =
        "{\"t\":\"2026-11-20T08:05:00Z\",\"sid\":\"m\",\"ev\":\"Stop\",\"id\":\"mk\"}\nnot json\n";
    let source = format!(
        "{}{}{}{kept}",
        // by brief, its re-filed form already in the clone's 451 log
        "{\"t\":\"2026-11-20T08:01:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"m1\",\"by\":\"a451\",\"task\":\"T236\"}\n",
        // by brief, not there yet
        "{\"t\":\"2026-11-20T08:02:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"m2\",\"by\":\"a451\",\"task\":\"T236\"}\n",
        // by task id, to a log the clone does not have yet
        "{\"t\":\"2026-11-20T05:30:00Z\",\"sid\":\"m\",\"ev\":\"PreToolUse\",\"id\":\"m3\",\"task\":\"T226\"}\n",
    );
    put(&mirror.join("_unassigned.jsonl"), &source);
    let root = d.display().to_string();
    let dir = ev.display().to_string();
    let from = mirror.display().to_string();
    let projects = d.join("projects").display().to_string();
    let run = |extra: &[&str]| {
        let mut a = vec![
            "--root",
            &root,
            "--dir",
            &dir,
            "--from",
            &from,
            "--projects",
            &projects,
        ];
        a.extend_from_slice(extra);
        cli(&args(&a))
    };
    let dry = run(&["--dry-run"]);
    assert_eq!(dry.code, 0, "{}", dry.stderr);
    for want in [
        format!("refile: 5 lines read in 1 logs under {from}\n"),
        "refile: _unassigned -> 451-a: 2 lines (2 by brief, 0 by task id)\n".to_owned(),
        "refile: _unassigned -> 449-b: 1 lines (0 by brief, 1 by task id)\n".to_owned(),
        "refile: 3 lines moved (dry run: nothing written)\n".to_owned(),
    ] {
        assert!(dry.stdout.contains(&want), "{want:?} in {}", dry.stdout);
    }
    assert_eq!(
        std::fs::read_to_string(mirror.join("_unassigned.jsonl")).unwrap(),
        source
    );
    assert!(!ev.join("449-b.jsonl").exists());
    let r = run(&[]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        std::fs::read_to_string(mirror.join("_unassigned.jsonl")).unwrap(),
        kept
    );
    assert_eq!(
        super::super::super::events::names(&mirror),
        ["_unassigned.jsonl"]
    );
    // the clone's own misfiled c1 and c2 stay: only the source directory's logs are re-filed
    assert_eq!(
        ids(&ev.join("451-a.jsonl")),
        ["c1:-", "c2:T226", "c3:T26", "m1:T26", "m2:T26"]
    );
    assert_eq!(ids(&ev.join("449-b.jsonl")), ["m3:T226"]);
    let again = run(&[]);
    assert!(
        again.stdout.contains("refile: 0 lines moved\n"),
        "{}",
        again.stdout
    );
    assert_eq!(cli(&args(&["--root", &root, "--from"])).code, 2);
}

#[test]
fn the_command_line_and_its_failures() {
    assert_eq!(cli(&args(&[])).code, 2);
    assert_eq!(cli(&args(&["--root"])).code, 2);
    assert_eq!(cli(&args(&["--nonsense"])).code, 2);
    let g = given(&args(&["--root", "/r"])).unwrap();
    assert!(!g.dir.as_os_str().is_empty() && g.projects.ends_with(".claude/projects") && !g.dry);
    let d = l7r_gate_core::ci::fixtures::no_repo("measure-refile-fail");
    world(&d);
    let ev = d.join("events");
    let root = d.display().to_string();
    let dir = ev.display().to_string();
    let run = || {
        cli(&args(&[
            "--root",
            &root,
            "--dir",
            &dir,
            "--projects",
            "/nonexistent",
        ]))
    };
    // a log that cannot be read
    std::fs::create_dir_all(ev.join("x.jsonl")).unwrap();
    assert_eq!(run().code, 1);
    std::fs::remove_dir(ev.join("x.jsonl")).unwrap();
    // a target that cannot be appended to
    put(
        &ev.join("449-b.jsonl"),
        "{\"t\":\"2026-11-20T07:30:00Z\",\"sid\":\"m\",\"ev\":\"Stop\",\"task\":\"T03\"}\n",
    );
    std::fs::create_dir_all(ev.join("451-a.jsonl")).unwrap();
    let r = run();
    assert_eq!(r.code, 1, "{}", r.stdout);
    assert!(r.stderr.starts_with("refile: "));
    std::fs::remove_dir(ev.join("451-a.jsonl")).unwrap();
    // a source that cannot be written back
    std::fs::create_dir_all(ev.join("449-b.jsonl.refile")).unwrap();
    assert_eq!(run().code, 1);
}

#[test]
fn a_line_a_hook_appends_during_the_rewrite_is_kept() {
    let d = l7r_gate_core::ci::fixtures::no_repo("measure-refile-late");
    let log = d.join("f.jsonl");
    put(&log, "a\nb\nlate\n");
    write_back(&log, b"a\n".to_vec(), 4).unwrap();
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "a\nlate\n");
}

// A log's left line names its eight largest task ids, the most first, ties by id, and sums the rest.
#[test]
fn a_left_line_names_the_largest_tasks_and_sums_the_rest() {
    let tasks: std::collections::BTreeMap<String, usize> =
        (1..=10).map(|n| (format!("T{n:02}"), n % 4 + 1)).collect();
    assert_eq!(
        super::left_line("464-x", &tasks),
        "refile: left in 464-x: 25 lines by task - T03 4, T07 4, T02 3, T06 3, T10 3, T01 2, T05 2, T09 2, 2 more tasks 2"
    );
}

// A task written `<number>:T<n>` by its log's own number is that log's `T<n>`, neither moved nor left; one the feature lacks is left
// under its written name.
#[test]
fn a_task_qualified_by_its_log_s_own_number_is_its_own() {
    let d = l7r_gate_core::ci::fixtures::no_repo("measure-refile-own");
    put(
        &d.join("specs/open/features/464-x/tasks.md"),
        "- [ ] T5 x\n",
    );
    let ev = d.join("events");
    let log = concat!(
        "{\"t\":\"2026-11-20T08:00:00Z\",\"sid\":\"m\",\"ev\":\"Phase\",\"id\":\"q1\",\"task\":\"464:T5\"}\n",
        "{\"t\":\"2026-11-20T08:00:00Z\",\"sid\":\"m\",\"ev\":\"Phase\",\"id\":\"q2\",\"task\":\"464:T9\"}\n",
    );
    put(&ev.join("464-x.jsonl"), log);
    let (root, dir) = (d.display().to_string(), ev.display().to_string());
    let projects = d.join("projects").display().to_string();
    let r = cli(&args(&[
        "--root",
        &root,
        "--dir",
        &dir,
        "--projects",
        &projects,
        "--dry-run",
    ]));
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("refile: 0 lines moved"), "{}", r.stdout);
    assert!(
        r.stdout
            .contains("refile: left in 464-x: 1 lines by task - 464:T9 1\n"),
        "{}",
        r.stdout
    );
}

// The task-id and fallback rules re-file only lines written before `WRITER_SINCE`, since a later line was filed by the writer's own
// reading, first of all by its own words, and is left where it is and counted apart. The brief rule moves a later line only where its
// log's feature lacks its task and the brief's has it. Unbounded, the fallback alone would move thousands of rightly filed lines, and a
// brief naming several tasks and a feature's number, such as `(T420, T425, 452)`, would send a builder's lines to a feature that has no
// such task.
#[test]
fn a_line_the_writer_filed_is_not_moved_by_brief_task_id_or_the_fallback() {
    let d = l7r_gate_core::ci::fixtures::no_repo("measure-refile-bound");
    put(
        &d.join("specs/open/features/385-c/tasks.md"),
        "- [ ] T03 old\n",
    );
    put(
        &d.join("specs/open/features/449-b/tasks.md"),
        "- [ ] T236 y\n",
    );
    put(
        &d.join("specs/open/features/451-a/tasks-done.md"),
        "- [x] T47 flake\n",
    );
    put(
        &d.join("specs/open/features/452-d/tasks.md"),
        "- [ ] T1 plan\n",
    );
    put(
        &d.join("projects/p/s1/subagents/agent-a452.meta.json"),
        r#"{"description":"452 T1: the briefs"}"#,
    );
    put(
        &d.join(".git/task-starts.jsonl"),
        concat!(
            "{\"feature\": \"451-a\", \"task\": \"T45\", \"utc\": \"2026-11-21T07:00:00Z\"}\n",
            "{\"feature\": \"449-b\", \"task\": \"T236\", \"utc\": \"2026-11-22T10:00:00Z\"}\n",
            "{\"feature\": \"451-a\", \"task\": \"T45\", \"utc\": \"2026-11-22T11:00:00Z\"}\n",
        ),
    );
    let ev = d.join("events");
    put(
        &ev.join("385-c.jsonl"),
        concat!(
            // before the bound: moved by the fallback (451-a's T45 the clone's last start)
            "{\"t\":\"2026-11-21T08:00:00Z\",\"sid\":\"m\",\"ev\":\"Stop\",\"id\":\"o1\",\"task\":\"T47\"}\n",
            // by brief before the bound: moved, its task the brief's
            "{\"t\":\"2026-11-21T08:00:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"o2\",\"by\":\"a452\"}\n",
            // after it: a task-id move (449-b's fresh T236 start) and a fallback move, both left
            "{\"t\":\"2026-11-22T12:00:00Z\",\"sid\":\"m\",\"ev\":\"Stop\",\"id\":\"n1\",\"task\":\"T236\"}\n",
            "{\"t\":\"2026-11-22T12:00:00Z\",\"sid\":\"m\",\"ev\":\"Stop\",\"id\":\"n2\",\"task\":\"T47\"}\n",
            // by brief after it: left, counted apart
            "{\"t\":\"2026-11-22T12:00:00Z\",\"sid\":\"s1\",\"ev\":\"PreToolUse\",\"id\":\"n3\",\"by\":\"a452\"}\n",
        ),
    );
    let (root, dir) = (d.display().to_string(), ev.display().to_string());
    let projects = d.join("projects").display().to_string();
    let r = cli(&args(&[
        "--root",
        &root,
        "--dir",
        &dir,
        "--projects",
        &projects,
    ]));
    assert_eq!(r.code, 0, "{}", r.stderr);
    for want in [
        "refile: 385-c -> 451-a: 1 lines (0 by brief, 0 by task id, 1 by the fallback)\n",
        "refile: 385-c -> 452-d: 1 lines (1 by brief, 0 by task id)\n",
        "refile: 2 lines moved\n",
        "refile: 2 lines left whose task",
        "refile: 2 of them written since 451 T56's writer (2026-11-21T08:32:51Z), which the task-id and fallback rules leave where the writer filed them (471 T16)\n",
        "refile: 1 lines written since 451 T56's writer (2026-11-21T08:32:51Z) whose dispatch's brief names another feature, which the brief rule leaves where the writer filed them (471 T24)\n",
    ] {
        assert!(r.stdout.contains(want), "{want:?} in {}", r.stdout);
    }
    assert_eq!(ids(&ev.join("385-c.jsonl")), ["n1:T236", "n2:T47", "n3:-"]);
    assert_eq!(ids(&ev.join("451-a.jsonl")), ["o1:T47"]);
    assert_eq!(ids(&ev.join("452-d.jsonl")), ["o2:T1"]);
}
