// A scratch repository and a scratch projects directory of builder transcripts, counted.

use std::path::Path;

use serde_json::{json, Value};

use super::*;

const PLAN: &str = "### T1 the section heading of a plan\n\nThe first line of the plan, long enough to count.\n---\nThe second line of the plan, long enough to count.\n";
const GONE: &str = "A line the plan held once and dropped since, long enough.";

fn git_ok(dir: &Path, args: &[&str]) {
    let done = l7r_os::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args),
    )
    .unwrap();
    let err = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{err}");
}

fn repo(tag: &str) -> l7r_os::tempdir::TempDir {
    let root = crate::checks::scratch(tag);
    std::fs::create_dir_all(root.join("specs/open/features/1-x")).unwrap();
    std::fs::write(
        root.join("specs/open/features/1-x/plan.md"),
        format!("{PLAN}{GONE}\n"),
    )
    .unwrap();
    std::fs::write(
        root.join("other.md"),
        "An unrelated line that is long enough to count.\n",
    )
    .unwrap();
    l7r_gate_core::ci::fixtures::held(&root, &[]);
    git_ok(&root, &["config", "user.email", "t@t"]);
    git_ok(&root, &["config", "user.name", "t"]);
    git_ok(&root, &["add", "-A"]);
    git_ok(&root, &["commit", "-qm", "one"]);
    std::fs::write(root.join("specs/open/features/1-x/plan.md"), PLAN).unwrap();
    git_ok(&root, &["commit", "-qam", "two"]);
    root
}

fn ask(also: bool) -> Ask {
    Ask {
        names: vec![re(r"plan(-done)?\.md")],
        also: also.then(|| re("plan-section")),
        days: vec!["2026-12-01".to_owned()],
        before: None,
        skip: vec![],
    }
}

fn lines() -> HashSet<String> {
    PLAN.lines().chain([GONE]).map(str::to_owned).collect()
}

fn row(kind: &str, ts: &str, content: &Value) -> String {
    json!({"type": kind, "timestamp": ts, "message": {"content": content}}).to_string()
}

fn use_(id: &str, name: &str, input: &Value) -> Value {
    json!({"type": "tool_use", "id": id, "name": name, "input": input})
}

fn result(id: &str, content: &Value) -> Value {
    json!({"type": "tool_result", "tool_use_id": id, "content": content})
}

// A builder's transcript: its brief, a plan Read, a plan-section, an unrelated Bash and a result of no call.
fn transcript(task: &str, ts: &str) -> String {
    [
        "not json".to_owned(),
        json!({"type": "summary"}).to_string(),
        row("assistant", ts, &json!([{"type": "text", "text": "hi"}])),
        row("user", ts, &json!(format!("BUILDER-BRIEF {task} KIND=fix"))),
        row(
            "assistant",
            ts,
            &json!([
                use_("a", "Read", &json!({"file_path": "/t/specs/open/features/1-x/plan.md", "offset": 3})),
                use_("b", "Bash", &json!({"command": "make plan-section T=T1"})),
                use_("c", "Bash", &json!({"command": "ls"})),
                {"type": "text", "text": "x"},
            ]),
        ),
        row(
            "user",
            ts,
            &json!([
                result(
                    "a",
                    &json!([{"type": "text", "text": format!("     1\t{GONE}")}, {"type": "image"}])
                ),
                result("b", &json!(format!("==> T1 (plan.md)\n{PLAN}"))),
                result("c", &json!("plain")),
                result("zz", &json!(5)),
            ]),
        ),
        row("user", ts, &json!("a later prompt")),
    ]
    .join("\n")
}

#[test]
fn a_line_counts_when_found_or_inside_a_run() {
    let (a, known) = (ask(false), lines());
    let long = "The first line of the plan, long enough to count.";
    assert_eq!(matched(long, &known, &a), long.len());
    // a Read's and a grep's prefixes are stripped; a short line only inside a run; a header naming a plan
    assert_eq!(
        matched(&format!("    12\t{long}"), &known, &a),
        long.len() + 7
    );
    assert_eq!(
        matched(
            &format!("specs/open/features/1-x/plan.md:4:{long}\n---\n\nshort"),
            &known,
            &a
        ),
        long.len() + 35 + 4 + 1
    );
    assert_eq!(matched("---\nshort", &known, &a), 0);
    // an unmatched line, then a matched last one: no newline follows it, so none is counted
    assert_eq!(
        matched(&format!("unmatched\n{long}"), &known, &a),
        long.len()
    );
    // with a trailing newline: the matched line's own newline counts, the empty segment after it adds nothing
    assert_eq!(
        matched(&format!("unmatched\n{long}\n"), &known, &a),
        long.len() + 1
    );
    assert_eq!(matched("==> T1 (plan.md)", &known, &a), 16);
    assert_eq!(matched("==> T1 (tasks.md)", &known, &a), 0);
    assert_eq!(
        matched("Not a line of any plan, but long enough.", &known, &a),
        0
    );
}

#[test]
fn each_call_has_its_shape() {
    let (a, b) = (ask(false), ask(true));
    let s = |k: &Ask, tool: &str, input: Value| k.shape(tool, &input);
    assert_eq!(
        s(&a, "Read", json!({"file_path": "plan.md"})).unwrap(),
        "Read whole file"
    );
    assert_eq!(
        s(
            &a,
            "Read",
            json!({"file_path": "plan.md", "offset": 0, "limit": null})
        )
        .unwrap(),
        "Read whole file"
    );
    assert_eq!(
        s(&a, "Read", json!({"file_path": "plan.md", "limit": 9})).unwrap(),
        "Read with offset/limit"
    );
    assert_eq!(s(&a, "Read", json!({"file_path": "x.md"})), None);
    assert_eq!(
        s(&a, "Grep", json!({"path": "specs", "glob": "plan.md"})).unwrap(),
        "Grep tool"
    );
    assert_eq!(s(&a, "Grep", json!({"path": "specs"})), None);
    assert_eq!(s(&a, "Write", json!({"file_path": "plan.md"})), None);
    for (cmd, want) in [
        ("grep -n x plan.md", "grep"),
        ("sed -n 1,9p plan.md", "sed range"),
        ("awk 1 plan.md", "awk"),
        ("head plan.md", "cat/head/tail"),
        ("wc -l plan.md", "other bash"),
    ] {
        assert_eq!(s(&a, "Bash", json!({"command": cmd})).unwrap(), want);
    }
    assert_eq!(s(&a, "Bash", json!({"command": "make plan-section"})), None);
    assert_eq!(
        s(&b, "Bash", json!({"command": "make plan-section"})).unwrap(),
        "plan-section"
    );
    assert_eq!(
        s(
            &b,
            "Bash",
            json!({"command": "make plan-section; cat plan.md"})
        )
        .unwrap(),
        "plan-section + named file"
    );
    assert!(
        !truthy(&json!(false))
            && !truthy(&Value::Null)
            && !truthy(&json!(0))
            && truthy(&json!("x"))
    );
}

#[test]
fn the_lines_known_are_the_files_now_and_their_history() {
    let root = repo("reads-lines");
    let known = known_lines(&root, &ask(false), "2000-01-01");
    assert!(
        known.contains(GONE)
            && known.contains("The second line of the plan, long enough to count.")
    );
    assert!(!known
        .iter()
        .any(|l| l.contains("unrelated") || l.starts_with("++")));
    // nothing touched since: the files as they are now
    let now = known_lines(&root, &ask(false), "2099-01-01");
    assert!(!now.contains(GONE) && now.contains("### T1 the section heading of a plan"));
    assert!(known_lines(&root.join("nowhere"), &ask(false), "2000-01-01").is_empty());
}

// A commit of `root` at the fixed `date` (author and committer both).
fn commit_at(root: &Path, date: &str, msg: &str) {
    let done = l7r_os::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["commit", "-qam", msg])
            .env("GIT_AUTHOR_DATE", date)
            .env("GIT_COMMITTER_DATE", date),
    )
    .unwrap();
    let err = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{err}");
}

#[test]
fn the_history_bound_is_the_days_utc_midnight_whatever_the_hour_or_zone() {
    // git reads a bare `--since=<day>` as that day at the run's local time, which would drop a commit early in the day (and, east of
    // UTC, keep one late the day before); the bound is the day's 00:00 UTC
    let root = repo("reads-since");
    let plan = root.join("specs/open/features/1-x/plan.md");
    let before = "A line dropped at half past eleven the night before, long enough.";
    let early = "A line dropped at half past midnight on the first day, long enough.";
    std::fs::write(&plan, format!("{PLAN}{before}\n{early}\n")).unwrap();
    commit_at(&root, "1999-12-31T22:00:00+0000", "add");
    std::fs::write(&plan, format!("{PLAN}{early}\n")).unwrap();
    commit_at(&root, "1999-12-31T23:30:00+0000", "drop the one");
    std::fs::write(&plan, PLAN).unwrap();
    commit_at(&root, "2000-01-01T00:30:00+0000", "drop the other");
    let known = known_lines(&root, &ask(false), "2000-01-01");
    assert!(known.contains(early) && !known.contains(before));
    assert!(!known_lines(&root, &ask(false), "2000-01-02").contains(early));
}

#[test]
fn a_builder_in_the_window_is_counted() {
    let dir = crate::checks::scratch("reads-builders");
    let sub = dir.join("-diagram-x/s1/subagents");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::create_dir_all(dir.join("-other/s/subagents")).unwrap();
    std::fs::write(
        sub.join("agent-a.jsonl"),
        transcript("472 T05", "2026-12-01T10:00:00Z"),
    )
    .unwrap();
    std::fs::write(
        sub.join("agent-b.jsonl"),
        transcript("472 T06", "2026-11-30T10:00:00Z"),
    )
    .unwrap();
    std::fs::write(sub.join("notes.txt"), "").unwrap();
    std::fs::write(
        dir.join("-diagram-x/s1/top.jsonl"),
        transcript("472 T07", "2026-12-01T10:00:00Z"),
    )
    .unwrap();
    std::fs::write(
        dir.join("-other/s/subagents/agent-c.jsonl"),
        transcript("472 T08", "2026-12-01T10:00:00Z"),
    )
    .unwrap();
    // the same file name under another project is read once
    std::fs::create_dir_all(dir.join("-diagram-y/subagents")).unwrap();
    std::fs::write(dir.join("-diagram-y/subagents/agent-a.jsonl"), "").unwrap();
    let found = transcripts(&dir);
    assert_eq!(found.len(), 2, "{found:?}");
    let (a, known) = (ask(true), lines());
    let b = builder(&sub.join("agent-a.jsonl"), &a, &known).unwrap();
    assert_eq!((b.task.as_str(), b.calls.len()), ("472 T05", 2));
    assert_eq!(b.calls[0].shape, "Read with offset/limit");
    assert_eq!(b.calls[0].matched, b.calls[0].whole);
    assert_eq!(b.calls[1].matched, b.calls[1].whole);
    assert_eq!(b.total, b.whole() + "plain".len());
    assert!(builder(&sub.join("agent-b.jsonl"), &a, &known).is_none());
    assert!(builder(&sub.join("missing.jsonl"), &a, &known).is_none());
    let skip = Ask {
        skip: vec!["472 T05".to_owned()],
        ..ask(true)
    };
    assert!(builder(&sub.join("agent-a.jsonl"), &skip, &known).is_none());
    let early = Ask {
        before: Some("2026-12-01T09:00:00Z".to_owned()),
        ..ask(true)
    };
    assert!(builder(&sub.join("agent-a.jsonl"), &early, &known).is_none());
    // a workflow's builder, its brief behind the harness's frame and a relay of the user's request before it
    let framed = transcript("472 T05", "2026-12-01T10:00:00Z").replace(
        &row("user", "2026-12-01T10:00:00Z", &json!("BUILDER-BRIEF 472 T05 KIND=fix")),
        &[
            row("user", "2026-12-01T10:00:00Z", &json!("[Workflow harness \u{2014} user request] relayed:\n  go")),
            row("user", "2026-12-01T10:00:00Z", &json!("[Workflow harness \u{2014} computed task] follows:\n  BUILDER-BRIEF 472 T05 KIND=fix")),
        ]
        .join("\n"),
    );
    std::fs::write(sub.join("agent-w.jsonl"), framed).unwrap();
    let w = builder(&sub.join("agent-w.jsonl"), &a, &known).unwrap();
    assert_eq!((w.task.as_str(), w.calls.len()), ("472 T05", 2));
    // a standalone task's builder
    let alone = transcript("standalone S2", "2026-12-01T10:00:00Z");
    std::fs::write(sub.join("agent-s.jsonl"), alone).unwrap();
    let s = builder(&sub.join("agent-s.jsonl"), &a, &known).unwrap();
    assert_eq!(s.task, "standalone S2");
    // a first prompt that is no brief, and one with no timestamp before it
    std::fs::write(
        sub.join("agent-d.jsonl"),
        row("user", "2026-12-01T10:00:00Z", &json!("hello")),
    )
    .unwrap();
    std::fs::write(
        sub.join("agent-e.jsonl"),
        json!({"type": "user", "message": {"content": "BUILDER-BRIEF 1 T1"}}).to_string(),
    )
    .unwrap();
    assert!(builder(&sub.join("agent-d.jsonl"), &a, &known).is_none());
    assert!(builder(&sub.join("agent-e.jsonl"), &a, &known).is_none());
}

#[test]
fn the_report_and_the_command_line() {
    let root = repo("reads-cli");
    let projects = crate::checks::scratch("reads-projects");
    let sub = projects.join("-diagram/s/subagents");
    std::fs::create_dir_all(&sub).unwrap();
    for (i, t) in ["1 T1", "1 T2", "1 T3"].iter().enumerate() {
        std::fs::write(
            sub.join(format!("agent-{i}.jsonl")),
            transcript(t, &format!("2026-12-01T1{i}:00:00Z")),
        )
        .unwrap();
    }
    let args = |extra: &[&str]| -> Vec<String> {
        let mut v: Vec<String> = [
            "--name",
            r"plan(-done)?\.md",
            "--day",
            "2026-12-01,",
            "--also",
            "plan-section",
        ]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
        v.extend([
            "--root".to_owned(),
            root.display().to_string(),
            "--projects".to_owned(),
            projects.display().to_string(),
        ]);
        v.extend(extra.iter().map(|s| (*s).to_owned()));
        v
    };
    let r = cli(
        &args(&["--skip", "1 T3", "--top", "1", "--before", "2026-12-02"]),
        Path::new("/nowhere"),
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("| 2 | 2 |"), "{}", r.stdout);
    assert!(
        r.stdout.contains("left out 1 T3")
            && r.stdout.contains("before 2026-12-02")
            && r.stdout.contains("also plan-section")
            && r.stdout.contains("line-matched is a lower bound")
    );
    assert!(
        r.stdout.contains("| plan-section | 2 |")
            && r.stdout.contains("| Read with offset/limit | 2 |")
    );
    assert_eq!(r.stdout.matches("| 1 T").count(), 1, "{}", r.stdout);
    // with no projects of its own, the home's: nothing found, every figure 0
    let words = ["--name", "x", "--day", "2026-12-01", "--root", "/"].map(str::to_owned);
    let empty = cli(&words, Path::new("/nowhere"));
    assert!(
        empty
            .stdout
            .contains("| 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0.0% |"),
        "{}",
        empty.stdout
    );
    for bad in [
        &["--day", "2026-12-01"][..],
        &["--name", "x"],
        &["--name", "(", "--day", "d"],
        &["--name", "x", "--day", "d", "--also", "("],
        &["--name", "x", "--day", "d", "--top", "y"],
        &["--nope"],
    ] {
        let words: Vec<String> = bad.iter().map(|s| (*s).to_owned()).collect();
        assert_eq!(cli(&words, Path::new("/nowhere")).code, 2, "{bad:?}");
    }
    assert_eq!((median(&[]), median(&[1, 3]), quantile(&[], 9)), (0, 2, 0));
}

const BIG: &str = "A line of the big file, long enough to count.";
const STRAY: &str = "Not a line of either file at all, long enough.";

fn rec(kind: &str, ts: &str, id: &str, content: &Value) -> String {
    json!({"type": kind, "timestamp": ts, "message": {"id": id, "content": content}}).to_string()
}

// The reviewing subagent's transcript: a cat of two files, a plan-section, an `ls` and a Grep, each answered.
fn review_transcript(day: &str) -> [String; 4] {
    [
        rec("user", day, "", &json!("review this")),
        rec(
            "assistant",
            day,
            "n1",
            &json!([
                use_(
                    "b",
                    "Bash",
                    &json!({"command": "cat docs/big.md specs/open/features/1-x/plan.md"})
                ),
                use_("c", "Bash", &json!({"command": "make plan-section T=T1"})),
                use_("d", "Bash", &json!({"command": "ls docs/big.md"})),
                use_("e", "Grep", &json!({"path": "docs/big.md", "pattern": "x"})),
            ]),
        ),
        rec(
            "user",
            day,
            "",
            &json!([
                result("b", &json!(format!("{BIG}\n{STRAY}\n"))),
                result("c", &json!("p".repeat(60))),
                result("d", &json!("docs/big.md")),
                result("e", &json!([{"type": "text", "text": BIG}])),
            ]),
        ),
        rec(
            "assistant",
            day,
            "n2",
            &json!([{"type": "text", "text": "done"}]),
        ),
    ]
}

// The builder subagent's transcript: its brief and a Read of the plan.
fn builder_transcript(day: &str) -> [String; 4] {
    [
        rec("user", day, "", &json!("BUILDER-BRIEF 477 T1 KIND=fix")),
        rec(
            "assistant",
            day,
            "q1",
            &json!([use_(
                "f",
                "Read",
                &json!({"file_path": "specs/open/features/1-x/plan.md"})
            )]),
        ),
        rec(
            "user",
            day,
            "",
            &json!([result("f", &json!("z".repeat(30)))]),
        ),
        rec(
            "assistant",
            day,
            "q2",
            &json!([{"type": "text", "text": "done"}]),
        ),
    ]
}

// A projects directory of four transcripts in the window (a session, a reviewing subagent, a builder subagent, a headless
// builder), one after it and one of another project; and a root holding the files they read.
fn rank_fixture(tag: &str) -> (l7r_os::tempdir::TempDir, l7r_os::tempdir::TempDir) {
    let root = crate::checks::scratch(&format!("{tag}-root"));
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::create_dir_all(root.join("specs/open/features/1-x")).unwrap();
    std::fs::write(
        root.join("docs/big.md"),
        format!("{BIG}\nThe second line of the big file, long too.\n"),
    )
    .unwrap();
    std::fs::write(root.join("specs/open/features/1-x/plan.md"), "### T1\n").unwrap();
    let projects = crate::checks::scratch(&format!("{tag}-projects"));
    let sub = projects.join("-diagram-x/sess/subagents");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::create_dir_all(projects.join("-other")).unwrap();
    let (day, before) = ("2026-12-01T10:00:00Z", "2026-11-30T23:00:00Z");
    let session = [
        rec("user", before, "", &json!("hello")),
        rec("assistant", before, "m0", &json!([use_("o", "Read", &json!({"file_path": "/diagram/docs/big.md"}))])),
        rec("user", before, "", &json!([result("o", &json!("early"))])),
        rec("assistant", day, "m1", &json!([use_("a", "Read", &json!({"file_path": "/diagram/.worktrees/b1/docs/big.md"}))])),
        rec("user", day, "", &json!([result("a", &json!("x".repeat(100)))])),
        json!({"type": "attachment", "timestamp": day, "attachment": {"type": "nested_memory", "path": "/diagram/rust/CLAUDE.md",
            "content": {"path": "/diagram/rust/CLAUDE.md", "content": "y".repeat(40)}}})
        .to_string(),
        rec("assistant", day, "m2", &json!([{"type": "text", "text": "a"}])),
        rec("assistant", day, "m2", &json!([{"type": "text", "text": "b"}])),
        rec("assistant", day, "m3", &json!([{"type": "text", "text": "c"}])),
        "not json".to_owned(),
    ];
    std::fs::write(projects.join("-diagram-x/sess.jsonl"), session.join("\n")).unwrap();
    let review = review_transcript(day);
    std::fs::write(sub.join("agent-a.jsonl"), review.join("\n")).unwrap();
    std::fs::write(
        sub.join("agent-a.meta.json"),
        r#"{"agentType":"spec-fidelity"}"#,
    )
    .unwrap();
    let builder = builder_transcript(day);
    std::fs::write(sub.join("agent-b.jsonl"), builder.join("\n")).unwrap();
    std::fs::write(
        sub.join("agent-b.meta.json"),
        r#"{"agentType":"general-purpose"}"#,
    )
    .unwrap();
    let headless = [
        rec("user", day, "", &json!("BUILDER-BRIEF 477 T2 KIND=fix")),
        rec(
            "assistant",
            day,
            "r1",
            &json!([use_("g", "Read", &json!({"file_path": "docs/big.md"}))]),
        ),
        rec(
            "user",
            day,
            "",
            &json!([result("g", &json!("w".repeat(8)))]),
        ),
    ];
    std::fs::write(
        projects.join("-diagram-x/headless.jsonl"),
        headless.join("\n"),
    )
    .unwrap();
    let late = "2026-12-03T10:00:00Z";
    let after = [
        rec(
            "assistant",
            late,
            "s1",
            &json!([use_("h", "Read", &json!({"file_path": "docs/big.md"}))]),
        ),
        rec(
            "user",
            late,
            "",
            &json!([result("h", &json!("v".repeat(1000)))]),
        ),
    ];
    std::fs::write(projects.join("-diagram-x/late.jsonl"), after.join("\n")).unwrap();
    std::fs::write(projects.join("-other/elsewhere.jsonl"), session.join("\n")).unwrap();
    (root, projects)
}

#[test]
fn the_rank_counts_every_agent_type_and_attachment_over_every_md_file() {
    let (root, projects) = rank_fixture("reads-rank");
    let words = || -> Vec<String> {
        let mut v: Vec<String> = [
            "--rank",
            "--since",
            "2026-12-01T00:00:00Z",
            "--until",
            "2026-12-02T00:00:00Z",
            "--over",
            "50",
        ]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
        v.extend([
            "--root".to_owned(),
            root.display().to_string(),
            "--projects".to_owned(),
            projects.display().to_string(),
        ]);
        v
    };
    let r = cli(&words(), Path::new("/nowhere"));
    assert_eq!(r.code, 0, "{}", r.stderr);
    let out = &r.stdout;
    // big.md: the session's Read (100 bytes, 2 later calls), the review's cat (BIG's line and its newline of the 2 files named,
    // 1 later call) and Grep (BIG, 1 later), the headless builder's Read (8, none later); the out-of-window Read is not counted
    let entry = 100 + BIG.len() + 1 + BIG.len() + 8;
    let carried = (100 * 2 + BIG.len() + 1 + BIG.len()) / 4;
    let size = BIG.len() + 1 + "The second line of the big file, long too.\n".len();
    let whole = 100 + format!("{BIG}\n{STRAY}\n").len() / 2 + BIG.len() + 8;
    let row = format!(
        "| 1 | docs/big.md | {size} | 4 | 3 | {} | {} | {carried} | 100 |",
        entry / 4,
        whole / 4
    );
    assert!(out.contains(&row), "{row}\n{out}");
    let plan = "| 2 | <plan.md via plan-section> | - | 1 | 1 | 15 | 15 | 15 | 60 |";
    assert!(out.contains(plan), "{out}");
    // the nested_memory attachment and the builder's Read are in the ranking of every file, under the size bar
    let small = out.contains("| rust/CLAUDE.md | - | 1 | 10 | 20 |")
        && out.contains("| specs/open/features/1-x/plan.md | 7 | 2 |");
    assert!(small, "{out}");
    for kind in [
        "| session | 2 |",
        "| spec-fidelity | 4 |",
        "| builder(general-purpose) | 1 |",
        "| builder(headless) | 1 |",
    ] {
        assert!(out.contains(kind), "{kind}\n{out}");
    }
    let four = out.contains("4 transcripts with records in the window");
    assert!(four, "{out}");
    assert_eq!(cli(&["--rank".to_owned()], Path::new("/nowhere")).code, 2);
}

// A record with no timestamp is read, and one of a type the rank does not count (`system`) passes by; a `head` of a file known
// counts its `==> <file> <==` header line among its line-matched bytes.
#[test]
fn the_rank_reads_an_untimed_record_and_counts_a_head_header() {
    let root = crate::checks::scratch("reads-rank-head-root");
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(root.join("docs/small.md"), format!("{BIG}\n")).unwrap();
    let day = "2026-12-01T10:00:00Z";
    let text = format!("==> docs/small.md <==\n{BIG}");
    let lines = [
        json!({"type": "system", "message": {"content": "no timestamp"}}).to_string(),
        rec(
            "assistant",
            day,
            "m1",
            &json!([use_("h", "Bash", &json!({"command": "head docs/small.md"}))]),
        ),
        rec("user", day, "", &json!([result("h", &json!(text))])),
    ];
    let path = root.join("t.jsonl");
    std::fs::write(&path, lines.join("\n")).unwrap();
    let w = rank::Window {
        since: "2026-12-01T00:00:00Z".to_owned(),
        until: "2026-12-02T00:00:00Z".to_owned(),
    };
    let mut tally = rank::Tally::default();
    rank::scan(&path, &w, &mut rank::Lines::new(&root), &mut tally);
    let f = &tally.files["docs/small.md"];
    assert_eq!(
        (tally.scanned, f.reads, f.entry, f.whole),
        (1, 1, text.len(), text.len())
    );
}

// Would catch a line taken out within the days, whose text opens as a diff's header does, left out of the history's lines.
#[test]
fn a_line_that_opens_as_a_header_is_of_the_history() {
    let root = repo("reads-header");
    let plan = root.join("specs/open/features/1-x/plan.md");
    std::fs::write(&plan, format!("{PLAN}-- a line opening with minus signs\n")).unwrap();
    commit_at(&root, "1999-12-31T22:00:00+0000", "add");
    std::fs::write(&plan, PLAN).unwrap();
    commit_at(&root, "2000-01-01T00:30:00+0000", "drop");
    let known = known_lines(&root, &ask(false), "2000-01-01");
    assert!(known.contains("-- a line opening with minus signs"));
}

// Asserts CHECK_PROVEN_TO_FIRE.subjects_counted.
// Catches a mistyped root answered as a file with no lines of its own, in the count and in the rank.
#[test]
fn a_root_that_is_not_there_is_refused() {
    for more in ["--rank", "--name=x"] {
        let words = [more, "--root", "/nonexistent/at/all"].map(str::to_owned);
        let said = cli(&words, Path::new("/nowhere"));
        assert_eq!((said.code, said.stdout.as_str()), (1, ""), "{more}");
        assert!(said.stderr.starts_with("FileNotFoundError"), "{more}");
    }
}
