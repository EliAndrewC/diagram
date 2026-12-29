// The `karo-gate arbiter` command line end to end, on fixture clones; the fixtures are `super`'s.

use std::path::Path;

use serde_json::json;

use super::super::{cli, open_fixes};
use super::{asked, clone_at, owe, python_tools, rows, run};

#[test]
fn every_verb_answers_on_a_clone() {
    // Asserts HOUSE_STYLE_CORRECTED.tool_writes_corrected.
    let root = clone_at("cli");
    assert_eq!(cli(&["bogus".to_owned()]).code, 2);
    assert_eq!(run(&root, &["bogus"]).code, 2);
    assert_eq!(run(&root, &[]).code, 2);
    assert_eq!(run(&root, &["gate-held"]).code, 0);
    owe(
        &root,
        &json!({"red-gate@t": {"kind": "red-gate", "feature": "999-x"}}),
    );
    let held = run(&root, &["gate-held"]);
    assert_eq!(held.code, 1);
    assert!(held.stderr.starts_with("make done: refused - a tripwire"));
    let dir_text = root
        .join("specs/open/features/999-x")
        .to_string_lossy()
        .into_owned();
    assert_eq!(run(&root, &["spec-verdict", &dir_text]).code, 1);
    assert_eq!(run(&root, &["spec-ruled", &dir_text]).code, 1);
    assert_eq!(run(&root, &["unit-ruled", "u", "c"]).code, 1);
    assert_eq!(run(&root, &["ask", "has space", "two words here"]).code, 2);
    assert_eq!(run(&root, &["ask", "ok-1", "short"]).code, 2);
    assert_eq!(
        run(&root, &["ask", "ok-1", "two words here", "wrong"]).code,
        2
    );
    let asked = run(&root, &["ask", "ok-1", "two words here", "spec"]);
    assert!(asked.code == 0 && asked.stdout.contains("(REVIEW=spec: an accept stands"));
    assert_eq!(run(&root, &["ask", "ok-5", "read-only"]).code, 0);
    let hint = run(&root, &["ask", "ok-2", "a plan review question"]);
    assert!(hint.stdout.contains("arbiter-ask: hint"));
    assert_eq!(
        run(&root, &["ask", "ok-3", "two words here", "claims:a"]).code,
        0
    );
    let plain = run(&root, &["ask", "ok-4", "two words here"]);
    assert!(!plain.stdout.contains("hint"));
    std::fs::write(
        root.join("rule.json"),
        format!(
            r#"{{"ruling": "continue", "why": "a colo{}r fix", "x": 1, "y": null}}"#,
            "u"
        ),
    )
    .unwrap();
    let rule = root.join("rule.json").to_string_lossy().into_owned();
    let bad = root.join("bad.json");
    std::fs::write(&bad, "nope").unwrap();
    let bad = bad.to_string_lossy().into_owned();
    let wrong = run(&root, &["ruled", "ask:ok-4", &rule, "--as", "main"]);
    assert!(wrong.code == 2 && wrong.stderr.starts_with("arbiter-ruled: declined"));
    assert_eq!(
        run(
            &root,
            &[
                "ruled",
                "ask:ok-4",
                "/no/such.json",
                "--as",
                "round-arbiter"
            ]
        )
        .code,
        1
    );
    assert_eq!(
        run(&root, &["ruled", "ask:ok-4", &bad, "--as", "round-arbiter"]).code,
        1
    );
    let ruled = run(
        &root,
        &["ruled", "ask:ok-4", &rule, "--as", "round-arbiter"],
    );
    assert!(
        ruled.code == 0
            && ruled
                .stdout
                .starts_with("arbiter-ruled: ask:ok-4 - continue (binding;"),
        "{}",
        ruled.stderr
    );
    assert!(rows(&root)[0]["why"].as_str().unwrap().contains("color"));
    assert_eq!(run(&root, &["ask", "ok-4", "two words here"]).code, 1);
    assert_eq!(
        run(&root, &["ruled-batch", &bad, "--as", "round-arbiter"]).code,
        1
    );
    assert_eq!(run(&root, &["ruled-batch", &rule, "--as", "main"]).code, 1);
    assert_eq!(
        run(
            &root,
            &["ruled", "ask:ok-3", &rule, "--as", "round-arbiter"]
        )
        .code,
        0
    );
}

pub(super) fn committed(root: &Path, rel: &str) {
    let run_git = |args: &[&str]| super::home::git_in(root, args);
    run_git(&["add", rel]);
    run_git(&[
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-q",
        "-m",
        "x",
    ]);
}

// Asserts GM_REVIEW_AFTER_LANDING.for_gm_asked.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one fixture walked through every path a settled fix can take"
)]
fn fixes_are_settled_and_nits_answered() {
    let root = clone_at("fixes-cli");
    python_tools(&root);
    let d = root.join("specs/open/features/999-x");
    let fix_row = |t: &str, f: &str| {
        format!(
            "{}\n",
            json!({"trigger": t, "fix": "open", "tooling_fix": f})
        )
    };
    std::fs::write(
        d.join("arbiter.jsonl"),
        fix_row("ask:f1", "one") + &fix_row("hour:999-x@2", "two"),
    )
    .unwrap();
    let none = run(&root, &["fix", "done", "ask:none", "a note here"]);
    assert!(
        none.code == 1
            && none.stderr.contains("no open tooling fix: ask:none")
            && none.stderr.contains("open now: ask:f1, hour:999-x@2"),
        "{}",
        none.stderr
    );
    assert!(run(&root, &["fix", "done", "", "a note here"])
        .stderr
        .contains("(no ID)"));
    assert_eq!(run(&root, &["fix", "done", "ask:f1", "x"]).code, 1);
    let notest = run(
        &root,
        &["fix", "done", "ask:f1", "a note here", "tests/none.sh"],
    );
    assert!(
        notest
            .stderr
            .contains("TEST=tests/none.sh is not a file under tests/ or a Rust crate's tests"),
        "{}",
        notest.stderr
    );
    assert!(run(&root, &["fix", "done", "ask:f1", "a note here"])
        .stderr
        .contains("TEST=<none>"));
    std::fs::create_dir_all(root.join("tests")).unwrap();
    std::fs::write(root.join("tests/t.sh"), "x").unwrap();
    // a Rust crate's own tests prove a fix too; a crate's other source does not
    for (path, taken) in [
        ("rust/c/src/m/tests.rs", true),
        ("rust/c/src/m/tests/flow.rs", true),
        ("rust/c/src/m.rs", false),
        ("other/tests.rs", false),
    ] {
        let p = root.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "x").unwrap();
        let out = run(&root, &["fix", "done", "ask:f1", "a note here", path]);
        assert_eq!(
            out.stderr.contains("is not on origin/main as it is here"),
            taken,
            "{path}: {}",
            out.stderr
        );
    }
    let not_main = run(
        &root,
        &["fix", "done", "ask:f1", "a note here", "tests/t.sh"],
    );
    assert!(
        not_main
            .stderr
            .contains("is not on origin/main as it is here"),
        "{}",
        not_main.stderr
    );
    committed(&root, "tests/t.sh");
    // a landed copy of the test settles it; the origin ref is the fixture's main
    let landed = ["update-ref", "refs/remotes/origin/main", "HEAD"];
    super::home::git_in(&root, &landed);
    let done = run(
        &root,
        &["fix", "done", "ask:f1", "a note here", "tests/t.sh"],
    );
    assert!(
        done.code == 0 && done.stdout.contains("1 fix(es) settled - ask:f1"),
        "{}",
        done.stderr
    );
    assert_eq!(open_fixes(&d).len(), 1);
    let declined_fix = run(
        &root,
        &[
            "fix",
            "declined",
            "hour:999-x@2",
            "this overhauls a process",
        ],
    );
    assert!(
        declined_fix.code == 0
            && declined_fix
                .stdout
                .contains("each a question owed escalation-check"),
        "{}",
        declined_fix.stderr
    );
    assert!(asked(&root).question.contains("Declined because"));
    let nofeature = clone_at("no-active");
    std::fs::remove_file(nofeature.join(".tooling/feature.json")).unwrap();
    assert!(run(&nofeature, &["fix", "done", "ask:none", "a note here"])
        .stderr
        .contains("the active feature (none)"));
    let nit_root = clone_at("nit");
    python_tools(&nit_root);
    let modal = nit_root.join("map-data/interactive/assets/modals/sheet/bath.md");
    std::fs::create_dir_all(modal.parent().unwrap()).unwrap();
    std::fs::write(&modal, "the NEW words\n").unwrap();
    let rid = "round:modal-form|modal:sheet/bath@3";
    std::fs::write(nit_root.join("specs/open/features/999-x/arbiter.jsonl"), format!("{}\n", json!({"trigger": rid, "ruling": "accept", "kind": "round", "unit": "modal-form|modal:sheet/bath", "what": "make OLD into NEW"}))).unwrap();
    let not_quoted = run(&nit_root, &["nit", rid, "zzz", "NEW"]);
    assert!(not_quoted.stderr.contains("must quote both OLD and NEW"));
    let unmade = run(&nit_root, &["nit", rid, "NEW", "OLD"]);
    assert!(
        unmade.stderr.contains("must hold NEW and no longer OLD"),
        "{}",
        unmade.stderr
    );
    let answered = run(&nit_root, &["nit", rid, "OLD", "NEW"]);
    assert!(
        answered.code == 0
            && answered
                .stdout
                .contains("1 unit(s) answered at today's words - u:modal-form"),
        "{}",
        answered.stderr
    );
    std::fs::write(nit_root.join(".fake-answer"), "none").unwrap();
    let none_owed = run(&nit_root, &["nit", rid, "OLD", "NEW"]);
    assert!(
        none_owed.stdout.contains("0 unit(s) answered") && none_owed.stdout.contains("none owed")
    );
    std::fs::write(nit_root.join(".fake-answer"), "fail").unwrap();
    let broken = run(&nit_root, &["nit", rid, "OLD", "NEW"]);
    assert!(broken.code == 1 && broken.stderr.contains("no engine here"));
}

// A pop-up's round is ruled in the feature its count began in: its nit is taken there while another feature is active.
#[test]
fn a_record_round_s_nit_is_read_in_its_unit_s_home_feature() {
    let root = clone_at("nit-home");
    python_tools(&root);
    let modal = root.join("map-data/interactive/assets/modals/sheet/bath.md");
    std::fs::create_dir_all(modal.parent().unwrap()).unwrap();
    std::fs::write(&modal, "the NEW words\n").unwrap();
    let rid = "round:modal-form|modal:sheet/bath@3";
    let home = root.join("specs/open/features/451-home");
    std::fs::create_dir_all(&home).unwrap();
    std::fs::write(home.join("arbiter.jsonl"), format!("{}\n", json!({"trigger": rid, "ruling": "accept", "kind": "round", "unit": "modal-form|modal:sheet/bath", "what": "make OLD into NEW"}))).unwrap();
    let unknown = run(&root, &["nit", rid, "OLD", "NEW"]);
    assert!(unknown.stderr.contains("has no `accept` ruling"));
    let state = karo_check_rounds::checks::state_path(&root.to_string_lossy()).unwrap();
    std::fs::create_dir_all(state.parent().unwrap()).unwrap();
    std::fs::write(
        &state,
        json!({"round_home": {"modal-form|modal:sheet/bath": "451-home"}}).to_string(),
    )
    .unwrap();
    let answered = run(&root, &["nit", rid, "OLD", "NEW"]);
    assert!(answered.code == 0, "{}", answered.stderr);
}

// A spec review's accept is read from the feature its trigger names, whatever feature is active, and its nit is made in that feature's
// spec files: with the edit made, the nit is taken; with OLD still in any of them it is refused, naming them.
#[test]
fn a_spec_rounds_nit_is_made_in_its_own_features_spec() {
    let root = clone_at("nit-spec");
    python_tools(&root);
    let d = root.join("specs/open/features/483-p");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("spec.md"), "# p\n").unwrap();
    std::fs::write(d.join("spec-2026-12-12.md"), "run 1's header says 12)\n").unwrap();
    let rid = "round:spec-fidelity|483-p#spec@5";
    let ruling = json!({"trigger": rid, "ruling": "accept", "kind": "round", "unit": "spec-fidelity|483-p#spec", "what": "OLD: \"and 483 T31's line say 12)\". NEW: \"says 12)\""});
    std::fs::write(d.join("arbiter.jsonl"), format!("{ruling}\n")).unwrap();
    let made = run(
        &root,
        &["nit", rid, "and 483 T31's line say 12)", "says 12)"],
    );
    assert!(
        made.code == 0 && made.stdout.contains("0 unit(s) answered"),
        "{}",
        made.stderr
    );
    std::fs::write(d.join("spec.md"), "and 483 T31's line say 12)\n").unwrap();
    let unmade = run(
        &root,
        &["nit", rid, "and 483 T31's line say 12)", "says 12)"],
    );
    assert!(
        unmade.code == 1
            && unmade
                .stderr
                .contains("specs/open/features/483-p's spec files (spec*.md) must hold NEW"),
        "{}",
        unmade.stderr
    );
}

// A plan review's accept (`spec-fidelity|plan:<NNN-slug>#<T>`) has its nit made in that task's plan section, wherever it stands,
// `plan.md` or a rolled-over `plan/<nn>-<t>.md` part. OLD in another task's section is no matter; still in its own, it is refused,
// naming the section.
#[test]
fn a_plan_rounds_nit_is_made_in_its_tasks_plan_section() {
    use karo_records::features::archive::plan_parts::{END, MARK};
    let root = clone_at("nit-plan");
    python_tools(&root);
    let d = root.join("specs/open/features/483-p");
    std::fs::create_dir_all(d.join("plan")).unwrap();
    std::fs::write(d.join("spec.md"), "# p\n").unwrap();
    let plan_md = |t02: &str| {
        format!("# plan\n\n{MARK}\n- `plan/01-t01.md`\n{END}\n\n### T02 (why)\n\n{t02}\n")
    };
    std::fs::write(d.join("plan.md"), plan_md("the NEW words")).unwrap();
    std::fs::write(
        d.join("plan/01-t01.md"),
        "<!-- Part 1 -->\n\n### T01 (why)\n\nOLD stays in T01\n",
    )
    .unwrap();
    let rows = ["T01", "T02"].map(|t| {
        json!({"trigger": format!("round:spec-fidelity|plan:483-p#{t}@4"), "ruling": "accept", "kind": "round", "unit": format!("spec-fidelity|plan:483-p#{t}"), "what": "OLD into NEW"})
    });
    std::fs::write(
        d.join("arbiter.jsonl"),
        format!("{}\n{}\n", rows[0], rows[1]),
    )
    .unwrap();
    let made = run(
        &root,
        &["nit", "round:spec-fidelity|plan:483-p#T02@4", "OLD", "NEW"],
    );
    assert!(
        made.code == 0 && made.stdout.contains("0 unit(s) answered"),
        "{}",
        made.stderr
    );
    // a repair's nit is looked for in its task's section
    let repair = "spec-fidelity|plan:483-p#T02-r640";
    let trigger = format!("round:{repair}@3");
    let row = json!({"trigger": trigger, "ruling": "accept", "kind": "round", "unit": repair, "what": "OLD into NEW"});
    std::fs::write(
        d.join("arbiter.jsonl"),
        format!("{}\n{}\n{row}\n", rows[0], rows[1]),
    )
    .unwrap();
    let made = run(&root, &["nit", &trigger, "OLD", "NEW"]);
    assert_eq!(made.code, 0, "{}", made.stderr);
    let unmade = run(
        &root,
        &["nit", "round:spec-fidelity|plan:483-p#T01@4", "OLD", "NEW"],
    );
    assert!(
        unmade.code == 1
            && unmade
                .stderr
                .contains("specs/open/features/483-p's plan section T01 must hold NEW"),
        "{}",
        unmade.stderr
    );
}
