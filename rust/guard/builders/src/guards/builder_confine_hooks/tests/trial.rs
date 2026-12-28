// A builder's timed trials are added up from its transcript, and the next one past 10 minutes is refused with the load; the runs of its
// own checks, a script only named, a builder whose task is no speed-up and the escape pass.

use serde_json::{json, Value};

use super::{put, refusal, world, World};

// The builder's transcript: its brief, then each call of `calls`, its input with the minute it began and the minute it ended.
fn ran(w: &World, calls: &[(Value, u32, u32)]) {
    let own = w.base.join("s/subagents/agent-a1.jsonl");
    let brief = std::fs::read_to_string(&own).unwrap();
    let mut rows = vec![brief.lines().next().unwrap().to_owned()];
    let at = |m: &u32| format!("2026-12-28T08:{m:02}:00.000Z");
    for (n, (input, from, _)) in calls.iter().enumerate() {
        let part =
            json!({"type": "tool_use", "id": format!("t{n}"), "name": "Bash", "input": input});
        rows.push(
            json!({"type": "assistant", "timestamp": at(from), "message": {"content": [part]}})
                .to_string(),
        );
    }
    for (n, (_, _, to)) in calls.iter().enumerate() {
        let part = json!({"type": "tool_result", "tool_use_id": format!("t{n}"), "content": "ok"});
        rows.push(
            json!({"type": "user", "timestamp": at(to), "message": {"content": [part]}})
                .to_string(),
        );
    }
    // a row with no time is passed over
    rows.push(r#"{"message": {"content": [{"type": "tool_use"}]}}"#.to_owned());
    put(&own, &rows.join("\n"));
}

// The builder's task file, of the type `kind`.
fn typed(w: &World, kind: &str) {
    let file = w.tree.join("specs/open/features/470-x/tasks/F470.T06.md");
    put(
        &file,
        &format!("---\nid: F470.T06\ntitle: t\ntype: {kind}\n---\n"),
    );
}

fn sh(cmd: &str) -> Value {
    json!({ "command": cmd })
}

const WRITES: &str = "cat > /tmp/470-t06-tri.sh <<'E'\nfor i in 1 2; do\n  TIMEFORMAT='%U %S'; { time ./old; } 2>> t\ndone\nE\nbash /tmp/470-t06-tri.sh 7";

// Catches trials that are each let through while together they take most of an hour, S1111's: a timed build, then scripts that time, some
// written by an earlier call, some side by side.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out.
#[test]
fn the_trial_after_ten_minutes_of_them_is_refused_with_the_load() {
    let w = world("trial", &["T06"], "");
    typed(&w, "Check, Speed-up");
    let build =
        "(time L7R_GATE_OWN_BUILD=1 scripts/gates/l7r-gate.sh check process-idents) 2>&1 | tail -3";
    ran(&w, &[(sh(build), 0, 6), (sh(WRITES), 10, 14)]);
    assert!(
        w.bash("bash /tmp/470-t06-tri.sh 7").is_empty(),
        "10 minutes are the most, and not past it"
    );
    // two side by side are one wait: 0 to 6, 10 to 15
    let file = json!({"file_path": "/tmp/470-t06-b.py", "content": "t = perf_counter()"});
    ran(
        &w,
        &[
            (sh(build), 0, 6),
            (sh(WRITES), 10, 14),
            (sh(build), 11, 15),
            (file, 20, 20),
        ],
    );
    for cmd in [
        "bash /tmp/470-t06-tri.sh 7",
        "cd /x && timeout 500 bash /tmp/470-t06-tri.sh wide; ls",
        "python3 -I /tmp/470-t06-b.py",
        "T=/tmp/470-t06-tri.sh; bash $T",
        "/usr/bin/time -v ./new",
        "for i in 1 2; do time ./new; done 2>&1; hyperfine ./new",
        "TIMEFORMAT='%U'; ./x",
    ] {
        let said = w.bash(cmd);
        let text = refusal(&said).unwrap_or_else(|| panic!("refused: {cmd}"));
        assert!(
            text.contains("470 T06 has waited 11 minutes on timed trials and replays"),
            "{text}"
        );
        assert!(
            text.contains("not timed: <the load") && text.contains(" cores."),
            "{text}"
        );
    }
}

// Catches a refusal of correct work: a check that is timed, a script or a word only named, another program.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out.
#[test]
fn what_is_no_trial_passes_however_long_the_trials_were() {
    let w = world("trial-pass", &["T06"], "");
    typed(&w, "Speed-up");
    ran(&w, &[(sh(WRITES), 0, 40)]);
    assert!(refusal(&w.bash("time ./new")).is_some());
    for cmd in [
        "time make builder-checks CRATE=rust/guard/builders",
        "rm -f /tmp/470-t06-tri.sh",
        "bash /tmp/470-t06-tri.sh.old",
        "grep -n 'time ' notes.py",
        "echo 'x; time spent'",
        "make time-report",
        "ls",
        "TRIAL_OK=\"the two forms differ in kind\" bash /tmp/470-t06-tri.sh",
    ] {
        assert!(w.bash(cmd).is_empty(), "{cmd}");
    }
    let bare = w.bash("TRIAL_OK=1 bash /tmp/470-t06-tri.sh");
    assert!(refusal(&bare).is_some_and(|t| t.contains("TRIAL_OK")));
    // the main session is no builder
    assert!(w.ask("", "Bash", &sh("time ./new"), &w.tree).is_empty());
}

// Catches a builder that is refused though its task is no speed-up - a measurement's run of some minutes, timed in passing, S2326's and
// S2296's - and the minutes of its own checks counted as trials.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out.
#[test]
fn a_task_that_is_no_speed_up_and_the_minutes_of_a_check_are_not_counted() {
    let w = world("trial-kind", &["T06"], "");
    typed(&w, "Speed-up");
    ran(
        &w,
        &[(sh("time make builder-checks CRATE=rust/guard"), 0, 40)],
    );
    assert!(w.bash("time ./new").is_empty());
    ran(&w, &[(sh("time ./old"), 0, 40)]);
    assert!(refusal(&w.bash("time ./new")).is_some());
    for kind in ["Measurement", "Measurement, Speed-up", "Lane"] {
        typed(&w, kind);
        assert!(w.bash("time ./new").is_empty(), "{kind}");
    }
    std::fs::remove_dir_all(w.tree.join("specs")).unwrap();
    assert!(w.bash("time ./new").is_empty());
}

const REPLAY: &str = "cat > /tmp/470-t06-replay.sh <<'E'\nxargs -a list -P 4 -I{} bash -c 'one {}'\nE\nbash /tmp/470-t06-replay.sh old new";

// Catches a builder of any task that waits out replays over all past cases, S2086's: the first run, then waits by its pid on it and on a
// second whose script a copy made; with it, a refusal of the launch in the background, of a build's wait and of a measurement's replay.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out.
#[test]
fn a_replay_is_held_to_the_same_minutes_in_any_task_but_a_measurement() {
    let w = world("trial-replay", &["T06"], "");
    typed(&w, "Lane");
    let wait = "sleep 1; timeout 170 tail --pid=$(pgrep -f 'bash /tmp/470-t06-replay.sh' | head -1) -f /dev/null; ls r | wc -l";
    ran(
        &w,
        &[(sh(REPLAY), 0, 3), (sh(wait), 3, 9), (sh(wait), 4, 10)],
    );
    assert!(w.bash(wait).is_empty(), "10 minutes are the most");
    ran(
        &w,
        &[(sh(REPLAY), 0, 3), (sh(wait), 3, 9), (sh(wait), 4, 12)],
    );
    for cmd in [
        wait,
        "bash /tmp/470-t06-replay.sh old new",
        "timeout 172 tail --pid=$(pgrep -f '^python3 -I /tmp/470-t06-replay[2]' | head -1) -f /dev/null",
    ] {
        let said = w.bash(cmd);
        let text = refusal(&said).unwrap_or_else(|| panic!("refused: {cmd}"));
        assert!(
            text.contains("470 T06 has waited 12 minutes on replays over past cases"),
            "{text}"
        );
        assert!(
            text.contains("Name a sample of the cases first") && text.contains("TRIAL_OK="),
            "{text}"
        );
    }
    for cmd in [
        "timeout 170 tail --pid=$(cat /tmp/470-t06-build.pid) -f /dev/null",
        "tail -3 /tmp/470-t06-replay.txt",
        "wc -l /tmp/470-t06-replay.sh",
        "time ./new",
        "TRIAL_OK=\"a rare case is looked for\" bash /tmp/470-t06-replay.sh",
    ] {
        assert!(w.bash(cmd).is_empty(), "{cmd}");
    }
    typed(&w, "Measurement");
    assert!(w.bash(wait).is_empty());
}

// Catches a speed-up's trial that is put in the background and waited on there, S2237's and S2412's, uncounted; and its replays counted
// apart from its trials.
// Asserts TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out.
#[test]
fn a_speed_up_waiting_on_its_trial_in_the_background_is_counted() {
    let w = world("trial-behind", &["T06"], "");
    typed(&w, "Speed-up");
    let wait =
        "timeout 175 tail --pid=$(pgrep -f 'sh /tmp/470-t06-tr[i].sh' | head -1) -f /dev/null";
    ran(
        &w,
        &[(sh(WRITES), 0, 1), (sh(wait), 1, 8), (sh(REPLAY), 8, 12)],
    );
    let said = w.bash(wait);
    assert!(refusal(&said)
        .is_some_and(|t| t.contains("has waited 12 minutes on timed trials and replays")));
    typed(&w, "Lane");
    assert!(w.bash(wait).is_empty());
}
