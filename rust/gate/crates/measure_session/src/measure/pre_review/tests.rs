// The trial's five figures over a scratch clone, its lane logs and its builders' transcripts.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, held_repo as repo, put, scratch};
use serde_json::json;

use super::super::shared::iso_of;
use super::{cli, cut, stats, task_keys};

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

// A commit of `rel` with `text`, its subject `subject`; its sha.
fn change(dir: &Path, rel: &str, text: &str, subject: &str) -> String {
    put(dir, rel, text);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", subject]);
    git(dir, &["rev-parse", "HEAD"])
}

// A builder's transcript: its brief at `start`, two calls, its last record `minutes` later.
fn builder(projects: &Path, name: &str, brief: &str, start: f64, minutes: f64) {
    let at = |s: f64| iso_of(start + s);
    let call = |id: &str, out: i64, s: f64| {
        json!({"type": "assistant", "timestamp": at(s), "message": {"id": id, "usage": {"input_tokens": 10, "cache_creation_input_tokens": 90, "cache_read_input_tokens": 1000, "output_tokens": out}}}).to_string()
    };
    let lines = [
        json!({"type": "queue-operation", "timestamp": at(0.0)}).to_string(),
        json!({"type": "user", "timestamp": at(1.0), "message": {"content": [{"type": "text", "text": format!("note\n{brief}\nmore")}]}}).to_string(),
        call("a", 5, 30.0),
        call("a", 9, 31.0),
        "not json".to_owned(),
        call("b", 1, minutes * 60.0),
    ];
    put(
        projects,
        &format!("-diagram-b1/s/subagents/{name}.jsonl"),
        &(lines.join("\n") + "\n"),
    );
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one scratch clone set up and every figure asked of it"
)]
fn the_five_figures_over_a_window_and_the_last_changes() {
    let dir = repo("pre-review");
    let root = dir.path();
    let until = (super::super::tool_yield::now() / 60.0).floor() * 60.0 + 3600.0;
    let h = |hours: f64| iso_of(until - hours * 3600.0);
    let old = change(
        root,
        "specs/open/features/477-x/tasks.md",
        "- [ ] T1 one\n",
        "477 T1: the box",
    );
    let c1 = change(
        root,
        "specs/open/features/477-x/tasks.md",
        "- [ ] T1 one\n- [ ] T5 filed\n- [ ] T6 filed\n",
        "477 T1,T3: a fix",
    );
    let c2 = change(root, "a.txt", "a", "lane thing (468 T9) then (477 T2)");
    let c3 = change(root, "b.txt", "- [ ] T9 in no tasks.md\n", "no task named");
    let many = (10..21).fold(String::new(), |mut s, n| {
        let _ = writeln!(s, "- [ ] T{n} x");
        s
    });
    let c4 = change(
        root,
        "specs/open/features/477-x/tasks.md",
        &many,
        "476 T01: a decomposition",
    );
    let landed = |utc: String, batch: &str, shas: &[&str]| {
        json!({"utc": utc, "event": "landed", "batch": batch, "landed": shas}).to_string()
    };
    let lane = [
        landed(h(200.0), "b0", &[&old]),
        landed(h(5.0), "b1", &[&c1]),
        "garbage".to_owned(),
        json!({"utc": h(4.5), "event": "backup-push"}).to_string(),
        landed(h(3.0), "b2", &[&c2, &c3]),
        landed(h(2.0), "b3", &[]),
        landed(h(1.5), "b4", &[&c4]),
        landed(h(-1.0), "b5", &[&c3]),
    ];
    let findings = [
        json!({"utc": h(4.0), "event": "finding", "id": "f1", "commit": c1, "class": "edge", "dependent": true, "occurred": false}).to_string(),
        json!({"utc": h(1.0), "event": "finding", "id": "f2", "commit": c2, "class": "prose", "dependent": false, "occurred": true}).to_string(),
        json!({"utc": h(1.0), "event": "deferred", "id": "f1", "task": "477 T9"}).to_string(),
        json!({"utc": h(4.0), "event": "reviewed", "batch": "b1", "changes": [c1, c2, old]}).to_string(),
    ];
    let common = root.join(".git");
    put(&common, "l7r-lane/lane.jsonl", &(lane.join("\n") + "\n"));
    put(
        &common,
        "l7r-lane/findings.jsonl",
        &(findings.join("\n") + "\n"),
    );
    let projects = scratch("pre-review-projects");
    let p = projects.path();
    builder(
        p,
        "a",
        "BUILDER-BRIEF 477 T1,T3 KIND=fix JOBS=1",
        until - 6.0 * 3600.0,
        10.0,
    );
    builder(
        p,
        "e",
        "BUILDER-BRIEF 477 T1,T3 KIND=fix JOBS=1",
        until - 9.0 * 3600.0,
        4.0,
    );
    builder(
        p,
        "b",
        "BUILDER-BRIEF 477 T2 KIND=build-half",
        until - 4.0 * 3600.0,
        5.5,
    );
    builder(
        p,
        "c",
        "BUILDER-BRIEF 477 T1,T2 KIND=fixup",
        until - 3.0 * 3600.0,
        2.0,
    );
    builder(
        p,
        "late",
        "BUILDER-BRIEF 477 T7 KIND=fix",
        until + 600.0,
        2.0,
    );
    builder(p, "d", "just a session", until - 3.0 * 3600.0, 2.0);
    put(p, "-other/s/x.jsonl", "{}\n");
    let common_s = common.display().to_string();
    let out = projects.path().join("tables");
    let ask = |extra: &[&str]| {
        let mut a = words(&[
            "--common",
            &common_s,
            "--until",
            &iso_of(until),
            "--last",
            "3",
        ]);
        a.extend(words(extra));
        cli(&a, root, p, until)
    };
    let said = ask(&["--out", &out.display().to_string()]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let s = said.stdout;
    for line in [
        "== window: 4 changes landed",
        "    builder-filed boxes, all changes:        n=4 sum=13 mean=3.25 ± 2.63 median=1.0 p90=11.0",
        "    builder-filed boxes, changes adding <=10: n=3 sum=2 mean=0.67 ± 0.67 median=0.0 p90=2.0  (over 10: ",
        "    carried findings (deferred to a task):   n=4 sum=1 mean=0.25 ± 0.25 median=0.0 p90=1.0",
        "(2) tier-review findings per landed change: n=4 sum=2 mean=0.50 ± 0.29 median=0.5 p90=1.0",
        "== last 3: 3 changes landed",
        "== window reviews: 1 batch reviews over 3 distinct changes; 2 findings (0.666 a reviewed change), 1 carried as tasks",
        "   by class: edge 1; prose 1; ",
        "dependent 1 of 2, occurred 1 of 2",
        "(3) throughput: window 4 changes / 168.00 h = 0.02 an hour",
        "    window lane batches: 4 batches, 1 landed nothing",
        " an hour (N-1 over the span from the first to the last landing)",
        "(4)(5) builders started in the window: 4 transcripts; by kind: build-half 1; fix 2; fixup 1; ",
        "    fix wall min: n=2 sum=14 mean=7.00 ± 3.00 median=7.0 p90=10.0",
        "    fix tokens:   n=2 sum=4420 mean=2210.00 ± 0.00 median=2210.0 p90=2210.0",
        "    per task (non-fixup builders summed, 2 tasks):",
        "      wall min: n=2 sum=20 mean=9.75 ± 4.25 median=9.8 p90=14.0",
        "    last 3: 2 tasks named by the 3 changes, 1 with a builder started in the window",
        "      wall min: n=1 sum=6 mean=5.50 median=5.5 p90=5.5",
    ] {
        assert!(s.contains(line), "{line}\n---\n{s}");
    }
    assert!(s.contains(&format!("{} 476 T01=11; ", &c4[..10])), "{s}");
    let rows = std::fs::read_to_string(out.join("changes-window.tsv")).unwrap();
    for want in [
        format!("{}\t477 T1,T3\t2\t1\t1\n", &c1[..10]),
        format!("{}\t477 T2\t0\t1\t0\n", &c2[..10]),
        format!("{}\tnone\t0\t0\t0\n", &c3[..10]),
    ] {
        assert!(rows.contains(&want), "{want}{rows}");
    }
    assert!(std::fs::read_to_string(out.join("builders-window.tsv"))
        .unwrap()
        .contains("\tfix\t10.0\t2210\t200\t2000\t10\t"));
    assert_eq!(
        std::fs::read_to_string(out.join("tasks-last.tsv")).unwrap(),
        "477 T2\t5.5\t2210\t1\n"
    );
    assert!(out.join("tasks-window.tsv").is_file() && out.join("changes-last.tsv").is_file());

    // the sample from a start: T1's first brief is before it, so its change and builders are out; so is a change naming no task
    let from = ask(&["--start", &h(5.0), "--hours", "48"]).stdout;
    for line in [
        "its sample the tasks first briefed at or after",
        "== window: 1 changes landed",
        "(3) throughput: window 1 changes / 5.00 h = 0.20 an hour",
        "    last 3: 1 changes landed",
        "(N-1 over the span",
        "(4)(5) builders started in the window: 1 transcripts; by kind: build-half 1; ",
        // the reviews of the sample's changes alone: `old`, reviewed and not in the sample, read from git; f1 and its carry are c1's
        "== window reviews: 1 batch reviews over 1 distinct changes; 1 findings (1.000 a reviewed change), 0 carried as tasks",
        "    window lane batches: 4 batches, 3 landed no change of the sample",
    ] {
        assert!(from.contains(line), "{line}\n---\n{from}");
    }
    assert!(from.contains(" 0.00 h = - an hour"), "{from}");

    // a task first briefed before the start by a builder last written before the window is still briefed before it
    builder(
        p,
        "old2",
        "BUILDER-BRIEF 477 T2 KIND=fix",
        until - 7.0 * 3600.0,
        1.0,
    );
    let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(until - 6.0 * 3600.0);
    let file = std::fs::File::options()
        .write(true)
        .open(p.join("-diagram-b1/s/subagents/old2.jsonl"))
        .unwrap();
    file.set_modified(old).unwrap();
    let none = ask(&["--start", &h(5.0)]).stdout;
    assert!(none.contains("== window: 0 changes landed"), "{none}");

    // tables to a place that cannot hold them are said, the figures kept
    put(p, "blocker", "x");
    let blocked = ask(&["--out", &p.join("blocker/t").display().to_string()]).stdout;
    assert!(blocked.contains("tables not written to "), "{blocked}");
}

#[test]
fn a_bad_ask_is_the_usage_and_a_clone_with_no_lane_log_is_said() {
    let dir = scratch("pre-review-bad");
    let d = dir.path();
    let code = |a: &[&str]| cli(&words(a), d, d, 1.0e9).code;
    assert_eq!(code(&[]), 2);
    assert_eq!(code(&["--nope"]), 2);
    assert_eq!(code(&["--common", "x", "--until", "garbage"]), 2);
    assert_eq!(code(&["--common", "x", "--start", "garbage"]), 2);
    assert_eq!(code(&["--common", "x", "--hours", "0"]), 2);
    assert_eq!(code(&["--common", "x", "--last", "many"]), 2);
    let none = cli(&words(&["--common", &d.display().to_string()]), d, d, 1.0e9);
    assert_eq!(none.code, 1);
    assert!(none.stderr.contains("no lane log at"), "{}", none.stderr);
    // an empty log: every figure says n=0
    put(d, "l7r-lane/lane.jsonl", "");
    let empty = cli(
        &words(&["--common", &d.display().to_string(), "--until", "now"]),
        d,
        d,
        1.0e9,
    );
    assert!(
        empty
            .stdout
            .contains("carried findings (deferred to a task):   n=0"),
        "{}",
        empty.stdout
    );
}

#[test]
fn the_helpers_cut_and_count_as_the_baseline_did() {
    assert_eq!(stats(&[]), "n=0");
    assert_eq!(
        stats(&[3.0, 1.0, 2.0]),
        "n=3 sum=6 mean=2.00 ± 0.58 median=2.0 p90=3.0"
    );
    assert_eq!(cut(4.5357, 2), "4.53");
    assert_eq!(cut(0.32, 3), "0.320");
    assert_eq!(task_keys("477 T1,2"), ["477 T1", "477 T2"]);
}

// The lines that a reading of a builder passes by - one not JSON, one with no timestamp, a timestamp later than the earliest before its
// brief and one earlier than the latest after it - and a transcript with no user record, which is no builder and holds no brief.
#[test]
fn a_builder_s_reading_passes_by_what_is_no_record_of_its_times() {
    let dir = scratch("pre-review-builders");
    let projects = dir.path();
    let usage = json!({"input_tokens": 1, "output_tokens": 2});
    let lines = [
        "not json".to_owned(),
        json!({"type": "progress"}).to_string(),
        json!({"type": "queue-operation", "timestamp": iso_of(1_000.0)}).to_string(),
        json!({"type": "queue-operation", "timestamp": iso_of(1_060.0)}).to_string(),
        json!({"type": "user", "timestamp": iso_of(1_120.0), "message": {"content": [{"type": "text", "text": "BUILDER-BRIEF 477 T5 KIND=fix"}]}}).to_string(),
        json!({"type": "assistant", "timestamp": iso_of(1_600.0), "message": {"id": "a", "usage": usage}}).to_string(),
        json!({"type": "assistant", "timestamp": iso_of(1_300.0), "message": {"id": "b", "usage": usage}}).to_string(),
    ];
    put(
        projects,
        "-diagram-b1/s/subagents/agent-one.jsonl",
        &(lines.join("\n") + "\n"),
    );
    put(
        projects,
        "-diagram-b1/s/subagents/agent-none.jsonl",
        &(json!({"type": "assistant", "timestamp": iso_of(1_000.0)}).to_string() + "\n"),
    );
    let first = super::builders::first_briefs(projects);
    assert_eq!(
        first.into_iter().collect::<Vec<_>>(),
        [("477 T5".to_owned(), 1_000.0)]
    );
    let read = super::builders::read(projects, 0.0, f64::MAX);
    assert_eq!(read.len(), 1);
    assert_eq!(
        (
            read[0].feature.as_str(),
            read[0].tasks.as_str(),
            read[0].kind.as_str(),
            read[0].minutes
        ),
        ("477", "T5", "fix", 10.0)
    );
}

// A builder that a workflow started (a close-out's fix round) has its brief behind the harness's frame, each line indented, with a
// relay of the user's request before it. It is read as the builder its brief names.
#[test]
fn a_workflow_builder_is_read_past_the_harness_frame() {
    let dir = scratch("pre-review-framed");
    let projects = dir.path();
    let user = |s: f64, text: &str| {
        json!({"type": "user", "timestamp": iso_of(s), "message": {"content": text}}).to_string()
    };
    let lines = [
        user(1_000.0, "[Workflow harness \u{2014} user request] relayed:\n  go"),
        user(1_001.0, "[Workflow harness \u{2014} computed task] follows:\n  BUILDER-BRIEF 495 T77 KIND=fix JOBS=1\n  more"),
        json!({"type": "assistant", "timestamp": iso_of(1_600.0), "message": {"id": "a", "usage": {"input_tokens": 1, "output_tokens": 2}}}).to_string(),
    ];
    put(
        projects,
        "-diagram-b1/s/subagents/workflows/wf_r/agent-w.jsonl",
        &(lines.join("\n") + "\n"),
    );
    let read = super::builders::read(projects, 0.0, f64::MAX);
    let got: Vec<_> = read
        .iter()
        .map(|b| (b.feature.as_str(), b.tasks.as_str(), b.kind.as_str()))
        .collect();
    assert_eq!(got, [("495", "T77", "fix")]);
    let first = super::builders::first_briefs(projects);
    assert_eq!(
        first.into_iter().collect::<Vec<_>>(),
        [("495 T77".to_owned(), 1_000.0)]
    );
}

// Figure (1) is counted by the kind that each landed change's tasks carry (`kind: <kind>/<domain>`, read from its file, or from the
// archive's line), the change's follow-ups under it, beside each kind's expected rate. A change whose tasks carry no tag is untagged.
#[test]
fn the_follow_ups_are_counted_by_the_kind_of_the_change_that_shook_them_out() {
    let dir = repo("pre-review-kinds");
    let root = dir.path();
    let until = (super::super::tool_yield::now() / 60.0).floor() * 60.0 + 3600.0;
    let h = |hours: f64| iso_of(until - hours * 3600.0);
    l7r_gate_core::ci::fixtures::task_files(
        &root.join("specs/open/features/477-x"),
        "- [ ] T1 [kind: structural/tooling] one\n- [ ] T5 filed\n- [ ] T6 filed\n",
    );
    let c1 = change(root, "a-rule.txt", "moved\n", "477 T1: a rule moved");
    let c2 = change(
        root,
        "specs/open/features/477-x/archive/tasks-done/001-T2-T2.md",
        "# part\n\n- [x] T2 [bugfix] [kind: local/tooling] two\n",
        "477 T2: a fix",
    );
    let c3 = change(
        root,
        "specs/open/features/477-x/tasks-done.md",
        "- [x] T2 an older copy, untagged, read before the archive\n- [x] T3 three, untagged\n- [x] T4 [kind: soon/x] bad\n",
        "477 T3,T4: other",
    );
    let c4 = change(root, "c.txt", "c", "no task named");
    let landed =
        json!({"utc": h(2.0), "event": "landed", "batch": "b1", "landed": [c1, c2, c3, c4]})
            .to_string();
    let findings = [
        json!({"utc": h(1.0), "event": "finding", "id": "f1", "commit": c2, "class": "edge"})
            .to_string(),
        json!({"utc": h(1.0), "event": "deferred", "id": "f1", "task": "477 T9"}).to_string(),
    ];
    let common = root.join(".git");
    put(&common, "l7r-lane/lane.jsonl", &(landed + "\n"));
    put(
        &common,
        "l7r-lane/findings.jsonl",
        &(findings.join("\n") + "\n"),
    );
    let projects = scratch("pre-review-kinds-projects");
    let said = cli(
        &words(&[
            "--common",
            &common.display().to_string(),
            "--until",
            &iso_of(until),
        ]),
        root,
        projects.path(),
        until,
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    let s = said.stdout;
    for line in [
        "(1) by the kind of change (477 T343; a follow-up counted under the change that shook it out): filed and carried a landed change, against the kind's expected rate",
        "    structural/tooling  n=1 mean=3.00  expected 1.50 (high, falling fast as the parts settle)",
        "    local/tooling       n=1 mean=1.00  expected 0.10 (near zero)",
        "    untagged            n=2 mean=0.00",
    ] {
        assert!(s.contains(line), "{line}\n---\n{s}");
    }
    assert!(!s.contains("speed/"), "{s}");
}

// Catches a standalone task's landed change read as naming no task, the standalone task its builder filed left out of the count, and
// its keys written with a feature's letter.
#[test]
fn a_standalone_task_s_change_is_named_and_its_filing_counted() {
    let dir = repo("pre-review-standalone");
    let root = dir.path();
    let file = |id: &str| format!("specs/open/standalone-tasks/{id}.md");
    let text = |id: &str| format!("---\nid: {id}\ntitle: a\ntype: Lane\n---\n\nWhy.\n");
    for (id, subject, named) in [
        ("S3", "S2: a fix", Some("standalone S2")),
        ("S4", "standalone S2,S5: a fix", Some("standalone S2,S5")),
        ("S5", "a fix (standalone S2)", Some("standalone S2")),
        ("S6", "S3 storage", None),
        ("S7", "S2a: a late note", Some("standalone S2a")),
        ("S8", "a fix (standalone S2a)", Some("standalone S2a")),
    ] {
        let sha = change(root, &file(id), &text(id), subject);
        let got = super::subject_and_boxes(root, &sha);
        assert_eq!(got, (named.map(str::to_owned), 1), "{subject}");
    }
    let keys = super::task_keys("standalone S2,S5");
    assert_eq!(keys, ["standalone S2", "standalone S5"]);
    let projects = scratch("pre-review-standalone-projects");
    builder(
        projects.path(),
        "a",
        "BUILDER-BRIEF standalone S2 KIND=fix",
        1e9,
        1.0,
    );
    let first = super::builders::first_briefs(projects.path());
    assert!(first.contains_key("standalone S2"), "{first:?}");
}
