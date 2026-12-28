// The count of a builder's turns: its phases, the refusals told apart, and which builders and tasks it takes.

use l7r_gate_core::ci::fixtures::git;
use serde_json::{json, Value};

use super::{cli, error, one, sizes};

const AT: &str = "2026-12-28T03:00:00.000Z";

fn turn(id: usize, cmd: &str) -> Value {
    json!({"type": "assistant", "message": {"id": format!("m{id}"), "content": [
        {"type": "text", "text": "x"}, {"type": "tool_use", "name": "Bash", "input": {"command": cmd}}]}})
}

fn result(said: &str, error: bool) -> Value {
    json!({"type": "user", "message": {"content": [{"type": "tool_result", "is_error": error, "content": said}]}})
}

// A builder of `n` turns: three that read, one that edits, `make decide` at the sixth, a hand-in at the third from the end.
fn builder(n: usize, brief: &str) -> Vec<Value> {
    let mut out = vec![json!({"type": "user", "timestamp": AT, "message": {"content": brief}})];
    for i in 0..n {
        out.push(turn(
            i,
            match i {
                3 => "sed -i s/a/b/ x.rs",
                5 => "make decide T=S1a",
                i if i + 3 == n => "timeout 170 make builder-done T=S1a MSG=\"$(cat <<E\nx\nE\n)\"",
                _ => "cat x.rs",
            },
        ));
        out.push(match i {
            0 => result("<persisted-output> cut", false),
            1 => result("BLOCKED (builder-confine): a builder's call reads at most 8000 bytes", true),
            6 => result("BLOCKED: a GUARD FILE written from a shell command.", true),
            7 => result("BLOCKED: another", true),
            // the words read in a file are no refusal, and a cut output past the opening is no cut opening
            8 => result("<persisted-output> BLOCKED: a GUARD FILE written from a shell command.", false),
            _ => json!({"type": "user", "message": {"content": [{"type": "tool_result", "content": [{"type": "text", "text": "ok"}]}]}}),
        });
    }
    out
}

const BRIEF: &str = "BUILDER-BRIEF standalone S1a KIND=fix JOBS=1";

// Catches a phase counted from the wrong turn, and a refusal taken for another or for the words of one.
#[test]
fn a_builders_turns_are_told_by_phase_and_its_refusals_by_guard() {
    let mut records = builder(20, BRIEF);
    // a request's copy of a refusal is no second one
    let mut copy = result("BLOCKED: a GUARD FILE written from a shell command.", true);
    copy["type"] = json!("api-request-blob");
    records.push(copy);
    let got = one(&records, "2026-12-28T02:00").unwrap();
    assert_eq!(
        got,
        (
            "S1a".to_owned(),
            [3.0, 2.0, 12.0, 3.0, 20.0, 1.0, 1.0, 1.0, 3.0, 1.0, 0.0, 0.0, 0.0]
        )
    );
    // one that never edited nor handed in spent every turn reading
    let mut idle = vec![builder(20, BRIEF)[0].clone()];
    idle.extend((0..15).map(|i| turn(i, "ls")));
    assert_eq!(one(&idle, "").unwrap().1[..5], [15.0, 0.0, 0.0, 0.0, 15.0]);
}

// Catches an early read, a refused one or a check's output counted as read late, two refusals of one turn counted as two turns, and a
// context at the cap taken for one past it.
#[test]
fn what_is_read_late_and_a_context_past_the_cap_are_counted() {
    let call = |id: usize, name: &str, cmd: &str, context: u64| {
        json!({"type": "assistant", "message": {"id": format!("m{id}"),
            "usage": {"input_tokens": 1, "cache_read_input_tokens": context - 2, "cache_creation_input_tokens": 1},
            "content": [{"type": "tool_use", "id": format!("c{id}"), "name": name, "input": {"command": cmd}}]}})
    };
    let said = |id: usize, bytes: usize, error: bool| {
        let lead = "BLOCKED (builder-confine): a builder's call reads at most";
        json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": format!("c{id}"),
            "is_error": error, "content": format!("{lead:<bytes$}")}]}})
    };
    let of = |peak: u64| {
        let mut records = vec![builder(20, BRIEF)[0].clone()];
        for (id, name, cmd, context, sizes, error) in [
            (0, "Bash", "cat a", 99_999, vec![9_000], false),
            (1, "Bash", "cat a", 100_000, vec![16_000], false),
            (2, "Read", "", 100_000, vec![16_001], false),
            (3, "Bash", "cat a", 100_000, vec![8_000], false),
            (4, "Bash", "make decide", 100_000, vec![9_000], false),
            (5, "Bash", "cat a", 100_000, vec![9_000, 9_000], true),
            (6, "Bash", "cat a", 100_000, vec![9_000], true),
        ] {
            records.push(call(id, name, cmd, context));
            records.extend(sizes.iter().map(|n| said(id, *n, error)));
        }
        records.extend((7..15).map(|id| call(id, "Edit", "", peak)));
        one(&records, "").unwrap().1
    };
    let got = of(300_000);
    assert_eq!((got[5], got[9], got[10], got[12]), (3.0, 2.0, 1.0, 0.0));
    assert!((got[11] - 40.001).abs() < 1e-6, "{}", got[11]);
    assert!((of(300_001)[12] - 100.0).abs() < 1e-6);
}

// Catches a builder counted that began before the window, one stopped early, one of another kind, and a session that is no builder.
#[test]
fn only_a_fix_builder_of_the_window_with_turns_enough_is_counted() {
    for (n, brief, since) in [
        (20, BRIEF, "2026-12-28T04:00"),
        (14, BRIEF, ""),
        (20, "BUILDER-BRIEF 9 T1 KIND=measurement", ""),
        (20, "hello", ""),
    ] {
        assert_eq!(one(&builder(n, brief), since), None, "{n} {brief} {since}");
    }
    assert_eq!(one(&[], ""), None);
}

// Catches tests, documents and a binary file counted as code, and a commit that names no task.
#[test]
fn a_tasks_size_is_its_code_lines_alone() {
    let log = "@S1a: a\n\n3\t5\trust/a.rs\n9\t0\trust/a/tests.rs\n9\t0\tdocs/a.json\n-\t-\tx.json\n@S1a repair r1: b\n2\t0\tMk/a.mk\n@none\n4\t0\tb.sh\n";
    let got = sizes(log);
    assert_eq!((got["S1a"], got.len()), (7, 2));
}

// Catches a small task left out of its column, and a transcript of the window not read.
#[test]
fn the_table_holds_the_small_tasks_beside_all() {
    let d = l7r_os::tempdir::TempDir::new("builder-turns");
    git(&d, &["init", "-q", "-b", "staging"]);
    std::fs::write(d.join("a.rs"), "a\nb\n").unwrap();
    git(&d, &["add", "a.rs"]);
    git(&d, &["commit", "-qm", "S1a: two lines"]);
    let at = d.join("projects/-diagram-b1");
    std::fs::create_dir_all(&at).unwrap();
    for (name, n, brief) in [("a", 20, BRIEF), ("b", 30, "BUILDER-BRIEF 9 T2 KIND=fix")] {
        let text: Vec<String> = builder(n, brief).iter().map(Value::to_string).collect();
        std::fs::write(at.join(format!("{name}.jsonl")), text.join("\n")).unwrap();
    }
    let root = d.to_string_lossy().into_owned();
    let got = cli(
        &[root, "2020-01-01T00:00:00Z".to_owned()],
        &d.join("projects"),
    );
    assert_eq!(got.code, 0);
    assert!(
        got.stdout.contains("| 1 small tasks | all 2 |"),
        "{}",
        got.stdout
    );
    assert!(
        got.stdout
            .contains("| all its turns | 20.00 | 25.00 ± 5.00 |"),
        "{}",
        got.stdout
    );
    assert_eq!(cli(&[], &d).code, 2);
}

// Catches an error printed for a mean of one builder, which would read as a figure sure to the last digit.
#[test]
fn a_mean_of_one_has_no_error() {
    let (a, b) = ([1.0; 13], [3.0; 13]);
    assert_eq!(error(&[&a], 0), None);
    assert_eq!(error(&[&a, &b], 0), Some(1.0));
}
