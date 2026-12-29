use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{own_task, refusal, undecided, Own};
use karo_os::tempdir::Held;
use karo_os::testkit::{new_layout, says};

// The coordinator's tree of a develop branch layout, its `.tooling/feature.json` naming feature 999-x.
fn coordinator_at(name: &str) -> Held<PathBuf> {
    new_layout(name, true).map(|checkout| {
        let tree = checkout.join(".worktrees/coordinator");
        write(
            &tree.join(".tooling/feature.json"),
            r#"{"feature_directory": "specs/open/features/999-x"}"#,
        );
        tree
    })
}

fn own(feature: &str, tasks: &[&str]) -> Own {
    let tasks = tasks.iter().map(|t| (*t).to_owned()).collect();
    Own {
        feature: feature.to_owned(),
        tasks,
    }
}

fn input(description: &str, prompt: &str, extra: &Value) -> Value {
    let mut v = json!({"tool_name": "Agent", "tool_input": {"subagent_type": "quote-check", "description": description, "prompt": prompt}});
    if let (Some(to), Some(from)) = (v.as_object_mut(), extra.as_object()) {
        to.extend(from.clone());
    }
    v
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// The git common directory of `coordinator_at`'s tree: the checkout's `.git`, which every tree shares.
fn common(tree: &Path) -> std::path::PathBuf {
    tree.parent().unwrap().parent().unwrap().join(".git")
}

// Its own words: the description's first task, else the prompt's first line's; the feature the number before it, else the one whose
// start names it, else feature.json's; a later line names nothing.
// Asserts CHECKS_DECIDE_THEN_FREEZE.decided_first.
#[test]
fn a_check_s_own_words_name_its_task_and_feature() {
    let root = coordinator_at("own-words");
    let none = json!({});
    let named = own_task(&input("449 T265 round 5", "x", &none), &root);
    assert_eq!(named, Some(own("449", &["T265"])));
    // the form the task files print
    let dotted = own_task(&input("F519.T99: look", "x", &none), &root);
    assert_eq!(dotted, Some(own("519", &["T99"])));
    // a late note's lettered id is read whole
    let lettered = own_task(&input("task S2a", "x", &none), &root);
    assert_eq!(lettered, Some(own("standalone", &["S2a"])));
    // a standalone task's id after `task` or its key; a page session's step S1 is none
    for words in ["S2", "standalone S2", "feature standalone-tasks, task S2"] {
        let alone = own_task(&input(words, "x", &none), &root);
        let want = (words != "S2").then(|| own("standalone", &["S2"]));
        assert_eq!(alone, want, "{words}");
    }
    let head = own_task(
        &input("impl-drift", "DECIDE_OK=\"451 T7's re-check\"\nT9", &none),
        &root,
    );
    assert_eq!(head, Some(own("451", &["T7"])));
    write(
        &common(&root).join("task-starts.jsonl"),
        "{\"feature\": \"449-rust\", \"task\": \"T3\", \"utc\": \"2026-11-22T10:00:00Z\"}\n",
    );
    let started = own_task(&input("T3 claims", "x", &none), &root);
    assert_eq!(started, Some(own("449-rust", &["T3"])));
    let fallback = own_task(&input("T4 claims", "x", &none), &root);
    assert_eq!(fallback, Some(own("999-x", &["T4"])));
    let later = own_task(
        &input("a check", "Read the bundle.\nT5 is named later", &none),
        &root,
    );
    assert_eq!(later, None);
    write(&root.join(".tooling/feature.json"), "{}");
    let unknown = own_task(&input("T4 claims", "x", &none), &root);
    assert_eq!(unknown, None);
}

// Its builder: the dispatching agent's brief, a bundle's builder every member; an agent that is no builder names nothing.
// Asserts CHECKS_DECIDE_THEN_FREEZE.decided_first.
#[test]
fn a_check_s_builder_names_its_task() {
    let root = coordinator_at("own-builder");
    let session = root.join("sess.jsonl");
    let subagents = root.join("sess/subagents");
    write(
        &subagents.join("agent-b1.meta.json"),
        &json!({"spawnDepth": 1, "description": "449 bundle T258, T268, T269: three"}).to_string(),
    );
    write(
        &subagents.join("agent-h1.meta.json"),
        &json!({"spawnDepth": 2, "description": "449 T1: a helper"}).to_string(),
    );
    let from = |aid: &str| json!({"agent_id": aid, "transcript_path": session.to_string_lossy()});
    let bundle = own_task(&input("a check", "Read the bundle.", &from("b1")), &root);
    assert_eq!(bundle, Some(own("449", &["T258", "T268", "T269"])));
    let helper = own_task(&input("a check", "Read the bundle.", &from("h1")), &root);
    assert_eq!(helper, None);
    let no_transcript = own_task(
        &input("a check", "Read it.", &json!({"agent_id": "b1"})),
        &root,
    );
    assert_eq!(no_transcript, None);
}

// Its page session: the brief its id names in the clone's index - the feature its path's, the task its first line's, else its file
// name's; an id the index lacks, or a brief outside `specs/`, names nothing.
// Asserts CHECKS_DECIDE_THEN_FREEZE.decided_first.
#[test]
fn a_page_session_s_brief_names_its_task() {
    let root = coordinator_at("own-page");
    let headed = root.join("specs/open/features/449-x/briefs/t197-g2-checks.md");
    write(
        &headed,
        "# Brief - feature 449 task T197, group G2: check and apply\n",
    );
    let bare = root.join("specs/open/features/449-x/briefs/t201-g1-write.md");
    write(&bare, "# Brief - the shrine group\n");
    let outside = root.join("notes/t5-x.md");
    write(&outside, "# T5\n");
    let index = format!(
        "s1 {}\ns2 {}\ns3 {}\nmalformed\n",
        headed.display(),
        bare.display(),
        outside.display()
    );
    write(&common(&root).join("page-sessions/index.txt"), &index);
    let none = json!({});
    let ask = || own_task(&input("a check", "Read the bundle.", &none), &root);
    let unset = ask();
    assert_eq!(unset, None);
    karo_text::env::set("KARO_PAGE_SESSION", "s1");
    let by_line = ask();
    assert_eq!(by_line, Some(own("449-x", &["T197"])));
    karo_text::env::set("KARO_PAGE_SESSION", "s2");
    let by_name = ask();
    assert_eq!(by_name, Some(own("449-x", &["T201"])));
    karo_text::env::set("KARO_PAGE_SESSION", "s3");
    let outside_specs = ask();
    assert_eq!(outside_specs, None);
    karo_text::env::set("KARO_PAGE_SESSION", "s9");
    let unindexed = ask();
    assert_eq!(unindexed, None);
    karo_text::env::unset("KARO_PAGE_SESSION");
}

// The gate is asked of the check's own tasks, each member of a bundle; the mark's form is asked only where nothing names one, and a
// check it refuses is told to name its task.
// Asserts CHECKS_DECIDE_THEN_FREEZE.decided_first.
#[test]
fn the_gate_is_asked_of_the_checks_own_tasks_and_of_the_mark_only_where_none_is_named() {
    let root = coordinator_at("own-undecided");
    let none = json!({});
    let gate = |args: &[&str]| match args {
        ["plan", "decided", _] => Some("the mark's".to_owned()),
        ["plan", "decided", _, "449", "T2"] => Some("T2 waits".to_owned()),
        _ => None,
    };
    let ask = |description: &str| undecided(&input(description, "x", &none), &root, gate);
    assert_eq!(ask("449 T1: look"), None);
    assert_eq!(ask("449 T2: look").as_deref(), Some("T2 waits"));
    let unnamed = ask("a look").unwrap();
    assert!(unnamed.contains("names no task it serves"), "{unnamed}");
    let told = unnamed.contains("is judged: the mark's\nServing another task?");
    assert!(told, "{unnamed}");
    assert_eq!(
        undecided(&input("a look", "x", &none), &root, |_| None),
        None
    );
}

// Only code 1 with something said is the gate's refusal: a gate not built, or one that refuses in silence, holds nothing.
// Asserts CHECKS_DECIDE_THEN_FREEZE.decided_first.
#[test]
fn only_a_spoken_code_one_refuses() {
    assert_eq!(
        refusal(&says(1, " no verdict\n")).as_deref(),
        Some("no verdict")
    );
    for said in [
        says(1, " \n"),
        says(0, "words"),
        says(karo_os::tool::UNBUILT, "not built"),
    ] {
        assert_eq!(refusal(&said), None);
    }
}
