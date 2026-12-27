// The guard on fixture trees, never the live switch: deferred refuses each start; open, malformed and, in a tree that is none of this
// project's, missing are silent; the escape passes with a reason and is refused bare.

use serde_json::{json, Value};

use super::judge;
use l7r_hooks::protocol::{Answer, Event};
use l7r_os::session::Session;
use l7r_os::tempdir::TempDir;

fn tree(body: Option<&str>) -> TempDir {
    let dir = TempDir::new("research-switch");
    if let Some(body) = body {
        std::fs::create_dir_all(dir.path().join("docs/settings")).unwrap();
        std::fs::write(dir.path().join("docs/settings/switches.json"), body).unwrap();
    }
    dir
}

const DEFERRED: &str = r#"{"research": {"state": "deferred", "why": "the GM: defer all of it", "who": "E", "utc": "2026-11-25T00:00:00Z"}}"#;

fn run(dir: &TempDir, tool: &str, input: &Value) -> Vec<Answer> {
    l7r_os::log::quiet();
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": tool, "tool_input": input}),
    };
    judge(&e, &Session::from_input(&e.input), dir.path())
}

fn agent(prompt: &str) -> Value {
    json!({"subagent_type": "research-pass", "prompt": prompt})
}

fn bash(cmd: &str) -> Value {
    json!({ "command": cmd })
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

// Asserts RESEARCH_WAITS_ON_SWITCH.starts_refused.
#[test]
fn deferred_refuses_a_research_pass_and_a_page_session_naming_the_switch() {
    let dir = tree(Some(DEFERRED));
    let a = run(&dir, "Agent", &agent("the ford's width"));
    assert!(refused(&a, "research is DEFERRED"));
    assert!(refused(&a, "the GM: defer all of it"));
    assert!(refused(&a, "make research-open"));
    assert!(refused(&a, "in the prompt"));
    let b = run(&dir, "Bash", &bash("make page-session BRIEF=/x/brief.md"));
    assert!(refused(&b, "BLOCKED: make page-session"));
    assert!(refused(&b, "in the command"));
    // what the page work is, is asked, and work on the record goes on
    assert!(refused(&b, "WORK=documentation in the command"));
    assert!(!refused(&a, "WORK=documentation"));
    let work = |cmd: &str| run(&dir, "Bash", &bash(cmd));
    assert!(work("make page-session BRIEF=/x/b.md WORK=documentation").is_empty());
    assert!(refused(
        &work("make page-session BRIEF=b WORK=search"),
        "DEFERRED"
    ));
    let two = "make page-session BRIEF=a WORK=documentation && make page-session BRIEF=b";
    assert!(refused(&work(two), "DEFERRED"));
    // a stop starts nothing; a start beside it is still one
    assert!(work("make page-session STOP=pages4 REASON='a tenth'").is_empty());
    assert!(refused(
        &work("make page-session STOP= BRIEF=b"),
        "DEFERRED"
    ));
    let beside = "make page-session STOP=pages4 REASON=x && make page-session BRIEF=b";
    assert!(refused(&work(beside), "DEFERRED"));
    // a mention is not an invocation, and another agent or target is not research
    assert!(run(&dir, "Bash", &bash("grep -n page-session Makefile")).is_empty());
    assert!(run(&dir, "Bash", &bash("make research-backlog STAGE=seat")).is_empty());
    assert!(run(
        &dir,
        "Agent",
        &json!({"subagent_type": "impl-drift", "prompt": "x"})
    )
    .is_empty());
    assert!(run(&dir, "Read", &json!({"file_path": "x"})).is_empty());
    let bare = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Agent"}),
    };
    assert!(judge(&bare, &Session::from_input(&bare.input), dir.path()).is_empty());
}

// Asserts RESEARCH_WAITS_ON_SWITCH.open_is_silent.
#[test]
fn open_missing_and_malformed_are_silent_in_a_scratch_world() {
    for body in [
        Some(r#"{"research": {"state": "open"}}"#),
        None,
        Some("not json"),
        Some(r#"{"research": {"state": "later"}}"#),
    ] {
        let dir = tree(body);
        assert!(run(&dir, "Agent", &agent("q\nBlocks: none")).is_empty());
        assert!(run(&dir, "Bash", &bash("make page-session BRIEF=b")).is_empty());
    }
}

// Asserts RESEARCH_WAITS_ON_SWITCH.escape_with_reason.
#[test]
fn the_escape_passes_with_a_reason_and_is_refused_bare() {
    let dir = tree(Some(DEFERRED.replace(", \"who\": \"E\"", "").as_str()));
    assert!(run(
        &dir,
        "Agent",
        &agent("the GM's question\nRESEARCH_OK: the GM asked for this pass\nBlocks: 451 T9")
    )
    .is_empty());
    assert!(refused(
        &run(&dir, "Agent", &agent("q RESEARCH_OK")),
        "with no reason"
    ));
    assert!(run(
        &dir,
        "Bash",
        &bash("RESEARCH_OK=\"the GM asked for it\" make page-session BRIEF=b")
    )
    .is_empty());
    assert!(refused(
        &run(
            &dir,
            "Bash",
            &bash("make page-session BRIEF=b # RESEARCH_OK")
        ),
        "with no reason"
    ));
    // no who recorded reads `?`
    assert!(refused(&run(&dir, "Agent", &agent("q")), "by ?"));
}

// Catches a search pass whose time the report books as holding up nothing because nobody said what waits on it.
// Asserts RESEARCH_WAITS_ON_SWITCH.waiter_asked.
#[test]
fn a_pass_that_names_no_waiter_is_refused_open_or_escaped_and_a_page_session_is_not_asked() {
    let open = tree(Some(r#"{"research": {"state": "open"}}"#));
    for prompt in ["the ford's width", "q\nBlocks: <feature> T<n>"] {
        let got = run(&open, "Agent", &agent(prompt));
        assert!(refused(&got, "does not say which task waits on its result"));
        assert!(refused(&got, "else `Blocks: none`"));
    }
    let deferred = tree(Some(DEFERRED));
    let escaped = agent("q\nRESEARCH_OK: the GM asked for this pass");
    assert!(refused(
        &run(&deferred, "Agent", &escaped),
        "which task waits"
    ));
    // its briefs are read by the runner, which refuses them itself
    assert!(run(&open, "Bash", &bash("make page-session BRIEF=b")).is_empty());
}

// Asserts RESEARCH_WAITS_ON_SWITCH.starts_refused.
#[test]
fn the_hook_reads_the_switch_of_the_tree_it_runs_in() {
    l7r_os::log::quiet();
    let dir = tree(Some(DEFERRED));
    std::fs::create_dir_all(dir.path().join(".git")).unwrap();
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Agent", "cwd": dir.path(), "tool_input": agent("q")}),
    };
    assert!(refused(
        &super::decide(&e, &Session::from_input(&e.input)),
        "research is DEFERRED"
    ));
}

// In the develop branch layout the switch record is the coordinator's tree's, never the main checkout's. A hook with no session id has no
// clone, so it starts from the main checkout, and the layout resolver leads it to the coordinator's tree. The main checkout's own record
// could read open while the coordinator's is deferred.
// Asserts RESEARCH_WAITS_ON_SWITCH.coordinator_record.
#[test]
fn in_the_develop_branch_layout_the_switch_is_the_coordinators_tree() {
    l7r_os::log::quiet();
    let dir = TempDir::new("research-switch-layout");
    let main = std::fs::canonicalize(dir.path()).unwrap();
    let common = main.join(".git");
    let coord = main.join(l7r_text::layout::WORKTREES).join("coordinator");
    let gd = common.join("worktrees/coordinator");
    std::fs::create_dir_all(&gd).unwrap();
    std::fs::create_dir_all(coord.join("docs/settings")).unwrap();
    std::fs::write(gd.join("commondir"), "../..\n").unwrap();
    // a worktree's `.git` is a FILE naming its git directory
    std::fs::write(coord.join(".git"), format!("gitdir: {}\n", gd.display())).unwrap();
    std::fs::write(coord.join("docs/settings/switches.json"), DEFERRED).unwrap();
    let entry = l7r_text::builder_pool::Tree {
        tree: coord.clone(),
        feature: String::new(),
        tasks: vec![l7r_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_text::builder_pool::write(&common, &[entry]).unwrap();
    let b1 = main.join(l7r_text::layout::WORKTREES).join("b1");
    let gd1 = common.join("worktrees/b1");
    std::fs::create_dir_all(&gd1).unwrap();
    std::fs::create_dir_all(&b1).unwrap();
    std::fs::write(gd1.join("commondir"), "../..\n").unwrap();
    std::fs::write(b1.join(".git"), format!("gitdir: {}\n", gd1.display())).unwrap();
    // from the coordinator's tree, a builder's tree and the main checkout itself: the coordinator's record
    for at in [&coord, &b1, &main] {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Agent", "cwd": at, "tool_input": agent("q")}),
        };
        let got = super::decide(&e, &Session::from_input(&e.input));
        let shown = at.display().to_string();
        assert!(refused(&got, "research is DEFERRED"), "{shown}");
    }
    // the main checkout's own record is not read: open there changes nothing
    std::fs::create_dir_all(main.join("docs/settings")).unwrap();
    std::fs::write(
        main.join("docs/settings/switches.json"),
        r#"{"research": {"state": "open"}}"#,
    )
    .unwrap();
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Agent", "cwd": main, "tool_input": agent("q")}),
    };
    assert!(refused(
        &super::decide(&e, &Session::from_input(&e.input)),
        "research is DEFERRED"
    ));
}

// Asserts RESEARCH_WAITS_ON_SWITCH.missing_record_refused.
#[test]
fn a_record_missing_from_a_tree_of_this_project_refuses_research_naming_it() {
    let dir = tree(None);
    std::fs::create_dir_all(dir.path().join("rust")).unwrap();
    std::fs::write(dir.path().join("rust/Cargo.toml"), "").unwrap();
    let a = run(&dir, "Agent", &agent("the ford's width"));
    assert!(refused(&a, "the research switch's record is MISSING"));
    assert!(refused(&a, "switches.toml is missing: deleted (git -C"));
    assert!(refused(
        &a,
        "RESEARCH_OK=\"<why: 2+ words, 8+ characters>\" in the prompt"
    ));
    let b = run(&dir, "Bash", &bash("make page-session BRIEF=b"));
    assert!(refused(&b, "BLOCKED: make page-session"));
    assert!(refused(&b, "in the command"));
    assert!(run(
        &dir,
        "Agent",
        &agent("q\nRESEARCH_OK: the GM asked for this pass\nBlocks: 451 T9")
    )
    .is_empty());
}
