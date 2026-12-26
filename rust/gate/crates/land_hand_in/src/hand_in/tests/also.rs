// A task built in full under another task's hand-in would stay offered by `make builder-next` and the pool-idle Stop until that
// hand-in landed. `make builder-done ALSO=<Tnn>` names it: its `Built here:` line in the commit's message, a done ref of its own on
// the hand-in's commit and the `done` line's `also`, which the ranking reads as handed in (`on_main`, the done refs).

use std::collections::BTreeMap;
use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_queue::builder_queue::policy::on_main::{self, At};
use l7r_text::builder_pool::Base;
use serde_json::Value;

use super::super::super::tests::has;
use super::super::{none as clear, run};
use super::{landed, pool};

const ALSO_DONE: &str = "refs/l7r/done/9001-T03";

// The pool's last `done` line.
fn done_line(root: &Path) -> Value {
    let log = std::fs::read_to_string(root.join(".git/builder-pool.log")).unwrap_or_default();
    log.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .rfind(|l| l["event"] == "done")
        .unwrap()
}

// 9001 T01's hand-in at `base`, MSG `msg`.
fn handed(tree: &Path, msg: &str, base: Base) -> l7r_gate_core::Reply {
    let args = ["T01".to_owned(), "9001".to_owned()];
    run(&args, tree, (msg, "", ""), &Ok(base), &clear)
}

#[test]
fn a_task_built_in_full_under_the_hand_in_is_kept_and_passed_over() {
    let (_dir, root, t01) = pool("also-staged");
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    // origin/main read, or the ranking places no hand-in (`on_main::placed`)
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    put(&t01, "rust/a.rs", "fn a() {}\n");
    let msg =
        l7r_gate_task_brief::builder_done::also("9001 T01: the work\n\nDecisions: none", "T03")
            .unwrap();
    let said = handed(&t01, &msg, Base::Staged);
    landed(&said);
    has(
        &said.stdout,
        "9001 T03 built in full by this hand-in (ALSO=)",
    );
    let sha = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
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
fn off_staging_the_also_task_s_done_ref_passes_it_over_until_its_carry() {
    let (_dir, root, t01) = pool("also-clone");
    put(&t01, "rust/a.rs", "fn a() {}\n");
    let msg = l7r_gate_task_brief::builder_done::also("9001 T01: the work", "T03 T04").unwrap();
    landed(&handed(&t01, &msg, Base::Clone));
    let sha = git(&root, &["rev-parse", "refs/l7r/done/9001-T01"]);
    assert_eq!(git(&root, &["rev-parse", ALSO_DONE]), sha);
    assert_eq!(git(&root, &["rev-parse", "refs/l7r/done/9001-T04"]), sha);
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
    assert_eq!(git(&root, &["for-each-ref", "refs/l7r/"]), "");
}

// Feature 902's box T87 as `text`, its unfilled plan stub beside it where `stub`, and T01's tree at that commit, T01 and T87 briefed
// at review tier `tier`.
fn elsewhere(
    tag: &str,
    text: &str,
    stub: bool,
    tier: &str,
) -> (super::TempDir, std::path::PathBuf) {
    let (dir, root, t01) = pool(tag);
    let plan = l7r_gate_plan::plan::template::stubs("T87")[1].clone();
    let plan = if stub { plan } else { String::new() };
    let files = [
        (
            "specs/open/features/902-y/tasks.md",
            format!("# Tasks\n\n{text}- [ ] T88 last\n"),
        ),
        (
            "specs/open/features/902-y/plan.md",
            format!("# Plan\n\n{plan}"),
        ),
    ];
    let files = files.each_ref().map(|(at, text)| (*at, text.as_str()));
    super::commit(&root, "another feature", &files);
    git(&root, &["update-ref", "refs/heads/staging", "HEAD"]);
    super::handed_out(&root, &t01);
    let brief = serde_json::json!({"utc": "2026-12-25T00:00:00Z", "event": "brief", "detail": "902 T87", "tier": tier});
    std::fs::write(root.join(".git/builder-pool.log"), format!("{brief}\n")).unwrap();
    put(&t01, "rust/a.rs", "fn a() {}\n");
    (dir, t01)
}

// It would catch a task of another feature let through to a tick that can only refuse it, after the whole apply, and a refusal that names
// no way out (526 T18's ALSO=511:T87); and one refused that its tick would close: ticked already, with no stub, briefed past the
// builder's tier, or of no feature there is.
#[test]
fn another_feature_s_task_with_an_unfilled_stub_is_refused_before_anything_is_done() {
    const REFUSED: &str = "ALSO= names a task of another feature";
    let open = "- [ ] T87 a fault\n";
    let hand = |t01: &Path, also: &str| {
        let msg = l7r_gate_task_brief::builder_done::also("9001 T01: the work", also).unwrap();
        handed(t01, &msg, Base::Staged)
    };
    let (_dir, t01) = elsewhere("also-elsewhere", open, true, "builder");
    let said = hand(&t01, "902:T87");
    assert_eq!((said.code, said.stdout.as_str()), (2, ""));
    has(&said.stderr, REFUSED);
    has(
        &said.stderr,
        "\n  make task-withdraw F=902 T=T87 WHY=\"built in full by 9001 T01\"\n",
    );
    assert_eq!(git(&t01, &["for-each-ref", "refs/l7r/"]), "");
    // a task of the hand-in's own feature, and one of no feature there is, are not this refusal's
    for also in ["T03", "777:T01"] {
        let said = hand(&t01, also);
        assert!(!said.stderr.contains(REFUSED), "{}", said.stderr);
    }
    let closable = [
        ("- [x] T87 a fault\n", true, "builder"),
        (open, false, "builder"),
        (open, true, "develop-to-main"),
    ];
    for (n, (text, stub, tier)) in closable.into_iter().enumerate() {
        let (_dir, t01) = elsewhere(&format!("also-closable-{n}"), text, stub, tier);
        let said = hand(&t01, "902:T87");
        assert!(!said.stderr.contains(REFUSED), "{n}: {}", said.stderr);
    }
}

// A build half ticks nothing, so what it names is left to its closing half.
#[test]
fn a_build_half_naming_another_feature_s_task_is_not_refused_for_it() {
    let (_dir, t01) = elsewhere("also-half", "- [ ] T87 a fault\n", true, "builder");
    let log = l7r_text::layout::common_dir(&t01)
        .unwrap()
        .join("builder-pool.log");
    let was = std::fs::read_to_string(&log).unwrap();
    let brief = serde_json::json!({"utc": "2026-12-25T00:00:01Z", "event": "brief", "tree": t01, "detail": "9001 T01", "kind": "build-half"});
    std::fs::write(&log, format!("{was}{brief}\n")).unwrap();
    let msg = l7r_gate_task_brief::builder_done::also("9001 T01: the work", "902:T87").unwrap();
    let said = handed(&t01, &msg, Base::Staged);
    assert!(
        !said.stderr.contains("ALSO= names a task"),
        "{}",
        said.stderr
    );
}
