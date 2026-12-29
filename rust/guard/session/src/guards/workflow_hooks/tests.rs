// The decider over a fixture repository, the Agent hooks stubbed; `tests/hooks/test-workflow-hooks.sh`, replayed through the
// shim, runs the guard whole.

use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::rc::Rc;

use serde_json::{json, Value};

use super::{
    agent_hooks, agent_type, call_end, calls, decide, judge, literal, prompt_of, refusal, verdict,
    Ctx, AGENT_CALL, WORKFLOW_CALL,
};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

fn world(tag: &str, hook: &str) -> (karo_os::tempdir::Held<PathBuf>, Ctx) {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("guard-workflow-{tag}"));
    std::fs::create_dir_all(d.join(".claude/agents")).unwrap();
    std::fs::create_dir_all(d.join(".claude/workflows")).unwrap();
    let (keep, d) = {
        let canon = d.canonicalize().unwrap();
        (d, canon)
    };
    std::fs::write(d.join(".claude/agents/quote-check.md"), "x").unwrap();
    std::fs::write(d.join(".claude/workflows/check-wave.js"), "x").unwrap();
    let settings = json!({"hooks": {"PreToolUse": [
        {"matcher": "Bash", "hooks": [{"type": "command", "command": "exit 2"}]},
        {"matcher": "Agent|Task", "hooks": [{"command": hook}, {"type": "other", "command": "exit 2"}]},
    ]}});
    std::fs::write(d.join("settings.json"), settings.to_string()).unwrap();
    let ctx = Ctx {
        root: d.clone(),
        settings: d.join("settings.json"),
    };
    (keep.hold(d), ctx)
}

// The hook command of a world whose shell is answered in memory ([`shell`]). Run for real it refuses, so a unit put through it with
// any other words, or under any other tree's project directory, is refused in place of passing unguarded.
const HELD: &str = "exit 2";

// Answers [`HELD`] on this thread as `says` does, given the unit on its stdin: its exit and its stderr, no process started. It answers
// the replay's exact command alone, `CLAUDE_PROJECT_DIR` the tree whose settings these are. Each real entry is
// `"$CLAUDE_PROJECT_DIR"/scripts/hooks/karo-hook <event>`, so a replay under another tree's directory could run nothing, exit 127, and
// let the unit through unguarded. The shell itself is run by `tests/hooks/test-workflow-hooks.sh`.
fn shell(ctx: &Ctx, says: impl Fn(&str) -> (i32, &'static str) + 'static) {
    let project = format!("CLAUDE_PROJECT_DIR={}", ctx.root.display());
    let answers = move |cmd: &Command, unit: &str| {
        let words = ["KARO_WAVE_UNIT=1", &project, "bash", "-c", HELD];
        (cmd.get_program() == "env" && cmd.get_args().eq(words)).then(|| {
            let (code, err) = says(unit);
            Output {
                status: ExitStatus::from_raw(code << 8),
                stdout: Vec::new(),
                stderr: err.as_bytes().to_vec(),
            }
        })
    };
    karo_os::spawn::answering(Some(Rc::new(answers)));
}

fn workflow(input: &Value, d: &Path) -> Event {
    Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Workflow", "session_id": "s", "cwd": d, "tool_use_id": "t1", "tool_input": input}),
    }
}

fn say(input: &Value, d: &Path, ctx: &Ctx) -> String {
    verdict(&workflow(input, d), ctx)
}

fn script(text: &str, d: &Path, ctx: &Ctx) -> String {
    say(&json!({"script": text}), d, ctx)
}

// Asserts AGENT_MODEL_BY_WORK_KIND.scripts_held_alike.
// Asserts AGENT_WAVE_THROUGH_WORKFLOW.untyped_call_refused.
// Asserts AGENT_WAVE_THROUGH_WORKFLOW.defined_type_outside_refused.
#[test]
fn a_scripts_agent_calls_are_held_to_the_rules() {
    let (d, ctx) = world("script", "exit 0");
    assert!(script("await agent('sum (a)', {label: 'a'})", &d, &ctx)
        .starts_with("UNTYPED agent('sum (a)'"));
    assert_eq!(
        script(
            "// GP_OK: a deliberate stage\nagent('x', {model: 'sonnet'})",
            &d,
            &ctx
        ),
        "ESCAPED"
    );
    assert!(
        script("// GP_OK: a deliberate stage\nagent('x', {})", &d, &ctx)
            .starts_with("PINNED - agent('x'")
    );
    for short in ["GP_OK", "GP_OK: a b"] {
        let said = script(
            &format!("// {short}\nagent('x', {{model: 'sonnet'}})"),
            &d,
            &ctx,
        );
        assert!(said.starts_with("UNTYPED"), "{short}: {said}");
    }
    assert_eq!(
        script("agent('x', {agentType: 'quote-check'})", &d, &ctx),
        "GUARDED quote-check"
    );
    assert_eq!(script("agent('x', {agentType: t})", &d, &ctx), "GUARDED ?");
}

// The rest of a script's agent calls held to the rules, split off because a lint bounds a function's length.
// Asserts AGENT_MODEL_BY_WORK_KIND.scripts_held_alike.
#[test]
fn a_scripts_agent_calls_name_their_model_as_the_rules_say() {
    let (d, ctx) = world("script-model", "exit 0");
    // The builder's own agent, its file pinning no model, is no check: a script sends it with no model, as an Agent dispatch
    // does, and a model named on it is refused. Held as a defined check, it would have no way to be sent.
    std::fs::write(
        d.join(".claude/agents/builder.md"),
        "---\nname: builder\n---\n",
    )
    .unwrap();
    assert_eq!(script("agent('x', {agentType: 'builder'})", &d, &ctx), "");
    assert!(script(
        "agent('x', {agentType: 'builder', model: 'opus'})",
        &d,
        &ctx
    )
    .starts_with("SESSION builder opus agent('x'"));
    assert!(refusal("SESSION builder opus agent('x')").contains("omit model"));
    // A refused check-wave unit's message ends at its way out, with no trailer.
    assert!(refusal("UNIT u2\nits own words").ends_with("run check-wave again."));
    // a builder file that pins a model is a defined agent as any other
    std::fs::write(
        d.join(".claude/agents/builder.md"),
        "---\nname: builder\nmodel: opus\n---\n",
    )
    .unwrap();
    assert_eq!(
        script("agent('x', {agentType: 'builder'})", &d, &ctx),
        "GUARDED builder"
    );
    assert_eq!(
        script("agent('x', {agentType: 'Plan', model: 'haiku'})", &d, &ctx),
        ""
    );
    // An ad-hoc call names a reading tier, or no model and its SESSION_MODEL reason; any other model is refused.
    assert!(
        script("agent('x', {agentType: 'Plan', model: 'opus'})", &d, &ctx)
            .starts_with("NAMED opus agent('x'")
    );
    assert!(script("agent('x', {agentType: 'Plan', model: m})", &d, &ctx).starts_with("NAMED ? "));
    assert_eq!(
        script(
            "agent(p, {agentType: 'Plan' /* SESSION_MODEL: judges the plan */})",
            &d,
            &ctx
        ),
        "MARKED"
    );
    assert_eq!(
        script(
            "// GP_OK: a deliberate stage\nagent(p, {model: 'haiku'})\nagent(`SESSION_MODEL: builds the stage\n${p}`, {agentType: 'claude'})",
            &d,
            &ctx
        ),
        "ESCAPED MARKED"
    );
    assert!(script(
        "// SESSION_MODEL: judges the plan\nagent('x', {agentType: 'Plan'})",
        &d,
        &ctx
    )
    .starts_with("MODEL "));
    assert!(script(
        "agent('SESSION_MODEL: judges', {agentType: 'Plan'})",
        &d,
        &ctx
    )
    .starts_with("MODEL "));
    // The refusal's own placeholder pasted back decides nothing; a prompt that says `model: opus` names no model.
    assert!(script(
        "agent('SESSION_MODEL: <what it judges or builds: 2+ words, 8+ characters>', {agentType: 'Plan'})",
        &d,
        &ctx
    )
    .starts_with("MODEL "));
    assert_eq!(
        script(
            "agent('compare the model: opus run, \\'quoted\\'', {agentType: 'Plan', model: \"sonnet\"})",
            &d,
            &ctx
        ),
        ""
    );
    assert!(script(
        "agent(\"the model: opus run\", {agentType: 'Plan'})",
        &d,
        &ctx
    )
    .starts_with("MODEL "));
    assert!(script("workflow('check-wave', {})", &d, &ctx).starts_with("SCRIPT"));
    assert_eq!(script("workflow('other', {})", &d, &ctx), "");
}

#[test]
fn a_named_or_file_script_is_read() {
    let (d, ctx) = world("named", "exit 0");
    std::fs::write(d.join(".claude/workflows/mine.js"), "agent('x', {})").unwrap();
    assert!(say(&json!({"name": "mine"}), &d, &ctx).starts_with("UNTYPED"));
    assert_eq!(say(&json!({"name": "none"}), &d, &ctx), "");
    let file = d.join(".claude/workflows/mine.js");
    assert!(say(&json!({"scriptPath": file}), &d, &ctx).starts_with("UNTYPED"));
    assert_eq!(say(&json!({"scriptPath": "/no/such.js"}), &d, &ctx), "");
    let wave = d.join(".claude/workflows/check-wave.js");
    assert!(say(&json!({"scriptPath": wave}), &d, &ctx).starts_with("ARGS"));
}

// The saved close-out workflow, by name or by its file, dispatches the close-out's own defined types and no other; the same calls
// inline, or in another saved script, still fall under the GUARDED rule.
// Asserts AGENT_MODEL_BY_WORK_KIND.scripts_held_alike.
// Asserts AGENT_WAVE_THROUGH_WORKFLOW.defined_type_outside_refused.
#[test]
fn the_saved_close_out_runs_its_own_defined_types_alone() {
    let (d, ctx) = world("close-out", "exit 2");
    let calls =
        "agent(p, {agentType: 'process-format'}); agent(p, {agentType: 'verdict-apply'});\n\
                 agent(p, {agentType: 'close-out-runner'}); agent(p, {agentType: 'builder'})";
    std::fs::write(d.join(".claude/workflows/close-out.js"), calls).unwrap();
    std::fs::write(d.join(".claude/agents/close-out-runner.md"), "x").unwrap();
    std::fs::write(d.join(".claude/agents/process-format.md"), "x").unwrap();
    assert_eq!(say(&json!({"name": "close-out"}), &d, &ctx), "");
    let file = d.join(".claude/workflows/close-out.js");
    assert_eq!(say(&json!({"scriptPath": file}), &d, &ctx), "");
    assert_eq!(script(calls, &d, &ctx), "GUARDED process-format");
    // A fix round's plan review, which its builder cannot dispatch inside the workflow, is the close-out's own call.
    let review = format!("{calls}\nagent(dispatch, {{ agentType: 'spec-fidelity', label }})");
    std::fs::write(d.join(".claude/agents/spec-fidelity.md"), "x").unwrap();
    std::fs::write(d.join(".claude/workflows/close-out.js"), &review).unwrap();
    assert_eq!(say(&json!({"name": "close-out"}), &d, &ctx), "");
    assert_eq!(script(&review, &d, &ctx), "GUARDED process-format");
    std::fs::write(d.join(".claude/workflows/close-out.js"), calls).unwrap();
    std::fs::write(d.join(".claude/workflows/other.js"), calls).unwrap();
    assert_eq!(
        say(&json!({"name": "other"}), &d, &ctx),
        "GUARDED process-format"
    );
    // a type the close-out does not dispatch is refused there too, and a type computed at run time
    std::fs::write(
        d.join(".claude/workflows/close-out.js"),
        "agent(p, {agentType: 'quote-check'})",
    )
    .unwrap();
    assert_eq!(
        say(&json!({"name": "close-out"}), &d, &ctx),
        "GUARDED quote-check"
    );
    std::fs::write(
        d.join(".claude/workflows/close-out.js"),
        "agent(p, {agentType: t})",
    )
    .unwrap();
    assert_eq!(say(&json!({"name": "close-out"}), &d, &ctx), "GUARDED ?");
    // Its fallback for a type the session lacks is general-purpose: the runner on its reading tier, a judgment on the session's
    // model by its SESSION_MODEL reason on a line of its own. Both are admitted; the judgment's stand-in without that reason is
    // not. The reason is read behind an escaped line break too, where no word boundary stands, and ends at the next escape.
    let fallback = "agent(as, { agentType: 'general-purpose', model: 'sonnet', effort: 'medium', label })\n\
                    agent(`${as}\nSESSION_MODEL: judges the close-out step as its defined agent`, { agentType: 'general-purpose', label })";
    std::fs::write(
        d.join(".claude/workflows/close-out.js"),
        "agent(`${as}\\nSESSION_MODEL: judges the step as its agent`, { agentType: 'general-purpose' })",
    )
    .unwrap();
    assert_eq!(say(&json!({"name": "close-out"}), &d, &ctx), "MARKED");
    std::fs::write(
        d.join(".claude/workflows/close-out.js"),
        "agent(`${as}\\nSESSION_MODEL: x\\nmore words`, { agentType: 'general-purpose' })",
    )
    .unwrap();
    assert!(say(&json!({"name": "close-out"}), &d, &ctx).starts_with("MODEL "));
    std::fs::write(
        d.join(".claude/workflows/close-out.js"),
        format!("{calls}\n{fallback}"),
    )
    .unwrap();
    assert_eq!(say(&json!({"name": "close-out"}), &d, &ctx), "MARKED");
    std::fs::write(
        d.join(".claude/workflows/close-out.js"),
        "agent(as, { agentType: 'general-purpose', label })",
    )
    .unwrap();
    assert!(say(&json!({"name": "close-out"}), &d, &ctx).starts_with("MODEL "));
}

fn wave(units: &Value) -> Value {
    json!({"name": "check-wave", "args": {"agentType": "quote-check", "units": units}})
}

// Asserts AGENT_WAVE_THROUGH_WORKFLOW.wave_jobs_authorized.
#[test]
fn a_waves_args_are_checked_before_any_unit_runs() {
    let (d, ctx) = world("args", "exit 2");
    assert!(say(&json!({"name": "check-wave", "args": "[]"}), &d, &ctx).contains("a JSON string"));
    assert!(say(&json!({"name": "check-wave"}), &d, &ctx).contains("check-wave needs args"));
    assert!(say(
        &json!({"name": "check-wave", "args": {"units": []}}),
        &d,
        &ctx
    )
    .contains("check-wave needs args"));
    assert!(say(
        &json!({"name": "check-wave", "args": {"agentType": "no", "units": [1]}}),
        &d,
        &ctx
    )
    .starts_with("JOB `no`"));
    assert!(say(&wave(&json!([{"label": "a"}])), &d, &ctx).contains("unit 0 needs"));
    assert!(say(&wave(&json!([1])), &d, &ctx).contains("unit 0 needs"));
    assert!(say(
        &wave(&json!([{"label": "a", "prompt": "p", "then": 1}])),
        &d,
        &ctx
    )
    .contains("then is a list"));
    assert!(say(
        &wave(
            &json!([{"label": "a", "prompt": "p", "then": [{"prompt": "x", "agentType": "no"}]}])
        ),
        &d,
        &ctx
    )
    .contains("verify step 0"));
}

// Asserts AGENT_WAVE_THROUGH_WORKFLOW.units_guarded.
#[test]
fn each_unit_meets_the_agent_hooks_and_the_first_refusal_refuses_the_run() {
    let (d, ctx) = world("units", HELD);
    shell(&ctx, |unit| {
        if unit.contains("REFUSE") {
            (2, "its own words\n")
        } else {
            (0, "")
        }
    });
    let good = wave(
        &json!([{"label": "a", "prompt": "p", "then": null}, {"label": "b", "prompt": "q", "then": [{"prompt": "v", "agentType": "source-reader"}]}]),
    );
    assert_eq!(say(&good, &d, &ctx), "WAVE-PASSED");
    let bad = wave(
        &json!([{"label": "a", "prompt": "p", "then": [{"prompt": "REFUSE", "agentType": "source-reader"}]}]),
    );
    assert_eq!(say(&bad, &d, &ctx), "UNIT a / source-reader\nits own words");
    let e = workflow(&good, &d);
    let unnamed = Event {
        name: e.name.clone(),
        input: json!({"tool_name": "Workflow", "tool_input": good}),
    };
    assert_eq!(verdict(&unnamed, &ctx), "WAVE-PASSED");
}

// Asserts AGENT_WAVE_THROUGH_WORKFLOW.units_guarded.
#[test]
fn the_settings_say_which_hooks_an_agent_meets() {
    let (d, ctx) = world("hooks", "exit 0");
    assert_eq!(agent_hooks(&ctx.settings), ["exit 0"]);
    std::fs::write(d.join("none.json"), r#"{"hooks": {"PreToolUse": [{"hooks": [{"command": "a"}]}, {"matcher": "Bash", "hooks": []}, {"matcher": "Agent"}]}}"#).unwrap();
    assert_eq!(agent_hooks(&d.join("none.json")), ["a"]);
    assert!(agent_hooks(&d.join("absent.json")).is_empty());
}

#[test]
fn the_call_scanner_balances_and_skips_strings() {
    assert_eq!(
        calls(
            "x.agent('a') ; agent('b(', [1], \"c\\\")\") tail",
            &AGENT_CALL
        ),
        ["agent('b(', [1], \"c\\\")\")"]
    );
    let nested = "$workflow('a'); agent('b'); workflow ('c')";
    assert_eq!(calls(nested, &WORKFLOW_CALL), ["workflow ('c')"]);
    assert_eq!(call_end(b"(a", 1), 2);
    assert_eq!(agent_type("{agentType: `x-y`}").as_deref(), Some("x-y"));
    assert_eq!(agent_type("{}"), None);
}

// The marker passes only on a type measured to inherit; any other ad-hoc call, an untyped one included, reads or is refused.
// Asserts AGENT_MODEL_BY_WORK_KIND.scripts_held_alike.
#[test]
fn the_marker_passes_only_on_a_type_measured_to_inherit() {
    let (d, ctx) = world("inherits", "exit 0");
    // Any other ad-hoc type reads, on sonnet or haiku, or is refused.
    for (call, passes) in [
        (
            "agent('SESSION_MODEL: judges the plan', {agentType: 'general-purpose'})",
            true,
        ),
        (
            "agent('SESSION_MODEL: judges the plan', {agentType: 'claude'})",
            true,
        ),
        (
            "agent('SESSION_MODEL: judges the plan', {agentType: 'Explore'})",
            false,
        ),
        ("agent('x', {agentType: 'Explore'})", false),
        ("agent('x', {agentType: 'Explore', model: 'opus'})", false),
        ("agent('x', {agentType: 'own', model: m})", false),
    ] {
        let got = script(call, &d, &ctx);
        assert_eq!(got == "MARKED", passes, "{call}: {got}");
        assert!(passes || got.starts_with("PINNED "), "{call}: {got}");
    }
    assert_eq!(
        script(
            "agent('x', {agentType: 'Explore', model: 'sonnet'})",
            &d,
            &ctx
        ),
        ""
    );
    let run = |input: &Value| {
        let e = workflow(input, &d);
        judge(&e, &Session::from_input(&e.input), &ctx)
    };
    let refused =
        |got: &[Answer], words: &str| matches!(got, [Answer::Refuse(t)] if t.contains(words));
    // The default workflow subagent was never measured, so an untyped stage reads, on a named tier, or is refused, marked or not.
    for untyped in [
        "agent('SESSION_MODEL: builds the stage', {})",
        "agent('x', {model: 'opus'})",
    ] {
        let got = run(&json!({"script": format!("// GP_OK: one deliberate\n{untyped}")}));
        assert!(refused(
            &got,
            "with no agentType is not measured to run on the session's model: agent('"
        ));
        assert!(refused(
            &got,
            "agentType: \"general-purpose\" with NO model"
        ));
    }
    let bare = run(&json!({"script": "agent('x', {})"}));
    assert!(refused(&bare, "which may only read: GP_OK: <reason"));
    assert!(!refused(&bare, "SESSION_MODEL"));
    let pinned =
        run(&json!({"script": "agent('SESSION_MODEL: judges the plan', {agentType: 'Explore'})"}));
    assert!(refused(
        &pinned,
        "of type `Explore` would not run on the session's model: agent('SESSION_MODEL"
    ));
    assert!(refused(
        &pinned,
        "Only `general-purpose`, `Plan` and `claude` inherit it."
    ));
    assert!(refused(&pinned, "model: \"sonnet\""));
    assert!(refused(
        &pinned,
        "agentType: \"general-purpose\" with NO model"
    ));
    assert!(!refused(&pinned, "workflow_hooks.rs"));
}

// Asserts AGENT_MODEL_BY_WORK_KIND.scripts_held_alike.
#[test]
fn the_answers() {
    let (d, ctx) = world("answers", HELD);
    shell(&ctx, |_| (0, ""));
    let run = |input: &Value| {
        let e = workflow(input, &d);
        judge(&e, &Session::from_input(&e.input), &ctx)
    };
    let refused =
        |got: &[Answer], words: &str| matches!(got, [Answer::Refuse(t)] if t.contains(words));
    assert!(refused(
        &run(&json!({"script": "agent('x', {})"})),
        "no agentType"
    ));
    assert!(refused(
        &run(&json!({"script": "agent('x', {agentType: 'Plan'})"})),
        "names no model"
    ));
    assert!(refused(
        &run(&json!({"script": "agent('x', {agentType: 'quote-check'})"})),
        "name: \"check-wave\""
    ));
    let named = run(&json!({"script": "agent('x', {agentType: 'Plan', model: 'fable'})"}));
    assert!(refused(&named, "names the model `fable`: agent('x'"));
    assert!(refused(&named, "SESSION_MODEL: <what it judges or builds"));
    assert!(refused(&named, "would not follow the session's"));
    assert!(refused(
        &run(&json!({"script": "agent('x', {agentType: 'Plan', model: m})"})),
        "names the model `?`: agent('x', {agentType: 'Plan', model: m})\n`?` is a model computed at run time"
    ));
    assert!(refused(
        &run(&json!({"script": "agent('x', {agentType: 'Plan'})"})),
        "NO model and\n`SESSION_MODEL: <"
    ));
    for passes in [
        "agent('x', {agentType: 'Plan' /* SESSION_MODEL: judges the plan */})",
        "// GP_OK: one deliberate\nagent('x', {model: 'haiku'})\nagent('SESSION_MODEL: builds the stage', {agentType: 'claude'})",
    ] {
        assert!(run(&json!({"script": passes})).is_empty());
    }
    assert!(refused(
        &run(&json!({"script": "workflow('check-wave')"})),
        "is run by name"
    ));
    assert!(
        run(&json!({"script": "// GP_OK: one deliberate\nagent('x', {model: 'sonnet'})"}))
            .is_empty()
    );
    assert!(run(&json!({"script": ""})).is_empty());
    assert!(
        matches!(&run(&wave(&json!([{"label": "a", "prompt": "p"}])))[..], [Answer::Notice(t)] if t.contains("make wave-report"))
    );
    let (d2, ctx2) = world("unit-answer", HELD);
    shell(&ctx2, |_| (2, "words\n"));
    let e = workflow(&wave(&json!([{"label": "z", "prompt": "p"}])), &d2);
    assert!(refused(
        &judge(&e, &Session::from_input(&e.input), &ctx2),
        "check-wave unit z - a guard of its type refused it"
    ));
    let bash = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash"}),
    };
    assert!(judge(&bash, &Session::from_input(&bash.input), &ctx).is_empty());
    let none = Ctx {
        root: d.clone(),
        settings: d.join("absent"),
    };
    let call = workflow(&json!({"script": "agent('x', {})"}), &d);
    assert!(judge(&call, &Session::from_input(&call.input), &none).is_empty());
    let _git = karo_os::testkit::git::elsewhere();
    let outside = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Workflow", "cwd": "/no/such/place"}),
    };
    assert!(decide(&outside, &Session::from_input(&outside.input)).is_empty());
}

#[test]
fn a_call_s_prompt_is_read_from_its_literals() {
    assert_eq!(
        literal(r"'a\tb\'c\\d' rest"),
        Some(("a\tb'c\\d".to_owned(), " rest"))
    );
    assert_eq!(literal("`x ${y}`"), Some(("x ${y}".to_owned(), "")));
    for open in ["'abc", "'abc\\", "abc'", ""] {
        assert_eq!(literal(open), None, "{open}");
    }
    assert_eq!(prompt_of("agent( 'a' +\n 'b', {})").as_deref(), Some("ab"));
    assert_eq!(prompt_of("agent('a' + p, {})"), None);
    assert_eq!(prompt_of("agent(p, {})"), None);
}

// Asserts BUILDER_BRIEF_FROM_TOOLING.block_required.
#[test]
fn a_builder_s_agent_call_is_held_to_the_builder_brief() {
    // An ad-hoc agent() call of a builder's type is put through `builder_brief_hooks::dispatched`, its prompt read as written.
    let (d, ctx) = world("brief", "exit 0");
    let main = d.join("m");
    std::fs::create_dir_all(main.join(".clones/c/.git")).unwrap();
    let tree = main.join(".clones/c-t271");
    let held = karo_text::builder_pool::Tree {
        tree: tree.clone(),
        feature: "451".to_owned(),
        tasks: vec!["T334".to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&main.join(".clones/c/.git"), &[held]).unwrap();
    let t = tree.display();
    let run = |text: &str| {
        let e = workflow(&json!({ "script": text }), &d);
        let mut s = Session::from_input(&e.input);
        s.main_seam = Some(main.to_string_lossy().into_owned());
        judge(&e, &s, &ctx)
    };
    let refused =
        |got: &[Answer], words: &str| matches!(got, [Answer::Refuse(t)] if t.contains(words));
    let opts = "{agentType: 'general-purpose' /* SESSION_MODEL: builds the task */}";
    // no marker: a pool tree named, in each quote; a STOP POINT line across an escaped newline; two literals joined by `+`
    for prompt in [
        format!("'Build 451 T334 in {t}.'"),
        format!("\"Build 451 T334 in {t}.\""),
        format!("`Build 451 T334\nin {t}.`"),
        "'Fix 451 T240 in the clone.\\nSTOP POINT (fix): red-first.'".to_owned(),
        format!("'Build 451 T334 ' + \"in {t}.\""),
    ] {
        let got = run(&format!("agent({prompt}, {opts})"));
        assert!(refused(&got, "BLOCKED (builder-brief): "), "{prompt}");
        assert!(refused(&got, "(Workflow agent() call: '"), "{prompt}");
    }
    let marker = format!("BUILDER-BRIEF 451 T334 KIND=fix JOBS=1 TREE={t}");
    // the marker on its own line after the quote, or after an escaped newline, borne out by the pool and sent as the builder agent:
    // passes
    std::fs::write(
        d.join(".claude/agents/builder.md"),
        "---\nname: builder\n---\n",
    )
    .unwrap();
    let typed = "{agentType: 'builder'}";
    assert!(run(&format!("agent(`{marker}\nWork in {t}.`, {typed})")).is_empty());
    assert!(run(&format!("agent('Brief:\\n{marker}', {typed})")).is_empty());
    // A marker borne out is refused on any other type, as an Agent dispatch is, in the script's words.
    let gp = run(&format!("agent(`{marker}`, {opts})"));
    assert!(refused(&gp, "sent as agentType \"general-purpose\""));
    assert!(refused(
        &gp,
        "Send the same call with agentType \"builder\""
    ));
    let none = run(&format!(
        "// GP_OK: a deliberate stage\nagent(`{marker}`, {{model: 'sonnet'}})"
    ));
    assert!(refused(&none, "sent with no agentType"));
    // a marker for another task's tree is refused; the escape on its own line passes, and is logged
    let other = format!("BUILDER-BRIEF 451 T335 KIND=fix JOBS=1 TREE={t}");
    assert!(refused(
        &run(&format!("agent(`{other}`, {opts})")),
        "is not held by 451 T335"
    ));
    let why = format!("agent('Read {t}/x.log.\\nBUILDER_BRIEF_OK: a reader of one log', {opts})");
    assert!(run(&why).is_empty());
    // what is not read: a prompt in a variable, an interpolated tree; a check's call is the GUARDED rule's; a reader of no pool tree
    assert!(run(&format!("const p = 'Work in {t}.'; agent(p, {opts})")).is_empty());
    assert!(run(&format!("agent(`Work in ${{tree}}.`, {opts})")).is_empty());
    assert!(run(&format!(
        "agent('Summarize {}/c/x.md', {opts})",
        main.join(".clones").display()
    ))
    .is_empty());
    assert!(run(
        "agent('Summarize docs/guidance/maps/usage.md', {agentType: 'Plan', model: 'haiku'})"
    )
    .is_empty());
    assert!(refused(
        &run(&format!(
            "agent('Work in {t}.', {{agentType: 'quote-check'}})"
        )),
        "check-wave"
    ));
}

#[test]
fn the_new_layout_s_pool_trees_are_read_from_a_workflow() {
    // In the develop branch layout a pool tree is `<checkout>/.worktrees/<role>`, its registry in the checkout's own `.git`, and
    // the coordinator's tree's `.git` is a FILE. A script that names only such a tree is read too.
    let (d, ctx) = world("layout", "exit 0");
    let main = d.join("m");
    let common = main.join(".git");
    let coordinator = main.join(".worktrees/coordinator");
    let tree = main.join(".worktrees/b1");
    std::fs::create_dir_all(common.join("worktrees/coordinator")).unwrap();
    std::fs::write(common.join("worktrees/coordinator/commondir"), "../..\n").unwrap();
    std::fs::create_dir_all(&coordinator).unwrap();
    std::fs::write(
        coordinator.join(".git"),
        format!(
            "gitdir: {}\n",
            common.join("worktrees/coordinator").display()
        ),
    )
    .unwrap();
    let entry = |at: &PathBuf, feature: &str, task: &str| karo_text::builder_pool::Tree {
        tree: at.clone(),
        feature: feature.to_owned(),
        tasks: vec![task.to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(
        &common,
        &[
            entry(&coordinator, "", karo_text::builder_pool::COORDINATOR),
            entry(&tree, "451", "T334"),
        ],
    )
    .unwrap();
    // the session sits in the coordinator's tree: its main checkout is the resolver's, no seam
    let run = |text: &str| {
        let e = workflow(&json!({ "script": text }), &coordinator);
        judge(&e, &Session::from_input(&e.input), &ctx)
    };
    let opts = "{agentType: 'general-purpose' /* SESSION_MODEL: builds the task */}";
    let t = tree.display();
    let got = run(&format!("agent('Build 451 T334 in {t}.', {opts})"));
    let held = matches!(&got[..], [Answer::Refuse(r)] if r.contains("make builder-brief T=T334 F=451 KIND="));
    assert!(held);
    let marker = format!("BUILDER-BRIEF 451 T334 KIND=fix JOBS=1 TREE={t}");
    // Sent as the builder agent.
    std::fs::write(
        d.join(".claude/agents/builder.md"),
        "---\nname: builder\n---\n",
    )
    .unwrap();
    assert!(run(&format!(
        "agent(`{marker}\nWork in {t}.`, {{agentType: 'builder'}})"
    ))
    .is_empty());
    // the coordinator's own tree is no builder's: naming it is no dispatch into the pool
    let own = format!("agent('Summarize {}/x.md', {opts})", coordinator.display());
    assert!(run(&own).is_empty());
}

#[test]
fn inside_a_repository_the_decider_is_reached() {
    let d = karo_os::tempdir::TempDir::new("guard-decide-wflw");
    assert!(karo_os::testkit::git::run(&d.to_string_lossy(), &["init", "-q"]).ok());
    let bash = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "cwd": d}),
    };
    assert!(decide(&bash, &Session::from_input(&bash.input)).is_empty());
}

#[test]
fn a_refused_builder_s_call_is_told_by_its_prompt_s_opening() {
    assert_eq!(super::opening("short"), "short");
    assert_eq!(
        super::opening(&"x".repeat(50)),
        format!("{}...", "x".repeat(40))
    );
}

// The saved close-out.js itself, as the repository holds it, passes the guard by name and by its file. So a change to the script
// that the guard refuses fails here, in its builder's checks, and not at the session's launch.
// Asserts AGENT_WAVE_THROUGH_WORKFLOW.defined_type_outside_refused.
#[test]
fn the_repositorys_close_out_passes_the_guard() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap();
    let ctx = Ctx {
        root: root.clone(),
        settings: root.join(".claude/settings.json"),
    };
    let file = root.join(".claude/workflows/close-out.js");
    for input in [json!({"name": "close-out"}), json!({"scriptPath": file})] {
        let got = say(&input, &root, &ctx);
        assert!(got.is_empty() || got == "MARKED", "{got}");
    }
}

// A comment is no call, though its words may say "an agent() of its type"; a call's own comment still carries its marker, and
// `//` inside a string is no comment.
#[test]
fn a_comment_is_no_call() {
    let (d, ctx) = world("comments", "exit 0");
    let commented = "// each judgment is an agent() of its type\n/* or agent(x) */\nconst x = 1";
    assert_eq!(script(commented, &d, &ctx), "");
    let marked = "agent(p /* the step's SESSION_MODEL: judges the step as its agent */, { agentType: 'general-purpose' })";
    assert_eq!(script(marked, &d, &ctx), "MARKED");
    assert!(script("agent('see http://x', {label: 'a'})", &d, &ctx).starts_with("UNTYPED"));
    assert!(
        script("// a note\nagent('x', {label: 'a'}) // agent()", &d, &ctx)
            .starts_with("UNTYPED agent('x'")
    );
    // an escaped quote stays in its string, and a comment left open runs to the end
    let open = "agent('it\\'s /* x', {label: 'a'}) /* agent() é";
    assert_eq!(
        script(open, &d, &ctx),
        "UNTYPED agent('it\\'s /* x', {label: 'a'})"
    );
}

// A resume runs by scriptPath, from the run's persisted copy, so the saved close-out's text from any file is the close-out's, its
// own types admitted; a copy whose text differs is any other script.
// Asserts AGENT_WAVE_THROUGH_WORKFLOW.defined_type_outside_refused.
#[test]
fn the_saved_close_out_s_text_from_another_file_is_the_close_out() {
    let (d, ctx) = world("persisted", "exit 0");
    let calls =
        "agent(p, {agentType: 'process-format'}); agent(p, {agentType: 'close-out-runner'})";
    std::fs::write(d.join(".claude/workflows/close-out.js"), calls).unwrap();
    std::fs::write(d.join(".claude/agents/close-out-runner.md"), "x").unwrap();
    std::fs::write(d.join(".claude/agents/process-format.md"), "x").unwrap();
    let persisted = d.join("persisted.js");
    std::fs::write(&persisted, calls).unwrap();
    assert_eq!(say(&json!({"scriptPath": persisted}), &d, &ctx), "");
    std::fs::write(&persisted, format!("{calls};")).unwrap();
    let other = say(&json!({"scriptPath": persisted}), &d, &ctx);
    assert_eq!(other, "GUARDED process-format");
}
