// A task built in full under another task's hand-in would stay offered by `make builder-next` and the pool-idle Stop until that
// hand-in landed. `make builder-done ALSO=<Tnn>` names it: its `Built here:` line in the commit's message, a done ref of its own on
// the hand-in's commit and the `done` line's `also`, which the ranking reads as handed in (`on_main`, the done refs).

use std::collections::BTreeMap;
use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};
use karo_queue::builder_queue::policy::on_main::{self, At};
use karo_text::builder_pool;
use serde_json::Value;

use super::super::super::tests::has;
use super::super::{none as clear, run};
use super::{found_saying, landed, pool};

const ALSO_DONE: &str = "refs/karo/done/9001-T03";

// The pool's last `done` line.
fn done_line(root: &Path) -> Value {
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap_or_default();
    log.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .rfind(|l| l["event"] == "done")
        .unwrap()
}

// 9001 T01's hand-in, MSG `msg`.
fn handed(tree: &Path, msg: &str) -> karo_gate_core::Reply {
    let args = ["T01".to_owned(), "9001".to_owned()];
    run(&args, tree, (msg, "", ""), &clear)
}

#[test]
fn a_task_built_in_full_under_the_hand_in_is_kept_and_passed_over() {
    let (_dir, root, t01) = pool("also-staged");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    // origin/main read, or the ranking places no hand-in (`on_main::placed`)
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    put(&t01, "rust/a.rs", "fn a() {}\n");
    let msg =
        karo_gate_task_brief::builder_done::also("9001 T01: the work\n\nDecisions: none", "T03")
            .unwrap();
    let said = handed(&t01, &msg);
    landed(&said);
    has(
        &said.stdout,
        "9001 T03 built in full by this hand-in (ALSO=)",
    );
    let sha = git(&root, &["rev-parse", "refs/heads/task/9001-T01"]);
    assert_eq!(git(&root, &["rev-parse", ALSO_DONE]), sha);
    let line = done_line(&root);
    assert_eq!(
        (&line["detail"], &line["also"]),
        (&Value::from("9001 T01"), &serde_json::json!(["T03"]))
    );
    let body = git(&root, &["log", "-1", "--format=%B", &sha]);
    has(
        &body,
        "Built here: T03 - built in full by this hand-in (make builder-done ALSO=)\n",
    );
    has(&body, "Decisions: none");
    // the sequence's end: the ranking's reading passes T03 over, handed in on staging, its box open
    let open = |_: &str| vec!["T01".to_owned(), "T03".to_owned(), "T04".to_owned()];
    let owed = on_main::read(&root, &root.join(".git"), &open);
    let named: BTreeMap<String, At> = owed.iter().map(|o| (o.task.clone(), o.at)).collect();
    assert_eq!(
        named,
        BTreeMap::from([
            ("T01".to_owned(), At::Staging),
            ("T03".to_owned(), At::Staging)
        ])
    );
}

#[test]
fn the_also_task_s_done_ref_passes_it_over_until_its_carry() {
    let (_dir, root, t01) = pool("also-clone");
    put(&t01, "rust/a.rs", "fn a() {}\n");
    let msg = karo_gate_task_brief::builder_done::also("9001 T01: the work", "T03 T04").unwrap();
    super::at_head(&t01);
    landed(&handed(&t01, &msg));
    let sha = git(&root, &["rev-parse", "refs/heads/task/9001-T01"]);
    assert_eq!(git(&root, &["rev-parse", ALSO_DONE]), sha);
    assert_eq!(git(&root, &["rev-parse", "refs/karo/done/9001-T04"]), sha);
    assert_eq!(done_line(&root)["also"], serde_json::json!(["T03", "T04"]));
}

#[test]
fn an_also_word_that_is_no_task_id_is_refused_with_nothing_done() {
    let (_dir, root, t01) = pool("also-refused");
    put(&t01, "rust/a.rs", "fn a() {}\n");
    let close = super::super::Close {
        moot: &|r: &str, _: &str| panic!("moot asked of {r}"),
        report: &|_: &Path, _: &str| Ok(()),
    };
    let var = |n: &str| match n {
        "MSG" => "9001 T01: the work".to_owned(),
        "ALSO" => "T03 115".to_owned(),
        _ => String::new(),
    };
    let args = ["T01".to_owned(), "9001".to_owned()];
    let said = super::super::cli_with(&args, &t01, &var, &close);
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    has(&said.stderr, "ALSO names \"115\", no task id");
    assert_eq!(git(&root, &["for-each-ref", "refs/karo/"]), "");
}

// Feature 902's task T87, finished where `done`, its section `own`, none where that is empty, and T01's tree at that commit, T01 and T87 briefed
// at review tier `tier`.
fn elsewhere(tag: &str, done: bool, own: &str, tier: &str) -> (super::TempDir, std::path::PathBuf) {
    let (dir, root, t01) = pool(tag);
    let home = "specs/open/features/902-y";
    karo_gate_core::ci::fixtures::tasks(&root, home, &["T87 a fault", "T88 last"]);
    if !own.is_empty() {
        karo_gate_core::ci::fixtures::task_text(&root, home, "T87", own);
    }
    if done {
        karo_gate_core::ci::fixtures::tick(&root, home, &["T87"]);
    }
    let plan = [("specs/open/features/902-y/plan.md", "# Plan\n")];
    super::commit(&root, "another feature", &plan);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    super::handed_out(&root, &t01);
    let brief = serde_json::json!({"utc": "2026-12-25T00:00:00Z", "event": "brief", "detail": "902 T87", "tier": tier});
    std::fs::write(root.join(".git/builder-pool.log"), format!("{brief}\n")).unwrap();
    put(&t01, "rust/a.rs", "fn a() {}\n");
    (dir, t01)
}

// It would catch a task of another feature let through to a tick that can only refuse it, after the whole apply, and a refusal that names
// no way out (526 T18's ALSO=511:T87); and one refused that its tick would close: ticked already, with no stub, briefed past the
// builder's tier, or of no feature there is. So too of a task whose section is the finding its filing wrote (S2576).
#[test]
fn another_feature_s_task_with_an_unfilled_stub_is_refused_before_anything_is_done() {
    const REFUSED: &str = "ALSO= names a task of another feature";
    let stub = &karo_gate_plan::plan::template::stubs("T87")[1];
    let said =
        |also: &str| karo_gate_task_brief::builder_done::also("9001 T01: the work", also).unwrap();
    let refused = |t01: &Path, also: &str| {
        super::super::also_elsewhere::refused(&found_saying(t01, &said(also))).is_some()
    };
    let (_dir, t01) = elsewhere("also-elsewhere", false, stub, "builder");
    let whole = handed(&t01, &said("902:T87"));
    assert_eq!((whole.code, whole.stdout.as_str()), (2, ""));
    has(&whole.stderr, REFUSED);
    has(
        &whole.stderr,
        "\n  make task-withdraw F=902 T=T87 WHY=\"built in full by 9001 T01\"\n",
    );
    assert_eq!(git(&t01, &["for-each-ref", "refs/karo/"]), "");
    // a task of the hand-in's own feature, and one of no feature there is, are not this refusal's
    for also in ["T03", "777:T01"] {
        assert!(!refused(&t01, also), "{also}");
    }
    let found = "### T87 (found by the watchdog)\n\nlook 1 at T1.\n";
    let (_dir, t01) = elsewhere("also-found", false, found, "builder");
    assert!(refused(&t01, "902:T87"));
    let closable = [
        (true, stub.as_str(), "builder"),
        (false, found, "develop-to-main"),
        (false, stub, "develop-to-main"),
    ];
    for (n, (done, stub, tier)) in closable.into_iter().enumerate() {
        let (_dir, t01) = elsewhere(&format!("also-closable-{n}"), done, stub, tier);
        assert!(!refused(&t01, "902:T87"), "{n}");
    }
}

// A build half ticks nothing, so what it names is left to its closing half.
#[test]
fn a_build_half_naming_another_feature_s_task_is_not_refused_for_it() {
    let stub = &karo_gate_plan::plan::template::stubs("T87")[1];
    let (_dir, t01) = elsewhere("also-half", false, stub, "builder");
    let log = karo_text::layout::common_dir(&t01)
        .unwrap()
        .join("builder-pool.log");
    let was = std::fs::read_to_string(&log).unwrap();
    let brief = serde_json::json!({"utc": "2026-12-25T00:00:01Z", "event": "brief", "tree": t01, "detail": "9001 T01", "kind": "build-half"});
    std::fs::write(&log, format!("{was}{brief}\n")).unwrap();
    let msg = karo_gate_task_brief::builder_done::also("9001 T01: the work", "902:T87").unwrap();
    assert!(super::super::also_elsewhere::refused(&found_saying(&t01, &msg)).is_none());
}

// It would catch a task ticked under the builder at work on it in another tree (S962: 485 T94's `ALSO=T92` while b3 built 485 T92), of the
// hand-in's own feature or another's, from a build half too; a refusal that names no holder or no way on; and a task of the hand-in's own
// tree, or one no tree holds, refused with it.
// Asserts TASK_TICK_BRANCH.held_elsewhere_refused.
#[test]
fn a_task_another_builder_s_tree_holds_is_refused_naming_the_tree_and_the_line_for_the_session() {
    let (_dir, root, t01) = pool("also-held");
    let common = root.join(".git");
    let holds = |tree: &Path, feature: &str, tasks: &[&str]| builder_pool::Tree {
        tree: tree.to_path_buf(),
        feature: feature.to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        since: String::new(),
    };
    let trees = [
        holds(&t01, "9001", &["T01"]),
        holds(Path::new("/w/b3"), "9001", &["T03"]),
        holds(Path::new("/w/b4"), "902", &["T87"]),
    ];
    builder_pool::write(&common, &trees).unwrap();
    super::super::super::tests::layout::coordinator(&root);
    put(&t01, "rust/a.rs", "fn a() {}\n");
    let said =
        |also: &str| karo_gate_task_brief::builder_done::also("9001 T01: the work", also).unwrap();
    let refused = |also: &str| {
        super::super::also_elsewhere::refused(&found_saying(&t01, &said(also))).map(|r| r.stderr)
    };
    let whole = handed(&t01, &said("T03 902:T87"));
    assert_eq!((whole.code, whole.stdout.as_str()), (2, ""));
    has(&whole.stderr, "put its line in your report's FOR THE SESSION field:\n  9001 T03, held by /w/b3, is built in full by 9001 T01: make run-stop T=T03 F=9001 ");
    has(&whole.stderr, "\n  902 T87, held by /w/b4, ");
    assert_eq!(git(&root, &["for-each-ref", "refs/karo/"]), "");
    // its own tree's task, and one no tree holds
    assert_eq!((refused("T01"), refused("T05")), (None, None));
    let brief = serde_json::json!({"utc": "2026-12-25T00:00:01Z", "event": "brief", "tree": t01, "detail": "9001 T01", "kind": "build-half"});
    std::fs::write(common.join("builder-pool.log"), format!("{brief}\n")).unwrap();
    assert!(refused("T03").is_some());
}
