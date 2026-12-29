use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{counted, judge, GUARD};
use l7r_hooks::protocol::{Answer, Event};
use l7r_os::session::Session;
use l7r_os::tempdir::Held;
use l7r_os::testkit::git::run;
use l7r_os::testkit::{dir, new_layout};
use l7r_os::testkit::{launcher, says};
use l7r_os::tool::Said;

// The tree's gate launcher, stood in for: `answers` is given the words it is run with.
fn gate(tree: &Path, answers: impl Fn(&[&str]) -> Said + 'static) {
    launcher(&tree.join("scripts/gates/l7r-gate.sh"), answers);
}

fn event(tool: &str, cwd: Option<&Path>, sub: &str, prompt: &str) -> Event {
    let mut input = json!({"tool_name": tool, "session_id": "s", "tool_use_id": "t1", "tool_input": {"subagent_type": sub, "prompt": prompt}});
    if let Some(c) = cwd {
        input["cwd"] = json!(c);
    }
    Event {
        name: "PreToolUse".to_owned(),
        input,
    }
}

// What the guard says of the call, without the write it keeps for a check let through.
fn call(e: &Event, here: &Path, tree: &Path) -> Vec<Answer> {
    let mut said = judge(e, &Session::from_input(&e.input), here, tree);
    said.retain(|a| !matches!(a, Answer::OnPass(_)));
    said
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

// The develop branch layout (`testkit::new_layout`, the registry naming the coordinator's tree) made one git reads: the
// checkout's repository initialized and the coordinator's own git directory given its `HEAD` and `gitdir`, as `git worktree add`
// writes them; a feature pointer at `F999` in the coordinator's tree. Answers the coordinator's tree.
fn coordinator_at(name: &str) -> Held<PathBuf> {
    new_layout(name, true).map(|checkout| {
        let tree = checkout.join(".worktrees/coordinator");
        // each answered from memory, so the guard's question of the tree's top starts no process
        for at in [&checkout, &tree] {
            assert!(run(&at.to_string_lossy(), &["init", "-q"]).ok());
        }
        let own = checkout.join(".git/worktrees/coordinator");
        std::fs::write(own.join("HEAD"), "ref: refs/heads/coordinator\n").unwrap();
        std::fs::write(
            own.join("gitdir"),
            format!("{}\n", tree.join(".git").display()),
        )
        .unwrap();
        std::fs::create_dir_all(tree.join(".tooling")).unwrap();
        std::fs::write(
            tree.join(".tooling/feature.json"),
            r#"{"feature_directory": "specs/open/features/999-x"}"#,
        )
        .unwrap();
        std::fs::create_dir_all(tree.join("specs/open/features/999-x")).unwrap();
        tree
    })
}

// Asserts RECORD_CHECKS_OWED_BY_WORDS.bundle_not_repository.
#[test]
fn a_dispatch_into_the_repository_is_refused_with_its_command() {
    let _none = l7r_os::testkit::git::elsewhere();
    l7r_os::log::quiet();
    let d = dir("bundle");
    gate(&d, |_| says(0, ""));
    let at = Some(d.path());
    let q = "research/questions/0087-road.html";
    let s = "research/sources/010-works-cited/00000/4220-edo-enwiki.html";
    assert!(call(&event("Bash", at, "quote-check", q), &d, &d).is_empty());
    assert!(refused(
        &call(&event("Agent", at, "record-format", q), &d, &d),
        "make check-bundle Q=0087\n"
    ));
    assert!(refused(
        &call(&event("Agent", at, "record-style", q), &d, &d),
        "make check-bundle Q=0087 FOR=record-style"
    ));
    assert!(refused(
        &call(&event("Agent", at, "translation-check", q), &d, &d),
        "FOR=translation-check"
    ));
    assert!(refused(
        &call(&event("Agent", at, "translation-check", q), &d, &d),
        "CHECK_BUNDLE_OK=\"<why: 2+ words, 8+ characters>\" in the prompt.\n"
    ));
    assert!(refused(
        &call(&event("Agent", at, "source-applicability", s), &d, &d),
        "make check-bundle KEY=edo-enwiki\n"
    ));
    assert!(refused(
        &call(&event("Agent", at, "source-reader", s), &d, &d),
        "KEY=edo-enwiki WHOLE=1"
    ));
    assert!(refused(
        &call(&event("Agent", at, "modal-form", q), &d, &d),
        "make modal-bundle KIND=<the modal class> FOR=modal-form"
    ));
    let dup = format!("{q} and {q}");
    let got = call(&event("Agent", at, "record-format", &dup), &d, &d);
    assert!(matches!(&got[..], [Answer::Refuse(t)] if t.matches("Q=0087").count() == 1));
    assert!(refused(
        &call(
            &event("Agent", at, "source-reader", "research/SOURCES.html"),
            &d,
            &d
        ),
        "Q=<question number>   (or KEY=<registry key> WHOLE=1)"
    ));
    assert!(call(
        &event("Agent", at, "record-format", "no paths here"),
        &d,
        &d
    )
    .is_empty());
    assert!(call(&event("Agent", at, "spec-fidelity", q), &d, &d).is_empty());
    assert!(refused(
        &call(
            &event(
                "Agent",
                at,
                "record-format",
                &format!("CHECK_BUNDLE_OK=\"x\" {q}")
            ),
            &d,
            &d
        ),
        "needs a REASON"
    ));
    assert!(call(
        &event(
            "Agent",
            at,
            "record-format",
            &format!("CHECK_BUNDLE_OK=\"a good reason here\" {q}")
        ),
        &d,
        &d
    )
    .is_empty());
    assert!((GUARD.decide)(
        &event("Bash", None, "x", ""),
        &Session::from_input(&json!({}))
    )
    .is_empty());
}

// Asserts RECORD_CHECKS_OWED_BY_WORDS.unowed_dispatch_refused.
#[test]
fn a_bundle_is_held_to_what_it_owes() {
    let _none = l7r_os::testkit::git::elsewhere();
    l7r_os::log::quiet();
    let d = dir("owed");
    gate(&d, |_| says(0, ""));
    let at = Some(d.path());
    let owes = d.join("a/MANIFEST.md");
    std::fs::create_dir_all(owes.parent().unwrap()).unwrap();
    std::fs::write(&owes, "owed-checks: record-format\n").unwrap();
    let old = d.join("b/MANIFEST.md");
    std::fs::create_dir_all(old.parent().unwrap()).unwrap();
    std::fs::write(&old, "no owed line\n").unwrap();
    let read = |p: &Path| format!("Read {}", p.display());
    assert!(call(&event("Agent", at, "record-format", &read(&owes)), &d, &d).is_empty());
    assert!(refused(
        &call(&event("Agent", at, "quote-check", &read(&owes)), &d, &d),
        "owes: record-format\nA check is owed only where the words it reads changed"
    ));
    assert!(refused(
        &call(&event("Agent", at, "quote-check", &read(&owes)), &d, &d),
        "CHECK_NOT_OWED_OK=\"<why: 2+ words, 8+ characters>\"\nin the prompt.\n"
    ));
    assert!(refused(
        &call(&event("Agent", at, "record-format", &read(&old)), &d, &d),
        "build it again: make check-bundle Q=<question number>"
    ));
    assert!(call(&event("Agent", at, "record-style", &read(&old)), &d, &d).is_empty());
    assert!(call(
        &event("Agent", at, "record-format", "see /gone/MANIFEST.md"),
        &d,
        &d
    )
    .is_empty());
    assert!(refused(
        &call(
            &event(
                "Agent",
                at,
                "quote-check",
                &format!("CHECK_NOT_OWED_OK=\"x\" {}", read(&owes))
            ),
            &d,
            &d
        ),
        "CHECK_NOT_OWED_OK needs a REASON"
    ));
    assert!(call(
        &event(
            "Agent",
            at,
            "quote-check",
            &format!("CHECK_NOT_OWED_OK=\"the GM asked for it\" {}", read(&owes))
        ),
        &d,
        &d
    )
    .is_empty());
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.decided_first.
#[test]
fn decide_first_and_the_dispatch_counter_run_first() {
    l7r_os::log::quiet();
    let root = coordinator_at("decide");
    gate(&root, |words| match words[0] {
        "plan" => says(1, "decide first: make decide F=9 T=T1"),
        _ => says(0, ""),
    });
    let at = Some(root.as_path());
    let got = call(
        &event("Agent", at, "record-format", "9 T1: Read /x/MANIFEST.md"),
        &root,
        &root,
    );
    assert!(
        refused(&got, "record-format on /x/MANIFEST.md: decide first")
            && refused(&got, "DECIDE_OK")
    );
    assert!(refused(
        &call(
            &event("Agent", at, "record-format", "9 T1 plain words"),
            &root,
            &root
        ),
        "on its prompt: decide first"
    ));
    for why in ["the GM asked for it", "read-only"] {
        let prompt = format!("DECIDE_OK=\"{why}\" plain");
        let escaped = call(&event("Agent", at, "record-format", &prompt), &root, &root);
        assert!(escaped.is_empty(), "{why}");
    }
    assert!(refused(
        &call(
            &event("Agent", at, "record-format", "DECIDE_OK=\"x\" 9 T1 plain"),
            &root,
            &root
        ),
        "decide first"
    ));
    assert!(call(&event("Agent", at, "not-a-check", "x"), &root, &root).is_empty());
    let nogit = dir("no-git");
    gate(&nogit, |_| says(1, ""));
    assert!(call(
        &event("Agent", Some(&nogit), "record-format", "words"),
        &nogit,
        &nogit
    )
    .is_empty());
    gate(&root, |_| says(0, "ignored"));
    std::fs::write(
        root.parent()
            .unwrap()
            .parent()
            .unwrap()
            .join(".git/arbiter-owed.json"),
        json!({"cascade@1": {"kind": "cascade", "feature": "999-x"}}).to_string(),
    )
    .unwrap();
    let held = call(
        &event("Agent", at, "impl-drift", "plain words"),
        &root,
        &root,
    );
    assert!(refused(&held, "cascade@1"));
    let v: Value = json!(null);
    assert!(v.is_null());
}

// DECIDE FIRST JUDGES THE CHECK'S OWN TASK. Two open tasks, T1 decided and T2 not; the stub gate answers `plan decided` by its task, and
// its form with none (the mark's) names T2, as the real gate does while T2 is the task started last.
// Asserts CHECKS_DECIDE_THEN_FREEZE.decided_first.
#[test]
fn a_check_is_judged_on_its_own_task_never_the_mark_s() {
    l7r_os::log::quiet();
    let root = coordinator_at("decide-own");
    gate(&root, |words| match words {
        ["plan", _, _] => says(1, "999-x T2: decide first (the mark's)"),
        ["plan", _, _, _, "T1"] => says(0, ""),
        ["plan", _, _, feature, task] => {
            says(1, &format!("{feature} {task}: no current CLEAR verdict"))
        }
        _ => says(0, ""),
    });
    let at = Some(root.as_path());
    let decided = call(
        &event("Agent", at, "quote-check", "999 T1: Read /x/MANIFEST.md"),
        &root,
        &root,
    );
    assert!(decided.is_empty(), "{decided:?}");
    let undecided = call(
        &event("Agent", at, "quote-check", "999 T2: Read /x/MANIFEST.md"),
        &root,
        &root,
    );
    let held = refused(&undecided, "999 T2: no current CLEAR verdict");
    assert!(held, "{undecided:?}");
    let none = call(
        &event("Agent", at, "quote-check", "Read /x/MANIFEST.md"),
        &root,
        &root,
    );
    let named = refused(&none, "names no task it serves");
    assert!(named, "{none:?}");
    let mark = refused(&none, "999-x T2: decide first (the mark's)");
    assert!(mark, "{none:?}");
}

// A repository path is read whole in the develop branch layout: a tree's `/diagram/.worktrees/<role>/` and the main checkout's own.
// Asserts RECORD_CHECKS_OWED_BY_WORDS.bundle_not_repository.
#[test]
fn a_repository_path_is_read_whole_in_the_layout() {
    let found = |text: &str| -> Vec<String> {
        super::REPO_PATHS
            .find_iter(text)
            .map_while(Result::ok)
            .map(|m| m.as_str().to_owned())
            .collect()
    };
    for path in [
        "/diagram/.worktrees/coordinator/research/questions/0123-x.html",
        "/diagram/.worktrees/b1/research/sources/010-works-cited/1-key-a.html",
        "/diagram/research/questions/0123-x.html",
        "research/questions/0123-x.html",
    ] {
        assert_eq!(found(&format!("read {path} now")), vec![path.to_owned()]);
    }
    // a tree's name is one component: no deeper directory is taken for it
    assert_eq!(
        found("/diagram/.worktrees/a/b/research/q.html"),
        vec!["research/q.html".to_owned()]
    );
}

// Asserts CHECKS_DECIDE_THEN_FREEZE.decided_first.
// Catches a call that names no directory read as standing in no repository: it stands where the hook does.
#[test]
fn a_call_with_no_directory_stands_where_the_hook_does() {
    let d = dir("bundle-no-cwd");
    let at = d.canonicalize().unwrap();
    assert!(run(&at.to_string_lossy(), &["init", "-q"]).ok());
    assert_eq!(super::git_root("", &at), at.to_string_lossy());
}

// Would catch a check refused for its bundle, or for a repository path, counted as a dispatch all the same: its row would freeze the
// page's edits for two minutes and weigh in the cascade, for a check that never ran. One let through is counted.
// Asserts RECORD_CHECKS_OWED_BY_WORDS.unowed_dispatch_refused.
#[test]
fn a_check_refused_for_its_bundle_is_not_counted() {
    l7r_os::log::quiet();
    let root = coordinator_at("uncounted");
    gate(&root, |_| says(0, ""));
    let manifest = root.join("a/MANIFEST.md");
    std::fs::create_dir_all(manifest.parent().unwrap()).unwrap();
    std::fs::write(&manifest, "owed-checks: record-format\n").unwrap();
    let bundle = format!("Read {}", manifest.display());
    let state = l7r_check_rounds::checks::state_path(&root.to_string_lossy()).unwrap();
    let counted = || {
        l7r_check_rounds::checks::load(&state)["dispatches"]
            .as_object()
            .map_or(0, serde_json::Map::len)
    };
    let send = |check: &str, prompt: &str| {
        let e = event("Agent", Some(root.as_path()), check, prompt);
        judge(&e, &Session::from_input(&e.input), &root, &root)
    };
    assert!(refused(&send("quote-check", &bundle), "is not owed"));
    assert_eq!(counted(), 0);
    let page = "Check research/questions/0087-road.html";
    assert!(refused(
        &send("quote-check", page),
        "files IN the repository"
    ));
    assert_eq!(counted(), 0);
    // one let through has its row, marked as passed only by the write kept until every guard has let the call through
    let got = send("record-format", &bundle);
    let [Answer::OnPass(write)] = got.as_slice() else {
        panic!("{got:?}")
    };
    assert_eq!(counted(), 1);
    let passed = || l7r_check_rounds::checks::load(&state)["dispatches"]["t1"]["passed"].clone();
    assert!(passed().is_null());
    (write.apply)(&write.with);
    assert_eq!(passed(), serde_json::json!(true));
}

// Would catch the work budget's cap or the footnote hold no longer asked of a dispatch, the escape refused, and a quote-check let through
// whose footnotes are not kept.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.quote_fix_held.
#[test]
fn a_capped_stage_and_a_failing_footnote_are_refused_before_the_check_state() {
    l7r_os::log::quiet();
    let root = l7r_os::testkit::memory_clone_at("bundle-own-counts");
    let ask = |sub: &str, prompt: &str| {
        counted(&event("Agent", Some(&root), sub, prompt).input, sub, prompt)
    };
    let phases = root.join("specs/open/features/999-x/phases");
    std::fs::create_dir_all(&phases).unwrap();
    for v in 1..=2 {
        std::fs::write(phases.join(format!("field.verdict-{v}.txt")), "x").unwrap();
    }
    let stage = "Read /tmp/l7r-check/work-budget-budget-field/MANIFEST.md";
    assert!(ask("work-budget", stage).contains("passes its cap"));
    let escaped = format!("{stage} ARBITER_OK=\"the arbiter ruled it\"");
    assert_eq!(ask("work-budget", &escaped), "");
    let bundle = root.join("MANIFEST.md");
    std::fs::write(&bundle, "unit: quote-check:0105#bath new\n").unwrap();
    let prompt = format!("Read {}", bundle.display());
    let counts = root.join(".git/quote-flags.json");
    assert_eq!(ask("quote-check", &prompt), "");
    let mut kept = l7r_check_rounds::checks::load(&counts);
    assert_eq!(kept["sent"]["t1"]["notes"], json!({"0105#bath": "new"}));
    kept["flags"] = json!({"0105#bath": {"n": 2, "fp": "old", "lines": ["L"]}});
    std::fs::write(&counts, kept.to_string()).unwrap();
    assert!(ask("quote-check", &prompt).contains("round:quote-check|q:0105@3"));
}
