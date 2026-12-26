// The carry record, the switch, the known drifts and the push's verdict at `report` and at `clean`.

use std::path::Path;

use serde_json::{json, Value};

use super::{
    carry, claims_mode, every_unit_gone, file_into, file_keys, filed, files_into, key_of, open_ids,
    recorded_known, rows, spec_glob, target, tasks, touches_engine,
};
use crate::claims::tests::{claims, commit_as_origin, fixture};
use crate::record::testkit::{git, put};

fn feature(root: &Path) {
    put(root, "specs/open/features/405-claims/tasks.md", "# Tasks\n\n- [ ] T01 fix `reach` [lands-open]\n- [x] T02 done\n- [ ] T03 open one\n\n- [ ] GM review (make gm-reviewed F=405) [lands-open]\n");
    put(
        root,
        "specs/open/features/405-claims/arbiter.jsonl",
        "{\"trigger\": \"ask:x\"}\nnot json\n",
    );
    put(
        root,
        "specs/open/features/406-other/tasks.md",
        "- [x] T01 done\n",
    );
    put(
        root,
        ".tooling/feature.json",
        "{\"feature_directory\": \"specs/open/features/406-other\"}",
    );
}

// The carry of `keys` named for `feature` and `task`, as `make claims-carry` asks it: where it files, then the filing.
fn carry_to(
    root: &Path,
    feature: &str,
    task: &str,
    keys: &[String],
    ruling: &str,
) -> Result<String, String> {
    let (d, task) = files_into(root, feature, task)??;
    carry(&d, &task, keys, ruling)
}

fn index_set(root: &Path, key: &str, row: Value) {
    let p = root.join("docs/generated/claims-index.json");
    let mut ix: Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    ix[key] = row;
    std::fs::write(p, ix.to_string()).unwrap();
}

#[test]
fn the_switch_and_the_record() {
    // Asserts RESEARCH_CLAIMS_CHECKED.switch_decides.
    let root = fixture("claims-carry-switch");
    assert_eq!(claims_mode(&root), "report");
    for (text, mode) in [
        ("{", "clean"),
        ("[]", "clean"),
        ("{}", "report"),
        ("{\"claims\": {}}", "report"),
        ("{\"claims\": 3}", "clean"),
        ("{\"claims\": {\"state\": \"clean\"}}", "clean"),
        ("{\"claims\": {\"state\": \"odd\"}}", "clean"),
        ("{\"claims\": {\"state\": \"report\"}}", "report"),
    ] {
        put(&root, "docs/settings/switches.json", text);
        assert_eq!(claims_mode(&root), mode, "{text}");
    }
    feature(&root);
    let d = root.join("specs/open/features/405-claims");
    assert_eq!(open_ids(&d).unwrap().len(), 2);
    // a tasks.md rolled over into parts is read whole: a box in its part is open as one in tasks.md
    {
        use l7r_records::features::archive::tasks_parts::{END, MARK};
        put(
            &root,
            "specs/open/features/9407-parts/tasks.md",
            &format!("# Tasks\n\n{MARK}\n- `tasks/01-t01.md`\n{END}\n- [ ] T02 filed since\n"),
        );
        put(
            &root,
            "specs/open/features/9407-parts/tasks/01-t01.md",
            "<!-- Part 1 -->\n\n- [ ] T01 moved\n",
        );
        let ids = open_ids(&root.join("specs/open/features/9407-parts")).unwrap();
        assert!(ids.contains("T01") && ids.contains("T02"), "{ids:?}");
    }
    assert!(rows(&d).unwrap().is_empty());
    put(
        &root,
        "specs/open/features/405-claims/claims-carried.jsonl",
        "{\"task\": \"T01\", \"keys\": [\"k\"]}\n\n",
    );
    assert_eq!(rows(&d).unwrap().len(), 1);
    put(
        &root,
        "specs/open/features/405-claims/claims-carried.jsonl",
        "{",
    );
    assert!(rows(&d).is_err());
    let text = std::fs::read_to_string(d.join("tasks.md")).unwrap();
    assert!(file_into(&text, "T01", &["a".into()], "me")
        .unwrap()
        .contains("- [ ] T01 fix `reach`; carried by me: a [lands-open]"));
    assert!(file_into(&text, "T03", &["a".into()], "me")
        .unwrap()
        .contains("- [ ] T03 open one; carried by me: a\n"));
    assert!(file_into(&text, "T02", &["a".into()], "me")
        .unwrap_err()
        .contains("T02 is ticked"));
    assert_eq!(
        file_into(&text, "T09", &["a".into()], "me").unwrap_err(),
        "no task T09 in tasks.md"
    );
    assert_eq!(key_of("DRIFTED        a::b#c - note - more"), "a::b#c");
    assert_eq!(key_of("DRIFTED        a::b#c -"), "a::b#c -");
    assert_eq!(spec_glob(&root, "405", None), vec![d.clone()]);
    assert!(spec_glob(&root, "407", Some("tasks.md")).is_empty());
    assert!(recorded_known(&root).unwrap().is_empty());
}

// The carry's tree: the claims feature and the active one committed as `origin/main`. Each test of it builds its own, to keep
// each under the tenth of a second a test may take.
fn filing(tag: &str) -> l7r_os::tempdir::TempDir {
    let root = fixture(tag);
    feature(&root);
    commit_as_origin(&root, "features");
    root
}

// [`filing`] with the switch at `clean`.
fn filing_clean(tag: &str) -> l7r_os::tempdir::TempDir {
    let root = filing(tag);
    put(
        &root,
        "docs/settings/switches.json",
        "{\"claims\": {\"state\": \"clean\"}}",
    );
    root
}

#[test]
fn a_carry_is_filed_only_where_the_switch_and_the_delta_allow() {
    // Asserts RESEARCH_CLAIMS_CHECKED.carried_filed.
    let root = filing("claims-carry-file");
    assert!(carry_to(&root, "405", "", &["k".into()], "")
        .unwrap_err()
        .contains("the claims switch is at report"));
    put(
        &root,
        "docs/settings/switches.json",
        "{\"claims\": {\"state\": \"clean\"}}",
    );
    assert!(!touches_engine(&root));
    assert!(carry_to(&root, "405", "", &["k".into()], "ask:none")
        .unwrap_err()
        .contains("RULING=ask:none is no trigger ruled on in 405-claims"));
    assert_eq!(
        carry_to(&root, "405", "", &[], "ask:x").unwrap(),
        "claims-carry: no carried finding is unfiled"
    );
    assert!(carry_to(&root, "405", "T03", &["k".into()], "ask:x")
        .unwrap()
        .contains("1 finding(s) filed into 405-claims T03"));
    let text =
        std::fs::read_to_string(root.join("specs/open/features/405-claims/tasks.md")).unwrap();
    assert!(text.contains("T03 open one; carried by the round arbiter's ruling ask:x: k"));
    assert!(std::fs::read_to_string(
        root.join("specs/open/features/405-claims/claims-carried.jsonl")
    )
    .unwrap()
    .contains("\"ruling\": \"ask:x\""));
    // a task archived in tasks-done.md is ticked, and its id is taken
    put(
        &root,
        "specs/open/features/405-claims/tasks-done.md",
        "- [x] T04 archived\n",
    );
    assert!(carry_to(&root, "405", "T04", &["k".into()], "ask:x")
        .unwrap_err()
        .contains("T04 is ticked"));
    assert!(carry_to(&root, "405", "", &["k2".into()], "")
        .unwrap()
        .contains("filed into 405-claims T05"));
    // the finding stands in a file of its own, no line written, and its id is the next one's to pass
    let own =
        std::fs::read_to_string(root.join("specs/open/features/405-claims/tasks/F405.T05.md"))
            .unwrap();
    assert!(own.contains("re-check each: k2 [lands-open]\n"), "{own}");
    assert!(carry_to(&root, "406", "", &["k3".into()], "")
        .unwrap()
        .contains("filed into 405-claims T06; commit tasks/F405.T06.md and claims-carried.jsonl"));
    assert!(carry_to(&root, "999", "", &["k".into()], "").unwrap_err().contains("filed only into the claims feature's - this delta holds no engine code (405-claims), not 999"));
}

#[test]
fn a_delta_with_engine_code_files_into_the_active_feature() {
    // Asserts RESEARCH_CLAIMS_CHECKED.carried_filed.
    let root = filing_clean("claims-carry-engine");
    put(&root, "rust/phases/src/new.rs", "pub fn x() {}\n");
    assert!(touches_engine(&root));
    assert!(carry_to(&root, "405", "", &["k".into()], "")
        .unwrap_err()
        .contains("filed only into the active task's (406-other), not 405"));
    put(
        &root,
        "specs/open/features/406-other/tasks.md",
        "- [ ] T01 open\n",
    );
    assert!(carry_to(&root, "406", "", &["k".into()], "")
        .unwrap()
        .contains("filed into 406-other T02"));
}

// A module moved out of the engine is a change of the engine, though its new path is none of it.
#[test]
fn a_module_moved_out_of_the_engine_is_engine_code() {
    let root = crate::claims::tests::fixture_with("claims-carry-moved", &|r| {
        put(r, "rust/phases/src/m.rs", "pub const GAP: u32 = 12;\n");
    });
    commit_as_origin(&root, "a module");
    std::fs::create_dir_all(root.join("docs")).unwrap();
    git(&root, &["mv", "rust/phases/src/m.rs", "docs/m.rs"]);
    assert!(touches_engine(&root));
}

#[test]
fn a_comment_or_an_added_module_is_engine_code_and_a_python_file_is_not() {
    // Asserts RESEARCH_CLAIMS_CHECKED.carried_filed.
    // a Rust module in the merge base's first commit; a `.py` file is no engine code
    let root = crate::claims::tests::fixture_with("claims-carry-module", &|r| {
        put(r, "rust/phases/src/m.rs", "pub const GAP: u32 = 12;\n");
    });
    feature(&root);
    commit_as_origin(&root, "features");
    put(
        &root,
        "docs/settings/switches.json",
        "{\"claims\": {\"state\": \"clean\"}}",
    );
    assert!(!touches_engine(&root));
    put(&root, "l7r/diagram/added.py", "x = 1\n");
    assert!(!touches_engine(&root));
    std::fs::remove_file(root.join("l7r/diagram/added.py")).unwrap();
    // a comment alone is engine code: the delta is judged by its paths, not by what changed in them
    put(
        &root,
        "rust/phases/src/m.rs",
        "pub const GAP: u32 = 12; // a comment\n",
    );
    assert!(touches_engine(&root));
    put(&root, "rust/phases/src/m.rs", "pub const GAP: u32 = 12;\n");
    put(&root, "rust/phases/src/added.rs", "pub fn x() {}\n");
    assert!(touches_engine(&root));
    put(&root, ".tooling/feature.json", "{}");
    std::fs::remove_file(root.join("rust/phases/src/added.rs")).unwrap();
    put(&root, "rust/phases/src/new.rs", "pub fn x() {}\n");
    assert!(carry_to(&root, "405", "", &["k".into()], "")
        .unwrap_err()
        .contains("(none: `make task-start F=<n> T=<Txx>` first), not 405"));
}

// The push's test stands in parts, since every step on one tree took several times the tenth of a second a test may take: each
// part below builds the tree its steps read - the claims recorded on `origin/main` and `reach` renamed for its task, the two
// findings recorded, the switch thrown, the GM's queue and box written - and asks its own steps of it.

const REACH: &str = "rust/phases/src/lib.rs::reach#reach";
const GAP: &str = "rust/phases/src/lib.rs::GAP#gap";
// The GM's queue row `make claims-known` writes for `reach`, its `utc` a fixed one.
const KNOWN_ROW: &str = "{\"kind\": \"known-drift\", \"claim\": \"rust/phases/src/lib.rs::reach#reach\", \"task\": \"T01\", \"finding\": \"DRIFTED        rust/phases/src/lib.rs::reach#reach - departs; fix: code\", \"utc\": \"2026-11-17T00:00:00Z\"}\n";
// The claims feature's tasks as `make claims-known` leaves them: the GM's box added.
const KNOWN_TASKS: &str = "# Tasks\n\n- [ ] T01 fix `reach` [lands-open]\n- [x] T02 done\n- [ ] T03 open one\n- [ ] GM review (make gm-reviewed F=405) [lands-open]\n      research: rendering\n      verify: the GM reviewed every row (make gm-review lists them)\n";

// Every claim recorded on `origin/main`, then `reach` named for the claims feature's T01 in a commit of its own.
fn pushed(tag: &str) -> l7r_os::tempdir::TempDir {
    pushed_naming(tag, "feature 405 T01")
}

// [`pushed`] with `task` named in that task's place.
fn pushed_naming(tag: &str, task: &str) -> l7r_os::tempdir::TempDir {
    let root = crate::claims::tests::fixture(tag);
    feature(&root);
    // the recording written as `record_all` writes it, pinned by `the_recorded_rust_units_are_what_record_all_writes`: a real
    // bundle and record would take half of each test's time
    crate::claims::tests::write_recorded(&root, "{}", "{}");
    commit_as_origin(&root, "recorded");
    let lib = std::fs::read_to_string(root.join("rust/phases/src/lib.rs")).unwrap();
    std::fs::write(
        root.join("rust/phases/src/lib.rs"),
        lib.replace("within GAP", &format!("within GAP ({task})")),
    )
    .unwrap();
    git(&root, &["commit", "-qam", "named its task"]);
    root
}

// [`pushed`] with `reach` checked DRIFTED and `GAP` recorded a DRIFTED finding outside the change.
fn drifted(tag: &str) -> l7r_os::tempdir::TempDir {
    drifted_naming(tag, "feature 405 T01")
}

// [`drifted`] with `task` named in the claims feature's task's place.
fn drifted_naming(tag: &str, task: &str) -> l7r_os::tempdir::TempDir {
    let root = pushed_naming(tag, task);
    let o = root.join("b").to_string_lossy().into_owned();
    claims(&root, &["bundle", "--units", REACH, "--out", &o]);
    let r = root.join("r.txt");
    std::fs::write(&r, format!("VERDICT {REACH} DRIFTED - departs; fix: code [§]\nVERDICT {GAP} DRIFTED - [outside the change] a carry; fix: code [§]\n")).unwrap();
    claims(
        &root,
        &["record", "--bundle", &o, "--reply", &r.to_string_lossy()],
    );
    let ix: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("docs/generated/claims-index.json")).unwrap(),
    )
    .unwrap();
    let mut row = ix[GAP].clone();
    row["verdict"] = json!("DRIFTED");
    row["outside"] = json!(true);
    row["note"] = json!("a carry");
    index_set(&root, GAP, row);
    root
}

// [`drifted`] with the switch at `clean`.
fn at_clean(tag: &str) -> l7r_os::tempdir::TempDir {
    let root = drifted(tag);
    put(
        &root,
        "docs/settings/switches.json",
        "{\"claims\": {\"state\": \"clean\"}}",
    );
    root
}

// [`at_clean`] with the known drift recorded for the GM, as `make claims-known` records it.
fn known_recorded(tag: &str) -> l7r_os::tempdir::TempDir {
    let root = at_clean(tag);
    put(
        &root,
        "specs/open/features/405-claims/tasks.md",
        KNOWN_TASKS,
    );
    put(
        &root,
        "specs/open/features/405-claims/gm-review.jsonl",
        KNOWN_ROW,
    );
    root
}

// The refusal at `report`, and at `clean` that of a feature the finding does not go into, are said without a claim read: the source
// here is no text, which a reading fails on, as the ask of the right feature does. What this would catch: a landing's batch reading
// every claim of the tree once for each feature it asks.
#[test]
fn a_refused_carry_reads_no_claim() {
    let root = pushed("claims-carry-unread");
    std::fs::write(root.join("rust/phases/src/lib.rs"), [0xff, 0xfe]).unwrap();
    let ask = |state: &str, feature: &str| {
        let set = format!("{{\"claims\": {{\"state\": \"{state}\"}}}}");
        put(&root, "docs/settings/switches.json", &set);
        claims(&root, &["carry", "--feature", feature])
    };
    let refused = |state: &str, said: &str| {
        let got = ask(state, "405");
        assert_eq!(got.code, 2, "{}", got.stderr);
        assert!(got.stderr.contains(said), "{}", got.stderr);
    };
    refused("report", "claims-carry: the claims switch is at report");
    refused("clean", "filed only into the active task's (406-other)");
    let read = ask("clean", "406");
    assert!(!read.stderr.contains("filed only"), "{}", read.stderr);
    assert_ne!(read.code, 0, "{}", read.stdout);
}

#[test]
fn the_push_reads_carries_known_drifts_and_open_findings() {
    let root = pushed("claims-carry-gate");
    let got = claims(&root, &["gate"]);
    assert_eq!(got.code, 1);
    assert!(got
        .stdout
        .contains("claims-gate: REFUSED owed (code changed): rust/phases/src/lib.rs::reach#reach"),);
}

#[test]
fn a_drift_the_change_names_is_known_and_one_outside_it_a_carry() {
    // Asserts RESEARCH_CLAIMS_CHECKED.known_drift_recorded.
    // Asserts RESEARCH_CLAIMS_CHECKED.carried_filed.
    let root = drifted("claims-carry-gate-drifted");
    let got = claims(&root, &["gate"]);
    assert_eq!(got.code, 0, "{}", got.stdout);
    assert!(got.stdout.contains("claims-gate: carry: DRIFTED        rust/phases/src/lib.rs::GAP#gap - a carry - a finding on code the change left unchanged: file it with `make claims-carry F=406`"), "{}", got.stdout);
    assert!(got.stdout.contains("claims-gate: known: DRIFTED        rust/phases/src/lib.rs::reach#reach - departs; fix: code - a known drift (405 T01) to record with its task"), "{}", got.stdout);
}

// Catches a drift whose text names a standalone task held as unknown, or its row written where no reader of the queue looks.
// Asserts RESEARCH_CLAIMS_CHECKED.known_drift_recorded.
#[test]
fn a_drift_that_names_a_standalone_task_is_known_and_recorded() {
    let root = drifted_naming("claims-carry-gate-standalone", "standalone S2");
    put(
        &root,
        "docs/settings/switches.json",
        "{\"claims\": {\"state\": \"clean\"}}",
    );
    let own = "---\nid: S2\ntitle: fix `reach`\ntype: Lane\n---\n\nWhy.\n";
    put(&root, "specs/open/standalone-tasks/S2.md", own);
    let got = claims(&root, &["known"]);
    assert_eq!(
        got.stdout,
        "claims-known: recorded standalone-tasks S2: rust/phases/src/lib.rs::reach#reach\n",
    );
    assert!(recorded_known(&root).unwrap().contains(REACH));
}

#[test]
fn at_report_a_known_drift_is_not_recorded_for_the_gm() {
    // Asserts RESEARCH_CLAIMS_CHECKED.switch_decides.
    let root = drifted("claims-carry-gate-report");
    let got = claims(&root, &["known"]);
    assert_eq!(got.stdout, "claims-known: no known drift is unrecorded\n");
}

#[test]
fn at_clean_a_known_drift_unrecorded_is_refused() {
    // Asserts RESEARCH_CLAIMS_CHECKED.known_drift_recorded.
    let root = at_clean("claims-carry-gate-clean");
    let got = claims(&root, &["gate"]);
    assert!(got.stdout.contains("claims-gate: REFUSED known: DRIFTED        rust/phases/src/lib.rs::reach#reach - departs; fix: code - a known drift (405 T01) to record with its task"), "{}", got.stdout);
}

#[test]
fn at_clean_the_known_drift_is_recorded_with_its_task() {
    // Asserts RESEARCH_CLAIMS_CHECKED.known_drift_recorded.
    let root = at_clean("claims-carry-gate-known");
    // T01 is a line of a shared tasks.md, so its row stands in a file named by it, and no box is opened for the GM
    let tasks =
        "# Tasks\n\n- [ ] T01 fix `reach` [lands-open]\n- [x] T02 done\n- [ ] T03 open one\n\n\n";
    put(&root, "specs/open/features/405-claims/tasks.md", tasks);
    let got = claims(&root, &["known"]);
    assert_eq!(
        got.stdout,
        "claims-known: recorded 405-claims T01: rust/phases/src/lib.rs::reach#reach\n",
    );
    assert!(recorded_known(&root).unwrap().contains(REACH));
    let written =
        std::fs::read_to_string(root.join("specs/open/features/405-claims/rulings/T01.jsonl"))
            .unwrap();
    let utc = written.rsplit("\"utc\": \"").next().unwrap();
    assert_eq!(
        written.replace(utc, "<utc>\"}\n"),
        "{\"kind\": \"known-drift\", \"claim\": \"rust/phases/src/lib.rs::reach#reach\", \"task\": \"T01\", \"finding\": \"DRIFTED        rust/phases/src/lib.rs::reach#reach - departs; fix: code\", \"utc\": \"<utc>\"}\n"
    );
    assert_eq!(
        std::fs::read_to_string(root.join("specs/open/features/405-claims/tasks.md")).unwrap(),
        tasks
    );
}

#[test]
fn an_unwritable_queue_fails_the_known() {
    let root = known_recorded("claims-carry-gate-queue");
    // a file stands where the rulings' folder goes: the command fails, naming the place
    std::fs::remove_file(root.join("specs/open/features/405-claims/gm-review.jsonl")).unwrap();
    put(&root, "specs/open/features/405-claims/rulings", "");
    let got = claims(&root, &["known"]);
    let said = format!("{}{}", got.stdout, got.stderr);
    let failed = got.code != 0 && said.contains("rulings/T01.jsonl");
    assert!(failed, "{said}");
}

#[test]
fn a_known_drift_recorded_is_pre_existing() {
    // Asserts RESEARCH_CLAIMS_CHECKED.known_drift_recorded.
    let root = known_recorded("claims-carry-gate-pre");
    let got = claims(&root, &["gate"]);
    assert!(got
        .stdout
        .contains("claims-gate: pre-existing: known drift (405 T01): DRIFTED"),);
}

#[test]
fn a_carry_is_filed_into_the_active_feature_only() {
    // Asserts RESEARCH_CLAIMS_CHECKED.carried_filed.
    let root = known_recorded("claims-carry-gate-carry");
    let got = claims(&root, &["carry", "--feature", "405"]);
    assert!(got
        .stderr
        .contains("filed only into the active task's (406-other), not 405"),);
}

// The active feature with a task three and the round arbiter's trigger.
fn active(root: &Path) {
    put(
        root,
        "specs/open/features/406-other/tasks.md",
        "- [ ] T01 open\n- [ ] T03 three\n",
    );
    put(
        root,
        "specs/open/features/406-other/arbiter.jsonl",
        "{\"trigger\": \"ask:x\"}\n",
    );
}

#[test]
fn a_carry_files_the_finding_outside_the_change_into_a_task_of_its_own() {
    // Asserts RESEARCH_CLAIMS_CHECKED.carried_filed.
    let root = known_recorded("claims-carry-gate-filed");
    active(&root);
    let got = claims(&root, &["carry", "--feature", "406"]);
    assert!(got.stdout.contains("1 finding(s) filed into 406-other T04"),);
    // the task the next test starts from, written by the carry itself
    let own = std::fs::read_to_string(root.join(CARRIED_FILE)).unwrap();
    assert_eq!(own, CARRIED_TASK);
    let rows =
        std::fs::read_to_string(root.join("specs/open/features/406-other/claims-carried.jsonl"))
            .unwrap();
    assert!(rows.starts_with(&CARRIED_ROW[..CARRIED_ROW.find("\"utc\"").unwrap()]));
}

// The carried task's file and its row as the carry above writes them, the row's `utc` a fixed one.
const CARRIED_FILE: &str = "specs/open/features/406-other/tasks/F406.T04.md";
const CARRIED_TASK: &str = "---\nid: F406.T04\ntitle: Carried by the claims gate (385 FR-013): findings on code the change left unchanged - fix the code or the claim and re-check each: rust/phases/src/lib.rs::GAP#gap [lands-open]\ntype: Map\nresearch: rendering\n---\n\n";
const CARRIED_ROW: &str = "{\"task\": \"T04\", \"keys\": [\"rust/phases/src/lib.rs::GAP#gap\"], \"utc\": \"2026-11-17T00:00:00Z\"}\n";

#[test]
fn a_carried_finding_is_named_with_its_task_and_stays_open() {
    // Asserts RESEARCH_CLAIMS_CHECKED.carried_filed.
    let root = known_recorded("claims-carry-gate-carried");
    active(&root);
    put(&root, CARRIED_FILE, CARRIED_TASK);
    put(
        &root,
        "specs/open/features/406-other/claims-carried.jsonl",
        CARRIED_ROW,
    );
    let got = claims(&root, &["gate"]);
    assert!(
        got.stdout
            .contains("claims-gate: carried (406-other T04): DRIFTED")
            && got
                .stdout
                .contains("REFUSED open (DRIFTED): rust/phases/src/lib.rs::GAP#gap - a carry"),
    );
}

// A ruling's carry files the keys it is given. The recorded drifts pass over a line that is no JSON, and fail on one that is JSON
// but no object.
#[test]
fn a_ruling_s_carry_needs_its_keys_and_the_recorded_drifts_read_as_python_read_them() {
    let root = filing_clean("claims-carry-ruling");
    put(
        &root,
        "specs/open/features/406-other/tasks.md",
        "- [ ] T01 open\n- [ ] T03 three\n",
    );
    put(
        &root,
        "specs/open/features/406-other/arbiter.jsonl",
        "{\"trigger\": \"ask:x\"}\n",
    );
    let lib = std::fs::read_to_string(root.join("rust/phases/src/lib.rs")).unwrap();
    std::fs::write(
        root.join("rust/phases/src/lib.rs"),
        lib.replace("within GAP", "within GAP (feature 405 T01)"),
    )
    .unwrap();
    let got = claims(&root, &["carry", "--feature", "406", "--keys", "a"]);
    assert_eq!((got.code, got.stderr.as_str()), (2, "claims-carry: KEYS= and RULING= go together: the findings a round-arbiter ruling carried, and that ruling's trigger\n"));
    let got = claims(
        &root,
        &[
            "carry",
            "--feature",
            "406",
            "--keys",
            "a; b",
            "--ruling",
            "ask:x",
            "--task",
            "T03",
        ],
    );
    assert!(got.stdout.contains("2 finding(s) filed into 406-other T03"),);
    put(
        &root,
        "specs/open/features/405-claims/gm-review.jsonl",
        "not json\n\n{\"kind\": \"known-drift\", \"claim\": 7}\n",
    );
    assert!(recorded_known(&root).unwrap().contains("7"));
    put(
        &root,
        "specs/open/features/405-claims/gm-review.jsonl",
        "3\n",
    );
    assert!(recorded_known(&root)
        .unwrap_err()
        .starts_with("AttributeError"));
}

#[test]
fn every_unit_the_base_held_is_gone() {
    let gone = every_unit_gone("rust/phases/src/lib.rs::reach");
    assert!(gone);
}

// A carry and a known drift a landing filed onto `staging` answer the gate beside the tree's own rows. Read from its own tree
// alone, the gate would give the landing that filed them its own `carry:` and `known:` refusals again.
#[test]
fn a_carry_and_a_known_drift_on_staging_answer_the_gate() {
    let root = filing("claims-carry-staged");
    let d = root.join("specs/open/features/405-claims");
    let open = |t: &str| super::filed(Some(&d)).unwrap().get(t).cloned();
    assert_eq!(open("on-staging"), None);
    // staging holds a carry into the open T03, a carry into the ticked T02, and a known drift, none of them in the tree
    put(&d, "claims-carried.jsonl", "{\"task\": \"T03\", \"keys\": [\"on-staging\"]}\n{\"task\": \"T02\", \"keys\": [\"ticked\"]}\n");
    put(
        &root,
        "specs/open/features/406-other/gm-review.jsonl",
        "{\"kind\": \"known-drift\", \"claim\": \"k#c\"}\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "filed onto staging"]);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    git(&root, &["reset", "-q", "--hard", "HEAD^"]);
    assert!(!d.join("claims-carried.jsonl").exists());
    assert_eq!(open("on-staging").as_deref(), Some("T03"));
    assert_eq!(open("ticked"), None);
    assert!(recorded_known(&root).unwrap().contains("k#c"));
    // the tree's own row stands beside staging's, and wins where both name a key
    put(
        &d,
        "claims-carried.jsonl",
        "{\"task\": \"T01\", \"keys\": [\"on-staging\", \"own\"]}\n",
    );
    assert_eq!(open("on-staging").as_deref(), Some("T01"));
    assert_eq!(open("own").as_deref(), Some("T01"));
}

// The landing's replay of a carry through `claims::carry_keys`: a new box where no task is named, its row in the carry record.
#[test]
fn carry_keys_files_a_new_box_and_its_row() {
    let root = filing("claims-carry-keys");
    let d = root.join("specs/open/features/405-claims");
    let said = crate::claims::carry_keys(&d, "", &["k#c".to_owned()], "").unwrap();
    assert!(said.contains("T04"), "{said}");
    assert_eq!(
        super::filed(Some(&d))
            .unwrap()
            .get("k#c")
            .map(String::as_str),
        Some("T04")
    );
}

// A carry naming a task the map of moved tasks holds, by its old feature and id, is filed under the task it moved to.
#[test]
fn a_carry_naming_a_moved_task_is_filed_under_its_new_reference() {
    let root = filing_clean("claims-carry-moved");
    put(
        &root,
        l7r_records::features::moved::MAP,
        "398 T9\t405 T03\t2026-12-17\n",
    );
    assert!(carry_to(&root, "398", "T9", &["k".into()], "ask:x")
        .unwrap()
        .contains("1 finding(s) filed into 405-claims T03"));
}

// A feature under `specs/closed/features/` and its known drifts are found as one directly under `specs/` is.
#[test]
fn a_feature_in_the_new_layout_is_globbed_and_its_known_drifts_read() {
    let root = fixture("carry-new-layout");
    let d = root.join("specs/closed/features/406-moved");
    put(
        &root,
        "specs/closed/features/406-moved/tasks.md",
        "- [ ] T01 x\n",
    );
    assert_eq!(spec_glob(&root, "406", None), vec![d.clone()]);
    assert_eq!(
        spec_glob(&root, "406", Some("tasks.md")),
        vec![d.join("tasks.md")]
    );
    put(
        &root,
        "specs/closed/features/406-moved/gm-review.jsonl",
        "{\"kind\": \"known-drift\", \"claim\": \"a::b#c\"}\n",
    );
    assert!(recorded_known(&root).unwrap().contains("a::b#c"));
}

// A finding carried into a task that is a file of its own goes into its title, where its line has it; a finished one takes none.
#[test]
fn a_finding_is_carried_into_a_task_s_own_file() {
    let root = fixture("claims-carry-own-file");
    let d = root.join("specs/open/features/405-claims");
    let own = |id: &str| format!("---\nid: F405.{id}\ntitle: fix it [lands-open]\n---\n\nWhy.\n");
    put(
        &root,
        "specs/open/features/405-claims/tasks/F405.T05.md",
        &own("T05"),
    );
    put(
        &root,
        "specs/open/features/405-claims/tasks/closed/F405.T06.md",
        &own("T06"),
    );
    put(
        &root,
        "specs/open/features/405-claims/tasks/F405.T07.md",
        "no header\n",
    );
    let said = file_keys(&d, "T05", &["a".into(), "b".into()], "").unwrap();
    assert!(said.contains("commit tasks/F405.T05.md and"), "{said}");
    let text = std::fs::read_to_string(d.join("tasks/F405.T05.md")).unwrap();
    let title = "title: fix it; carried by the claims gate (385 FR-013): a, b [lands-open]\n";
    assert!(text.contains(title), "{text}");
    assert_eq!(rows(&d).unwrap().len(), 1);
    let done = file_keys(&d, "T06", &["a".into()], "").unwrap_err();
    assert!(done.contains("T06 is ticked"), "{done}");
    let unread = file_keys(&d, "T07", &["a".into()], "").unwrap_err();
    assert!(unread.contains("its first line is not"), "{unread}");
}

// A new carry's task takes the id past every one the feature or a filing in another tree holds, in the standalone tasks' home as in a
// feature; a ruling is named in its title.
#[test]
fn a_new_carry_is_a_file_under_the_next_free_id() {
    let root = fixture("claims-carry-new-file");
    let d = root.join("specs/open/features/405-claims");
    put(
        &root,
        "specs/open/features/405-claims/tasks.md",
        "- [ ] T7 x\n",
    );
    let said = file_keys(&d, "", &["a".into(), "b".into()], "ask:r").unwrap();
    let named = "filed into 405-claims T08; commit tasks/F405.T08.md and";
    assert!(said.contains(named), "{said}");
    let text = std::fs::read_to_string(d.join("tasks/F405.T08.md")).unwrap();
    let title = "title: Carried by the round arbiter's ruling ask:r: findings it carried - fix the code or the claim and re-check each: a, b [lands-open]\n";
    assert!(text.contains(title), "{text}");
    let task = filed(Some(&d)).unwrap().remove("a");
    assert_eq!(task.as_deref(), Some("T08"));
    // T11 reserved by a filing not yet in this tree
    let held = tasks::reserved_path(&d).unwrap();
    std::fs::write(&held, "405-claims T11\n").unwrap();
    let said = file_keys(&d, "", &["c".into()], "").unwrap();
    assert!(said.contains("405-claims T12;"), "{said}");
    // the standalone tasks' home
    let own = "---\nid: S3\ntitle: x\ntype: Lane\n---\n";
    put(&root, "specs/open/standalone-tasks/S3.md", own);
    let home = root.join("specs/open/standalone-tasks");
    let said = file_keys(&home, "", &["d".into()], "").unwrap();
    assert!(said.contains(" S4; commit S4.md and"), "{said}");
}
