//! A scratch repository and a scratch projects directory of builder transcripts, counted.

use std::path::Path;

use serde_json::{json, Value};

use super::*;

const PLAN: &str = "### T1 the section heading of a plan\n\nThe first line of the plan, long enough to count.\n---\nThe second line of the plan, long enough to count.\n";
const GONE: &str = "A line the plan held once and dropped since, long enough.";

fn git_ok(dir: &Path, args: &[&str]) {
    let done = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{err}");
}

fn repo(tag: &str) -> l7r_shared::tempdir::TempDir {
    let root = crate::checks::scratch(tag);
    std::fs::create_dir_all(root.join("specs/1-x")).unwrap();
    std::fs::write(root.join("specs/1-x/plan.md"), format!("{PLAN}{GONE}\n")).unwrap();
    std::fs::write(
        root.join("other.md"),
        "An unrelated line that is long enough to count.\n",
    )
    .unwrap();
    git_ok(&root, &["init", "-q"]);
    git_ok(&root, &["config", "user.email", "t@t"]);
    git_ok(&root, &["config", "user.name", "t"]);
    git_ok(&root, &["add", "-A"]);
    git_ok(&root, &["commit", "-qm", "one"]);
    std::fs::write(root.join("specs/1-x/plan.md"), PLAN).unwrap();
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

/// A builder's transcript: its brief, a plan Read, a plan-section, an unrelated Bash and a result of no call.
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
                use_("a", "Read", &json!({"file_path": "/t/specs/1-x/plan.md", "offset": 3})),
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
            &format!("specs/1-x/plan.md:4:{long}\n---\n\nshort"),
            &known,
            &a
        ),
        long.len() + 21 + 4 + 1
    );
    assert_eq!(matched("---\nshort", &known, &a), 0);
    // an unmatched line, then a matched last one: no newline follows it, so none is counted (472 T24 f131)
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

/// A commit of `root` at the fixed `date` (author and committer both).
fn commit_at(root: &Path, date: &str, msg: &str) {
    let done = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["commit", "-qam", msg])
        .env("GIT_AUTHOR_DATE", date)
        .env("GIT_COMMITTER_DATE", date)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "{err}");
}

#[test]
fn the_history_bound_is_the_days_utc_midnight_whatever_the_hour_or_zone() {
    // 472 T24 f130: a bare `--since=<day>` is that day at the run's local time, so a commit early in the day was dropped
    // (and one late the day before kept, east of UTC); the bound is the day's 00:00 UTC
    let root = repo("reads-since");
    let plan = root.join("specs/1-x/plan.md");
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
    let words = ["--name", "x", "--day", "2026-12-01", "--root", "/nowhere"].map(str::to_owned);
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
