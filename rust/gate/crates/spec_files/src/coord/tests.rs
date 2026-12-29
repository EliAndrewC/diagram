// `make lines` and `make append` over scratch files: where FILE resolves, what is shown and appended, and every refusal.

use std::collections::HashMap;
use std::path::Path;

use serde_json::json;

use super::{agent_cells, append, cli, ledger_row_problems, lines, resolve, with_cost, Env};

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| (*w).to_owned()).collect()
}

const GOOD: &str = "| 2026-10-02 | plan-review | privy | PASS | reads | nothing | - | - | 412 s | 3100k in (2900k cached) / 4.2k out |";

#[test]
fn a_relative_file_is_taken_from_where_make_ran_else_the_repository() {
    let d = karo_gate_core::ci::fixtures::scratch("coord-resolve");
    // held in memory, the files on disk
    karo_os::testkit::git::run(&d.to_string_lossy(), &["init", "-q"]);
    let top = std::fs::canonicalize(&*d).unwrap();
    std::fs::create_dir_all(top.join("sub/inner")).unwrap();
    std::fs::write(top.join("here.md"), "").unwrap();
    let sub = top.join("sub");
    assert_eq!(resolve("/abs/x.md", &sub), Path::new("/abs/x.md"));
    assert_eq!(resolve("inner/new.md", &sub), sub.join("inner/new.md"));
    assert_eq!(resolve("./here.md", &top), top.join("here.md"));
    assert_eq!(resolve("specs/x/new.md", &sub), top.join("specs/x/new.md"));
    let none = Path::new("/no/such/dir");
    assert_eq!(resolve("a/b.md", none), none.join("a/b.md"));
}

#[test]
fn lines_shows_at_most_eighty_and_says_how_many() {
    let d = karo_gate_core::ci::fixtures::scratch("coord-lines");
    let f = d.join("h.md");
    let mut body: String = (1..=90)
        .flat_map(|n| ["- 269 line ".to_owned(), n.to_string(), "\r\n".to_owned()])
        .collect();
    body += "other\x1cend";
    std::fs::write(&f, body).unwrap();
    let got = lines(&f, "^- 269").unwrap();
    assert_eq!(got.len(), 82);
    assert_eq!(got[0], "1: - 269 line 1");
    assert_eq!(got[80], "(80 of 92 lines shown)");
    assert_eq!(got[81], "(10 more matched - narrow KEY)");
    assert_eq!(
        lines(&f, "^end").unwrap(),
        ["92: end", "(1 of 92 lines shown)"]
    );
    assert!(lines(&f, "(").unwrap_err().is_err());
    // `\Z` is the end of the text; an escaped backslash before a Z is a backslash; a lone one at the end no pattern
    assert_eq!(
        lines(&f, r"end\Z").unwrap(),
        ["92: end", "(1 of 92 lines shown)"]
    );
    assert_eq!(lines(&f, r"\\Z").unwrap(), ["(0 of 92 lines shown)"]);
    assert!(lines(&f, "end\\").unwrap_err().is_err());
    assert!(lines(&d.join("none"), "x").unwrap_err().is_ok());
}

#[test]
fn append_writes_one_line_and_a_newline_only_where_owed() {
    let d = karo_gate_core::ci::fixtures::scratch("coord-append");
    let f = d.join("new/dir/c.md");
    append(&f, "one\n").unwrap();
    append(&f, "two").unwrap();
    std::fs::write(d.join("open.md"), "no newline").unwrap();
    append(&d.join("open.md"), "three").unwrap();
    std::fs::write(d.join("empty.md"), "").unwrap();
    append(&d.join("empty.md"), "four").unwrap();
    assert_eq!(std::fs::read_to_string(&f).unwrap(), "one\ntwo\n");
    assert_eq!(
        std::fs::read_to_string(d.join("open.md")).unwrap(),
        "no newline\nthree\n"
    );
    assert_eq!(
        std::fs::read_to_string(d.join("empty.md")).unwrap(),
        "four\n"
    );
    std::fs::write(d.join("file"), "").unwrap();
    assert!(append(&d.join("file/x.md"), "x").is_err());
}

#[test]
fn a_ledger_row_is_linted_and_closed_with_its_cost() {
    let ledger = Path::new("/r/.tooling/logs/review-ledger.md");
    assert!(ledger_row_problems(ledger, GOOD).is_empty());
    let bad = ledger_row_problems(ledger, "| 2026-10-02 | plan-review | privy |");
    assert_eq!(bad.len(), 1);
    assert!(bad[0].starts_with("3 cells, the table has 10"), "{bad:?}");
    assert!(ledger_row_problems(Path::new("/r/other/review-ledger.md"), "| x |").is_empty());
    assert!(ledger_row_problems(Path::new("/r/dev/other.md"), "| x |").is_empty());
    assert_eq!(with_cost("| a | b |  ", "1 s | 2k"), "| a | b | 1 s | 2k |");
    assert_eq!(with_cost("| a | b", "1 s | 2k"), "| a | b | 1 s | 2k |");
    let d = karo_gate_core::ci::fixtures::scratch("coord-cost");
    let home = d.to_string_lossy().into_owned();
    assert_eq!(
        agent_cells("nobody", &home).unwrap_err(),
        format!("_review_cost: no transcript for agent nobody under {home}/.claude/projects")
    );
    let sub = d.join(".claude/projects/p/s/subagents");
    std::fs::create_dir_all(&sub).unwrap();
    let turn = format!(
        "{}\n{}\n",
        json!({"timestamp": "2026-11-01T00:00:00Z", "message": {"role": "user", "content": "go"}}),
        json!({"timestamp": "2026-11-01T00:00:13Z", "requestId": "go", "message": {"usage": {"output_tokens": 2500}}})
    );
    std::fs::write(sub.join("agent-one.jsonl"), turn).unwrap();
    assert_eq!(
        agent_cells("one", &home).unwrap(),
        "13 s | 0k in (0k cached) / 2.5k out"
    );
}

#[test]
fn the_command_reads_its_line_from_the_environment_and_refuses_by_exit_two() {
    let d = karo_gate_core::ci::fixtures::scratch("coord-cli");
    let cwd = std::fs::canonicalize(&*d).unwrap();
    std::fs::write(cwd.join("c.md"), "a\nb\n").unwrap();
    std::fs::create_dir_all(cwd.join(".tooling/logs")).unwrap();
    let home = cwd.to_string_lossy().into_owned();
    let run = |a: &[&str], vars: &[(&str, &str)]| run_at(&cwd, a, vars);
    assert_eq!(run(&["lines"], &[]).code, 2);
    let got = run(&["lines", "c.md", "b"], &[]);
    assert_eq!(
        (got.code, got.stdout.as_str()),
        (0, "2: b\n(1 of 2 lines shown)\n")
    );
    assert!(run(&["lines", "no.md", "b"], &[])
        .stderr
        .starts_with("make lines: no file "));
    assert!(run(&["lines", "c.md", "("], &[])
        .stderr
        .starts_with("make lines: KEY is not a regular expression - "));
    std::fs::write(cwd.join("bad.md"), "x").unwrap();
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(cwd.join("bad.md"), std::fs::Permissions::from_mode(0o000))
            .unwrap();
    }
    assert_eq!(run(&["lines", "bad.md", "x"], &[]).code, 1);
    let refused = "make append: LINE=<text> is required, and it is ONE line\n";
    assert_eq!(run(&["append", "c.md"], &[]).stderr, refused);
    assert_eq!(run(&["append", "c.md"], &[("LINE", " ")]).stderr, refused);
    assert_eq!(
        run(&["append", "c.md"], &[("LINE", "a\nb")]).stderr,
        refused
    );
    let ok = run(
        &["append", "c.md"],
        &[("LINE", "c \"$x\"\n"), ("AGENT", "")],
    );
    assert_eq!(ok.stdout, format!("appended to {home}/c.md\n"));
    assert_eq!(
        std::fs::read_to_string(cwd.join("c.md")).unwrap(),
        "a\nb\nc \"$x\"\n"
    );
    let agent = run(
        &["append", ".tooling/logs/review-ledger.md"],
        &[("LINE", "| x |"), ("AGENT", "none"), ("HOME", &home)],
    );
    assert_eq!(agent.code, 2);
    assert!(agent
        .stderr
        .starts_with("make append: AGENT=none - _review_cost: no transcript"));
    let sub = cwd.join(".claude/projects/p/s/subagents");
    std::fs::create_dir_all(&sub).unwrap();
    let turn = format!(
        "{}\n{}\n",
        json!({"timestamp": "2026-11-01T00:00:00Z", "message": {"role": "user", "content": "go"}}),
        json!({"timestamp": "2026-11-01T00:00:09Z", "requestId": "go", "message": {"usage": {"output_tokens": 100}}})
    );
    std::fs::write(sub.join("agent-a1.jsonl"), turn).unwrap();
    let row = "| 2026-10-02 | plan-review | privy | PASS | reads | nothing | - | - |";
    let closed = run(
        &["append", ".tooling/logs/review-ledger.md"],
        &[("LINE", row), ("AGENT", "a1"), ("HOME", &home)],
    );
    assert_eq!(closed.code, 0, "{}", closed.stderr);
    assert_eq!(
        std::fs::read_to_string(cwd.join(".tooling/logs/review-ledger/2026-10.md")).unwrap(),
        format!(
            "{}{row} 9 s | 0k in (0k cached) / 0.1k out |\n",
            karo_records::ledger::folder::head("2026-10", 1)
        )
    );
}

// `make append` run in `cwd` with `vars` as its environment.
fn run_at(cwd: &Path, a: &[&str], vars: &[(&str, &str)]) -> karo_gate_core::Reply {
    let map: HashMap<String, String> = vars
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    let var = |k: &str| map.get(k).cloned();
    cli(
        &args(a),
        &Env {
            cwd: cwd.to_path_buf(),
            var: &var,
        },
    )
}

// The ledger's folder takes a row (its month's file), a row out of form is refused, and a folder that cannot be written (here a file
// stands at its path) is raised naming it.
#[test]
fn the_ledger_row_goes_to_its_folder_and_a_folder_that_cannot_be_written_is_raised() {
    let d = karo_gate_core::ci::fixtures::scratch("coord-cli-folder");
    let cwd = std::fs::canonicalize(&*d).unwrap();
    std::fs::create_dir_all(cwd.join(".tooling/logs")).unwrap();
    let run = |a: &[&str], vars: &[(&str, &str)]| run_at(&cwd, a, vars);
    // the folder named is the ledger too; its row is linted and goes to its month's file
    let to_folder = run(
        &["append", ".tooling/logs/review-ledger"],
        &[("LINE", "| 2026-11-02 | plan-review | p | PASS | r | nothing | - | verified | 9 s | 1k in (0k cached) / 0.1k out |")],
    );
    assert_eq!(to_folder.code, 0, "{}", to_folder.stderr);
    assert!(
        to_folder
            .stdout
            .ends_with(".tooling/logs/review-ledger/2026-11.md\n"),
        "{}",
        to_folder.stdout
    );
    assert!(ledger_row_problems(Path::new("/r/.tooling/logs/review-ledger"), "| x |").len() == 1);
    let lint = run(
        &["append", ".tooling/logs/review-ledger.md"],
        &[("LINE", "| short |")],
    );
    assert!(lint
        .stderr
        .starts_with("make append: the ledger row was NOT appended - 1 cells"));
    std::fs::write(cwd.join("file"), "").unwrap();
    assert_eq!(run(&["append", "file/x.md"], &[("LINE", "x")]).code, 1);
    // by either name it had before the logs moved, the ledger's row goes to the folder where it stands today
    let row = "| 2026-11-02 | plan-review | p | PASS | r | nothing | - | verified | 9 s | 1k in (0k cached) / 0.1k out |";
    for once in [
        "docs/records/review-ledger",
        "docs/records/review-ledger.md",
    ] {
        let said = run(&["append", once], &[("LINE", row)]);
        assert_eq!(said.code, 0, "{said:?}");
    }
    assert!(!cwd.join("docs/records").exists());
    let month = cwd.join(".tooling/logs/review-ledger/2026-11.md");
    let text = std::fs::read_to_string(month).unwrap();
    // the row above and these two
    assert_eq!(text.matches(row).count(), 3, "{text}");
    // a file standing where the folder goes: the folder's write is raised, its path named
    let walled = cwd.join("walled/.tooling/logs");
    std::fs::create_dir_all(&walled).unwrap();
    std::fs::write(walled.join("review-ledger"), "").unwrap();
    let raised = run(
        &["append", "walled/.tooling/logs/review-ledger.md"],
        &[("LINE", "| 2026-11-02 | plan-review | p | PASS | r | nothing | - | verified | 9 s | 1k in (0k cached) / 0.1k out |")],
    );
    assert_eq!(raised.code, 1, "{raised:?}");
    assert!(
        raised.stderr.contains("walled/.tooling/logs/review-ledger"),
        "{}",
        raised.stderr
    );
}

// A feature's `briefs/handoff.md` rolls over by session - an append that would take it to the md-size bar first moves its whole earlier
// sessions into the next numbered part, a pointer line left where they stood, so the queue's filing at its end is not refused.
#[test]
fn a_handoff_at_the_bar_rolls_its_earlier_sessions_into_a_part() {
    let d = karo_gate_core::ci::fixtures::scratch("coord-handoff");
    let cwd = std::fs::canonicalize(&*d).unwrap();
    let briefs = cwd.join("specs/open/features/487-x/briefs");
    std::fs::create_dir_all(&briefs).unwrap();
    let head = briefs.join("handoff.md");
    let fill = "x".repeat(9_955);
    let s1 = format!("## Session S1\n- {fill}\n");
    let s2 = format!("## Session S2\n- {fill}\n");
    std::fs::write(briefs.join("handoff-41-part-1.md"), "earlier\n").unwrap();
    std::fs::write(
        &head,
        format!("Queue 1 is in handoff-41-part-1.md.\n{s1}{s2}"),
    )
    .unwrap();
    let run = |line: &str| {
        run_at(
            &cwd,
            &["append", "specs/open/features/487-x/briefs/handoff.md"],
            &[("LINE", line)],
        )
    };
    // within the bar: appended as ever
    assert_eq!(run("- short").code, 0);
    assert!(!briefs.join("handoff-42.md").exists());
    // a new session's heading past the bar: every earlier section moves, whole, the heading starting the head's new section
    let s3 = format!("- {}", "y".repeat(2_500));
    let ok = run("## Session S3");
    assert_eq!(ok.code, 0, "{}", ok.stderr);
    assert!(ok.stdout.contains("handoff-42.md"), "{}", ok.stdout);
    assert_eq!(
        std::fs::read_to_string(briefs.join("handoff-42.md")).unwrap(),
        format!("{s1}{s2}- short\n")
    );
    let pointer = "`## Session S1`, `## Session S2` are in [`handoff-42.md`](handoff-42.md), rolled over under the md-size bar by `make append` (477 T527).\n";
    assert_eq!(
        std::fs::read_to_string(&head).unwrap(),
        format!("Queue 1 is in handoff-41-part-1.md.\n{pointer}## Session S3\n")
    );
    // a session's own line past the bar: the sections before its own move, its own stays whole in the head
    for _ in 0..4 {
        assert_eq!(run(&s3).code, 0);
    }
    assert_eq!(run("## Session S4").code, 0);
    for _ in 0..3 {
        assert_eq!(run(&s3).code, 0);
    }
    assert!(!briefs.join("handoff-43.md").exists());
    assert_eq!(run(&s3).code, 0);
    let part = std::fs::read_to_string(briefs.join("handoff-43.md")).unwrap();
    let whole = part.starts_with("## Session S3\n") && !part.contains("S4");
    assert!(whole);
    let now = std::fs::read_to_string(&head).unwrap();
    let rolled = now.contains(pointer) && now.contains("`## Session S3` is in [`handoff-43.md`]");
    assert!(rolled);
    let own = format!("## Session S4\n{s3}\n{s3}\n{s3}\n{s3}\n");
    assert!(now.ends_with(&own));
    assert!(now.len() <= 20_000);
    // one session alone past the bar: nothing earlier to move, appended for md-size to name
    for _ in 0..5 {
        assert_eq!(run(&s3).code, 0);
    }
    assert!(!briefs.join("handoff-44.md").exists());
    // a head of no section past the bar: nothing to move
    let bare = cwd.join("specs/open/features/487-y/briefs/handoff.md");
    std::fs::create_dir_all(bare.parent().unwrap()).unwrap();
    std::fs::write(&bare, "y".repeat(20_000)).unwrap();
    assert_eq!(
        run_at(
            &cwd,
            &["append", "specs/open/features/487-y/briefs/handoff.md"],
            &[("LINE", "## Session S1")]
        )
        .code,
        0
    );
    assert!(!cwd
        .join("specs/open/features/487-y/briefs/handoff-1.md")
        .exists());
    // a handoff under `specs/open/features/` rolls over as one under `specs/` does
    let moved = cwd.join("specs/open/features/487-z/briefs/handoff.md");
    std::fs::create_dir_all(moved.parent().unwrap()).unwrap();
    std::fs::write(&moved, format!("{s1}{s2}{s3}\n")).unwrap();
    let rel = "specs/open/features/487-z/briefs/handoff.md";
    let said = run_at(&cwd, &["append", rel], &[("LINE", "## Session S3")]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(moved.with_file_name("handoff-1.md").is_file());
    // a file not a feature's briefs/handoff.md is never rolled
    let other = cwd.join("specs/open/features/487-x/notes/handoff.md");
    std::fs::create_dir_all(other.parent().unwrap()).unwrap();
    std::fs::write(&other, format!("{s1}{s2}{s2}")).unwrap();
    assert_eq!(
        run_at(
            &cwd,
            &["append", "specs/open/features/487-x/notes/handoff.md"],
            &[("LINE", "## Session S9")]
        )
        .code,
        0
    );
    assert!(!cwd
        .join("specs/open/features/487-x/notes/handoff-1.md")
        .exists());
}

// A roll-over whose part or head cannot be written is an error naming the file - the part where the folder takes no new file, the head
// where it is read-only.
#[test]
fn a_roll_over_that_cannot_write_names_the_file() {
    use std::os::unix::fs::PermissionsExt as _;
    let d = karo_gate_core::ci::fixtures::scratch("coord-handoff-unwritable");
    let briefs = d.join("specs/open/features/487-x/briefs");
    std::fs::create_dir_all(&briefs).unwrap();
    let head = briefs.join("handoff.md");
    let fill = "x".repeat(10_000);
    std::fs::write(
        &head,
        format!("## Session S1\n- {fill}\n## Session S2\n- {fill}\n"),
    )
    .unwrap();
    let mode =
        |p: &Path, m: u32| std::fs::set_permissions(p, std::fs::Permissions::from_mode(m)).unwrap();
    mode(&briefs, 0o555);
    let part = super::handoff::roll(&head, "## Session S3");
    mode(&briefs, 0o755);
    let why = part.unwrap_err();
    assert!(why.contains("handoff-1.md: "), "{why}");
    mode(&head, 0o444);
    let headed = super::handoff::roll(&head, "## Session S3");
    mode(&head, 0o644);
    let why = headed.unwrap_err();
    assert!(why.contains("handoff.md: "), "{why}");
}
