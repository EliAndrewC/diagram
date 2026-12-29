use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use super::{
    dumps, engine_key, gate_green, log_bypass, now, pairing_file, record_dispatch, record_round,
    round_number, wall, write_pairing,
};

use karo_os::testkit::{launcher, program, says};

fn clone(tag: &str) -> karo_os::tempdir::TempDir {
    let d = karo_os::tempdir::TempDir::new(&format!("guard-state-{tag}"));
    std::fs::create_dir_all(d.join(".git")).unwrap();
    d
}

// The gate launcher of `c` answers the engine key `key` in this thread, exit 1 with it where it is empty, and any other question exit 0.
fn key_is(c: &Path, key: &'static str) {
    let script = c.join("scripts/gates/karo-gate.sh");
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    std::fs::write(&script, "").unwrap();
    launcher(&script, move |words| match words {
        ["delta", "key", "worktree"] => says(i32::from(key.is_empty()), key),
        _ => says(0, ""),
    });
}

fn read(p: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
}

#[test]
fn json_is_written_as_pythons_indent_writes_it() {
    let v = json!({"b": [1, {}], "a": "x"});
    assert_eq!(
        dumps(&v, 2),
        "{\n  \"b\": [\n    1,\n    {}\n  ],\n  \"a\": \"x\"\n}"
    );
    assert_eq!(dumps(&json!({"k": []}), 1), "{\n \"k\": []\n}");
}

#[test]
fn the_pairing_state_keeps_its_other_fields() {
    let c = clone("pairing");
    std::fs::write(pairing_file(&c), "not json").unwrap();
    write_pairing(&c, "gate_key", "k1");
    write_pairing(&c, "review_dispatch_key", "k2");
    assert_eq!(
        read(&pairing_file(&c)),
        json!({"gate_key": "k1", "review_dispatch_key": "k2"})
    );
}

#[test]
fn the_clock_is_seamed_only_in_a_temporary_tree() {
    // the test thread's own environment: set in the process's, the clock would race every pair test under `/tmp`
    karo_text::env::set("PAIR_NOW", "1234");
    assert_eq!(now(Path::new("/tmp/x")), 1234);
    assert_eq!(now(Path::new("/a/test-b")), 1234);
    assert!(now(Path::new("/home/c")) > 1_700_000_000);
    karo_text::env::set("PAIR_NOW", "not a number");
    assert!(now(Path::new("/tmp/x")) > 1_700_000_000);
    karo_text::env::unset("PAIR_NOW");
    assert!(wall() > 1_700_000_000);
}

// Asserts REVIEW_ONE_UNIT_PER_DISPATCH.span_recorded.
#[test]
fn the_last_owed_dispatch_says_whether_they_went_out_together() {
    let c = clone("dispatch");
    let owed = ["m1".to_owned(), "m2".to_owned()];
    assert_eq!(record_dispatch(&c, "m1", "k", 100, &owed), "");
    assert_eq!(record_dispatch(&c, "m2", "k", 130, &owed), "parallel 30");
    assert_eq!(record_dispatch(&c, "m2", "k", 140, &owed), "");
    assert_eq!(record_dispatch(&c, "m1", "k2", 100, &owed), "");
    assert_eq!(
        record_dispatch(&c, "m2", "k2", 300, &owed),
        "serialized 200"
    );
    assert_eq!(record_dispatch(&c, "m1", "k", 0, &[]), "");
    assert_eq!(
        read(&pairing_file(&c))["dispatched"]["m1"],
        json!({"key": "k", "at": 0})
    );
}

#[test]
fn rounds_count_each_new_key_once_since_the_tasks_landed() {
    let c = clone("rounds");
    assert_eq!(round_number(&c, "u", "k1"), 1);
    record_round(&c, "u", "k1", 50);
    record_round(&c, "u", "k1", 60);
    assert_eq!(round_number(&c, "u", "k1"), 1);
    assert_eq!(round_number(&c, "u", "k2"), 2);
    std::fs::create_dir_all(c.join(".tooling")).unwrap();
    std::fs::write(
        c.join(".tooling/feature.json"),
        r#"{"feature_directory": "specs/open/features/1-x"}"#,
    )
    .unwrap();
    record_round(&c, "u", "k3", 70);
    let d = read(&c.join(".git/review-rounds.json"));
    assert_eq!(
        (
            d["none"]["u"].clone(),
            d["specs/open/features/1-x"]["u"].clone()
        ),
        (json!(["k1@50"]), json!(["k3@70"]))
    );
    std::fs::write(
        c.join(".git/review-rounds.json"),
        r#"{"specs/open/features/1-x": {"u": ["old", "k3@70"]}}"#,
    )
    .unwrap();
    assert_eq!(round_number(&c, "u", "k4"), 3);
}

#[test]
fn a_bypass_is_logged_only_where_the_tree_has_a_git_directory() {
    let bare = karo_os::tempdir::TempDir::new("guard-state-bypass-bare");
    let at = UNIX_EPOCH + Duration::from_secs(1_794_112_496);
    log_bypass(&bare, "why", "what", at);
    assert!(!bare.join(".git").exists() && !bare.join("dev").exists());
    let c = clone("bypass");
    log_bypass(&c, "named in the dispatch", "review alone", at);
    assert!(!c.join("dev/bypass-log").exists());
    let month = karo_records::records::log_dir(&c, "bypass-log").join("2026-11");
    let files: Vec<_> = std::fs::read_dir(&month)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.file_name().into_string().unwrap())
        .collect();
    assert_eq!(files.len(), 1);
    assert!(
        files[0].starts_with("20261108T043456Z-")
            && files[0].len() == "20261108T043456Z-123456.json".len()
    );
    let rec = read(&month.join(&files[0]));
    assert_eq!(
        rec,
        json!({"utc": "20261108T043456Z", "guard": "pair-hooks", "what": "review alone", "reason": "named in the dispatch"})
    );
    std::fs::remove_dir_all(&month).unwrap();
    std::fs::write(&month, "a file where the month folder goes").unwrap();
    log_bypass(&c, "why", "what", at);
}

// Catches a kept key that an engine edit does not move: `.git/pairing-key` was reused while no `.py` was newer, and of the engine none is
// Python, so the main checkout's stood from 2026-12-02 to 2026-12-26 (S1176).
#[test]
fn the_engine_key_is_asked_each_time_and_never_kept() {
    let c = clone("key");
    assert_eq!(engine_key(&c), "", "no launcher to ask");
    std::fs::write(c.join(".git/pairing-key"), "kept").unwrap();
    key_is(&c, "first\n");
    assert_eq!(engine_key(&c), "first");
    key_is(&c, "second\n");
    assert_eq!(engine_key(&c), "second");
    key_is(&c, "");
    assert_eq!(engine_key(&c), "");
}

// Asserts REVIEW_ON_GREEN_GATE.green_first.
#[test]
fn a_green_gate_is_the_stamp_else_the_recorded_key() {
    let c = clone("green");
    assert!(!gate_green(&c, ""));
    std::fs::write(
        c.join(".git/verification-state.json"),
        r#"{"engine_key": "k"}"#,
    )
    .unwrap();
    assert!(gate_green(&c, "k") && !gate_green(&c, "other"));
    std::fs::create_dir_all(c.join("scripts/gates")).unwrap();
    let script = c.join("scripts/gates/karo-gate.sh");
    std::fs::write(&script, "").unwrap();
    launcher(&script, |words| {
        says(i32::from(words != ["stamp", "--fresh", "diagram"]), "")
    });
    assert!(gate_green(&c, "other"));
}

// In a linked worktree of the clone, whose `.git` is a file, the dispatches, the rounds and the review tree's snapshots are in the
// clone's common git directory, where the reviews crate reads them. The verification record is of the tree's own
// files, so it is in its own git directory and the clone's is never read for it.
#[test]
fn in_a_linked_worktree_review_state_is_the_clones_and_the_trees_keys_are_its_own() {
    let d = clone("linked");
    let (main, tree) = karo_os::testkit::held_linked_worktree(&d);
    let own = karo_event_log::guards::event_log_hooks::own_git_dir(&tree);
    assert_eq!(pairing_file(&tree), main.join(".git/pairing-state.json"));
    assert_eq!(record_dispatch(&tree, "m1", "k", 5, &[]), "");
    assert_eq!(
        read(&pairing_file(&main))["dispatched"]["m1"]["key"],
        json!("k")
    );
    record_round(&tree, "u", "k1", 50);
    assert_eq!(round_number(&main, "u", "k2"), 2);
    let snap = main.join(".git/review-snapshot/m1");
    std::fs::create_dir_all(&snap).unwrap();
    std::fs::write(snap.join("tree.json"), r#"{"commit": "c", "key": "SK"}"#).unwrap();
    assert_eq!(super::snapshot_key(&tree, "m1").as_deref(), Some("SK"));
    std::fs::write(
        own.join("verification-state.json"),
        r#"{"engine_key": "t"}"#,
    )
    .unwrap();
    std::fs::write(
        main.join(".git/verification-state.json"),
        r#"{"engine_key": "c"}"#,
    )
    .unwrap();
    assert!(gate_green(&tree, "t") && !gate_green(&tree, "c"));
}

// The stamp's question is spared the launcher's walk of the sources once an earlier gate call of this process has succeeded, which
// proves that the launcher let that binary run.
#[test]
fn the_stamp_rides_an_earlier_fresh_gate_call() {
    let c = clone("fresh");
    karo_text::env::set("KARO_GATE_TARGET", "/t504-target");
    std::fs::create_dir_all(c.join("scripts/gates")).unwrap();
    let launcher = c.join("scripts/gates/karo-gate.sh");
    std::fs::write(
        &launcher,
        "[ \"$1\" = warm ] || [ \"$*,${KARO_GATE_FRESH:-}\" = \"stamp --fresh diagram,/t504-target/tool/karo-gate\" ]\n",
    )
    .unwrap();
    assert!(!gate_green(&c, "k"));
    assert!(karo_os::tool::ask_gate(&c, &launcher, &["warm"], "").ok());
    assert!(gate_green(&c, "k"));
}

// Catches the rounds of a standalone task counted on past the last standalone task finished, or set back by one filed.
#[test]
fn a_finished_standalone_task_sets_the_rounds_back_and_a_filed_one_does_not() {
    let dir = karo_os::tempdir::TempDir::new("guard-state-rounds-standalone");
    let git = |args: &[&str]| {
        let mut all = vec!["-C", dir.to_str().unwrap()];
        all.extend(["-c", "user.name=t", "-c", "user.email=t@t"]);
        all.extend(args);
        assert!(karo_os::tool::ask(&dir, "git", &all, "").ok(), "{args:?}");
    };
    let file = |rel: &str, text: &str| {
        let at = dir.join(rel);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    };
    git(&["init", "-q", "-b", "main"]);
    let home = "specs/open/standalone-tasks";
    let pointer = json!({ "feature_directory": home }).to_string();
    file(".tooling/feature.json", &pointer);
    let rounds = json!({home: {"u": ["old@50", "new@99999999999"]}}).to_string();
    file(".git/review-rounds.json", &rounds);
    file(&format!("{home}/S1.md"), "---\nid: S1\ntitle: a\n---\n");
    let commit = |subject: &str| {
        git(&["add", "specs"]);
        git(&["commit", "-qm", subject]);
        git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    };
    commit("filed");
    assert_eq!(round_number(&dir, "u", "next"), 3);
    file(
        "specs/closed/standalone-tasks/S1.md",
        "---\nid: S1\ntitle: a\n---\n",
    );
    std::fs::remove_file(dir.join(home).join("S1.md")).unwrap();
    commit("S1 finished");
    assert_eq!(round_number(&dir, "u", "next"), 2);
}

// Catches the rounds counted on past a landing where the pointer was kept from before its feature's directory moved: the landing is
// looked for where the feature stands now, the rounds under the pointer's own words.
#[test]
fn a_landing_sets_the_rounds_back_under_a_pointer_kept_from_before_the_move() {
    let dir = karo_os::tempdir::TempDir::new("guard-state-rounds-moved");
    let git = |args: &[&str]| {
        let mut all = vec!["-C", dir.to_str().unwrap()];
        all.extend(["-c", "user.name=t", "-c", "user.email=t@t"]);
        all.extend(args);
        assert!(karo_os::tool::ask(&dir, "git", &all, "").ok(), "{args:?}");
    };
    let file = |rel: &str, text: &str| {
        let at = dir.join(rel);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    };
    git(&["init", "-q", "-b", "main"]);
    file(
        ".tooling/feature.json",
        "{\"feature_directory\": \"specs/500-f\"}",
    );
    let rounds = json!({"specs/500-f": {"u": ["old@50", "new@99999999999"]}}).to_string();
    file(".git/review-rounds.json", &rounds);
    file("specs/open/features/500-f/tasks.md", "x");
    git(&["add", "specs"]);
    git(&["commit", "-qm", "landed"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    assert_eq!(round_number(&dir, "u", "next"), 2);
}

// Catches a work tree of a project with no launcher of its own that reads as never green and has no engine key, or is answered for the
// project's main checkout.
// Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
#[test]
fn a_tree_with_no_launcher_is_answered_for_by_the_running_build() {
    let c = clone("kept");
    let gates = c.join("scripts/gates");
    std::fs::create_dir_all(&gates).unwrap();
    std::fs::write(
        gates.join("karo-gate.sh"),
        "echo KEY; [ \"$KARO_PROJECT_TREE\" = \"$PWD\" ]\n",
    )
    .unwrap();
    karo_os::testkit::tools_elsewhere(&c, &c.join("kept"));
    assert_eq!(engine_key(&c), "KEY");
    assert!(gate_green(&c, "KEY") && super::stamp_fresh(&c));
}
