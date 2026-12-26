// The re-file's TOOLS OWNER rule: the develop tools refresh's `tool-build` line named `l7r-tools`, and the `slot-wait` written beside it,
// are moved from the mirror clone's fallback feature to the refresh's owner. The lines carry no task, so no rule that goes by a line's
// task can move them.

use std::path::Path;

use serde_json::Value;

use l7r_text::env::Rooted;

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// Each line as `<step>:<name>:<task>:<fallback>`.
fn rows(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .map(|e| {
            format!(
                "{}:{}:{}:{}",
                e["step"].as_str().unwrap_or("-"),
                e["name"].as_str().unwrap_or("-"),
                e["task"].as_str().unwrap_or("-"),
                e.get("fallback").is_some()
            )
        })
        .collect()
}

// A Phase line of the mirror clone: `step` from `t0` to `t1`, `name` and `task` where given.
fn phase(step: &str, t0: &str, t1: &str, name: &str, clone: &str, task: &str) -> String {
    let name = if name.is_empty() {
        String::new()
    } else {
        format!(",\"name\":\"{name}\"")
    };
    let task = if task.is_empty() {
        ",\"fallback\":true".to_owned()
    } else {
        format!(",\"task\":\"{task}\"")
    };
    format!(
        "{{\"ev\":\"Phase\",\"src\":\"rust\",\"step\":\"{step}\",\"t0\":\"{t0}\",\"t1\":\"{t1}\",\"t\":\"{t1}\",\"code\":0,\"make\":\"\",\"clone\":\"/c/.clones/{clone}\"{name},\"sid\":\"s\"{task}}}\n"
    )
}

// The other feature's log: what moves and what stays.
fn elsewhere_log() -> String {
    [
        // moved: a refresh's wait and its build, 2 ms apart; a build with no wait
        phase(
            "slot-wait",
            "2026-12-01T14:34:28.798Z",
            "2026-12-01T14:34:32.797Z",
            "",
            "mirror",
            "",
        ),
        phase(
            "tool-build",
            "2026-12-01T14:34:32.799Z",
            "2026-12-01T14:34:54.699Z",
            "l7r-tools",
            "mirror",
            "",
        ),
        phase(
            "tool-build",
            "2026-12-01T15:00:00.000Z",
            "2026-12-01T15:00:20.000Z",
            "l7r-tools",
            "mirror",
            "",
        ),
        // kept: a wait whose next build is the guard's, though the refresh's starts within the second
        phase(
            "slot-wait",
            "2026-12-01T16:00:00.000Z",
            "2026-12-01T16:00:05.000Z",
            "",
            "mirror",
            "",
        ),
        phase(
            "tool-build",
            "2026-12-01T16:00:05.003Z",
            "2026-12-01T16:00:09.000Z",
            "l7r-guard",
            "mirror",
            "",
        ),
        phase(
            "tool-build",
            "2026-12-01T16:00:05.500Z",
            "2026-12-01T16:00:30.000Z",
            "l7r-tools",
            "mirror",
            "",
        ),
        // kept: a wait of another clone, and one a second and more before the refresh
        phase(
            "slot-wait",
            "2026-12-01T16:59:00.000Z",
            "2026-12-01T17:00:00.000Z",
            "",
            "t269",
            "",
        ),
        phase(
            "tool-build",
            "2026-12-01T17:00:00.001Z",
            "2026-12-01T17:00:10.000Z",
            "l7r-tools",
            "mirror",
            "",
        ),
        phase(
            "slot-wait",
            "2026-12-01T17:59:00.000Z",
            "2026-12-01T18:00:00.000Z",
            "",
            "mirror",
            "",
        ),
        // kept: a refresh filed by an owner the knob named (`--task`)
        phase(
            "tool-build",
            "2026-12-01T18:00:01.500Z",
            "2026-12-01T18:00:10.000Z",
            "l7r-tools",
            "mirror",
            "T01",
        ),
        // kept: another step; a wait with no end; a build whose start does not parse; another event
        phase("test", "2026-12-01T18:30:00.000Z", "2026-12-01T18:30:01.000Z", "", "mirror", ""),
        "{\"ev\":\"Phase\",\"step\":\"slot-wait\",\"t\":\"2026-12-01T18:40:00.000Z\",\"clone\":\"/c/.clones/mirror\",\"sid\":\"s\"}\n".to_owned(),
        phase("tool-build", "x", "2026-12-01T18:50:00.000Z", "l7r-guard", "mirror", ""),
        "{\"ev\":\"Stop\",\"t\":\"2026-12-01T18:55:00.000Z\"}\n".to_owned(),
    ]
    .concat()
}

// The owner's own log.
fn home_log() -> String {
    [
        // re-tasked in place: the owner's own log, no task
        phase(
            "tool-build",
            "2026-12-01T19:00:00.000Z",
            "2026-12-01T19:00:10.000Z",
            "l7r-tools",
            "mirror",
            "",
        ),
        // kept: already filed with its owner's task
        phase(
            "tool-build",
            "2026-12-02T20:00:00.000Z",
            "2026-12-02T20:00:10.000Z",
            "l7r-tools",
            "mirror",
            "T62",
        ),
    ]
    .concat()
}

#[test]
fn the_tools_refresh_s_lines_move_to_their_owner_once() {
    let d = l7r_gate_core::ci::fixtures::no_repo("measure-refile-tools");
    put(
        &d.join("specs/open/features/358-a/tasks.md"),
        "- [ ] T01 x\n",
    );
    put(
        &d.join("specs/open/features/464-d/tasks.md"),
        "- [ ] T62 tools\n",
    );
    let ev = d.join("events");
    let (elsewhere, home) = (elsewhere_log(), home_log());
    put(&ev.join("358-a.jsonl"), &elsewhere);
    put(&ev.join("464-d.jsonl"), &home);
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
        "refile: 358-a -> 464-d: 5 lines (0 by brief, 0 by task id, 5 by the tools' owner)\n",
        "refile: 464-d: 1 lines re-tasked within the log to the tools refresh's owner, T62 (470 T81)\n",
        "refile: 5 lines moved (dry run: nothing written)\n",
    ] {
        assert!(dry.stdout.contains(want), "{want:?} in {}", dry.stdout);
    }
    assert_eq!(
        std::fs::read_to_string(ev.join("358-a.jsonl")).unwrap(),
        elsewhere
    );
    let r = run(&[]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        rows(&ev.join("358-a.jsonl")),
        [
            "slot-wait:-:-:true",
            "tool-build:l7r-guard:-:true",
            "slot-wait:-:-:true",
            "slot-wait:-:-:true",
            "tool-build:l7r-tools:T01:false",
            "test:-:-:true",
            "slot-wait:-:-:false",
            "tool-build:l7r-guard:-:true",
            "-:-:-:false",
        ]
    );
    assert_eq!(
        rows(&ev.join("464-d.jsonl")),
        [
            "tool-build:l7r-tools:T62:false",
            "tool-build:l7r-tools:T62:false",
            "slot-wait:-:T62:false",
            "tool-build:l7r-tools:T62:false",
            "tool-build:l7r-tools:T62:false",
            "tool-build:l7r-tools:T62:false",
            "tool-build:l7r-tools:T62:false",
        ]
    );
    let again = run(&[]);
    assert!(
        again.stdout.contains("refile: 0 lines moved\n"),
        "{}",
        again.stdout
    );
    assert!(!again.stdout.contains("re-tasked"), "{}", again.stdout);
}

#[test]
fn no_owner_feature_here_moves_nothing() {
    let d = l7r_gate_core::ci::fixtures::no_repo("measure-refile-tools-none");
    put(
        &d.join("specs/open/features/358-a/tasks.md"),
        "- [ ] T01 x\n",
    );
    let ev = d.join("events");
    let line = phase(
        "tool-build",
        "2026-12-01T15:00:00.000Z",
        "2026-12-01T15:00:20.000Z",
        "l7r-tools",
        "mirror",
        "",
    );
    put(&ev.join("358-a.jsonl"), &line);
    let a: Vec<String> = [
        "--root",
        &d.display().to_string(),
        "--dir",
        &ev.display().to_string(),
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    let r = super::cli_in(&a, Rooted::with(".", &[]).reader());
    assert!(r.stdout.contains("refile: 0 lines moved\n"), "{}", r.stdout);
    assert_eq!(
        std::fs::read_to_string(ev.join("358-a.jsonl")).unwrap(),
        line
    );
}
