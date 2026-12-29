// A trigger's feature, resolved once. A trigger that gives the feature's path in place of its directory name must not be ruled in the
// active feature's log, where its accept clears that feature's plan blocks, and an entry owed under no feature must go when it is
// ruled, or it holds every check dispatch that reads it.

use karo_gate_core::ci::fixtures::{plan_files, task_files};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::super::home::{named, resolve};
use super::super::{record_batch, record_ruling};
use super::{clone_at, owe, own, python_tools, refused, rows, rule_file, run};

pub(super) const PLAN: &str = "# p\n\n## Shared\n\nshared\n\n## T05 the bath\n\nbody\n";

pub(super) fn tasks(d: &Path, lines: &str) {
    task_files(&d, format!("# Tasks\n\n{lines}"));
}

pub(super) fn owed_at(common: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(common.join("arbiter-owed.json")).unwrap())
        .unwrap()
}

pub(super) fn accept() -> Value {
    json!({"ruling": "accept", "why": "fine", "reviewer": "upheld"})
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruled_in_named_feature.
#[test]
fn a_trigger_naming_its_feature_by_path_is_refused_and_nothing_is_written() {
    let root = clone_at("home-path");
    python_tools(&root);
    let d = root.join("specs/open/features/999-x");
    tasks(&d, "- [ ] T01 a\n");
    plan_files(&d, PLAN);
    for (trigger, said) in [
        (
            "round:spec-fidelity|plan:specs/open/features/999-x#T01@3",
            "names no feature",
        ),
        (
            "round:spec-fidelity|plan:999-x#T377@3",
            "names no task of 999-x",
        ),
        ("round:spec-fidelity|plan:999-x@3", "names no task of 999-x"),
        (
            "round:spec-fidelity|plan:999-x#T377-r640@3",
            "names no task of 999-x",
        ),
        (
            "round:spec-fidelity|plan:999-x#T01-x@3",
            "names no task of 999-x",
        ),
        (
            "round:spec-fidelity|specs/open/features/999-x#1@6",
            "names no feature",
        ),
    ] {
        refused(
            record_ruling(
                &own(&root),
                trigger,
                &accept(),
                "round-arbiter",
                None,
                false,
            ),
            said,
        );
        let file = rule_file(&root, "a.json", &accept());
        let r = run(&root, &["ruled", trigger, &file, "--as", "round-arbiter"]);
        assert_eq!(r.code, 1, "{trigger}: {}", r.stderr);
        assert!(r.stderr.contains("`round:spec-fidelity|"), "{}", r.stderr);
    }
    // a batch with one such member writes no row at all
    owe(
        &root,
        &json!({"round:a|q:1@3": {"kind": "round", "unit": "a|q:1", "feature": "999-x", "t": 1}}),
    );
    refused(
        record_batch(
            &own(&root),
            &json!({"ruling": "continue", "why": "w", "triggers": ["round:a|q:1@3", "round:spec-fidelity|plan:specs/open/features/999-x#T01@3"]}),
            "round-arbiter",
            None,
        ),
        "round:spec-fidelity|plan:specs/open/features/999-x#T01@3: round:spec-fidelity|plan:specs/open/features/999-x#T01@3 names no feature",
    );
    assert!(rows(&root).is_empty());
    assert!(!karo_records::features::review_record::path(&d).exists());
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruled_in_named_feature.
#[test]
fn a_ruling_is_filed_in_the_feature_its_trigger_names_or_was_owed_in() {
    let root = clone_at("home-filed");
    python_tools(&root);
    let other = root.join("specs/open/features/449-y");
    std::fs::create_dir_all(&other).unwrap();
    tasks(&other, "- [ ] T05 the bath\n");
    plan_files(&other, PLAN);
    // a log's rows that are no ruling - a fix's settling, a line that is no JSON - are no trigger it has ruled
    std::fs::write(
        other.join("arbiter.jsonl"),
        "{\"fix_of\": \"ask:f\", \"status\": \"done\"}\nnot json\n",
    )
    .unwrap();
    assert!(super::super::home::ruled_in(&other).is_empty());
    // owed while 449 was active, ruled while 999 is: filed in 449's log, never the active feature's
    owe(
        &root,
        &json!({
            "round:quote-check|q:1@3": {"kind": "round", "unit": "quote-check|q:1", "feature": "449-y", "t": 1},
            "reversal:/f": {"kind": "reversal", "unit": "/f", "feature": "", "t": 1},
            "reversal:/g": {"kind": "reversal", "unit": "/g", "feature": "448-gone", "t": 1},
            "reversal:/h": {"kind": "reversal", "unit": "/h", "feature": "specs/open/features/449-y", "t": 1},
        }),
    );
    let w = json!({"ruling": "continue", "why": "w"});
    record_ruling(
        &own(&root),
        "round:quote-check|q:1@3",
        &w,
        "round-arbiter",
        None,
        false,
    )
    .unwrap();
    assert_eq!(super::super::home::ruled_in(&other).len(), 1);
    assert!(rows(&root).is_empty());
    // feature "", a feature not here and a feature named by its path (never a directory name): the active one
    for t in ["reversal:/f", "reversal:/g", "reversal:/h"] {
        record_ruling(&own(&root), t, &w, "round-arbiter", None, false).unwrap();
    }
    assert_eq!(rows(&root).len(), 3);
    // a plan round naming 449's task: filed there, its accept applied to 449's plan, and said so
    let file = rule_file(&root, "a.json", &accept());
    let r = run(
        &root,
        &[
            "ruled",
            "round:spec-fidelity|plan:449-y#T05@3",
            &file,
            "--as",
            "round-arbiter",
        ],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout
            .contains("recorded in specs/open/features/449-y/tasks/F449.T05.md"),
        "{}",
        r.stdout
    );
    assert!(
        r.stdout
            .contains("of T05's section recorded CLEAR: ## T05 the bath"),
        "{}",
        r.stdout
    );
    assert!(!root
        .join("specs/open/features/999-x/plan-review.json")
        .exists());
    refused(
        record_ruling(
            &own(&root),
            "round:spec-fidelity|plan:449-y#T05@3",
            &accept(),
            "round-arbiter",
            None,
            false,
        ),
        "already ruled",
    );
    // a batch's member owed in 449 is filed there too, and its plan accept applied there
    owe(
        &root,
        &json!({"ask:449-T05-again": {"kind": "ask", "unit": "", "feature": "449-y", "t": 1, "review": "plan"}}),
    );
    let batch = rule_file(
        &root,
        "b.json",
        &json!({"ruling": "accept", "why": "fine", "triggers": ["ask:449-T05-again"]}),
    );
    let r = run(&root, &["ruled-batch", &batch, "--as", "round-arbiter"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.contains("of T05's section recorded CLEAR"),
        "{}",
        r.stdout
    );
    assert!(super::super::home::ruled_in(&other).contains_key("ask:449-T05-again"));
    refused(
        record_batch(
            &own(&root),
            &json!({"ruling": "continue", "why": "w", "triggers": ["ask:449-T05-again"]}),
            "round-arbiter",
            None,
        ),
        "already ruled: ask:449-T05-again",
    );
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruled_in_named_feature.
#[test]
fn an_ask_is_filed_under_its_feature_or_refused() {
    let root = clone_at("home-ask");
    tasks(&root.join("specs/open/features/999-x"), "- [ ] T01 a\n");
    for (args, said) in [
        (
            vec!["ask", "998-elsewhere", "why is this here"],
            "names feature 998, which 0 directories",
        ),
        (
            vec!["ask", "999-T377-q", "why is this here", "plan"],
            "names T377, no task of 999-x",
        ),
        (
            vec!["ask", "about-T377", "why is this here", "plan"],
            "names T377, no task of 999-x",
        ),
        (
            vec!["ask", "999-t377-q", "why is this here", "plan"],
            "names T377, no task of 999-x",
        ),
    ] {
        let r = run(&root, &args);
        assert_eq!(r.code, 2, "{args:?}: {}", r.stderr);
        assert!(r.stderr.contains(said), "{args:?}: {}", r.stderr);
        assert!(r.stderr.contains("`ask:<NNN>-<slug>`"), "{}", r.stderr);
    }
    assert!(!root.join(".git/arbiter-owed.json").exists());
    let r = run(&root, &["ask", "999-T01-q", "why is this here", "plan"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        owed_at(&root.join(".git"))["ask:999-T01-q"]["feature"],
        "999-x"
    );
    // no feature resolves: refused at filing, never filed as feature ""
    let orphan = clone_at("home-ask-orphan");
    std::fs::remove_file(orphan.join(".tooling/feature.json")).unwrap();
    let r = run(&orphan, &["ask", "foo", "why is this here"]);
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(
        r.stderr.contains("no feature to file ask:foo under"),
        "{}",
        r.stderr
    );
    assert!(!orphan.join(".git/arbiter-owed.json").exists());
    let r = run(&orphan, &["ask", "foo-T01", "why is this here", "plan"]);
    assert!(
        r.stderr.contains("names T01, no task of no feature"),
        "{}",
        r.stderr
    );
    // an owed file that cannot be written: not filed, and said so
    std::fs::remove_file(root.join(".git/arbiter-owed.json")).unwrap();
    std::fs::create_dir(root.join(".git/arbiter-owed.json")).unwrap();
    let r = run(&root, &["ask", "999-T01-r", "why is this here"]);
    assert_eq!(r.code, 1, "{}", r.stderr);
    assert!(
        r.stderr.contains("ask:999-T01-r was not filed"),
        "{}",
        r.stderr
    );
}

// An ask that names no feature is refused where the active one is closed: its ruling's open fix would be filed in the closed feature's
// `arbiter.jsonl` and hold that folder back from filing. A filed ask says the feature it went to.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruled_in_named_feature.
#[test]
fn an_ask_under_a_closed_active_feature_is_refused_and_a_filed_one_names_its_feature() {
    let root = clone_at("home-ask-closed");
    std::fs::write(
        root.join("specs/open/features/999-x/spec.md"),
        "# t\n\n**Status**: Done 2026-12-08\n\n## Body\n\ntext\n",
    )
    .unwrap();
    std::fs::create_dir_all(root.join("specs/open/features/477-open")).unwrap();
    let r = run(&root, &["ask", "tip-broken", "why is this here"]);
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(
        r.stderr.contains("the active feature 999-x is closed"),
        "{}",
        r.stderr
    );
    assert!(r.stderr.contains("`ask:<NNN>-<slug>`"), "{}", r.stderr);
    assert!(!root.join(".git/arbiter-owed.json").exists());
    // a lane batch's own ask is the lane's feature's, whatever is active
    let r = run(&root, &["ask", "lane-254-closing", "why is this here"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("recorded under 477-open"), "{}", r.stdout);
    // the same question naming the open feature it belongs to is filed there, and says so
    let r = run(&root, &["ask", "477-tip-broken", "why is this here"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout
            .contains("ask:477-tip-broken recorded under 477-open (its ruling goes to feature 477, in the file of the task it is about, else rulings/)"),
        "{}",
        r.stdout
    );
    assert_eq!(
        owed_at(&root.join(".git"))["ask:477-tip-broken"]["feature"],
        "477-open"
    );
}

// An ask given its feature (`--feature`, `make arbiter-ask F=`) is filed, bundled and ruled there, so that its open fix holds that
// feature's ticks alone. In the active feature it would refuse every tick of work it has nothing to do with.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruled_in_named_feature.
#[test]
fn an_ask_given_its_feature_is_filed_and_ruled_there_never_in_the_active_one() {
    let root = clone_at("home-ask-given");
    let other = root.join("specs/open/features/483-other");
    std::fs::create_dir_all(&other).unwrap();
    tasks(&other, "- [ ] T12 the fix\n");
    let ask = |subject: &str, review: &str, f: &str| {
        run(
            &root,
            &["ask", subject, "why is this here", review, "--feature", f],
        )
    };
    let r = ask("refs-json-cascade", "", "483");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.contains("recorded under 483-other"),
        "{}",
        r.stdout
    );
    let owed = owed_at(&root.join(".git"));
    assert_eq!(owed["ask:refs-json-cascade"]["feature"], "483-other");
    let fault = json!({"ruling": "process-fault", "why": "the check refuses correct work", "tooling_fix": "stop comparing named_by", "fix_minutes": 193});
    record_ruling(
        &own(&root),
        "ask:refs-json-cascade",
        &fault,
        "round-arbiter",
        None,
        false,
    )
    .unwrap();
    assert_eq!(
        super::open_fixes(&other),
        vec![(
            "ask:refs-json-cascade".to_owned(),
            "stop comparing named_by".to_owned()
        )]
    );
    assert!(super::open_fixes(&root.join("specs/open/features/999-x")).is_empty());
    // Catches the standalone tasks' home refused as no feature where it is given by its key, as every other tool takes it.
    std::fs::create_dir_all(root.join("specs/open/standalone-tasks")).unwrap();
    let r = ask("a-cap", "", "standalone");
    assert_eq!(r.code, 0, "{}", r.stderr);
    let owed = owed_at(&root.join(".git"));
    assert_eq!(owed["ask:a-cap"]["feature"], "standalone-tasks");
    // the directory's name is taken as its number is; a plan review's tasks are the given feature's
    let r = ask("T12-plan", "plan", "483-other");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        owed_at(&root.join(".git"))["ask:T12-plan"]["feature"],
        "483-other"
    );
    for (subject, f, said) in [
        ("q", "998", "--feature 998 names no feature under specs/"),
        (
            "999-q",
            "483",
            "ask:999-q names 999-x and --feature 483-other",
        ),
        (
            "lane-483-T01",
            "999-x",
            "names 483-other and --feature 999-x",
        ),
        ("T13-plan", "483", "names T13, no task of 483-other"),
    ] {
        let r = ask(
            subject,
            if subject.ends_with("plan") {
                "plan"
            } else {
                ""
            },
            f,
        );
        assert_eq!(r.code, 2, "{subject}: {}", r.stderr);
        assert!(r.stderr.contains(said), "{subject}: {}", r.stderr);
    }
    let r = run(
        &root,
        &["ask", "q", "why is this here", "", "--fature", "483"],
    );
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(
        r.stderr
            .contains("takes --feature <feature> after REVIEW, not '--fature'"),
        "{}",
        r.stderr
    );
    assert!(owed_at(&root.join(".git")).get("ask:q").is_none());
}

#[test]
fn the_named_feature_reads_each_form() {
    let root = clone_at("home-named");
    let r = own(&root);
    assert_eq!(named(&r, "round:quote-check|q:1@3", "").unwrap(), None);
    assert_eq!(named(&r, "ask:foo", "").unwrap(), None);
    assert_eq!(named(&r, "ask:foo", "plan").unwrap(), None);
    assert_eq!(
        named(&r, "round:spec-fidelity|999-x#1@6", "").unwrap(),
        Some(root.join("specs/open/features/999-x"))
    );
    assert_eq!(
        named(&r, "ask:999-a", "").unwrap(),
        Some(root.join("specs/open/features/999-x"))
    );
    std::fs::create_dir_all(root.join("specs/open/features/999-y")).unwrap();
    assert!(named(&r, "ask:999-a", "")
        .unwrap_err()
        .contains("which 2 directories"));
    let orphan = clone_at("home-named-orphan");
    std::fs::remove_file(orphan.join(".tooling/feature.json")).unwrap();
    assert!(resolve(&own(&orphan), "ask:x")
        .unwrap_err()
        .contains("no active feature"));
}

// The tripwire's row names the landing that tripped it (`home`, `tasks`, from `tree`'s `state::second_red_gate`). The ruling is filed
// there, and its part B is owed by the landing's tasks still open, never by the active task of the feature that the clone's
// `.tooling/feature.json` points at, which may be another.
#[test]
fn a_red_gate_ruling_is_filed_under_the_landing_that_tripped_it() {
    for home in ["specs/open/features/461-x", "specs/open/features/461-x"] {
        filed_under_the_landing(home);
    }
}

// The case above, the landing's feature standing at `home`.
fn filed_under_the_landing(home: &str) {
    let root = clone_at("home-red-gate");
    std::fs::create_dir_all(root.join("docs/process")).unwrap();
    std::fs::write(root.join("docs/process/approach-checklist.md"), "1. one\n").unwrap();
    let active = root.join("specs/open/features/999-x");
    tasks(&active, "- [ ] T22 waiting\n");
    plan_files(&active, "# p\n\n### T22 w\n");
    let landing = root.join(home);
    std::fs::create_dir_all(&landing).unwrap();
    tasks(
        &landing,
        "- [x] T63 landed\n- [ ] T74 open\n- [ ] T81 other\n",
    );
    plan_files(&landing, "# p\n\n### T74 a\n");
    owe(
        &root,
        &json!({"red-gate@1": {"kind": "red-gate", "detail": "a second red make done in a row", "unit": "", "t": 1, "home": "461-x", "tasks": ["T74", "T63"]}}),
    );
    let file = rule_file(
        &root,
        "r.json",
        &json!({"ruling": "continue", "why": "w", "what": "again"}),
    );
    let r = run(
        &root,
        &["ruled", "red-gate@1", &file, "--as", "round-arbiter"],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let here = "open/features/461-x/rulings/red-gate.jsonl;";
    assert!(r.stdout.contains(here), "{}", r.stdout);
    assert!(rows(&root).is_empty());
    let filed = karo_records::features::rulings::text(&landing);
    assert!(
        filed.contains("\"trigger\": \"red-gate@1\"")
            && filed.contains("\"tasks\": [\"T74\", \"T63\"]")
    );
    let owed = std::fs::read_to_string(root.join(".git/approach-owed.json")).unwrap();
    assert!(owed.contains("\"feature\": \"461-x\"") && owed.contains("\"task\": \"T74\""));
    // by its `"task"` field, never the bare id: the file's `utc` reads `...T22:...` for an hour of each day
    for other in ["T22", "T63", "T81"] {
        assert!(!owed.contains(&format!("\"task\": \"{other}\"")), "{owed}");
    }
    assert!(r.stdout.contains("T74 owes the checklist's"));
    // a landing whose tasks have all landed owes no part B, and charges no other task
    owe(
        &root,
        &json!({"red-gate@2": {"kind": "red-gate", "unit": "", "t": 2, "home": "461-x", "tasks": ["T63"]}}),
    );
    std::fs::remove_file(root.join(".git/approach-owed.json")).unwrap();
    let r = run(
        &root,
        &["ruled", "red-gate@2", &file, "--as", "round-arbiter"],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(!root.join(".git/approach-owed.json").exists());
    assert!(!r.stdout.contains("owes the checklist"), "{}", r.stdout);
}

// `git` in `at`, which must succeed.
pub(super) fn git_in(at: &Path, args: &[&str]) {
    karo_gate_core::ci::fixtures::git(at, args);
}

// The develop branch layout: the main checkout `<tmp>/m` holds the common directory, and the coordinator's tree
// `<tmp>/m/.worktrees/coordinator` (its `.git` a file) is the one the registry names.
pub(super) fn checkout(tag: &str) -> (karo_os::tempdir::Held<PathBuf>, PathBuf, PathBuf) {
    let base = karo_os::tempdir::TempDir::new(&format!("gate-arbiter-{tag}"));
    let top = std::fs::canonicalize(&base).unwrap();
    let m = top.join("m");
    std::fs::create_dir_all(&m).unwrap();
    // held in memory, the files on disk
    karo_os::testkit::git::run(&m.to_string_lossy(), &["init", "-q"]);
    git_in(
        &m,
        &[
            "-c",
            "user.email=t@t",
            "-c",
            "user.name=t",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "base",
        ],
    );
    git_in(
        &m,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            ".worktrees/coordinator",
        ],
    );
    let coord = m.join(".worktrees/coordinator");
    let entry = karo_text::builder_pool::Tree {
        tree: coord.clone(),
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&m.join(".git"), &[entry]).unwrap();
    (base.hold(top), m, coord)
}

// A ruling in the coordinator's tree clears the one owed file, the main checkout's common directory's, which every tree under it
// shares.
#[test]
fn in_the_develop_branch_layout_a_ruling_clears_the_one_owed_file() {
    let (_held, m, coord) = checkout("layout-pop");
    let common = m.join(".git");
    std::fs::create_dir_all(coord.join("specs/open/features/999-x")).unwrap();
    std::fs::create_dir_all(coord.join(".tooling")).unwrap();
    std::fs::write(
        coord.join(".tooling/feature.json"),
        r#"{"feature_directory": "specs/open/features/999-x"}"#,
    )
    .unwrap();
    owe(
        &m,
        &json!({"ask:a": {"kind": "ask", "unit": "", "feature": "999-x", "t": 1}}),
    );
    let w = json!({"ruling": "continue", "why": "w"});
    record_ruling(&own(&coord), "ask:a", &w, "round-arbiter", None, false).unwrap();
    assert_eq!(owed_at(&common), json!({}));
    assert!(coord
        .join("specs/open/features/999-x/rulings/a.jsonl")
        .is_file());
}

// A tree outside any repository has no common directory to share, so its trigger is popped from its own owed file alone.
#[test]
fn a_tree_in_no_git_tree_pops_its_own_owed_file_alone() {
    let d = karo_os::tempdir::TempDir::new("arbiter-home-lone");
    let root = d.path().join("lone");
    std::fs::create_dir_all(&root).unwrap();
    assert_eq!(
        super::super::home::pop_ruled(&root, &root.join("specs/open/features/999-x"), "cascade@1"),
        Ok(())
    );
}

// [`checkout`] with features 463 and 474 in the coordinator's tree, 474 active by `.tooling/feature.json`, and the lane's tree
// `<tmp>/m/.worktrees/check` beside it, which holds the specs too (as a batch's reset leaves them).
pub(super) fn coordinator_and_check(
    tag: &str,
) -> (karo_os::tempdir::Held<PathBuf>, PathBuf, PathBuf, PathBuf) {
    let (held, m, coord) = checkout(tag);
    git_in(
        &m,
        &["worktree", "add", "-q", "--detach", ".worktrees/check"],
    );
    let check = m.join(".worktrees/check");
    for tree in [&coord, &check] {
        for (f, request) in [
            ("463-layout", "the GM on 463"),
            ("474-docs", "the GM on 474"),
        ] {
            let d = tree.join("specs/open/features").join(f);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("request.md"), format!("{request}\n")).unwrap();
            std::fs::write(d.join("spec.md"), format!("# spec of {f}\n")).unwrap();
        }
        std::fs::create_dir_all(tree.join(".tooling")).unwrap();
        std::fs::write(
            tree.join(".tooling/feature.json"),
            r#"{"feature_directory": "specs/open/features/474-docs"}"#,
        )
        .unwrap();
    }
    (held, m, coord, check)
}

// An ask whose subject names its feature (`lane-<feature>-<task>`, `spec-<feature>-<task>`) is that feature's and not the active
// one's, and its bundle carries that feature's request and spec. Its ruling is recorded in the coordinator's tree, where the lane's
// repair step reads it (`lane::runner::run::eject::file_ruled`): the lane's own tree is wiped at its next reset.
#[test]
fn an_ask_naming_its_feature_is_ruled_there_in_the_coordinator_s_tree() {
    let (_held, m, coord, check) = coordinator_and_check("t50-lane");
    let w = json!({"ruling": "continue", "why": "w", "what": "file the repair"});
    // asked in the lane's tree, as the runner asks it; ruled there, as the bundle's root line sent the arbiter
    for (tree, subject) in [
        (&check, "lane-463-T069"),
        (&coord, "lane-463-T043"),
        (&coord, "spec-463-T028"),
    ] {
        let r = run(
            tree,
            &[
                "ask",
                subject,
                "is the ejected change worth another attempt",
            ],
        );
        assert_eq!(r.code, 0, "{subject}: {}", r.stderr);
        let trigger = format!("ask:{subject}");
        assert_eq!(
            owed_at(&m.join(".git"))[&trigger]["feature"],
            "463-layout",
            "{subject}"
        );
        let out = tree.join(format!("bundle-{subject}"));
        let b = run(
            tree,
            &[
                "bundle",
                &trigger,
                "--root",
                &tree.to_string_lossy(),
                "--out",
                &out.to_string_lossy(),
            ],
        );
        assert_eq!(b.code, 0, "{subject}: {}", b.stderr);
        assert_eq!(
            std::fs::read_to_string(out.join("request.md")).unwrap(),
            "the GM on 463\n",
            "{subject}: the bundle carries the named feature's request"
        );
        assert_eq!(
            std::fs::read_to_string(out.join("spec.md")).unwrap(),
            "# spec of 463-layout\n"
        );
        let manifest = std::fs::read_to_string(out.join("MANIFEST.md")).unwrap();
        assert!(
            manifest.contains(&format!(
                "Clone root (for `make arbiter-ruled`): {}",
                coord.display()
            )),
            "{manifest}"
        );
        record_ruling(&own(tree), &trigger, &w, "round-arbiter", None, false).unwrap();
        assert!(
            karo_check_rounds::checks::arbiter::rulings_of(
                &coord.join("specs/open/features/463-layout")
            )
            .contains_key(&trigger),
            "{subject}: ruled in the coordinator's 463"
        );
    }
    for tree in [&coord, &check] {
        assert!(
            karo_records::features::rulings::text(&tree.join("specs/open/features/474-docs"))
                .is_empty()
        );
    }
    assert!(
        karo_records::features::rulings::text(&check.join("specs/open/features/463-layout"))
            .is_empty()
    );
    // a lane batch's own number is no feature: `lane-124-fixup` is the active feature's where the tree has no lane feature
    let r = run(
        &coord,
        &["ask", "lane-124-fixup", "is the fix-up worth another round"],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        owed_at(&m.join(".git"))["ask:lane-124-fixup"]["feature"],
        "474-docs"
    );
    // a subject naming a feature no directory holds is refused, as `ask:<NNN>-...` is
    let r = run(
        &coord,
        &["ask", "lane-998-T01", "is this worth another attempt"],
    );
    assert_eq!(r.code, 2, "{}", r.stderr);
    assert!(r.stderr.contains("names feature 998"), "{}", r.stderr);
}

// A lane batch's ask goes to the lane's record where the tree has one, not to the active feature: asked in the lane's tree, recorded
// in the coordinator's lane feature.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruled_in_named_feature.
#[test]
fn a_lane_batch_s_ask_is_ruled_in_the_lane_s_feature() {
    let (_held, m, coord, check) = coordinator_and_check("t36-lane");
    let w = json!({"ruling": "continue", "why": "w", "what": "file the repair"});
    let lane = format!("{}-lane", karo_check_rounds::checks::arbiter::LANE_FEATURE);
    for tree in [&coord, &check] {
        std::fs::create_dir_all(tree.join("specs/open/features").join(&lane)).unwrap();
    }
    let r = run(
        &check,
        &["ask", "lane-254-closing", "end the batch, nothing ejected"],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert_eq!(
        owed_at(&m.join(".git"))["ask:lane-254-closing"]["feature"],
        lane.as_str()
    );
    record_ruling(
        &own(&check),
        "ask:lane-254-closing",
        &w,
        "round-arbiter",
        None,
        false,
    )
    .unwrap();
    assert!(karo_check_rounds::checks::arbiter::rulings_of(
        &coord.join("specs/open/features").join(&lane)
    )
    .contains_key("ask:lane-254-closing"));
    assert!(
        karo_records::features::rulings::text(&coord.join("specs/open/features/474-docs"))
            .is_empty()
    );
    assert!(karo_check_rounds::checks::arbiter::rulings_at(
        &check,
        &check.join("specs/open/features").join(&lane)
    )
    .contains_key("ask:lane-254-closing"));
}

// A record check's round is filed and ruled in the feature its count began in, which the owed row names, whatever feature is active,
// because the round guard reads its rulings there. The ruling is written in the coordinator's tree when it is ruled from the lane's,
// and is read there from the lane's tree too: a cap that reads only the tree it runs in never sees the `continue` that lifts it.
#[test]
fn a_record_round_is_ruled_in_its_unit_s_home_feature_and_read_there_from_the_tree_that_asked() {
    let (_held, m, coord, check) = coordinator_and_check("t50-round");
    for tree in [&coord, &check] {
        std::fs::create_dir_all(tree.join("specs/open/features/451-home")).unwrap();
    }
    owe(
        &m,
        &json!({"round:record-format|q:0097@3": {"kind": "round", "unit": "record-format|q:0097", "feature": "451-home", "t": 1}}),
    );
    let w = json!({"ruling": "continue", "why": "w"});
    record_ruling(
        &own(&check),
        "round:record-format|q:0097@3",
        &w,
        "round-arbiter",
        None,
        false,
    )
    .unwrap();
    let home =
        karo_check_rounds::checks::arbiter::rulings_of(&coord.join("specs/open/features/451-home"));
    assert!(home.contains_key("round:record-format|q:0097@3"));
    assert_eq!(
        karo_check_rounds::checks::arbiter::continues_of(&home, "round:record-format|q:0097@", 0),
        1
    );
    assert!(
        karo_records::features::rulings::text(&coord.join("specs/open/features/474-docs"))
            .is_empty()
    );
    assert!(
        karo_records::features::rulings::text(&check.join("specs/open/features/451-home"))
            .is_empty()
    );
    let from_check = karo_check_rounds::checks::arbiter::rulings_at(
        &check,
        &check.join("specs/open/features/451-home"),
    );
    assert_eq!(
        karo_check_rounds::checks::arbiter::continues_of(
            &from_check,
            "round:record-format|q:0097@",
            0
        ),
        1
    );
}

// A ruling that falls to the active feature, asked in a tree where that feature is open, is recorded in the coordinator's tree also where the
// feature is closed there. Written in the asking tree it is lost at that tree's next reset.
#[test]
fn a_ruling_in_the_active_feature_goes_to_the_coordinator_s_tree_though_it_is_closed_there() {
    let (_held, m, coord, check) = coordinator_and_check("s1643-closed");
    let closed = coord.join("specs/closed/features/474-docs");
    std::fs::create_dir_all(coord.join("specs/closed/features")).unwrap();
    std::fs::rename(coord.join("specs/open/features/474-docs"), &closed).unwrap();
    let trigger = "round:record-format|q:0097";
    owe(
        &m,
        &json!({trigger: {"kind": "round", "unit": "record-format|q:0097", "t": 1}}),
    );
    let w = json!({"ruling": "continue", "why": "w"});
    record_ruling(&own(&check), trigger, &w, "round-arbiter", None, false).unwrap();
    assert!(karo_check_rounds::checks::arbiter::rulings_of(&closed).contains_key(trigger));
    let asked = check.join("specs/open/features/474-docs");
    assert!(karo_records::features::rulings::text(&asked).is_empty());
    assert!(karo_check_rounds::checks::arbiter::rulings_at(&check, &asked).contains_key(trigger));
}

// A plan review's ruling (`make arbiter-ask REVIEW=plan`, or a plan round's cap) is recorded in the builder's tree that holds its task
// or, where none does, in the tree it is ruled from: that tree's plan section was judged, and its commit carries the verdict to the
// tick. Every other ask goes to the coordinator's.
#[test]
fn a_plan_review_s_ruling_stays_in_the_tree_that_asked_it() {
    let (_held, m, coord, check) = coordinator_and_check("t59-plan");
    for tree in [&coord, &check] {
        let d = tree.join("specs/open/features/463-layout");
        tasks(&d, "- [ ] T05 the bath\n- [ ] T06 the well\n");
        plan_files(&d, PLAN);
        std::fs::write(tree.join(".fake-answer"), "ok").unwrap();
    }
    let accept = rule_file(&check, "a.json", &accept());
    // an ask with REVIEW=plan, asked, bundled and ruled in the builder's tree
    let r = run(
        &check,
        &[
            "ask",
            "463-T05-third-plan-round",
            "is the plan section right now",
            "plan",
        ],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let trigger = "ask:463-T05-third-plan-round";
    let out = check.join("bundle-plan");
    let b = run(
        &check,
        &[
            "bundle",
            trigger,
            "--root",
            &check.to_string_lossy(),
            "--out",
            &out.to_string_lossy(),
        ],
    );
    assert_eq!(b.code, 0, "{}", b.stderr);
    let manifest = std::fs::read_to_string(out.join("MANIFEST.md")).unwrap();
    assert!(
        manifest.contains(&format!(
            "Clone root (for `make arbiter-ruled`): {}",
            check.display()
        )),
        "{manifest}"
    );
    // a plan round's cap, owed in the builder's tree
    let round = "round:spec-fidelity|plan:463-layout#T06@3";
    let mut owed = owed_at(&m.join(".git"));
    owed[round] = json!({"kind": "round", "unit": "spec-fidelity|plan:463-layout#T06", "feature": "463-layout", "t": 1});
    owe(&m, &owed);
    for t in [trigger, round] {
        let said = run(&check, &["ruled", t, &accept, "--as", "round-arbiter"]);
        assert_eq!(said.code, 0, "{t}: {}", said.stderr);
        assert!(
            said.stdout.contains("recorded CLEAR"),
            "{t}: {}",
            said.stdout
        );
        assert!(
            karo_check_rounds::checks::arbiter::rulings_of(
                &check.join("specs/open/features/463-layout")
            )
            .contains_key(t),
            "{t}: ruled in the builder's tree"
        );
    }
    let review: Value = serde_json::from_str(
        &karo_records::features::review_record::text(&check.join("specs/open/features/463-layout"))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(review["tasks"]["T05"]["declared"], "round-arbiter");
    // T06 has no section of its own in PLAN, so the round's accept is the whole plan's
    assert_eq!(
        review["blocks"]["## Shared"]["declared"], "round-arbiter",
        "{review}"
    );
    assert!(
        karo_records::features::rulings::text(&coord.join("specs/open/features/463-layout"))
            .is_empty()
    );
    assert!(!coord
        .join("specs/open/features/463-layout/plan-review.json")
        .exists());
    // the same tree's ask with no REVIEW=plan is still the coordinator's
    let r = run(
        &check,
        &[
            "ask",
            "lane-463-T05",
            "is the ejected change worth another attempt",
        ],
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    record_ruling(
        &own(&check),
        "ask:lane-463-T05",
        &json!({"ruling": "continue", "why": "w", "what": "file the repair"}),
        "round-arbiter",
        None,
        false,
    )
    .unwrap();
    assert!(karo_check_rounds::checks::arbiter::rulings_of(
        &coord.join("specs/open/features/463-layout")
    )
    .contains_key("ask:lane-463-T05"));
}
