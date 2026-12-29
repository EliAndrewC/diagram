// Which bundles are process-format runs, and what a later run's finding is new ground to.

use super::*;

// A later run's bundle holds a changed file only as a diff, its whole text kept beside it as `<IDENT>.files.json`. So text that a
// fix wrote after the first run and the second run judged is text an earlier run saw, not new ground (`third_run_classed`); the
// bundle's `### <file>` section alone would not show it.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn text_a_later_run_saw_in_its_diff_alone_is_no_new_ground() {
    let root = repo();
    let common = root.join(".git");
    let card = "docs/process/X_Y/CLAUDE.md";
    bundle(&root, "20261201T000000Z", "X_Y", &[(card, "The rule.\n")]);
    let second = bundle(&root, "20261202T000000Z", "X_Y", &[]);
    let kept = std::path::Path::new(&second).with_extension("files.json");
    std::fs::write(kept, json!({card: "Round 1\nwrote this.\n"}).to_string()).unwrap();
    let third = bundle(&root, "20261203T000000Z", "X_Y", &[]);
    let of = |words: &str| {
        let found = broken(card, words);
        let text = format!("BUNDLE: {third}\nprocess-format: X_Y - 1 finding(s)\n{found}");
        new_ground_run(&common, &root.join("projects"), "X_Y", &text).is_some()
    };
    assert!(!of("Round 1 wrote this."));
    assert!(!of("The rule."));
    assert!(of("Round 2 wrote this."));
}

// A bundle no verdict names and no agent was sent on is no run: it is neither the newest, where it would hide the real last
// verdict, nor an earlier one that makes a second run a third.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_bundle_no_agent_was_sent_on_is_no_run() {
    let root = repo();
    std::fs::write(root.join("t"), "TOUCHES a.rs::f#X_Y - its rule\n").unwrap();
    let refused = |text: &str| {
        std::fs::write(root.join("f"), text).unwrap();
        let evidence = Evidence {
            format: "f",
            triage: "t",
        };
        refusals(&root, "X_Y", &evidence)
    };
    let last = verdict(&root, "20261202T000000Z", "X_Y", 0, "");
    unjudged(&root, "20261203T000000Z", "X_Y", &[]);
    assert_eq!(refused(&last), Vec::<String>::new());
    // a second run's findings, an undispatched bundle before it, are fixed and run again
    unjudged(&root, "20261130T000000Z", "X_Y", &[]);
    bundle(&root, "20261201T000000Z", "X_Y", &[]);
    let found = broken("docs/process/X_Y/why.md", "New.");
    let got = refused(&verdict(&root, "20261202T000000Z", "X_Y", 1, &found));
    assert!(sole(&got, "does not pass"), "{got:?}");
    // a close-out's saved reply naming the newer bundle makes it the newest, whatever words stand before its BUNDLE line
    let newer = root.join(".git/karo-process-format/20261203T000000Z/X_Y.md");
    let saved = root.join(".git/karo-close-out");
    std::fs::create_dir_all(&saved).unwrap();
    let reply = format!("Judged.\nBUNDLE: {}\n", newer.display());
    std::fs::write(saved.join("490-T92-format3.md"), reply).unwrap();
    let got = refused(&last);
    assert!(sole(&got, "is not the verdict on X_Y's newest"), "{got:?}");
}

// Writes the files of an agent `agent` of type `kind`, sent on `bundle`, in `dir`; the path of its `.meta.json`.
fn send(dir: &std::path::Path, agent: &str, kind: &str, bundle: &str) -> std::path::PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    let meta = dir.join(format!("agent-{agent}.meta.json"));
    std::fs::write(&meta, json!({"agentType": kind}).to_string()).unwrap();
    let first = json!({"message": {"content": format!("Read the bundle {bundle} and rule the ident in it.")}});
    let transcript = dir.join(format!("agent-{agent}.jsonl"));
    std::fs::write(transcript, format!("{first}\n")).unwrap();
    meta
}

// The other evidence of a run: a process-format agent sent on the bundle, its verdict not yet saved, in a session's own `subagents`
// or a workflow's. An agent of another type whose prompt names the bundle (a runner, a measurer) is none.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_bundle_a_process_format_agent_was_sent_on_is_a_run() {
    let root = repo();
    let common = root.join(".git");
    let projects = root.join("projects");
    let session = projects.join("-p/s1/subagents");
    let [own, flow, other, _] =
        ["1", "2", "3", "4"].map(|d| unjudged(&root, &format!("2026120{d}T000000Z"), "X_Y", &[]));
    let all = |text: &str| Runs::read(&common, &projects, "X_Y", text).all;
    assert!(all("").is_empty());
    send(&session, "a", "process-format", &own);
    send(
        &session.join("workflows/wf_1"),
        "b",
        "process-format",
        &flow,
    );
    send(&session, "c", "measure-reader", &other);
    assert_eq!(all(""), ["20261201T000000Z", "20261202T000000Z"]);
    // the verdict in hand names its own bundle
    let runs = all(&format!("BUNDLE: {other}\n"));
    assert_eq!(runs.last().unwrap(), "20261203T000000Z");
}

// An agent file last written before the oldest bundle with no verdict is passed over unopened: the agent here names a bundle, so
// were its file opened the bundle would be a run. The bound is the OLDEST such bundle's time, not the newest's nor a judged one's,
// and a run directory whose name is no time leaves every file read.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn an_agent_file_older_than_every_bundle_with_no_verdict_is_not_opened() {
    let root = repo();
    let common = root.join(".git");
    let projects = root.join("projects");
    bundle(&root, "20261130T000000Z", "X_Y", &[]);
    let older = unjudged(&root, "20261201T000000Z", "X_Y", &[]);
    unjudged(&root, "20261203T000000Z", "X_Y", &[]);
    let meta = send(
        &projects.join("-p/s1/subagents"),
        "a",
        "process-format",
        &older,
    );
    let runs_with_it_written = |utc: &str| {
        let at = std::time::Duration::from_secs_f64(karo_os::iso::epoch(utc));
        let file = std::fs::File::options().write(true).open(&meta).unwrap();
        file.set_modified(std::time::UNIX_EPOCH + at).unwrap();
        Runs::read(&common, &projects, "X_Y", "").all
    };
    let judged_alone = ["20261130T000000Z"];
    let both = ["20261130T000000Z", "20261201T000000Z"];
    assert_eq!(runs_with_it_written("2026-11-30T23:59:59Z"), judged_alone);
    assert_eq!(runs_with_it_written("2026-12-01T00:00:00Z"), both);
    assert_eq!(runs_with_it_written("2026-12-02T00:00:00Z"), both);
    unjudged(&root, "by-hand", "X_Y", &[]);
    assert_eq!(runs_with_it_written("2026-11-30T23:59:59Z"), both);
}

// A close-out's closing run follows a run that passed, so its findings on text written since are fixed with no further run though
// it is the ident's second. One on text the passed run saw is the arbiter's, and a second run after findings is run again.
// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn a_run_after_a_passed_one_ends_on_new_ground() {
    let root = repo();
    let card = "docs/process/X_Y/CLAUDE.md";
    bundle(&root, "20261201T000000Z", "X_Y", &[(card, "The rule.\n")]);
    let refused = |previous: &str, words: &str| {
        let at = bundle(&root, "20261202T000000Z", "X_Y", &[]);
        let held = format!("# process-format, X_Y\n\n## The previous run's verdict (/v.md)\n\n````text\n{previous}\n````\n\n## The diff since the previous run\n\nprocess-format: X_Y - 0 finding(s)\n");
        std::fs::write(&at, held).unwrap();
        let found = broken(card, words);
        let text = format!("BUNDLE: {at}\nprocess-format: X_Y - 1 finding(s)\n{found}");
        std::fs::write(root.join("f"), &text).unwrap();
        let evidence = Evidence {
            format: "f",
            triage: "t",
        };
        let got = refusals(&root, "X_Y", &evidence);
        let why = got.into_iter().find(|w| w.starts_with("FORMAT="));
        // `make builder-brief`'s opening check reads the same ending
        let run = new_ground_run(&root.join(".git"), &root.join("projects"), "X_Y", &text);
        assert_eq!(run.is_some(), why.is_none(), "{why:?}");
        why.unwrap_or_default()
    };
    let passed = "BUNDLE: /b.md\nprocess-format: X_Y - 0 finding(s)\nterse_card: HOLDS";
    assert_eq!(refused(passed, "Written since."), "");
    let seen = refused(passed, "The rule.");
    assert!(seen.contains("on text an earlier run saw"), "{seen}");
    let again = refused(&passed.replace("- 0 ", "- 1 "), "Written since.");
    assert!(again.contains("does not pass"), "{again}");
}
