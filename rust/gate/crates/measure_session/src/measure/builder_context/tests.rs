// The count of what the read bar does: which sessions it takes and how it groups them, and what counts as read back after a refusal.

use serde_json::{json, Value};

use super::{bar_at, builder, cli, median, one, report, share, Session};

const AT: &str = "2026-12-28T18:00:00.000Z";
const BRIEF: &str = "BUILDER-BRIEF standalone S1 KIND=fix TREE=/repo/.worktrees/b5\nx";

fn opened(at: &str, brief: &str) -> Value {
    json!({"type": "user", "timestamp": at, "message": {"content": brief}})
}

fn call(id: usize, name: &str, cmd: &str, context: u64) -> Value {
    let key = if name == "Read" {
        "file_path"
    } else {
        "command"
    };
    json!({"type": "assistant", "message": {"id": format!("m{id}"), "model": "opus",
        "usage": {"input_tokens": 1, "cache_read_input_tokens": context - 2, "cache_creation_input_tokens": 1},
        "content": [{"type": "text", "text": "x"}, {"type": "tool_use", "id": format!("c{id}"), "name": name, "input": {key: cmd}}]}})
}

fn said(id: usize, text: &str, error: bool) -> Value {
    json!({"type": "user", "message": {"content": [
        {"type": "tool_result", "tool_use_id": format!("c{id}"), "is_error": error, "content": text}]}})
}

fn refusal(asked: usize, files: &[&str]) -> String {
    let mut text = format!("hook error: BLOCKED (builder-confine): a builder's call reads at most 16000 bytes of files in all; this one reads {asked}:\n");
    for f in files {
        text += &format!("  {f}: {asked} of {asked} bytes, 9 lines\n");
    }
    text
}

fn session(calls: &[(&str, &str, String, bool)]) -> Session {
    let mut records = vec![opened(AT, BRIEF)];
    for (i, (name, cmd, text, error)) in calls.iter().enumerate() {
        records.push(call(i, name, cmd, 100));
        records.push(said(i, text, *error));
    }
    one(&records).unwrap()
}

fn bytes(n: usize) -> String {
    "x".repeat(n)
}

// Catches a call counted once a record, a message of the harness's own taken for a call or a model, a session of no call counted, and a
// tree told as another kind.
#[test]
fn a_builder_is_counted_by_its_calls() {
    let mut own = call(9, "Bash", "ls", 2);
    own["message"]["usage"] = json!({"input_tokens": 0});
    own["message"]["model"] = json!("<synthetic>");
    let records = [
        opened(AT, BRIEF),
        own,
        call(0, "Bash", "ls", 300_000),
        call(0, "Bash", "ls", 300_000),
        call(1, "Edit", "", 300_001),
    ];
    let got = one(&records).unwrap();
    assert_eq!(
        (got.calls, got.peak, got.spent, got.model.as_str()),
        (2, 300_001, 600_001, "opus")
    );
    assert_eq!(one(&records[..2]), None);
    assert_eq!(one(&[]), None);
    for (brief, tree) in [
        (BRIEF, "Rust"),
        ("BUILDER-BRIEF 9 T1 TREE=/repo/.worktrees/light12", "light"),
        ("BUILDER-BRIEF 9 T1 TREE=/repo/.worktrees/no-wait", "other"),
        ("BUILDER-BRIEF 9 T1", "other"),
    ] {
        let got = one(&[opened(AT, brief), call(0, "Bash", "ls", 9)]);
        assert_eq!(got.unwrap().tree, tree, "{brief}");
    }
}

// Catches a session outside the window or of no brief read as a builder's, a gate repair's builder left out, and a request's copy of a message kept.
#[test]
fn a_builder_of_the_window_alone_is_read() {
    let d = l7r_os::tempdir::TempDir::new("builder-context-window");
    let path = d.join("a.jsonl");
    let read = |brief: &str, since: &str, until: &str| {
        let rows = [
            json!({"type": "mode"}),
            opened(AT, brief),
            json!({"type": "api-request-blob"}),
            call(0, "Bash", "ls", 9),
        ];
        let rows: Vec<String> = rows.iter().map(Value::to_string).collect();
        std::fs::write(&path, format!("{}\nno json", rows.join("\n"))).unwrap();
        builder(&path, since, until).map(|r| r.len())
    };
    assert_eq!(read(BRIEF, "2026-12-28T18:00", "2026-12-28T19:00"), Some(2));
    assert_eq!(
        read("BUILDER-BRIEF main r708 KIND=fix", "", "9999"),
        Some(2)
    );
    assert_eq!(read(BRIEF, "2026-12-28T19:00", "9999"), None);
    assert_eq!(read(BRIEF, "", "2026-12-28T18:00"), None);
    assert_eq!(read("the words BUILDER-BRIEF 9 T1", "", "9999"), None);
    assert_eq!(builder(&d.join("gone"), "", "9999"), None);
    std::fs::write(&path, "{}").unwrap();
    assert_eq!(builder(&path, "", "9999"), None);
}

// Catches a refusal repeated on its file counted as a second chain, one on another file joined to it, a read of other files or a check's
// output taken for read back, one past the fifth call, and a refusal's words read in a file taken for a refusal.
#[test]
fn what_is_read_after_a_refusal_goes_to_its_chain() {
    let one_file = refusal(40_000, &["/t/src/a.rs"]);
    let got = session(&[
        ("Bash", "cat src/a.rs", one_file.clone(), true),
        (
            "Bash",
            "cat src/a.rs docs/b.md",
            refusal(20_000, &["/t/src/a.rs", "/t/docs/b.md"]),
            true,
        ),
        (
            "Bash",
            "sed -n 1,9p src/a.rs other/a.rs",
            bytes(1000),
            false,
        ),
        ("Read", "/t/docs/b.md", bytes(300), false),
        ("Bash", "make x F=src/a.rs", bytes(7000), false),
        ("Bash", "cat c.rs", refusal(17_000, &["/t/c.rs"]), true),
        (
            "Bash",
            "WHOLE_READ_OK=\"all of it\" cat $D/c.rs",
            bytes(50),
            false,
        ),
        ("Bash", "cat src/a.rs", one_file.clone(), false),
        ("Bash", "cat src/a.rs", one_file.clone(), true),
        ("Bash", "ls", bytes(9), false),
        ("Bash", "ls", bytes(9), false),
        ("Bash", "ls", bytes(9), false),
        ("Bash", "ls", bytes(9), false),
        ("Bash", "cat src/a.rs", bytes(10), false),
        ("Bash", "cat src/a.rs", bytes(5000), false),
    ]);
    let told: Vec<_> = got
        .chains
        .iter()
        .map(|c| (c.refusals, c.asked, c.back.round(), c.whole))
        .collect();
    assert_eq!(
        told,
        [
            (2, 30_000, 800.0, false),
            (1, 17_000, 50.0, true),
            (1, 30_000, 10.0, false)
        ]
    );
    assert_eq!(got.chains[0].bar, 16_000);
    assert_eq!(
        got.chains[2].beside,
        one_file.len() + 2 * "cat src/a.rs".len()
    );
}

// Catches a file of the same name in another folder matched, and a command that names no path dividing by nothing.
#[test]
fn a_path_matches_by_its_name_and_its_folder() {
    let files = ["/t/src/a.rs".to_owned(), "/t/Makefile".to_owned()].into();
    for (cmd, want) in [
        ("cat a.rs", 1.0),
        ("cat ./a.rs", 1.0),
        ("cat $D/a.rs", 1.0),
        ("cat tests/a.rs", 0.0),
        ("cat Makefile docs/b.md", 0.5),
        ("cat x/Makefile", 0.0),
        ("ls", 0.0),
    ] {
        assert!((share(&files, cmd) - want).abs() < 1e-9, "{cmd}");
    }
}

// Catches a session put under the bar that came after it began.
#[test]
fn a_session_stands_under_the_bar_of_its_start() {
    let got = [
        "2026-12-20T09:00",
        "2026-12-22T21:59",
        "2026-12-22T22:00:01Z",
        AT,
    ]
    .map(bar_at);
    assert_eq!(got, [0, 1, 2, 4]);
    assert_eq!(median([4, 1, 2, 9].into_iter()), 3);
    assert_eq!(median(std::iter::empty()), 0);
}

// Catches a group left out of a table, a peak at the cap counted past it, and an old transcript or one of no builder read into the figures.
#[test]
fn the_tables_group_by_bar_model_and_tree() {
    let d = l7r_os::tempdir::TempDir::new("builder-context");
    let at = d.join("projects/-diagram-b1");
    std::fs::create_dir_all(&at).unwrap();
    let light = "BUILDER-BRIEF 9 T1 TREE=/repo/.worktrees/light1";
    let past = [
        opened(AT, BRIEF),
        call(0, "Bash", "cat a.rs", 300_001),
        said(0, &refusal(20_000, &["/t/a.rs"]), true),
        call(1, "Bash", "head a.rs", 300_001),
        said(1, &bytes(5000), false),
    ];
    let under = [opened(AT, light), call(0, "Bash", "ls", 300_000)];
    let early = [
        opened("2026-12-28T03:00:00Z", light),
        call(0, "Bash", "ls", 9),
    ];
    for (name, records) in [
        ("a", &past[..]),
        ("b", &under[..]),
        ("c", &early[..]),
        ("d", &[opened(AT, "hello")][..]),
    ] {
        let text: Vec<String> = records.iter().map(Value::to_string).collect();
        std::fs::write(at.join(format!("{name}.jsonl")), text.join("\n")).unwrap();
    }
    let ask = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
        cli(&args, &d.join("projects"))
    };
    let got = ask(&["2026-12-28T00:00:00Z"]).stdout;
    for row in [
        "| 24,000 early, 8,000 late: opus, light | 1 | 0 | 0.0% | 9 | 1 | 0.00 |  |",
        "| 24,000 early, 16,000 late: all | 2 | 1 | 50.0% ± 25.00 | 300,000 | 1 | 0.45 | 16,000 (1) |",
        "| 24,000 early, 16,000 late: opus, Rust | 1 | 1 | 100.0% | 300,001 | 2 | 0.60 | 16,000 (1) |",
        "| 24,000 early, 16,000 late: opus, light | 1 | 0 | 0.0% | 300,000 | 1 | 0.30 |  |",
        "| all | 1 | 1 | 20,000 | 5,000 | 25% | 0 |",
        "| refused at 16,000 bytes | 1 | 1 |",
        "| WHOLE_READ_OK then given | 0 | 0 | 0 | 0 | 0% | 0 | 0 |",
        "| without it | 1 | 1 |",
    ] {
        assert!(got.contains(row), "{row}\n{got}");
    }
    let until = ask(&["2026-12-28T00:00:00Z", "2026-12-28T04:00:00Z"]).stdout;
    assert!(!until.contains("16,000 late"), "{until}");
    // every file here is written after 2000, and none after 2999
    assert_eq!(ask(&["2999-01-01T00:00:00Z"]).stdout, report(&[]));
    for wrong in [&[][..], &["soon"], &["1", "2", "3"]] {
        assert_eq!(ask(wrong).code, 2);
    }
}
