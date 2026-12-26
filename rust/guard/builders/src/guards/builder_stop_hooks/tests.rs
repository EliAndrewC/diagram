// `builder-stop-hooks`: a builder of a started task stops only ready to land, each exit pinned.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{judge, judge_at, Said};
use l7r_guard_run_state::guards::finished_run_hooks::runs::Procs;
use l7r_hooks::protocol::{run, Answer, Event};
use l7r_os::session::Session;
use l7r_os::tempdir::TempDir;

// The develop branch layout from the files alone: a main checkout `m/` whose `.git` is the one registry, the coordinator's entry
// first, and two worktrees under `.worktrees/` - the coordinator's (the session's tree, `tree`) and a builder's (`b1`). Feature
// 451's T84 is started (in the common directory's `task-starts.jsonl`) and open, a defined agent stands in the coordinator's
// tree, and a builder `a1` of T84 was dispatched by the session.
struct World {
    _dir: TempDir,
    tree: PathBuf,
    builder: PathBuf,
    common: PathBuf,
    own: PathBuf,
    session: PathBuf,
}

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// A worktree at `tree` of the repository whose common directory is `common`, as git writes one: its `.git` a file naming
// `common/worktrees/<id>`, whose `commondir` is `../..`.
fn worktree(common: &Path, tree: &Path, id: &str) {
    let gd = common.join("worktrees").join(id);
    put(&gd.join("commondir"), "../..\n");
    put(&tree.join(".git"), &format!("gitdir: {}\n", gd.display()));
}

impl World {
    fn new(tag: &str) -> Self {
        let dir = TempDir::new(&format!("guard-builder-stop-{tag}"));
        let main = dir.path().join("m");
        let common = main.join(".git");
        let tree = main.join(".worktrees/coordinator");
        let builder = main.join(".worktrees/b1");
        worktree(&common, &tree, "coordinator");
        worktree(&common, &builder, "b1");
        let entry = l7r_text::builder_pool::Tree {
            tree: tree.clone(),
            feature: String::new(),
            tasks: vec![l7r_text::builder_pool::COORDINATOR.to_owned()],
            since: String::new(),
        };
        l7r_text::builder_pool::write(&common, &[entry]).unwrap();
        put(&tree.join(".claude/agents/spec-fidelity.md"), "agent\n");
        l7r_os::testkit::tasks::put(
            &tree.join("specs/open/features/451-x"),
            "- [x] T83 done\n- [ ] T84 the stop\n",
        );
        put(
            &common.join("task-starts.jsonl"),
            "{\"feature\": \"451-x\", \"task\": \"T83\"}\n{\"feature\": \"451-x\", \"task\": \"T84\"}\n",
        );
        // review-tier `builder`, where a section and its review are owed (past it a builder owes neither)
        put(
            &tree.join("docs/settings/switches.json"),
            "{\"review-tier\": {\"state\": \"builder\"}}\n",
        );
        let session = dir.path().join("p/sess.jsonl");
        put(&session, "");
        let own = dir.path().join("p/sess/subagents/agent-a1.jsonl");
        put(&own, "");
        let world = World {
            _dir: dir,
            tree,
            builder,
            common,
            own,
            session,
        };
        world.meta(1, "451 T84: the stop");
        world
    }

    fn meta(&self, depth: u64, description: &str) {
        put(
            &self.own.with_extension("meta.json"),
            &json!({"agentType": "general-purpose", "description": description, "spawnDepth": depth}).to_string(),
        );
    }

    fn input(&self, said: &str) -> Value {
        json!({"hook_event_name": "SubagentStop", "agent_id": "a1", "agent_type": "general-purpose",
               "cwd": self.tree, "transcript_path": self.session, "last_assistant_message": said})
    }

    fn judged(&self, input: &Value, code: i32, out: &str) -> Said {
        let asked = |root: &Path, args: &[&str]| {
            assert_eq!(root, self.tree);
            assert_eq!(
                args,
                ["plan", "decided", self.tree.to_str().unwrap(), "451", "T84"]
            );
            (code, out.to_owned())
        };
        judge(input, &self.tree, None, &asked)
    }
}

const NOT_DECIDED: &str = "451-x T84: its plan section carries no current CLEAR verdict - run `make decide F=451 T=T84` and dispatch the MODE 4 review it prints yourself, then fix what it finds\n";

// A builder of a started task stopping with its section unreviewed is held, told the decide and the review to dispatch; once the
// gate says decided it stops.
// Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
// Asserts BUILDER_STOPS_READY_TO_LAND.gate_unanswered.
#[test]
fn a_builder_whose_section_is_not_decided_is_held_and_told_the_review() {
    let w = World::new("held");
    let said = w.judged(&w.input("done"), 1, NOT_DECIDED);
    assert!(matches!(&said, Said::Held(reason, detail)
            if reason.starts_with("builder-stop: 451-x T84: its plan section carries no current CLEAR verdict - run `make decide F=451 T=T84`")
            // the gate's why carries the decide and the review, so the block says them once, in one sentence with the review's
            // type and its wake
            && reason.matches("make decide").count() == 1
            && reason.matches("MODE 4 review").count() == 1
            && reason.contains("- run `make decide F=451 T=T84`, then dispatch the MODE 4 review it prints (subagent_type spec-fidelity, in the background; its notification wakes you), fix its findings, and file each deferral with `make task-add F=451 TITLE=\"...\"`\nA builder that cannot finish")
            && reason.contains("STOP_OK=\"<reason: 2+ words, 8+ characters>\"; past the context cap it needs none - write the handoff and stop.")
            && !reason.contains("(recorded)")
            && detail.starts_with("451 T84: 451-x T84: its plan section")));
    // the builder's own defined agent is held as an ad-hoc builder is
    put(&w.tree.join(".claude/agents/builder.md"), "agent\n");
    let mut typed = w.input("done");
    typed["agent_type"] = json!("builder");
    assert!(matches!(w.judged(&typed, 1, NOT_DECIDED), Said::Held(..)));
    assert_eq!(w.judged(&w.input("done"), 0, ""), Said::Quiet);
    assert_eq!(
        w.judged(&w.input("done"), 2, "usage"),
        Said::Passed("gate-unanswered", "451 T84: exit 2".to_owned())
    );
}

// Past review-tier `builder` a builder writes no plan section and runs no `make decide`, so its stop is held for neither and the
// gate is not asked. With no record the tier is the default develop-to-main; a record that does not read is `builder`, the
// stricter reading.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
// Asserts BUILDER_STOPS_READY_TO_LAND.builder_tier_only.
#[test]
fn past_the_builder_review_tier_no_section_is_owed() {
    let w = World::new("tier");
    let asks = std::cell::Cell::new(0);
    let never = |_: &Path, _: &[&str]| {
        asks.set(asks.get() + 1);
        (0, String::new())
    };
    put(
        &w.tree.join("docs/settings/switches.json"),
        "{\"review-tier\": {\"state\": \"develop-to-main\"}}\n",
    );
    assert_eq!(judge(&w.input("done"), &w.tree, None, &never), Said::Quiet);
    std::fs::remove_file(w.tree.join("docs/settings/switches.json")).unwrap();
    assert_eq!(judge(&w.input("done"), &w.tree, None, &never), Said::Quiet);
    // the one ask is this line's own: no case above asked the gate
    assert_eq!(
        (never(Path::new("/"), &[]), asks.get()),
        ((0, String::new()), 1)
    );
    put(&w.tree.join("docs/settings/switches.json"), "not json\n");
    assert!(matches!(
        w.judged(&w.input("done"), 1, NOT_DECIDED),
        Said::Held(..)
    ));
}

// A task whose procedure replaces the plan review is quiet at the stop at review-tier `builder`, the gate unasked: its close-out
// is the session's after the hand-in. A `replaces: nothing` procedure, a listed kind with no file and a file the reader refuses
// run the default, and are held.
// Asserts BUILDER_STOPS_READY_TO_LAND.review_replaced.
#[test]
fn a_procedure_task_replacing_the_review_stops_unasked() {
    let w = World::new("procedure");
    let file = |replaces: &str| {
        format!("# x\n\n## Opening check\n\nreplaces: {replaces}\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n\n## Close-out\n\n- `make procedure-close F=<feature> T=<task>`.\n")
    };
    put(
        &w.tree.join("docs/process/procedures/conv.md"),
        &file("plan review"),
    );
    put(
        &w.tree.join("docs/process/procedures/keep.md"),
        &file("nothing"),
    );
    put(
        &w.tree.join("docs/process/procedures/bad.md"),
        "# no parts\n",
    );
    let tagged = |name: &str| {
        l7r_os::testkit::tasks::put(
            &w.tree.join("specs/open/features/451-x"),
            &format!("- [x] T83 done\n- [ ] T84 [procedure: {name}] the stop\n"),
        );
    };
    let asks = std::cell::Cell::new(0);
    let never = |_: &Path, _: &[&str]| {
        asks.set(asks.get() + 1);
        (0, String::new())
    };
    tagged("conv");
    assert_eq!(judge(&w.input("done"), &w.tree, None, &never), Said::Quiet);
    // the one ask is this line's own: the stop above never asked the gate
    assert_eq!(
        (never(Path::new("/"), &[]), asks.get()),
        ((0, String::new()), 1)
    );
    for name in ["keep", "research", "bad"] {
        tagged(name);
        let held = matches!(w.judged(&w.input("done"), 1, NOT_DECIDED), Said::Held(..));
        assert!(held, "{name}");
    }
}

// The stops that are no builder's of a started task pass before the gate is asked.
// Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
#[test]
fn every_other_stop_passes_unasked() {
    let w = World::new("others");
    let asks = std::cell::Cell::new(0);
    let never = |_: &Path, _: &[&str]| {
        asks.set(asks.get() + 1);
        (0, String::new())
    };
    let quiet = |input: &Value| judge(input, &w.tree, None, &never);
    let mut main = w.input("done");
    main.as_object_mut().unwrap().remove("agent_id");
    assert_eq!(quiet(&main), Said::Quiet);
    let mut odd = w.input("done");
    odd["agent_id"] = json!("../a1");
    assert_eq!(quiet(&odd), Said::Quiet);
    let mut defined = w.input("done");
    defined["agent_type"] = json!("spec-fidelity");
    assert_eq!(quiet(&defined), Said::Quiet);
    let mut nowhere = w.input("done");
    nowhere["cwd"] = json!("/");
    assert_eq!(judge(&nowhere, Path::new("/"), None, &never), Said::Quiet);
    let mut no_path = w.input("done");
    no_path["transcript_path"] = json!("");
    assert_eq!(quiet(&no_path), Said::Quiet);
    // the session's tree (the registry's coordinator), when it is one, is read over the cwd's tree
    let mut moved = w.input("done");
    moved["cwd"] = json!("/");
    let mut own = w.input("done");
    own["agent_transcript_path"] = json!(w.own);
    let in_coordinator = |input: &Value| {
        judge(
            input,
            Path::new("/"),
            Some(w.tree.clone()),
            &|_: &Path, _: &[&str]| (1, NOT_DECIDED.to_owned()),
        )
    };
    assert!(matches!(in_coordinator(&moved), Said::Held(..)));
    assert!(matches!(in_coordinator(&own), Said::Held(..)));
    // a helper a builder dispatched, a brief naming no task, a task not started, a task ticked, a feature with no tasks.md
    w.meta(2, "451 T84 part 1: the lock");
    assert_eq!(quiet(&w.input("done")), Said::Quiet);
    w.meta(1, "the stop's measurement");
    assert_eq!(quiet(&w.input("done")), Said::Quiet);
    std::fs::remove_file(w.own.with_extension("meta.json")).unwrap();
    assert_eq!(quiet(&w.input("done")), Said::Quiet);
    for (tag, brief) in [
        ("not started", "451 T85: another"),
        ("ticked", "451 T83: done"),
        ("no feature", "452 T84: x"),
    ] {
        w.meta(1, brief);
        assert_eq!(quiet(&w.input("done")), Said::Quiet, "{tag}");
    }
    // the one ask is this line's own: no case above asked the gate
    assert_eq!(
        (never(Path::new("/"), &[]), asks.get()),
        ((0, String::new()), 1)
    );
}

// The exits: `STOP_OK` with a reason, recorded, and without one held; past the context cap; a review in flight.
// Asserts BUILDER_STOPS_READY_TO_LAND.escapes_apart.
// Asserts BUILDER_STOPS_READY_TO_LAND.cap_passes.
// Asserts BUILDER_STOPS_READY_TO_LAND.review_awaited.
#[test]
fn the_escape_the_cap_and_a_review_in_flight_pass() {
    let w = World::new("exits");
    let asks = std::cell::Cell::new(0);
    let never = |_: &Path, _: &[&str]| {
        asks.set(asks.get() + 1);
        (0, String::new())
    };
    let said = judge(
        &w.input("my handoff is written. STOP_OK=\"the context cap is near\""),
        &w.tree,
        None,
        &never,
    );
    assert_eq!(
        said,
        Said::Passed("stop-ok", "451 T84: the context cap is near".to_owned())
    );
    assert!(
        matches!(judge(&w.input("STOP_OK=\"x\""), &w.tree, None, &never), Said::NoReason("STOP_OK", t) if t.contains("STOP_OK with no reason given"))
    );
    // past the cap: its last model call's context over CONTEXT_CAP_TOKENS
    let row = json!({"type": "assistant", "message": {"id": "m", "usage": {"input_tokens": 310_000, "cache_read_input_tokens": 0, "cache_creation_input_tokens": 0, "output_tokens": 5}}});
    put(&w.own, &format!("{row}\n"));
    assert_eq!(
        judge(&w.input("done"), &w.tree, None, &never),
        Said::Passed("past-cap", "451 T84: 310000 tokens".to_owned())
    );
    // its spec-fidelity review launched, no notification yet: passed, the notification wakes it
    let call = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "tu1", "name": "Agent", "input": {"subagent_type": "spec-fidelity", "prompt": "MODE 4"}}]}});
    let other = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "tu2", "name": "Agent", "input": {"subagent_type": "Explore"}}]}});
    let back = json!({"type": "user", "message": {"content": [
        {"type": "tool_result", "tool_use_id": "tu1", "content": [{"type": "text", "text": "Async agent launched successfully. agentId: abc123 (internal)"}]},
        {"type": "tool_result", "tool_use_id": "tu2", "content": "agentId: zzz"}]}});
    put(&w.own, &format!("{call}\n{other}\nnot json\n{back}\n"));
    assert_eq!(
        judge(&w.input("done"), &w.tree, None, &never),
        Said::Passed("review-in-flight", "451 T84: abc123".to_owned())
    );
    // the one ask is this line's own: no exit above asked the gate
    assert_eq!(
        (never(Path::new("/"), &[]), asks.get()),
        ((0, String::new()), 1)
    );
    let woke = json!({"type": "user", "message": {"content": "<task-notification>\n<task-id>abc123</task-id>\n"}});
    put(&w.own, &format!("{call}\n{back}\n{woke}\n"));
    assert!(matches!(
        w.judged(&w.input("done"), 1, NOT_DECIDED),
        Said::Held(..)
    ));
}

// Through the hook: a held stop answers `decision: block` from the gate's own words (a stand-in gate script), and the main session's
// stop is not held.
// Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
// Asserts BUILDER_STOPS_READY_TO_LAND.escapes_apart.
// Asserts BUILDER_STOPS_READY_TO_LAND.cap_passes.
#[test]
fn the_hook_blocks_the_stop_through_the_gate_script() {
    let w = World::new("hook");
    // the gate's words kept in a file, so that their backticks reach the block as the gate prints them: quoted into the script,
    // the shell would run them and the why would lose its `make decide`
    let said_file = w.tree.join("scripts/gates/said");
    put(&said_file, NOT_DECIDED);
    put(
        &w.tree.join("scripts/gates/l7r-gate.sh"),
        &format!("cat '{}'\nexit 1\n", said_file.display()),
    );
    let mut e = Event {
        name: "SubagentStop".to_owned(),
        input: w.input("done"),
    };
    let session = Session::with_env(&e.input, |_| None);
    let said = (super::GUARD.decide)(&e, &session);
    assert!(matches!(&said[..], [Answer::StopBlock(r)] if r.contains("make decide F=451 T=T84")));
    let reply = run(&mut e, &[super::GUARD]);
    let decision = serde_json::from_str::<Value>(&reply.stdout).unwrap()["decision"].clone();
    assert_eq!(decision, json!("block"));
    for (said, rule) in [
        ("STOP_OK=\"the context cap is near\"", "stop-ok"),
        ("STOP_OK=\"x\"", "no reason"),
    ] {
        let e = Event {
            name: "SubagentStop".to_owned(),
            input: w.input(said),
        };
        let answers = (super::GUARD.decide)(&e, &Session::with_env(&e.input, |_| None));
        assert_eq!(answers.is_empty(), rule == "stop-ok", "{rule}");
    }
    // past the cap: passed and recorded, the gate not asked
    let row = json!({"type": "assistant", "message": {"id": "m", "usage": {"input_tokens": 310_000, "cache_read_input_tokens": 0, "cache_creation_input_tokens": 0, "output_tokens": 5}}});
    put(&w.own, &format!("{row}\n"));
    let e = Event {
        name: "SubagentStop".to_owned(),
        input: w.input("done"),
    };
    assert!((super::GUARD.decide)(&e, &Session::with_env(&e.input, |_| None)).is_empty());
    let mut main = w.input("done");
    main.as_object_mut().unwrap().remove("agent_id");
    let e = Event {
        name: "SubagentStop".to_owned(),
        input: main,
    };
    assert!((super::GUARD.decide)(&e, &Session::with_env(&e.input, |_| None)).is_empty());
}

// A bundle's builder is held on its first member: its description names the members before its colon, or names none and its
// prompt's first line names them.
// Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
#[test]
fn a_bundle_s_builder_is_held_on_its_first_member() {
    let w = World::new("bundle");
    w.meta(1, "451 bundle T84, T85: two tooling follow-ups");
    let said = w.judged(&w.input("done"), 1, NOT_DECIDED);
    assert!(matches!(&said, Said::Held(..)), "{said:?}");
    w.meta(1, "451 record bundle: two follow-ups");
    put(&w.own, "{\"type\":\"user\",\"message\":{\"role\":\"user\",\"content\":\"Feature 451, a bundle of two: T84 and T85. Work only here.\"}}\n");
    let said = w.judged(&w.input("done"), 1, NOT_DECIDED);
    assert!(matches!(&said, Said::Held(..)), "{said:?}");
}

// A builder whose task was started - twice - and then unstarted (`make task-unstart`) is no builder of a started task: its stop
// passes unasked, where the same stop is held while the start stands.
// Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
#[test]
fn a_task_started_and_unstarted_holds_no_stop() {
    let w = World::new("unstarted");
    let held = |_: &Path, _: &[&str]| (1, NOT_DECIDED.to_owned());
    assert!(matches!(
        judge(&w.input("done"), &w.tree, None, &held),
        Said::Held(..)
    ));
    let start = "{\"feature\": \"451-x\", \"task\": \"T84\", \"tree\": \"/t\"}\n";
    let undo = "{\"unstart\": {\"feature\": \"451-x\", \"task\": \"T84\"}, \"tree\": \"/t\", \"utc\": \"u\"}\n";
    put(
        &w.common.join("task-starts.jsonl"),
        &format!("{start}{start}{undo}"),
    );
    assert_eq!(judge(&w.input("done"), &w.tree, None, &held), Said::Quiet);
}

// Through the hook, the gate's `plan decided` rides an earlier fresh call's proof through the same launcher in this hook process,
// handed `L7R_GATE_FRESH`; with none it is asked in full.
#[test]
fn the_decided_question_rides_an_earlier_fresh_gate_call() {
    let w = World::new("fresh");
    l7r_text::env::set("L7R_GATE_TARGET", "/t504-target");
    let said_file = w.tree.join("scripts/gates/said");
    put(&said_file, NOT_DECIDED);
    let launcher = w.tree.join("scripts/gates/l7r-gate.sh");
    put(
        &launcher,
        &format!(
            "[ \"$1\" = warm ] && exit 0\n[ \"${{L7R_GATE_FRESH:-}}\" = /t504-target/tool/l7r-gate ] || exit 0\ncat '{}'\nexit 1\n",
            said_file.display()
        ),
    );
    let e = Event {
        name: "SubagentStop".to_owned(),
        input: w.input("done"),
    };
    let decide = || (super::GUARD.decide)(&e, &Session::with_env(&e.input, |_| None));
    assert!(decide().is_empty());
    assert!(l7r_os::tool::ask_gate(&w.tree, &launcher, &["warm"], "").ok());
    assert!(
        matches!(&decide()[..], [Answer::StopBlock(r)] if r.contains("make decide F=451 T=T84"))
    );
}

// A background Bash launch's result as the harness writes it into the builder's transcript, its output file named.
fn launched(id: &str, out: &Path, moved: bool) -> String {
    let said = if moved {
        format!("Command was moved to the background (ID: {id}) after running for 180s. Output is being written to: {}. You will be notified when it completes.", out.display())
    } else {
        format!("Command running in background with ID: {id}. Output is being written to: {}. You will be notified when it completes.", out.display())
    };
    let call = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": format!("tu-{id}"), "name": "Bash", "input": {"command": "make builder-checks", "run_in_background": true}}]}});
    let back = json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": format!("tu-{id}"), "content": said}]}});
    format!("{call}\n{back}\n")
}

// Through the hook, on the real `/proc`, a builder whose plan section is decided but whose own background shell still writes its
// output file is held and told the foreground wait; once that shell has ended it stops.
// Asserts BUILDER_STOPS_READY_TO_LAND.background_held.
#[test]
fn a_builder_with_a_live_background_shell_is_held_until_it_ends() {
    let w = World::new("background");
    put(&w.tree.join("scripts/gates/l7r-gate.sh"), "exit 0\n");
    let out = w.tree.join("tasks/b83live.output");
    put(&out, "");
    let mut child = Reaped(
        std::process::Command::new("tail")
            .args(["-f", "/dev/null"])
            .stdout(std::fs::File::create(&out).unwrap())
            .spawn()
            .unwrap(),
    );
    put(&w.own, &launched("b83live", &out, false));
    let e = Event {
        name: "SubagentStop".to_owned(),
        input: w.input("checks started, done"),
    };
    let decide = || (super::GUARD.decide)(&e, &Session::with_env(&e.input, |_| None));
    let held = decide();
    let pid = child.0.id();
    assert!(
        matches!(&held[..], [Answer::StopBlock(r)] if r.contains("b83live") && r.contains(&format!("tail --pid={pid}")) && r.contains("BACKGROUND_STOP_OK=\"<reason: 2+ words, 8+ characters>\"")),
    );
    child.0.kill().unwrap();
    child.0.wait().unwrap();
    assert!(decide().is_empty());
}

// A test's child, killed and waited however the test ends.
struct Reaped(std::process::Child);

impl Drop for Reaped {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

// A stand-in `/proc` under `root`: each (pid, parent, state, the file its fd 1 and 2 name).
fn table(root: &Path, rows: &[(u32, u32, char, &Path)]) -> Procs {
    for (pid, ppid, state, out) in rows {
        let dir = root.join(pid.to_string());
        put(
            &dir.join("stat"),
            &format!("{pid} (bash) {state} {ppid} 0 0\n"),
        );
        std::fs::create_dir_all(dir.join("fd")).unwrap();
        std::os::unix::fs::symlink(out, dir.join("fd/1")).unwrap();
        std::os::unix::fs::symlink(out, dir.join("fd/2")).unwrap();
    }
    Procs {
        root: root.to_path_buf(),
        mine: 1,
    }
}

// On a stand-in `/proc`, each launch form is read, the wait names the shell at the root of its file's writers, a launch nothing
// writes (ended, or its writer a zombie) or one only quoted in text is no live work; the escape with a reason passes, without one
// is held, the context cap passes a builder and no defined agent, and the background token escapes nothing but the background rule.
// Asserts BUILDER_STOPS_READY_TO_LAND.background_held.
// Asserts BUILDER_STOPS_READY_TO_LAND.escapes_apart.
// Asserts BUILDER_STOPS_READY_TO_LAND.cap_passes.
#[test]
fn the_background_rule_reads_its_launches_waits_and_exits() {
    let w = World::new("bg-table");
    let dir = w.tree.join("tasks");
    let (ba, bb, bc, bd) = (
        dir.join("ba.output"),
        dir.join("bb.output"),
        dir.join("bc.output"),
        dir.join("bd.output"),
    );
    let quoted = json!({"type": "assistant", "message": {"content": [{"type": "text", "text": format!("Output is being written to: {}", bd.display())}]}});
    put(
        &w.own,
        &format!(
            "{}{}{}{quoted}\n{}",
            launched("ba", &ba, false),
            launched("bb", &bb, true),
            launched("bc", &bc, false),
            launched("ba", &ba, false)
        ),
    );
    let procs = table(
        &w.tree.join("proc"),
        &[
            (100, 50, 'S', &ba),
            (101, 100, 'S', &ba),
            (200, 1, 'S', &bb),
            (300, 1, 'Z', &bc),
            (400, 1, 'S', &bd),
        ],
    );
    let gate = |_: &Path, _: &[&str]| (1, NOT_DECIDED.to_owned());
    let at = |said: &str| judge_at(&w.input(said), &w.tree, None, &gate, &procs);
    let held = at("done");
    assert!(matches!(&held, Said::Running(r, d) if d == "451 T84: ba bb"
            && r.starts_with("builder-stop: your own background work still runs: ba (pid 100), bb (pid 200).")
            && r.contains("`timeout 170 tail --pid=100 -f /dev/null`, then `timeout 170 tail --pid=200 -f /dev/null` as a Bash call")
            && r.ends_with("BACKGROUND_STOP_OK=\"<reason: 2+ words, 8+ characters>\".\n")),);
    // the background token opens its own hold alone: the undecided section holds the stop still, and a decided one lets it pass
    let escaped = "BACKGROUND_STOP_OK=\"the GM asked to stop\"";
    assert!(matches!(at(escaped), Said::Held(..)));
    let decided = |_: &Path, _: &[&str]| (0, String::new());
    assert_eq!(
        judge_at(&w.input(escaped), &w.tree, None, &decided, &procs),
        Said::Passed(
            "background-stop-ok",
            "451 T84: ba bb: the GM asked to stop".to_owned()
        )
    );
    // each hold's own token: passed, both reasons recorded; the other hold's with no reason: held
    assert_eq!(
        at(&format!("{escaped} STOP_OK=\"cannot finish here\"")),
        Said::Passed(
            "background-stop-ok",
            "451 T84: ba bb: the GM asked to stop; stop-ok: 451 T84: cannot finish here".to_owned()
        )
    );
    assert!(matches!(
        at(&format!("{escaped} STOP_OK=\"x\"")),
        Said::NoReason("STOP_OK", _)
    ));
    assert!(
        matches!(at("BACKGROUND_STOP_OK=\"x\""), Said::NoReason("BACKGROUND_STOP_OK", t) if t.contains("BACKGROUND_STOP_OK with no reason given"))
    );
    // STOP_OK is the not-ready rule's: it does not let a builder stop on live work
    assert!(matches!(
        at("STOP_OK=\"cannot finish here\""),
        Said::Running(..)
    ));
    let row = json!({"type": "assistant", "message": {"id": "m", "usage": {"input_tokens": 310_000, "cache_read_input_tokens": 0, "cache_creation_input_tokens": 0, "output_tokens": 5}}});
    let text = std::fs::read_to_string(&w.own).unwrap();
    put(&w.own, &format!("{text}{row}\n"));
    assert_eq!(
        at("done"),
        Said::Passed(
            "past-cap",
            "451 T84: 310000 tokens, ba bb running".to_owned()
        )
    );
    // the cap refuses a builder's calls alone, an ad-hoc agent's of no task among them: a defined agent past it can wait, and is held
    let of = |kind: &str| {
        let mut input = w.input("done");
        input["agent_type"] = json!(kind);
        judge_at(&input, &w.tree, None, &gate, &procs)
    };
    assert!(matches!(of("spec-fidelity"), Said::Running(_, d) if d == "spec-fidelity a1: ba bb"));
    w.meta(1, "task breakdown");
    assert!(matches!(of("general-purpose"), Said::Passed("past-cap", _)));
    w.meta(1, "451 T84: the stop");
    // nothing live: the background token is no STOP_OK, so the section's rule holds the stop
    put(&w.own, &launched("bc", &bc, false));
    assert!(matches!(
        at("BACKGROUND_STOP_OK=\"the GM asked to stop\""),
        Said::Held(..)
    ));
}

// The background rule holds every agent - an ad-hoc one whose brief names no task, a defined one, a helper a builder dispatched -
// and names the kill of the shell's whole tree beside the wait, since a hung `find | head` has no end to wait for; with nothing
// live each stops unasked.
// Asserts BUILDER_STOPS_READY_TO_LAND.background_held.
#[test]
fn any_agent_s_live_background_shell_holds_its_stop() {
    let w = World::new("bg-any");
    let out = w.tree.join("tasks/hung.output");
    let procs = table(
        &w.tree.join("proc"),
        &[
            (100, 50, 'S', &out),
            (101, 100, 'S', Path::new("pipe:[1]")),
            (102, 100, 'S', &out),
            (103, 101, 'Z', &out),
        ],
    );
    let gate = |_: &Path, _: &[&str]| (1, NOT_DECIDED.to_owned());
    let mut adhoc = w.input("report written");
    adhoc["agent_type"] = json!("measure-reader");
    let mut defined = w.input("report written");
    defined["agent_type"] = json!("spec-fidelity");
    for (input, depth, brief, named) in [
        (&adhoc, 1, "task breakdown", "measure-reader a1: hung"),
        (&defined, 1, "task breakdown", "spec-fidelity a1: hung"),
        (
            &adhoc,
            2,
            "451 T84 part 1: the lock",
            "measure-reader a1: hung",
        ),
    ] {
        w.meta(depth, brief);
        put(&w.own, &launched("hung", &out, true));
        let said = judge_at(input, &w.tree, None, &gate, &procs);
        let held =
            matches!(&said, Said::Running(r, d) if d == named && r.contains("`kill 102 101 100`"));
        assert!(held, "{said:?}");
        put(&w.own, "");
        let said = judge_at(input, &w.tree, None, &gate, &procs);
        assert_eq!(said, Said::Quiet, "{named}");
    }
    // a builder's, with nothing live, is still held by its section
    w.meta(1, "451 T84: the stop");
    let said = judge_at(&w.input("done"), &w.tree, None, &gate, &procs);
    assert!(matches!(said, Said::Held(..)), "{said:?}");
}

// Through the hook, a live background shell's stop is recorded `background-live`, its escape `escaped` - and the escape's refusal
// without a reason names its own token.
// Asserts BUILDER_STOPS_READY_TO_LAND.escapes_apart.
#[test]
fn the_hook_records_the_background_rule() {
    let w = World::new("bg-hook");
    put(&w.tree.join("scripts/gates/l7r-gate.sh"), "exit 0\n");
    let out = w.tree.join("tasks/b83hook.output");
    put(&out, "");
    let _child = Reaped(
        std::process::Command::new("tail")
            .args(["-f", "/dev/null"])
            .stdout(std::fs::File::create(&out).unwrap())
            .spawn()
            .unwrap(),
    );
    put(&w.own, &launched("b83hook", &out, true));
    for (said, held) in [
        ("BACKGROUND_STOP_OK=\"the GM asked to stop\"", false),
        ("BACKGROUND_STOP_OK=\"x\"", true),
    ] {
        let e = Event {
            name: "SubagentStop".to_owned(),
            input: w.input(said),
        };
        let answers = (super::GUARD.decide)(&e, &Session::with_env(&e.input, |_| None));
        assert_eq!(!answers.is_empty(), held, "{said}");
    }
}

// The session's tree is the coordinator's worktree `<checkout>/.worktrees/coordinator`, whose `.git` is a file naming its git
// directory, and the task's start is in the checkout's common `.git/task-starts.jsonl`, read through the layout resolver; a
// builder standing in its own tree beside it is held on the coordinator's.
// Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
#[test]
fn the_new_layout_s_coordinator_tree_and_common_dir_are_read() {
    let w = World::new("layout");
    let mut input = w.input("done");
    input["cwd"] = json!(w.builder);
    let held = |root: &Path, _: &[&str]| {
        assert_eq!(root, w.tree);
        (1, NOT_DECIDED.to_owned())
    };
    assert!(matches!(
        judge(&input, &w.builder, Some(w.tree.clone()), &held),
        Said::Held(..)
    ));
    // no start in the common directory: no stop held
    put(&w.common.join("task-starts.jsonl"), "");
    assert_eq!(
        judge(&input, &w.builder, Some(w.tree.clone()), &held),
        Said::Quiet
    );
}

// A builder briefed by a task's old reference (`300 T9`, the map moving it to `451 T84`) is held on the task where it stands now,
// its old feature's directory gone, and the gate is asked by its new reference.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
// Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
#[test]
fn a_builder_briefed_by_a_moved_task_is_held_where_the_task_stands_now() {
    let w = World::new("moved");
    put(
        &w.tree.join(l7r_records::features::moved::MAP),
        "300 T9\t451 T84\t2026-12-17\n",
    );
    w.meta(1, "300 T9: the stop");
    let said = w.judged(&w.input("done"), 1, NOT_DECIDED);
    assert!(matches!(&said, Said::Held(..)), "{said:?}");
}

// A builder whose task was handed in since its latest start (`make builder-done`'s `done` line, `handed_in`, in the pool's log)
// stops unasked, the hand-in's tick having judged its section; the clone may still hold the task's unfilled stub, for which the
// gate would hold it. Another task's hand-in, another feature's, or one before a later start of the task does not free this stop.
// Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
#[test]
fn a_task_handed_in_since_its_start_stops_unasked() {
    let w = World::new("handed-in");
    let held = |_: &Path, _: &[&str]| (1, NOT_DECIDED.to_owned());
    let log = w.common.join(l7r_text::names::POOL_LOG);
    let done = |detail: &str, utc: &str, commit: &str| {
        format!("{{\"utc\":\"{utc}\",\"event\":\"done\",\"tree\":\"/t\",\"detail\":\"{detail}\",\"commit\":\"{commit}\",\"handed_in\":true}}\n")
    };
    // another task's and another feature's hand-in, and a done line that is no hand-in: held still
    let not_ours = format!(
        "{}{}{}",
        done("451 T83", "2026-12-19T16:46:31Z", "c1"),
        done("452 T84", "2026-12-19T16:46:31Z", "c2"),
        "{\"utc\":\"2026-12-19T16:46:31Z\",\"event\":\"done\",\"tree\":\"/t\",\"detail\":\"451 T84\",\"commit\":\"c3\"}\n"
    );
    put(&log, &not_ours);
    assert!(matches!(
        judge(&w.input("done"), &w.tree, None, &held),
        Said::Held(..)
    ));
    // its own hand-in, a bundle's too: passed, recorded with the commit
    put(
        &log,
        &format!(
            "{not_ours}{}",
            done("451 T84,T85", "2026-12-19T16:46:31Z", "e3ef")
        ),
    );
    assert_eq!(
        judge(&w.input("done"), &w.tree, None, &held),
        Said::Passed("handed-in", "451 T84: e3ef".to_owned())
    );
    // started again after the hand-in (a repair): held
    put(
        &w.common.join("task-starts.jsonl"),
        "{\"feature\": \"451-x\", \"task\": \"T84\", \"utc\": \"2026-12-19T16:45:03Z\"}\n{\"feature\": \"451-x\", \"task\": \"T84\", \"utc\": \"2026-12-19T17:00:00Z\"}\n",
    );
    assert!(matches!(
        judge(&w.input("done"), &w.tree, None, &held),
        Said::Held(..)
    ));
}

// A hand-in that left the task open ticked nothing, so its builder is held as any other of an open task: one whose commit's message has
// the task on a `Leaves open:` line, or a build half's, known by that line and, where git cannot read the commit, by its brief's kind.
// One whose message completes the task passes, and so does an older one where a later left it open again.
// Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
#[test]
fn a_hand_in_that_left_the_task_open_holds_the_stop() {
    let w = World::new("left-open");
    let main = w.common.parent().unwrap().to_owned();
    let git = |args: &[&str]| {
        let said = l7r_os::testkit::git::run(&main.to_string_lossy(), args);
        assert!(said.ok(), "{args:?}: {}", said.err);
        said.out.trim().to_owned()
    };
    git(&["init", "-q"]);
    let commit = |message: &str| {
        git(&["commit", "-q", "--allow-empty", "-m", message]);
        git(&["rev-parse", "HEAD"])
    };
    let log = w.common.join(l7r_text::names::POOL_LOG);
    let done = |commit: &str| {
        format!("{{\"utc\":\"2026-12-19T16:46:31Z\",\"event\":\"done\",\"tree\":\"/t\",\"detail\":\"451 T84,T85\",\"commit\":\"{commit}\",\"handed_in\":true}}\n")
    };
    let gate = |_: &Path, _: &[&str]| (1, NOT_DECIDED.to_owned());
    let stops = |lines: &str| {
        put(&log, lines);
        judge(&w.input("done"), &w.tree, None, &gate)
    };
    let passed = |c: &str| Said::Passed("handed-in", format!("451 T84: {c}"));
    let rest = commit("a part\n\nCompletes: T85\nLeaves open: T84 -> T90\n");
    assert!(matches!(stops(&done(&rest)), Said::Held(..)));
    let half = commit("a build half\n\nLeaves open: T84, T85\n");
    assert!(matches!(stops(&done(&half)), Said::Held(..)));
    // a fix's message has neither line and completes each of its tasks
    let fix = commit("the stop\n");
    assert_eq!(stops(&done(&fix)), passed(&fix));
    let whole = commit("measured\n\nCompletes: T84\nLeaves open: T85 -> T91\n");
    let both = format!("{}{}", done(&whole), done(&rest));
    assert_eq!(stops(&both), passed(&whole));
    // a commit git cannot read: the log's own lines decide, a build half's by the brief its tree was taken with
    let gone = "0123456789012345678901234567890123456789";
    assert_eq!(stops(&done(gone)), passed(gone));
    let brief = "{\"utc\":\"2026-12-19T16:40:00Z\",\"event\":\"brief\",\"tree\":\"/t\",\"detail\":\"451 T84,T85\",\"kind\":\"build-half\"}\n";
    assert!(matches!(
        stops(&format!("{brief}{}", done(gone))),
        Said::Held(..)
    ));
}

// A stop this guard lets stand is written to the pool's log as the builder's end: without it no log says that a session's builder
// ended, and its tree, held while a tick waits, counts as a builder at work. A held stop, one waiting on its review and a defined
// check's own write nothing.
#[test]
fn a_builder_s_standing_stop_is_recorded_as_its_end() {
    let w = World::new("end");
    let mut trees = l7r_text::builder_pool::read_all(&w.common);
    trees.push(l7r_text::builder_pool::Tree {
        tree: w.builder.clone(),
        feature: "451".to_owned(),
        tasks: vec!["T84".to_owned()],
        since: "2026-12-21T12:24:05Z".to_owned(),
    });
    l7r_text::builder_pool::write(&w.common, &trees).unwrap();
    let brief = format!(
        "BUILDER-BRIEF 451 T84 KIND=fix JOBS=1 TREE={}\nBlocks: none",
        w.builder.display()
    );
    let first = json!({"type": "user", "timestamp": "2026-12-21T12:25:00.5Z", "message": {"content": brief}});
    let review = json!({"message": {"content": [{"type": "tool_use", "id": "t1", "input": {"subagent_type": "spec-fidelity"}}]}});
    let out = json!({"message": {"content": [{"type": "tool_result", "tool_use_id": "t1", "content": "agentId: r1 output_file: /o"}]}});
    put(
        &w.tree.join("scripts/gates/l7r-gate.sh"),
        "echo undecided\nexit 1\n",
    );
    let log = w.common.join(l7r_text::names::POOL_LOG);
    let ends = |input: Value| {
        let _ = std::fs::remove_file(&log);
        let e = Event {
            name: "SubagentStop".to_owned(),
            input,
        };
        let _ = (super::GUARD.decide)(&e, &Session::with_env(&e.input, |_| None));
        std::fs::read_to_string(&log).unwrap_or_default()
    };
    // held for its review, then a reason-less escape: not its end
    put(&w.own, &format!("{first}\n"));
    assert_eq!(ends(w.input("done")), "");
    assert_eq!(ends(w.input("STOP_OK=\"x\"")), "");
    // its review out: the notification wakes it
    put(&w.own, &format!("{first}\n{review}\n{out}\n"));
    assert_eq!(ends(w.input("done")), "");
    // the stop stands: its end, naming its tree, its start and its transcript
    put(&w.own, &format!("{first}\n"));
    let stands = "STOP_OK=\"the hand-in waits on another task\"";
    let line: Value = serde_json::from_str(&ends(w.input(stands))).unwrap();
    assert_eq!(line["event"], "builder-ended");
    assert_eq!(line["tree"], json!(w.builder));
    assert_eq!(line["detail"], "451 T84");
    assert_eq!(line["started"], "2026-12-21T12:25:00.5Z");
    assert_eq!(line["transcript"], json!(w.own));
    // a defined check whose prompt quotes the brief, and the main session's own stop: no builder's end
    let mut check = w.input(stands);
    check["agent_type"] = json!("spec-fidelity");
    assert_eq!(ends(check), "");
    let mut main = w.input(stands);
    main.as_object_mut().unwrap().remove("agent_id");
    assert_eq!(ends(main), "");
}

// A headless builder is a session, which ends by its own Stop and not by a `SubagentStop`. The session's Stop records its end,
// and holds none; the main session's, whose process is no headless one, writes nothing.
#[test]
fn a_headless_builder_s_own_stop_is_recorded_as_its_end() {
    let w = World::new("headless-end");
    let mut trees = l7r_text::builder_pool::read_all(&w.common);
    trees.push(l7r_text::builder_pool::Tree {
        tree: w.builder.clone(),
        feature: "451".to_owned(),
        tasks: vec!["T84".to_owned()],
        since: "2026-12-22T01:00:00Z".to_owned(),
    });
    l7r_text::builder_pool::write(&w.common, &trees).unwrap();
    // its transcript opens with its owner's rows and its queue's, as a `claude -p`'s does
    let rows = [
        json!({"type": "agent-setting"}),
        json!({"type": "queue-operation", "timestamp": "2026-12-22T01:00:30Z"}),
        json!({"type": "user", "timestamp": "2026-12-22T01:00:31Z", "message": {"content": format!(
            "BUILDER-BRIEF 451 T84 KIND=fix JOBS=1 TREE={}", w.builder.display())}}),
    ];
    let own = w.common.join("session.jsonl");
    put(&own, &rows.map(|r| format!("{r}\n")).concat());
    let input = json!({"hook_event_name": "Stop", "session_id": "s1", "transcript_path": own, "cwd": w.tree});
    let log = w.common.join(l7r_text::names::POOL_LOG);
    let ended = || std::fs::read_to_string(&log).unwrap_or_default();
    let before = ended();
    super::session_end(&input, false, Some(w.tree.clone()));
    assert_eq!(ended(), before);
    let e = Event {
        name: "Stop".to_owned(),
        input: json!({"hook_event_name": "Stop", "session_id": "s1"}),
    };
    let said = (super::GUARD.decide)(&e, &Session::with_env(&e.input, |_| None));
    assert!(said.is_empty());
    super::session_end(&input, true, Some(w.tree.clone()));
    let line: Value = serde_json::from_str(ended().lines().last().unwrap()).unwrap();
    assert_eq!(line["event"], "builder-ended");
    assert_eq!(line["tree"], json!(w.builder));
    assert_eq!(line["started"], "2026-12-22T01:00:30Z");
}

// A feature is found by its number in either layout of `specs/` where its tasks.md stands; two of one number are no one feature.
// Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
#[test]
fn the_brief_s_feature_is_found_in_either_layout() {
    let d = TempDir::new("guard-builder-stop-moved");
    let open = d.join("specs/open/features/451-x");
    l7r_os::testkit::tasks::put(&open, "- [ ] T84 the stop\n");
    std::fs::create_dir_all(d.join("specs/open/features/451-empty")).unwrap();
    assert_eq!(super::spec_dir(d.path(), "451"), Some(open));
    assert_eq!(super::spec_dir(d.path(), "45"), None);
    l7r_os::testkit::tasks::put(&d.join("specs/open/features/451-empty"), "- [ ] T1 a\n");
    assert_eq!(super::spec_dir(d.path(), "451"), None);
}

// Catches a builder let go unheld where its task became a standalone one: read under no feature, it had no directory.
// Asserts BUILDER_STOPS_READY_TO_LAND.not_ready_held.
#[test]
fn a_builder_briefed_by_a_task_now_standalone_is_held_on_it() {
    let w = World::new("moved-standalone");
    let map = w.tree.join(l7r_records::features::moved::MAP);
    put(&map, "300 T9\tS7\t2026-12-25\n");
    let task = "---\nid: S7\ntitle: the stop\n---\n\ntext\n";
    put(&w.tree.join("specs/open/standalone-tasks/S7.md"), task);
    put(
        &w.common.join("task-starts.jsonl"),
        "{\"feature\": \"standalone-tasks\", \"task\": \"S7\"}\n",
    );
    w.meta(1, "300 T9: the stop");
    let asked = |_: &Path, args: &[&str]| {
        assert_eq!(args[3..], ["standalone", "S7"]);
        (1, NOT_DECIDED.to_owned())
    };
    let said = judge(&w.input("done"), &w.tree, None, &asked);
    assert!(matches!(&said, Said::Held(..)), "{said:?}");
}
