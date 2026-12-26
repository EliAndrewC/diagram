// `l7r-gate open-features` over scratch trees: every flag, the report's groupings, a session clone left unread, the check's two
// refusals and the work budget's view.

use l7r_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use l7r_gate_core::ci::fixtures::{commit, git, held_repo as repo, put, scratch};
use serde_json::json;

use super::work_budget_view::lines;
use super::{cli, truthy};

const VOCAB: &str = r#"{"tags": {"hamlet": {"stage": "now"}, "village": {"stage": "village"}, "town": {"stage": "town"}, "tooling": {"stage": "now"}}, "aliases": {"every tier": ["hamlet", "village", "town"]}, "placeholders": {"village": "380-village"}}"#;

fn run(cwd: &Path, args: &[&str]) -> super::Reply {
    cli(
        &args.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>(),
        cwd,
    )
}

// A tree of features in each state, with its vocabulary.
fn tree(root: &Path) {
    put(root, ".tooling/affects.json", VOCAB);
    put(
        root,
        "specs/open/features/1-filed/spec.md",
        "# Feature 1: Filed\n**Affects**: hamlet\n",
    );
    put(
        root,
        "specs/open/features/2-planned/spec.md",
        "# Planned\n**Affects**: every tier\n",
    );
    task_files(&root.join("specs/open/features/2-planned"), "- [ ] T1 a\n");
    put(
        root,
        "specs/open/features/3-going/spec.md",
        "# Going\n**Affects**: town\n",
    );
    task_files(
        &root.join("specs/open/features/3-going"),
        "- [x] T1 a\n- [ ] T2 b\n- [ ] T3 c\n",
    );
    put(
        root,
        "specs/open/features/380-village/spec.md",
        "# Village\n**Affects**: village\n",
    );
    put(
        root,
        "specs/open/features/4-done/spec.md",
        "# Done\n**Status**: Done (2026-10-10)\n",
    );
    task_files(&root.join("specs/open/features/5-ticked"), "- [x] T1 a\n");
    put(
        root,
        "specs/open/features/6-review/spec.md",
        "# Review\n**Affects**: tooling\n",
    );
    task_files(
        &root.join("specs/open/features/6-review"),
        "- [x] T1 a\n- [ ] GM review\n",
    );
    put(
        root,
        "specs/open/features/6-review/gm-review.jsonl",
        "{\"row\": 1}\n",
    );
}

#[test]
fn the_report_groups_the_open_by_stage_and_lists_the_closed() {
    let dir = repo("todo-report");
    tree(&dir);
    let r = run(&dir, &["--root", &dir.to_string_lossy(), "--all"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.starts_with("FILED (2)\n  owed at now (1)\n    1-filed  Filed  [hamlet]  not begun\n  owed at village (1)\n    380-village  Village  [village]  not begun\n\nPLANNED (1)\n  owed at now (1)\n    2-planned  Planned  0/1  [hamlet, village, town]\n"));
    assert!(r
        .stdout
        .contains("  owed at town (1)\n    3-going  Going  1/3  [town]\n"));
    assert!(r.stdout.contains(
        "DONE - GM REVIEW PENDING (1)\n  owed at now (1)\n    6-review  Review  1/2  [tooling]\n"
    ));
    assert!(r.stdout.contains("CLOSED (2)\n  4-done  Done  Done (2026-10-10)\n  5-ticked  ticked  (no spec.md)  every task ticked\n"));
    assert!(r
        .stdout
        .ends_with("open: 2 filed, 1 planned, 1 in progress; closed: 2\n"));
    let log = std::fs::read_to_string(dir.join(".git/tool-usage.jsonl")).unwrap();
    assert!(
        log.contains("\"tool\": \"open-features\", \"kind\": \"check\", \"outcome\": \"passed\"")
    );
    let by = run(&dir, &["--root", &dir.to_string_lossy(), "--by-affects"]);
    assert!(by
        .stdout
        .contains("PLANNED (1)\n  affects hamlet (1)\n    2-planned"));
    assert!(by.stdout.contains("  affects village (1)\n    380-village"));
    let bare = scratch("todo-bare");
    task_files(&bare.join("specs/open/features/9-x"), "- [ ] T1\n");
    let by = run(&bare, &["--root", &bare.to_string_lossy(), "--by-affects"]);
    assert!(by
        .stdout
        .contains("  affects NOTHING NAMED (make open-features CHECK=1 says how to set it) (1)\n"));
}

#[test]
fn a_tag_filter_keeps_the_features_carrying_it_and_refuses_an_unknown_tag() {
    let dir = repo("todo-affects");
    tree(&dir);
    let root = dir.to_string_lossy().into_owned();
    let r = run(&dir, &["--root", &root, "--affects", "Town"]);
    assert!(r.stdout.starts_with("affects town\n\nFILED (0)\n"));
    assert!(r
        .stdout
        .ends_with("open: 0 filed, 1 planned, 1 in progress; closed: 0 (affects town)\n"));
    let bad = run(&dir, &["--root", &root, "--affects", "town, castles"]);
    assert_eq!(bad.code, 2);
    assert_eq!(
        bad.stderr,
        "open-features: AFFECTS names no tag it knows: castles\nTags: hamlet, village, town, tooling, every tier.\n"
    );
    let none = run(&dir, &["--root", &root, "--affects", " , "]);
    assert!(none.stderr.contains("knows:  , \n"));
    let log = std::fs::read_to_string(dir.join(".git/tool-usage.jsonl")).unwrap();
    assert!(log.contains("\"outcome\": \"refused\""));
}

#[test]
fn the_check_names_the_missing_tags_and_the_features_outside_their_placeholder() {
    let dir = repo("todo-check");
    let root = dir.to_string_lossy().into_owned();
    assert_eq!(run(&dir, &["--root", &root, "--check"]).code, 0);
    task_files(&dir.join("specs/open/features/7-x"), "- [ ] T1\n");
    // no vocabulary: nothing to check
    assert_eq!(run(&dir, &["--root", &root, "--check"]).code, 0);
    tree(&dir);
    put(
        &dir,
        "specs/open/features/8-y/spec.md",
        "# Y\n**Affects**: castles\n",
    );
    put(
        &dir,
        "specs/open/features/9-z/spec.md",
        "# Z\n**Affects**: town\n",
    );
    put(
        &dir,
        "specs/open/features/10-w/spec.md",
        "# W\n**Owed at**: village\n**Affects**: hamlet\n",
    );
    put(&dir, "specs/open/features/11-v/spec.md", "# V\n");
    let r = run(&dir, &["--root", &root, "--check"]);
    assert_eq!(r.code, 1);
    assert!(r.stderr.starts_with("open-features: 3 open feature(s) do not say what they affect:\n  specs/open/features/7-x/spec.md  (no spec.md - write one first)\n  specs/open/features/8-y/spec.md  (unknown: castles)\n  specs/open/features/11-v/spec.md  (no **Affects** line)\nAdd this line"));
    assert!(r
        .stderr
        .contains("Tags: hamlet, village, town, tooling, every tier.\nA new tag"));
    assert!(r.stderr.contains("  specs/open/features/10-w/  (owed at village): carry its text into specs/open/features/380-village/spec.md under '## Carried items' and close it '**Status**: Superseded by 380 (<date>): carried word for word ...'\n"));
    assert!(r.stderr.contains("open-features: 3 feature(s) owed at a tier not yet scripted sit outside that tier's placeholder:\n  specs/open/features/3-going/  (owed at town, which has no placeholder yet): make it the town tier's placeholder - add \"town\": \"3-going\" under \"placeholders\" in .tooling/affects.json\n"));
    assert!(r
        .stderr
        .contains("scripted kind too - hamlet, magistracy - if it is owed now.)\n"));
    // the closed ones of the fixture stand among the open, which is said last
    assert!(
        r.stderr.contains("specs/open/features/4-done"),
        "{}",
        r.stderr
    );
    put(
        &dir,
        ".tooling/affects.json",
        &VOCAB.replace("\"380-village\"", "5"),
    );
    assert!(run(&dir, &["--root", &root, "--check"])
        .stderr
        .contains("AttributeError"));
}

#[test]
fn the_single_answers_come_first_in_mains_order() {
    let dir = repo("todo-single");
    tree(&dir);
    let d = dir.join("specs/open/features/3-going");
    let at = d.to_string_lossy().into_owned();
    put(
        &dir,
        ".git/active-task",
        r#"{"feature": "3-going", "task": "T2"}"#,
    );
    let held = run(&dir, &["--holding", &at, "--check", "--state", &at]);
    assert_eq!(
        held.stdout,
        "T2 [touches: none] b  <- the active task (make task-start), open: hand it in with make builder-done F=3 T=T2\n"
    );
    assert_eq!(run(&dir, &["--closed-by-status", &at]).stdout, "no\n");
    let done = dir
        .join("specs/open/features/4-done")
        .to_string_lossy()
        .into_owned();
    assert_eq!(
        run(&dir, &["--closed-by-status", &done, "--state", &at]).stdout,
        "yes\n"
    );
    assert_eq!(run(&dir, &["--state", &at]).stdout, "in progress\n");
    assert_eq!(
        run(&dir, &["--holding", "", "--state", &done]).stdout,
        "closed\n"
    );
    let each = run(
        &dir,
        &[
            "--each-state",
            &at,
            &done,
            "/no/such",
            &format!("{at}/../4-done/"),
        ],
    );
    assert_eq!(each.stdout, "in progress\nclosed\nfiled\nclosed\n");
    let lines = std::fs::read_to_string(dir.join(".git/tool-usage.jsonl"))
        .unwrap()
        .lines()
        .count();
    assert_eq!(lines, 5, "--each-state records no run");
    std::fs::remove_file(d.join("tasks.md")).unwrap();
    std::os::unix::fs::symlink("/proc/self/mem", d.join("tasks.md")).unwrap();
    let unreadable = run(&dir, &["--each-state", &done, &at]);
    assert_eq!(unreadable.code, 1);
    assert!(unreadable.stdout.starts_with("closed\nerror: "));
    assert!(unreadable.stderr.contains("3-going: "));
    let broken = run(&dir, &["--state", &at]);
    assert_eq!(broken.code, 1);
    assert!(broken
        .stderr
        .starts_with("Traceback (most recent call last):\n"));
    let root = dir.to_string_lossy().into_owned();
    let given = run(&dir, &["--root", &root, "--each-state", &done]);
    assert_eq!((given.code, given.stdout.as_str()), (0, "closed\n"));
    // a broken vocabulary fails each form that reads it: `--state`, `--each-state` above the directory, and `--each-state --root`
    // before any line
    put(&dir, ".tooling/affects.json", "not json");
    assert!(run(&dir, &["--state", &done])
        .stderr
        .starts_with("Traceback"));
    let each = run(&dir, &["--each-state", &done]);
    assert_eq!(
        (each.code, each.stdout.as_str()),
        (
            1,
            "error: json.decoder.JSONDecodeError: expected ident at line 1 column 2\n"
        )
    );
    let given = run(&dir, &["--root", &root, "--each-state", &done]);
    assert_eq!((given.code, given.stdout.as_str()), (1, ""));
    assert!(given.stderr.starts_with("Traceback"));
    assert_eq!(run(&dir, &["--root", &root, "--affects", "town"]).code, 1);
    assert_eq!(run(&dir, &["--nonsense"]).code, 2);
}

// A session clone beside the tree, held in memory with its files on disk, its event log `hours` old.
fn clone(dir: &Path, name: &str, hours: u64) -> PathBuf {
    let c = dir.join(".clones").join(name);
    std::fs::create_dir_all(&c).unwrap();
    l7r_os::testkit::git::run(&c.to_string_lossy(), &["init", "-q", "-b", "main"]);
    git(&c, &["config", "user.email", "t@t"]);
    git(&c, &["config", "user.name", "t"]);
    tree(&c);
    task_files(&c.join("specs/open/features/4-done"), "- [x] T1\n");
    commit(&c, "x", "x\n");
    git(&c, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    put(&c, ".git/l7r-events/f.jsonl", "{}\n");
    let when = SystemTime::now() - Duration::from_secs(hours * 3600);
    std::fs::File::options()
        .write(true)
        .open(c.join(".git/l7r-events/f.jsonl"))
        .unwrap()
        .set_modified(when)
        .unwrap();
    c
}

// The develop branch's layout: the main checkout `diagram` holding the common directory, and the coordinator's worktree
// `.worktrees/coordinator` (its `.git` a file) named by the registry. Answers the world, the checkout, and the coordinator's tree
// with its features written as [`tree`] writes them.
fn layout(tag: &str) -> (l7r_os::tempdir::TempDir, PathBuf, PathBuf) {
    let world = scratch(tag);
    let checkout = world.join("diagram");
    let common = checkout.join(".git");
    let own = common.join("worktrees/coordinator");
    put(&own, "commondir", "../..\n");
    let coordinator = checkout.join(".worktrees/coordinator");
    put(
        &coordinator,
        ".git",
        &format!("gitdir: {}\n", own.display()),
    );
    let entry = l7r_text::builder_pool::Tree {
        tree: coordinator.clone(),
        feature: String::new(),
        tasks: vec![l7r_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_text::builder_pool::write(&common, &[entry]).unwrap();
    tree(&coordinator);
    task_files(
        &coordinator.join("specs/open/features/4-done"),
        "- [x] T1\n",
    );
    (world, checkout, coordinator)
}

// A tree's report is its own: a session clone under the main checkout's `.clones/` is not read, even one whose session is active
// and that holds a feature differently.
#[test]
fn a_session_clone_holding_a_feature_differently_is_not_read() {
    let (_world, checkout, root) = layout("todo-clones");
    let b = clone(&checkout, "b", 1);
    task_files(
        &b.join("specs/open/features/3-going"),
        "- [x] T1\n- [x] T2\n- [x] T3\n",
    );
    put(
        &b,
        "specs/open/features/4-done/spec.md",
        "# Done\n**Status**: Implemented\n",
    );
    task_files(
        &b.join("specs/open/features/4-done"),
        "- [x] T1\n- [ ] T2 reopened\n",
    );
    let r = run(&root, &["--root", &root.to_string_lossy(), "--all"]);
    assert!(!r.stdout.contains("[in "), "{}", r.stdout);
    assert!(
        r.stdout.contains("    3-going  Going  1/3  [town]"),
        "{}",
        r.stdout
    );
    assert!(r.stdout.contains("CLOSED (2)\n"), "{}", r.stdout);
    // a root that is there and holds no feature has none
    let away = scratch("todo-away");
    assert!(run(&away, &["--root", &away.to_string_lossy()])
        .stdout
        .ends_with("closed: 0\n"));
}

#[test]
fn feature_444s_row_carries_the_work_budgets_view() {
    let dir = repo("todo-444");
    task_files(&dir.join("specs/open/features/444-hamlet"), "- [ ] T1\n");
    let root = dir.to_string_lossy().into_owned();
    let r = run(&dir, &["--root", &root]);
    assert!(r.stdout.contains(
        "    444-hamlet  hamlet  0/1  (no spec.md)\n      work budget: no standing record yet"
    ));
    put(
        &dir,
        "docs/generated/work-budget.md",
        "| stage |\n| a | b | c |\r\n",
    );
    assert!(run(&dir, &["--root", &root])
        .stdout
        .contains("0/1  (no spec.md)\n        c (1): a (b)\n        moved since"));
    put(&dir, "docs/generated/work-budget.md", "| x |\n");
    assert_eq!(run(&dir, &["--root", &root]).code, 1);
}

#[test]
fn the_view_summarizes_the_record_and_what_moved() {
    let dir = scratch("todo-view");
    assert_eq!(lines(&dir).unwrap().len(), 1);
    put(
        &dir,
        "docs/generated/work-budget.md",
        "# Work budget\n\n| stage | ops @40 | exponent | budget @40 | ops @40 | status |\n|---|---|---|---|---|---|\n| **the whole roll** | 1 | 1.1 | 9 | 2,000 | WITHIN |\n| streets | - | - | - | 5 | WITHIN |\n| walls | - | - | - | - | OVER |\n| wells | 1 | 1 | 1 | 3 | WITHIN |\n",
    );
    assert_eq!(
        lines(&dir).unwrap(),
        [
            "work budget (docs/generated/work-budget.md): the whole roll 2,000 counted operations @40, exponent 1.1, budget 9, WITHIN",
            "  WITHIN (2): streets (5), wells (3)",
            "  OVER (1): walls",
            "  moved since the previous run (@40): none",
        ]
    );
    let run40 = |stages: serde_json::Value| json!({"summary": {"stages": stages}}).to_string();
    put(
        &dir,
        ".tooling/logs/work-budget/1.json",
        &run40(
            json!({"a": {"per": {"40": {"ops": 1500.5}}}, "b": {"per": {"40": {"ops": 7}}}, "roll": {"per": {"40": {"ops": 1}}}}),
        ),
    );
    // one run moves nothing
    assert!(lines(&dir).unwrap().last().unwrap().ends_with("none"));
    put(
        &dir,
        ".tooling/logs/work-budget/2.json",
        &run40(
            json!({"c": {"per": {"40": {"ops": -2_500_000}}}, "b": {"per": {"40": {"ops": 7.0}}}, "roll": {"per": {"40": {"ops": 2}}}, "d": {"per": {}}, "e": {"per": {"40": {"ops": true}}}}),
        ),
    );
    assert_eq!(
        lines(&dir).unwrap().last().unwrap(),
        "  moved since the previous run (@40): c 0 -> -2,500,000; e 0 -> 1; a 1,500 -> 0"
    );
    put(
        &dir,
        "docs/generated/work-budget.md",
        "| stage | x |\n| **the whole roll** | 1 |\n",
    );
    assert_eq!(lines(&dir).unwrap()[0], "work budget (docs/generated/work-budget.md): the whole roll - counted operations @40, exponent -, budget -, -");
    for bad in [
        json!([]).to_string(),
        json!({"summary": [1]}).to_string(),
        json!({"summary": {"stages": [1]}}).to_string(),
        run40(json!({"a": 1})),
        run40(json!({"a": {"per": [1]}})),
        run40(json!({"a": {"per": {"40": {"x": 1}}}})),
        run40(json!({"a": {"per": {"40": {"ops": "many"}}}})),
        "not json".to_owned(),
    ] {
        put(&dir, ".tooling/logs/work-budget/3.json", &bad);
        assert!(lines(&dir).is_err(), "{bad}");
    }
    put(
        &dir,
        ".tooling/logs/work-budget/3.json",
        &json!({"summary": {}}).to_string(),
    );
    assert!(lines(&dir)
        .unwrap()
        .last()
        .unwrap()
        .ends_with("c -2,500,000 -> 0; b 7 -> 0; e 1 -> 0"));
    std::fs::write(dir.join(".tooling/logs/work-budget/3.json"), b"\xff").unwrap();
    assert!(lines(&dir).is_err());
    std::fs::remove_file(dir.join(".tooling/logs/work-budget/3.json")).unwrap();
    std::fs::create_dir_all(dir.join(".tooling/logs/work-budget/3.json")).unwrap();
    assert!(lines(&dir).is_err());
    std::fs::write(dir.join("docs/generated/work-budget.md"), b"\xff").unwrap();
    assert!(lines(&dir).is_err());
}

#[test]
fn python_truth_of_a_placeholder() {
    for (v, want) in [
        (json!(null), false),
        (json!(true), true),
        (json!(0), false),
        (json!(""), false),
        (json!([1]), true),
        (json!({}), false),
    ] {
        assert_eq!(truthy(&v), want, "{v}");
    }
}

// The landing asks the holding boxes in process: the tasks it ticks are handed in, the run is recorded as the command records it,
// and a broken active-task mark fails with the command's traceback.
#[test]
fn the_landing_asks_the_holding_box_in_process() {
    // Asserts LANDING_TAKES_FINISHED_WORK.active_task_holds.
    let dir = repo("todo-holding-reply");
    tree(&dir);
    let at = dir
        .join("specs/open/features/3-going")
        .to_string_lossy()
        .into_owned();
    put(
        &dir,
        ".git/active-task",
        r#"{"feature": "3-going", "task": "T2"}"#,
    );
    let held = super::holding_reply(&at, "T9", &dir);
    assert!(held.stdout.contains("<- the active task"), "{held:?}");
    assert_eq!(super::holding_reply(&at, "T2 T9", &dir).stdout, "");
    let usage = std::fs::read_to_string(dir.join(".git/tool-usage.jsonl")).unwrap();
    assert!(usage.contains("\"open-features\""));
    put(&dir, ".git/active-task", "[1]");
    assert_eq!(super::holding_reply(&at, "", &dir).code, 1);
}

// The implementation check's stand-in: one entry owed by a feature whose name ends `-owes`, none by any other.
#[expect(clippy::unnecessary_wraps, reason = "an `ImplCheck`")]
fn owes_one(dirs: &[&Path]) -> Result<Vec<Vec<String>>, String> {
    Ok(dirs
        .iter()
        .map(|d| {
            let n = d.file_name().unwrap().to_string_lossy().into_owned();
            if n.ends_with("-owes") {
                vec![format!(
                    "{n} owes its implementation check (feature 378): 0123 changed"
                )]
            } else {
                Vec::new()
            }
        })
        .collect())
}

fn owed_here(d: &Path) -> Result<Vec<String>, String> {
    crate::close_check::owed(d, owes_one)
}

// A feature whose one open box is the GM review, no row left to review, lists under IN PROGRESS while its close check owes, its row
// saying what it owes. One that passes lists under CLOSED.
#[test]
fn a_gm_box_feature_owing_its_close_check_lists_in_progress_saying_what_it_owes() {
    l7r_records::features::ask_close_check(owed_here);
    let dir = repo("todo-close-owed");
    put(&dir, ".tooling/affects.json", VOCAB);
    for name in ["7-owes", "8-passes"] {
        put(
            &dir,
            &format!("specs/open/features/{name}/spec.md"),
            "# It\n**Affects**: tooling\n",
        );
        put(&dir, &format!("specs/open/features/{name}/report.md"), "r");
        task_files(
            &dir.join(format!("specs/open/features/{name}")),
            "- [x] T1 a\n- [ ] GM review (make gm-reviewed F=7) [lands-open]\n",
        );
    }
    let r = run(&dir, &["--root", &dir.to_string_lossy(), "--all"]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout.contains("IN PROGRESS (1)\n  owed at now (1)\n    7-owes  It  1/2  [tooling]  owes 1 implementation-check entry (l7r-gate close-check specs/open/features/7-owes)\n"),
        "{}",
        r.stdout
    );
    // named again at the end as a fault, with what it owes, and nothing else is
    assert!(
        r.stdout.contains("FAULT - NO TASK OPEN AND NOT CLOSED (1)\n  7-owes  owes 1 implementation-check entry (l7r-gate close-check specs/open/features/7-owes)\n\nopen: "),
        "{}",
        r.stdout
    );
    assert!(r
        .stdout
        .contains("CLOSED (1)\n  8-passes  It  every task ticked; no GM row to review\n"));
    let by = run(&dir, &["--root", &dir.to_string_lossy(), "--by-affects"]);
    assert!(by
        .stdout
        .contains("    7-owes  It  1/2  [tooling]  owes 1 implementation-check entry"));
}

// A feature with no task at all was filed for later and is no fault; one whose tasks were moved away, none of them done, is one, as nothing
// will ever close it.
// Asserts FEATURE_CLOSES_WITH_REPORT.unclosed_said.
#[test]
fn a_feature_not_begun_is_no_fault_and_one_emptied_by_a_move_is() {
    let dir = repo("todo-not-begun");
    put(&dir, ".tooling/affects.json", VOCAB);
    for name in ["7-later", "8-emptied"] {
        let spec = format!("specs/open/features/{name}/spec.md");
        put(&dir, &spec, "# It\n**Affects**: tooling\n");
    }
    let args = ["--root", &dir.to_string_lossy()].map(str::to_owned);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let r = run(&dir, &args);
    assert!(
        r.stdout.contains("7-later  It  [tooling]  not begun\n"),
        "{}",
        r.stdout
    );
    assert!(!r.stdout.contains("FAULT"), "{}", r.stdout);
    put(&dir, "specs/task-map.tsv", "8 T1\tS4\t2026-12-26\n");
    let r = run(&dir, &args);
    assert!(
        r.stdout.contains("FAULT - NO TASK OPEN AND NOT CLOSED (1)\n  8-emptied  its tasks were moved away and none was done"),
        "{}",
        r.stdout
    );
}

// A feature in the new folder layout is named where it stands, never at the old layout's path.
#[test]
fn the_check_names_a_moved_feature_where_it_stands() {
    let dir = repo("todo-check-moved");
    let root = dir.to_string_lossy().into_owned();
    tree(&dir);
    put(
        &dir,
        "specs/open/features/8-y/spec.md",
        "# Y\n**Affects**: castles\n",
    );
    task_files(&dir.join("specs/open/features/8-y"), "- [ ] T1\n");
    let r = run(&dir, &["--root", &root, "--check"]);
    assert_eq!(r.code, 1);
    assert!(
        r.stderr
            .contains("  specs/open/features/8-y/spec.md  (unknown: castles)"),
        "{}",
        r.stderr
    );
}

// The check refuses what stands in the wrong folder for its state, whoever touched it, and gives the command that moves it; that command
// moves it and leaves what stands in both folders to its reader.
#[test]
fn the_check_names_what_stands_in_the_wrong_folder_and_settle_moves_it() {
    // Asserts FEATURE_NAMED_BY_NUMBER.wrong_folder_refused.
    let dir = repo("todo-astray");
    let root = dir.to_string_lossy().into_owned();
    let at = |folder: &str| format!("specs/{folder}/features/8-y/tasks.md");
    commit(&dir, &at("open"), "- [x] T1\n");
    let r = run(&dir, &["--root", &root, "--check"]);
    assert_eq!(
        (r.code, r.stderr.as_str()),
        (1, "open-features: 1 in the wrong folder for the state:\n  specs/open/features/8-y  (closed: every task ticked)\nMove them: make open-features SETTLE=1 (it stages the moves; they go in with your commit).\n")
    );
    let r = run(&dir, &["--root", &root, "--settle"]);
    assert_eq!(
        (r.code, r.stdout.as_str()),
        (0, "open-features: specs/open/features/8-y moved to specs/closed/features/ (closed: every task ticked)\n")
    );
    assert!(dir.join(at("closed")).is_file());
    assert_eq!(run(&dir, &["--root", &root, "--check"]).code, 0);
    let r = run(&dir, &["--root", &root, "--settle"]);
    assert!(r.stdout.ends_with("stands in the folder of its state\n"));
    put(&dir, &at("open"), "- [ ] T1\n");
    let r = run(&dir, &["--root", &root, "--settle"]);
    assert_eq!((r.code, r.stdout.as_str()), (1, ""));
    assert!(r.stderr.starts_with("open-features: 2 in both the open and the closed folder:\n  specs/closed/features/8-y  (in both folders)\n"), "{}", r.stderr);
}

// Catches a mistyped root answered as a repository with no feature open.
#[test]
fn a_root_that_is_not_there_is_refused() {
    for more in [&[][..], &["--each-state", "/"]] {
        let gone = run(
            Path::new("/"),
            &[&["--root", "/nonexistent/at/all"], more].concat(),
        );
        assert_eq!((gone.code, gone.stdout.as_str()), (1, ""));
        assert!(gone.stderr.contains("PosixPath('/nonexistent/at/all')"));
    }
}
