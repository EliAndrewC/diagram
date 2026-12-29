// The decider against a fixture clone whose `git`, gate and `make` answer in memory (`karo_os::testkit`), the gate from files the test
// writes, so no test starts a process. `tests/hooks/test-pair-hooks.sh` runs the guard as a hook, on a real launcher.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{decide, find_root, is_gate_invocation, judge, resolved, Ctx};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_os::testkit::{git, launcher, program, says};
use karo_os::tool::{Said, UNBUILT};

const GATE: &str = "scripts/gates/karo-gate.sh";

// What the gate launcher answers `words` for the clone `at`, each branch from the clone's `.git/<file>`: `plan decided`, `reviews <tool>`
// and the stamp.
fn gate(at: &Path, words: &[&str]) -> Said {
    let git = at.join(".git");
    let kept = |file: &str| {
        let text = std::fs::read_to_string(git.join(file)).unwrap_or_default();
        text.trim_end_matches('\n').to_owned()
    };
    let stands = |file: &str| git.join(file).is_file();
    let mark = |file: &str| std::fs::write(git.join(file), "").unwrap();
    match words {
        // the named task's own answer, else the mark's
        ["plan", _, _, _, task] => says(1, &kept(&format!("undecided-{task}"))),
        ["plan", ..] => says(1, &kept("undecided")),
        ["reviews", "checkpoint", ..] => says(0, &kept("due")),
        ["reviews", "prereq", "content-key", ..] => says(0, "ck"),
        ["reviews", "prereq", "gate-state", _, _, _, unit, ..]
            if stands(&format!("gate-state-{unit}")) =>
        {
            says(0, &kept(&format!("gate-state-{unit}")))
        }
        ["reviews", "prereq", "gate-state", ..] => says(0, &kept("gate-state")),
        ["reviews", "prereq", "named", ..] => says(0, &kept("named")),
        ["reviews", "prereq", ..] if stands("problems") => Said {
            err: "on stderr".to_owned(),
            ..says(1, &kept("problems"))
        },
        ["reviews", "owed", _, _] => {
            mark("owed-asked");
            says(0, &kept("owed"))
        }
        ["reviews", "owed", _, _, "--glyph-gate", unit, ..] if stands("early") => {
            says(1, &format!("not due: {unit}"))
        }
        ["reviews", "owed", _, _, "--glyph-gate", ..] | ["reviews", "prereq", ..] => says(0, ""),
        ["reviews", "owed", _, _, _, unit] => {
            mark(&format!("glyph-{unit}"));
            says(0, "")
        }
        ["reviews", "owed", _, _, _, unit, ..] => {
            mark(&format!("glyph-{unit}-escaped"));
            says(0, "")
        }
        ["delta", "key", "worktree"] => says(i32::from(stands("unkeyed")), "KEY\n"),
        ["stamp", ..] => says(i32::from(!stands("green")), ""),
        _ => panic!("a gate call this stand-in does not know: {words:?}"),
    }
}

struct Fixture {
    clone: karo_os::tempdir::TempDir,
    input: Value,
}

impl Fixture {
    fn new(tag: &str, tool: &str, tool_input: &Value) -> Self {
        karo_os::log::quiet();
        let clone = karo_os::tempdir::TempDir::new(&format!("guard-pair-{tag}"));
        git::run(&clone.to_string_lossy(), &["init", "-q"]);
        let script = clone.join(GATE);
        std::fs::create_dir_all(script.parent().unwrap()).unwrap();
        std::fs::write(&script, "").unwrap();
        let at = clone.to_path_buf();
        launcher(&script, move |words| gate(&at, words));
        Self {
            input: json!({"tool_name": tool, "tool_input": tool_input, "session_id": "s"}),
            clone,
        }
    }

    fn set(&self, file: &str, text: &str) -> &Self {
        std::fs::write(self.clone.join(".git").join(file), text).unwrap();
        self
    }

    // A ruling on the fixture's own feature (`F900`, the clone's `.tooling/feature.json`).
    fn ruling(&self, trigger: &str, ruling: &str) {
        std::fs::create_dir_all(self.clone.join(".tooling")).unwrap();
        std::fs::write(
            self.clone.join(".tooling/feature.json"),
            r#"{"feature_directory": "specs/open/features/900-x"}"#,
        )
        .unwrap();
        std::fs::create_dir_all(self.clone.join("specs/open/features/900-x")).unwrap();
        std::fs::write(
            self.clone.join("specs/open/features/900-x/arbiter.jsonl"),
            format!("{}\n", json!({"trigger": trigger, "ruling": ruling})),
        )
        .unwrap();
        // the feature pointer moves the rounds' count to that feature's key
        let rounds = std::fs::read_to_string(self.clone.join(".git/review-rounds.json"))
            .unwrap_or_default()
            .replace("\"none\"", "\"specs/open/features/900-x\"");
        std::fs::write(self.clone.join(".git/review-rounds.json"), rounds).unwrap();
    }

    fn has(&self, file: &str) -> bool {
        self.clone.join(".git").join(file).exists()
    }

    fn judge_as(&self, event: &str, fell_back: bool) -> Vec<Answer> {
        let e = Event {
            name: event.to_owned(),
            input: self.input.clone(),
        };
        let session = Session::from_input(&json!({}));
        judge(&Ctx {
            event: &e,
            session: &session,
            clone: self.clone.to_path_buf(),
            tree: self.clone.to_path_buf(),
            fell_back,
        })
    }

    fn judge(&self) -> Vec<Answer> {
        self.judge_as("PreToolUse", false)
    }
}

fn refusal(answers: &[Answer]) -> String {
    let [Answer::Refuse(why)] = answers else {
        return format!("not one refusal: {answers:?}");
    };
    why.clone()
}

fn review(prompt: &str) -> Value {
    json!({"subagent_type": "settlement-review", "prompt": prompt})
}

// Asserts REVIEW_ON_GREEN_GATE.gate_as_typed.
#[test]
fn a_gate_is_an_invocation_not_a_mention() {
    assert!(is_gate_invocation("make done"));
    assert!(is_gate_invocation("cd x && make -s FULL=1 done 2>&1"));
    assert!(is_gate_invocation("echo hi\nmake done"));
    assert!(!is_gate_invocation("make maps")); // the map sweep, which is no gate
    assert!(!is_gate_invocation("echo 'make done'"));
    assert!(!is_gate_invocation("cat <<EOF\nmake done\nEOF"));
    assert!(!is_gate_invocation("make -n done"));
    // a dry run however it is flagged, which would otherwise keep a gate key for a gate that never ran
    assert!(!is_gate_invocation("make -C /t -n done"));
    assert!(!is_gate_invocation("make -sn done"));
    assert!(!is_gate_invocation("make done --dry-run"));
    // a dry run frees itself alone, never the gate beside it
    assert!(is_gate_invocation("make -n done && make done"));
    assert!(!is_gate_invocation("make doneish"));
    // a mention is no gate; a shell's `-c` string and a timed run are
    assert!(!is_gate_invocation("echo make done"));
    assert!(is_gate_invocation("bash -c 'make done'"));
    assert!(is_gate_invocation("(timeout 2400 make done > log) &"));
    assert!(is_gate_invocation(
        "cat <<EOF\nmake -n done\nEOF\nmake done"
    ));
}

// Asserts REVIEW_ON_GREEN_GATE.gate_as_typed.
#[test]
fn a_gate_runs_as_typed_with_its_key_kept() {
    let f = Fixture::new("gate", "Bash", &json!({"command": "make done"}));
    assert!(f.judge().is_empty());
    let state: Value = serde_json::from_str(
        &std::fs::read_to_string(f.clone.join(".git/pairing-state.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(state["gate_key"], "KEY");
    let other = Fixture::new("plain", "Bash", &json!({"command": "ls"}));
    assert!(other.judge().is_empty() && !other.has("pairing-state.json"));
}

// Asserts SESSION_STEPS_BACK_HOURLY.opened_past_hour.
#[test]
fn the_step_back_refuses_a_gate_and_an_agent_past_its_hour() {
    let f = Fixture::new("due", "Bash", &json!({"command": "make done"}));
    f.set("due", "the hour's step-back is due");
    assert_eq!(
        refusal(&f.judge()),
        "\nBLOCKED: the hour's step-back is due\n"
    );
    let a = Fixture::new(
        "due-agent",
        "Agent",
        &json!({"subagent_type": "spec-fidelity"}),
    );
    a.set("due", "due");
    assert!(refusal(&a.judge()).contains("BLOCKED: due"));
    a.set("due", "");
    assert!(a.judge().is_empty(), "a check that is not a review passes");
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.decided_first.
#[test]
fn a_review_waits_for_the_plans_decisions_unless_decide_ok_says_why() {
    let f = Fixture::new(
        "decide",
        "Agent",
        &review("read /tmp/karo-check/x/MANIFEST.md"),
    );
    f.set("undecided", "T1's decisions have no verdict")
        .set("green", "");
    let why = refusal(&f.judge());
    assert!(why.contains("BLOCKED: settlement-review on /tmp/karo-check/x/MANIFEST.md: it names no task it serves"), "{why}");
    assert!(why.contains("T1's decisions have no verdict"), "{why}");
    let bare = Fixture::new("decide-bare", "Agent", &review("no bundle named"));
    bare.set("undecided", "no verdict");
    assert!(refusal(&bare.judge()).contains("started task is judged: no verdict"));
    let ok = Fixture::new(
        "decide-ok",
        "Agent",
        &review(r#"DECIDE_OK="ruled in the hour" go"#),
    );
    ok.set("undecided", "no verdict").set("green", "");
    assert!(ok.judge().is_empty());
    let joined = Fixture::new(
        "decide-joined",
        "Agent",
        &review(r#"DECIDE_OK="read-only""#),
    );
    joined.set("undecided", "no verdict").set("green", "");
    assert!(joined.judge().is_empty(), "a hyphen joins two words");
    let short = Fixture::new("decide-short", "Agent", &review(r#"DECIDE_OK="ok""#));
    short.set("undecided", "no verdict");
    assert!(refusal(&short.judge()).contains("on its prompt"));
}

// A review is judged on the task it serves, whatever task the clone's mark names.
// Asserts CHECKS_DECIDE_THEN_FREEZE.decided_first.
#[test]
fn a_review_is_judged_on_its_own_task_never_the_marks() {
    let served = |tag: &str, task: &str| {
        let f = Fixture::new(tag, "Agent", &review(&format!("900 {task}: look")));
        f.set("undecided", "the mark's T2 waits")
            .set("undecided-T2", "900 T2: no verdict")
            .set("green", "");
        f
    };
    let decided = served("decide-own", "T1").judge();
    assert!(decided.is_empty(), "{decided:?}");
    let why = refusal(&served("decide-own-held", "T2").judge());
    assert!(why.contains("on its prompt: 900 T2: no verdict"), "{why}");
}

// Asserts REVIEW_ONE_UNIT_PER_DISPATCH.one_unit_each.
#[test]
fn one_unit_an_agent() {
    let f = Fixture::new("multi", "Agent", &review("two maps"));
    f.set("named", "m1\nm2\n");
    std::fs::create_dir_all(f.clone.join(".git/review-snapshot/m1")).unwrap();
    std::fs::write(f.clone.join(".git/review-snapshot/m1/dispatch.md"), "").unwrap();
    let why = refusal(&f.judge());
    assert!(
        why.contains("asks for 2 units in ONE agent")
            && why.contains("m1/dispatch.md\n")
            && why.contains("    m2: no prompt file")
    );
    assert!(why.ends_with("There is no escape for this shape (feature 248 D1).\n"));
}

// A glyph-check dispatch naming `g1`, its gate green.
fn glyph(tag: &str, prompt: &str) -> Fixture {
    let f = Fixture::new(
        tag,
        "Agent",
        &json!({"subagent_type": "glyph-check", "prompt": prompt}),
    );
    f.set("named", "g1\n").set("green", "");
    f
}

// Asserts GLYPH_CHECK_HOURLY.early_refused.
#[test]
fn a_glyph_unit_waits_for_its_hour_unless_glyph_due_ok_says_why() {
    let early = glyph("glyph-early", "check g1");
    early.set("early", "");
    let why = refusal(&early.judge());
    assert!(
        why.contains("BLOCKED: not due: g1")
            && why.contains("GLYPH_DUE_OK=\"<why: 2+ words, 8+ characters>\"")
    );
    let due = glyph("glyph-due", "check g1");
    assert!(due.judge().is_empty() && due.has("glyph-g1"));
}

// The guard log's rows of a call `f` lets through, in a log of its own: a row that names an escape and not its reason shows here.
fn guard_rows(f: &Fixture) -> String {
    let dir = f.clone.join("guard-log");
    karo_text::env::set("GUARD_LOG_DIR", dir.as_os_str());
    let said = f.judge();
    karo_text::env::unset("GUARD_LOG_DIR");
    assert!(said.is_empty());
    let files = std::fs::read_dir(dir).unwrap().flatten();
    files
        .map(|e| std::fs::read_to_string(e.path()).unwrap())
        .collect()
}

// Asserts GLYPH_CHECK_HOURLY.early_refused.
// Asserts GUARD_ESCAPE_STATES_REASON.reason_floor.
// Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
#[test]
fn glyph_due_ok_needs_its_reason_and_an_unnamed_unit_waits_for_no_hour() {
    let escaped = glyph("glyph-ok", r#"GLYPH_DUE_OK="the GM asked now""#);
    escaped.set("early", "");
    let rows = guard_rows(&escaped);
    assert!(escaped.has("glyph-g1-escaped"));
    assert!(rows.contains("glyph-check: the GM asked now"), "{rows}");
    let bare = glyph("glyph-bare", "GLYPH_DUE_OK=now");
    assert!(refusal(&bare.judge()).contains("GLYPH_DUE_OK needs a REASON"));
    let none = Fixture::new(
        "glyph-none",
        "Agent",
        &json!({"subagent_type": "glyph-check", "prompt": "x"}),
    );
    none.set("green", "");
    assert!(none.judge().is_empty(), "no unit named, no glyph hour");
}

// Asserts REVIEW_ON_GREEN_GATE.prereq_escape.
#[test]
fn a_review_is_not_spent_on_unverified_work() {
    let f = Fixture::new("prereq", "Agent", &review("m1"));
    f.set("named", "m1\n")
        .set("problems", "the map is stale\nits notes are missing");
    let why = refusal(&f.judge());
    assert!(
        why.contains("  - the map is stale\n  - its notes are missing\n  - on stderr\n")
            && why.contains("REVIEW_PREREQ_OK")
    );
    let owed = Fixture::new("prereq-owed", "Agent", &review("none named"));
    owed.set("owed", "m9\n").set("problems", "stale");
    assert!(refusal(&owed.judge()).contains("  - stale\n"));
    let ok = Fixture::new(
        "prereq-ok",
        "Agent",
        &review(r#"REVIEW_PREREQ_OK="left so on purpose""#),
    );
    ok.set("problems", "stale").set("green", "");
    let rows = guard_rows(&ok);
    assert!(rows.contains(": left so on purpose"), "{rows}");
    let bare = Fixture::new("prereq-bare", "Agent", &review(r#"REVIEW_PREREQ_OK="no""#));
    assert!(refusal(&bare.judge()).contains("REVIEW_PREREQ_OK needs a REASON"));
}

// A fixture at its third round of `m1`, in its feature `F900`: a tripwire is filed under a feature or not at all.
fn third_round(tag: &str) -> Fixture {
    let f = Fixture::new(tag, "Agent", &review("m1"));
    f.set("named", "m1\n").set("green", "");
    std::fs::create_dir_all(f.clone.join(".tooling")).unwrap();
    std::fs::create_dir_all(f.clone.join("specs/open/features/900-x")).unwrap();
    std::fs::write(
        f.clone.join(".tooling/feature.json"),
        r#"{"feature_directory": "specs/open/features/900-x"}"#,
    )
    .unwrap();
    std::fs::write(
        f.clone.join(".git/review-rounds.json"),
        r#"{"specs/open/features/900-x": {"m1": ["a@1", "b@2"]}}"#,
    )
    .unwrap();
    f
}

#[test]
fn past_two_rounds_the_round_arbiter_is_owed_its_ruling() {
    let f = third_round("rounds-owed");
    let why = refusal(&f.judge());
    assert!(
        why.contains("BLOCKED: round 3 of m1 for settlement-review")
            && why.contains("round:settlement-review|m1@3")
    );
    assert!(
        std::fs::read_to_string(f.clone.join(".git/arbiter-owed.json"))
            .unwrap()
            .contains("round:settlement-review|m1@3")
    );
}

#[test]
fn a_continue_ruling_lets_the_round_go() {
    let f = third_round("rounds-continue");
    f.ruling("round:settlement-review|m1@9", "continue");
    assert!(f.judge().is_empty());
}

#[test]
fn a_closed_unit_is_not_re_asked() {
    let f = third_round("rounds-closed");
    f.ruling("round:settlement-review|m1@9", "accept");
    let said = refusal(&f.judge());
    assert!(said.contains("the round arbiter closed"), "{said}");
}

// Asserts REVIEW_ON_GREEN_GATE.green_first.
// Asserts REVIEW_ON_GREEN_GATE.fallback_told.
#[test]
fn a_review_needs_a_green_gate_unless_pair_ok() {
    let f = Fixture::new("green", "Agent", &review("m1"));
    f.set("named", "m1\n").set("owed", "m1\n");
    let why = refusal(&f.judge());
    assert!(why.contains("a settlement-review with no green gate") && !why.contains("NOTE:"));
    assert!(refusal(&f.judge_as("PreToolUse", true))
        .contains("NOTE: this session's clone could not be resolved"));
    f.set("green", "");
    assert!(f.judge().is_empty());
    let state: Value = serde_json::from_str(
        &std::fs::read_to_string(f.clone.join(".git/pairing-state.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        (
            state["review_dispatch_key"].as_str(),
            state["dispatched"]["m1"]["key"].as_str()
        ),
        (Some("KEY"), Some("KEY"))
    );
}

// Asserts GUARD_ESCAPE_STATES_REASON.prompt_excepted.
// Asserts REVIEW_ON_GREEN_GATE.one_sided_escape.
// Asserts REVIEW_ON_GREEN_GATE.green_first.
#[test]
fn pair_ok_lets_a_review_go_and_a_gate_with_no_key_is_not_green() {
    let ok = Fixture::new(
        "pair-ok",
        "Agent",
        &review(r#"m1 PAIR_OK="its gate still runs""#),
    );
    ok.set("named", "m1\n");
    assert!(ok.judge().is_empty());
    let unkeyed = Fixture::new("unkeyed", "Agent", &review("m1"));
    unkeyed
        .set("named", "m1\n")
        .set("green", "")
        .set("unkeyed", "");
    assert!(
        refusal(&unkeyed.judge()).contains("no green gate") && !unkeyed.has("pairing-state.json")
    );
}

// Taken bare, or from a mention, `PAIR_OK` would start a review with no green gate and leave the audit no reason to read; asked where the
// gate is green, it would hold a review that needs no escape.
// Asserts GUARD_ESCAPE_STATES_REASON.reason_floor.
// Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
// Asserts REVIEW_ON_GREEN_GATE.one_sided_escape.
#[test]
fn pair_ok_owes_its_reason_and_the_bypass_record_keeps_it() {
    let bypass = |f: &Fixture| -> Vec<String> {
        let dir = karo_records::records::log_dir(&f.clone, karo_records::records::BYPASS);
        let months = std::fs::read_dir(dir).into_iter().flatten().flatten();
        let files = months.flat_map(|m| std::fs::read_dir(m.path()).unwrap().flatten());
        files
            .map(|e| std::fs::read_to_string(e.path()).unwrap())
            .collect()
    };
    for (n, prompt) in [
        "m1 PAIR_OK",
        "m1 PAIR_OK because asked",
        "m1, whose guard reads `PAIR_OK=` in a prompt",
        r#"m1 PAIR_OK="now""#,
        r#"m1 PAIR_OK="a b""#,
    ]
    .iter()
    .enumerate()
    {
        let bare = Fixture::new(&format!("pair-bare-{n}"), "Agent", &review(prompt));
        bare.set("named", "m1\n");
        let said = bare.judge();
        assert!(!said.is_empty(), "{prompt}: let through");
        assert!(refusal(&said).contains("PAIR_OK needs a REASON"));
        assert_eq!(bypass(&bare), Vec::<String>::new(), "{prompt}");
        bare.set("green", "");
        assert!(bare.judge().is_empty(), "{prompt}: a green gate asks none");
    }
    // the refusal's own form quoted before the use is passed over; a longer token is no `PAIR_OK`
    let ok = Fixture::new(
        "pair-reason",
        "Agent",
        &review(r#"m1 (PAIR_OK="<why>") PAIR_OK="its gate still runs""#),
    );
    ok.set("named", "m1\n");
    assert!(ok.judge().is_empty());
    let kept = bypass(&ok);
    assert_eq!(kept.len(), 1);
    assert!(kept[0].contains("PAIR_OK: its gate still runs"));
    let longer = Fixture::new(
        "pair-longer",
        "Agent",
        &review(r#"m1 REPAIR_OK="its gate still runs""#),
    );
    longer.set("named", "m1\n");
    assert!(refusal(&longer.judge()).contains("no green gate"));
}

// Judged by the clone's stamp, a snapshotted unit would be held whenever another builder's edit turned the clone red, its rounds counted
// at the clone's key.
// Asserts REVIEW_ON_GREEN_GATE.snapshot_judged.
#[test]
fn a_snapshotted_unit_is_judged_by_its_snapshots_gate() {
    let f = Fixture::new("snap", "Agent", &review("m1"));
    f.set("named", "m1\n").set("gate-state-m1", "green\n");
    std::fs::create_dir_all(f.clone.join(".git/review-snapshot/m1")).unwrap();
    f.set(
        "review-snapshot/m1/tree.json",
        r#"{"commit": "c1", "key": "SNAPKEY"}"#,
    );
    // no .git/green: the clone's stamp is red
    assert!(f.judge().is_empty(), "{:?}", f.judge());
    let state: Value = serde_json::from_str(
        &std::fs::read_to_string(f.clone.join(".git/pairing-state.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(state["dispatched"]["m1"]["key"].as_str(), Some("SNAPKEY"));
    f.set("gate-state-m1", "red\n").set("green", "");
    assert!(refusal(&f.judge()).contains("no green gate"));
    // a record with no commit, or an empty unit, is no snapshot
    f.set("review-snapshot/m1/tree.json", r#"{"key": "SNAPKEY"}"#);
    assert_eq!(super::state::snapshot_key(&f.clone, "m1"), None);
    assert_eq!(super::state::snapshot_key(&f.clone, ""), None);
}

// Asserts REVIEW_ON_GREEN_GATE.red_refused.
#[test]
fn a_red_paired_gate_refuses_a_review_pair_ok_or_not() {
    let both = r#"m1 PAIR_OK="its gate still runs" REVIEW_PREREQ_OK="the earlier rounds were not reviewable""#;
    let red = Fixture::new("gate-red", "Agent", &review(both));
    red.set("named", "m1\n").set("gate-state", "red\n");
    let why = refusal(&red.judge());
    let says = [
        "paired gate reads RED",
        "NOT-REVIEWABLE",
        "make review-paired-gate",
        "make verify",
        "GATE_RED_OK",
    ];
    let missing: Vec<&str> = says.into_iter().filter(|s| !why.contains(s)).collect();
    assert_eq!(missing, Vec::<&str>::new());
    let running = Fixture::new("gate-running", "Agent", &review(both));
    running.set("named", "m1\n").set("gate-state", "running\n");
    assert!(running.judge().is_empty());
    let ok = Fixture::new(
        "gate-red-ok",
        "Agent",
        &review(&format!(
            r#"{both} GATE_RED_OK="the verdict is not wanted, only the read""#
        )),
    );
    ok.set("named", "m1\n").set("gate-state", "red\n");
    let rows = guard_rows(&ok);
    let kept = rows.contains(": the verdict is not wanted, only the read");
    assert!(kept, "{rows}");
    let bare = Fixture::new(
        "gate-red-bare",
        "Agent",
        &review(&format!(r#"{both} GATE_RED_OK="no""#)),
    );
    bare.set("named", "m1\n").set("gate-state", "red\n");
    assert!(refusal(&bare.judge()).contains("GATE_RED_OK needs a REASON"));
}

// Asserts REVIEW_ONE_UNIT_PER_DISPATCH.span_recorded.
#[test]
fn owed_units_sent_together_are_logged_parallel_and_apart_serialized() {
    for (tag, gap, rule) in [("par", 5, "parallel"), ("ser", 500, "serialized")] {
        let f = Fixture::new(tag, "Agent", &review("m"));
        f.set("owed", "m1\nm2\n").set("green", "");
        std::fs::write(
            f.clone.join(".git/pairing-state.json"),
            format!(
                r#"{{"dispatched": {{"m1": {{"key": "KEY", "at": {}}}}}}}"#,
                super::state::wall() - gap
            ),
        )
        .unwrap();
        f.set("named", "m2\n");
        assert!(f.judge().is_empty(), "{rule}");
    }
}

// Asserts REVIEW_OWED_ON_OCCASION.dispatch_answered.
#[test]
fn a_turn_may_not_end_with_a_dropped_dispatch() {
    let mut f = Fixture::new("stop", "", &json!({}));
    assert!(f.judge_as("Stop", false).is_empty());
    let transcript = f.clone.join("t.jsonl");
    let rows = [
        json!({"timestamp": "1", "message": {"content": [{"type": "tool_use", "name": "Agent", "id": "a", "input": {"subagent_type": "x", "description": "d"}}]}}),
        json!({"message": {"content": [{"type": "tool_result", "tool_use_id": "a", "is_error": true, "content": "PreToolUse:Agent hook error"}]}}),
    ];
    std::fs::write(
        &transcript,
        rows.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n"),
    )
    .unwrap();
    f.input["transcript_path"] = json!(transcript);
    assert!(refusal(&f.judge_as("Stop", false)).contains("neither sent again nor recorded dropped"));
    assert!(!f.has("owed-asked"));
}

#[test]
fn the_clone_is_the_sessions_else_the_cwds_tree() {
    let d = karo_os::tempdir::TempDir::new("guard-pair-root");
    std::fs::create_dir_all(d.join(".tooling/session-claims")).unwrap();
    std::fs::create_dir_all(d.join(".clones/mine/.git")).unwrap();
    std::fs::create_dir_all(d.join(".git")).unwrap();
    std::fs::write(
        d.join(".tooling/session-claims/sid"),
        d.join(".clones/mine").to_string_lossy().as_bytes(),
    )
    .unwrap();
    let mut s = Session::from_input(&json!({"session_id": "sid"}));
    s.main_seam = Some(d.to_string_lossy().into_owned());
    assert_eq!(
        find_root(&s, Path::new("/")),
        Some((d.join(".clones/mine"), false))
    );
    let mut none = Session::from_input(&json!({}));
    none.main_seam = Some(d.to_string_lossy().into_owned());
    assert_eq!(find_root(&none, &d), Some((d.to_path_buf(), true)));
    assert_eq!(
        find_root(&none, &d.join(".clones/mine")),
        Some((d.join(".clones/mine"), false))
    );
    assert_eq!(find_root(&none, Path::new("/")), None);
    let ls = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "tool_input": {"command": "ls"}}),
    };
    assert!(resolved(&ls, &none, &d, None).is_empty());
    assert!(decide(&ls, &none).is_empty());
    assert!(refusal(&[]).starts_with("not one refusal"));
    assert!(resolved(&ls, &none, Path::new("/"), Some("/t".to_owned())).is_empty());
    assert_eq!(
        super::tree(Some("/t".to_owned()), Path::new("/c")),
        PathBuf::from("/t")
    );
    assert_eq!(super::tree(None, Path::new("/c")), PathBuf::from("/c"));
}

// In the develop branch layout, where the registry names the coordinator's tree under `.worktrees/`, the main checkout is main's tree
// whether or not a `.clones/` stands in it, and the coordinator's tree, whose `.git` is a file, is not.
#[test]
fn in_the_develop_branch_layout_the_checkout_is_mains_tree_and_the_coordinators_is_not() {
    let d = karo_os::tempdir::TempDir::new("guard-pair-layout");
    let root = std::fs::canonicalize(d.path()).unwrap();
    let main = root.join("diagram");
    let common = main.join(".git");
    let tree = main.join(".worktrees/coordinator");
    let private = common.join("worktrees/coordinator");
    std::fs::create_dir_all(&private).unwrap();
    std::fs::create_dir_all(tree.join("rust")).unwrap();
    std::fs::write(private.join("commondir"), "../..\n").unwrap();
    std::fs::write(
        tree.join(".git"),
        format!("gitdir: {}\n", private.display()),
    )
    .unwrap();
    let mut none = Session::from_input(&json!({}));
    none.main_seam = Some(main.to_string_lossy().into_owned());
    // with no coordinator's entry, no layout is seen: a checkout without a `.clones/` is not main's tree
    assert_eq!(find_root(&none, &main), Some((main.clone(), false)));
    let entry = karo_text::builder_pool::Tree {
        tree: tree.clone(),
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&common, &[entry]).unwrap();
    assert_eq!(find_root(&none, &main), Some((main.clone(), true)));
    assert_eq!(
        find_root(&none, &tree.join("rust")),
        Some((tree.clone(), false))
    );
    std::fs::create_dir_all(main.join(".clones")).unwrap();
    assert_eq!(find_root(&none, &main), Some((main.clone(), true)));
    assert_eq!(find_root(&none, &tree), Some((tree, false)));
}

// A long refusal costs the session that reads it, so past the first few problems it names the file that holds them all.
#[test]
fn many_unmet_prerequisites_name_the_first_few_and_the_file_holding_them_all() {
    let f = Fixture::new("prereq-many", "Agent", &review("m1"));
    let problems: Vec<String> = (1..=12).map(|i| format!("map m{i} is stale")).collect();
    f.set("named", "m1\n").set("problems", &problems.join("\n"));
    let why = refusal(&f.judge());
    assert!(why.contains("  - map m2 is stale\n  and 11 more: `cat ") && !why.contains("m3 is"));
    let kept = why
        .split("more: `cat ")
        .nth(1)
        .unwrap()
        .split('`')
        .next()
        .unwrap();
    assert!(std::fs::read_to_string(kept)
        .unwrap()
        .contains("  - map m12 is stale\n  - on stderr\n"));
    assert!(why.contains("REVIEW_PREREQ_OK"));
}

// A gate not built (a hook's query answered `tool::UNBUILT`, the launcher compiling nothing) skips the review checks: the glyph hour,
// the prerequisites, the clone's green stamp and a snapshot's gate. The units named still come from the lookup, so each check is reached.
// Asserts GLYPH_CHECK_HOURLY.early_refused.
// Asserts REVIEW_ON_GREEN_GATE.unbuilt_passes.
#[test]
fn a_gate_not_built_skips_the_review_checks() {
    let unbuilt = |f: &Fixture| {
        let at = f.clone.to_path_buf();
        launcher(&f.clone.join(GATE), move |words| match words {
            ["reviews", "prereq", "named", ..] => gate(&at, words),
            _ => says(UNBUILT, ""),
        });
    };
    let early = glyph("unbuilt-glyph", "check g1");
    early.set("early", "").set("problems", "stale");
    unbuilt(&early);
    assert!(early.judge().is_empty(), "{:?}", early.judge());
    let plain = Fixture::new("unbuilt-review", "Agent", &review("m1"));
    plain.set("named", "m1\n").set("problems", "stale");
    unbuilt(&plain);
    assert!(plain.judge().is_empty(), "{:?}", plain.judge());
    let snapped = Fixture::new("unbuilt-snap", "Agent", &review("m1"));
    snapped.set("named", "m1\n");
    std::fs::create_dir_all(snapped.clone.join(".git/review-snapshot/m1")).unwrap();
    snapped.set(
        "review-snapshot/m1/tree.json",
        r#"{"commit": "c1", "key": "SNAPKEY"}"#,
    );
    unbuilt(&snapped);
    assert!(snapped.judge().is_empty(), "{:?}", snapped.judge());
}

// Catches the review lookups going unanswered in a project with no launcher of its own.
// Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
#[test]
fn a_lookup_is_asked_of_the_running_build_where_the_tree_has_no_launcher() {
    let f = Fixture::new("kept", "Bash", &json!({}));
    let kept = f.clone.join("kept");
    karo_os::testkit::tools_elsewhere(&f.clone, &kept);
    launcher(&kept.join(GATE), |words| says(0, &words.join(" ")));
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: f.input.clone(),
    };
    let cx = Ctx {
        event: &e,
        session: &Session::from_input(&json!({})),
        clone: f.clone.to_path_buf(),
        tree: f.clone.to_path_buf(),
        fell_back: false,
    };
    assert_eq!(super::reviews(&cx, &["owed"]).out, "reviews owed");
}
