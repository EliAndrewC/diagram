use std::io::Write as _;

use serde_json::json;

use super::super::spent::Tokens;
use super::super::{read_subagents, Each, READS};
use super::*;

fn usage(id: &str, sec: u32, out: u32, content: &Value) -> String {
    json!({"timestamp": format!("2026-12-25T08:00:{sec:02}.123Z"), "message": {"id": id, "model": "m", "content": content,
        "usage": {"input_tokens": 1, "output_tokens": out,
            "iterations": [{"type": "advisor_message", "input_tokens": 7, "output_tokens": 2}]}}})
    .to_string()
}

fn bash(id: &str, command: &str) -> Value {
    json!([{"type": "tool_use", "id": id, "name": "Bash", "input": {"command": command}}])
}

// A session's transcript with a row of every kind, and lines that give none.
fn every_kind() -> String {
    let when = "2026-12-25T08:00:09Z";
    let queue = |v: Value| {
        let mut row = json!({"type": "queue-operation", "operation": "enqueue", "timestamp": when,
            "content": "<tool-use-id>toolu_q</tool-use-id>"});
        row.as_object_mut()
            .unwrap()
            .extend(v.as_object().unwrap().clone());
        row.to_string()
    };
    [
        usage("m1", 1, 5, &bash("toolu_a", "make tick T=T5")),
        // the message's second block, then another message, then the first again with other tokens
        usage("m1", 2, 5, &bash("toolu_b", "make carry T=T5\n\t\"x\"")),
        usage("m2", 3, 6, &json!([])),
        usage("m1", 4, 9, &json!([])),
        json!({"timestamp": "never", "message": {"id": "m3", "usage": {}}}).to_string(),
        "{\"usage\"".to_owned(),
        queue(json!({})),
        queue(json!({"type": "user"})),
        queue(json!({"content": "no call"})),
        "\"enqueue\"".to_owned(),
        json!({"attachment": {"type": "queued_command", "timestamp": when, "prompt": "<tool-use-id>toolu_n</tool-use-id>"}})
            .to_string(),
        json!({"message": {"content": [{"type": "tool_use", "id": "toolu_s", "name": "TaskStop", "input": {"task_id": "b7"}}]}})
            .to_string(),
        "{\"Bash\"".to_owned(),
    ]
    .join("\n")
}

fn rows_of(text: &str, name: &str, main: bool) -> Rows {
    let mut rows = Rows::default();
    rows.read(text, reads(Path::new(name), main));
    rows
}

// Red if a row written to the kept file came back as another: its time to the last bit, a command with a line break in it, or the tokens
// of a message's later rows, which are written as their time alone.
#[test]
fn every_row_comes_back_as_it_was_read() {
    let rows = rows_of(&every_kind(), "s.jsonl", true);
    let mut saved = String::new();
    rows.save(&mut saved);
    let back = Rows::load(&saved.lines().collect::<Vec<_>>()).unwrap();
    let got: Vec<Said> = back.each().collect();
    assert_eq!(got, rows.each().collect::<Vec<_>>());
    let model_calls: Vec<(&str, f64, f64, usize)> = got
        .iter()
        .filter_map(|r| match r {
            Said::Usage(u) => Some((u.id.as_str(), u.at, u.tok.out, u.uses.len())),
            _ => None,
        })
        .collect();
    let at = |sec: u32| ts(&format!("2026-12-25T08:00:{sec:02}.123Z")).unwrap();
    assert_eq!(
        model_calls,
        [
            ("m1", at(1), 5.0, 1),
            ("m1", at(2), 5.0, 1),
            ("m2", at(3), 6.0, 0),
            ("m1", at(4), 9.0, 0),
        ]
    );
    let when = ts("2026-12-25T08:00:09Z").unwrap();
    let id = str::to_owned;
    assert_eq!(
        got.iter()
            .filter(|r| !matches!(r, Said::Usage(_)))
            .cloned()
            .collect::<Vec<_>>(),
        [
            Said::Enqueued(id("toolu_q"), when),
            Said::Command(id("toolu_a"), program::kept("make tick T=T5")),
            Said::Command(id("toolu_b"), program::kept("make carry T=T5\n\t\"x\"")),
            Said::Queued(id("toolu_n"), when),
            Said::Stopped(id("toolu_s"), id("b7")),
        ]
    );
    let Some(Said::Usage(first)) = got.first() else {
        panic!("{got:?}")
    };
    assert_eq!(first.uses, [(id("toolu_a"), vec![id("T5")])]);
    assert_eq!(
        first.tok.adv,
        Some(Adv {
            input: 7.0,
            out: 2.0
        })
    );
    // an agent's calls name no tools, and an agent has no queue
    let agent = rows_of(&every_kind(), "agent-a.jsonl", false);
    assert!(agent
        .each()
        .all(|r| !matches!(r, Said::Enqueued(..))
            && !matches!(r, Said::Usage(u) if !u.uses.is_empty())));
}

// Red if a line that this code does not write stopped a report, or gave it a row.
#[test]
fn a_line_that_is_no_row_is_passed_over() {
    let lines = [
        "=[1,[]]", "u[]", "=x", "e[]", "q[]", "c[]", "s[]", "z[]", "", "é",
    ];
    assert_eq!(Rows::load(&lines).unwrap().each().count(), 0);
}

// Red if a second report read a transcript again, missed what was added to it, or trusted rows that another code wrote.
#[test]
fn a_second_report_reads_only_what_was_added() {
    let d = crate::checks::scratch("where-kept-rows");
    std::fs::create_dir_all(d.join("p/s/subagents")).unwrap();
    let (main, agent) = (d.join("p/s.jsonl"), d.join("p/s/subagents/agent-a.jsonl"));
    std::fs::write(&main, every_kind() + "\n").unwrap();
    std::fs::write(&agent, usage("n1", 1, 3, &json!([])) + "\n").unwrap();
    std::fs::write(d.join("p/s/subagents/agent-a.meta.json"), "{}").unwrap();
    let each = Each {
        sessions: true,
        agents: true,
    };
    let ask = || {
        READS.with(|r| r.borrow_mut().clear());
        let got = read_subagents(&["s".to_owned()], &d, (0.0, f64::MAX), each);
        let read = |p: &Path| READS.with(|r| r.borrow()[p]);
        (got, read(&main), read(&agent))
    };
    let (first, whole, _) = ask();
    assert_eq!(whole, std::fs::metadata(&main).unwrap().len());
    let (again, n, m) = ask();
    assert_eq!((n, m), (0, 0));
    assert_eq!(
        (
            &again.session,
            &again.timed,
            &again.commands,
            &again.stopped
        ),
        (
            &first.session,
            &first.timed,
            &first.commands,
            &first.stopped
        )
    );
    assert_eq!(
        (again.enqueued, again.queued),
        (first.enqueued, first.queued)
    );
    let more = usage("n2", 5, 4, &json!([])) + "\n";
    let mut f = std::fs::File::options().append(true).open(&agent).unwrap();
    f.write_all(more.as_bytes()).unwrap();
    let (grown, n, m) = ask();
    assert_eq!((n, m, grown.calls["a"]), (0, more.len() as u64, 2));
    // rows under another code's stamp are read afresh; a file that is no transcript keeps none
    let kept = d.join("p/s/karo-kept-rows").join(&*STAMP).join("agent-a");
    let text = std::fs::read_to_string(&kept).unwrap();
    std::fs::write(&kept, text.replacen(STAMP.as_str(), "other", 1)).unwrap();
    let (fresh, _, m) = ask();
    assert_eq!(
        (m, fresh.calls["a"]),
        (std::fs::metadata(&agent).unwrap().len(), 2)
    );
    assert_eq!(
        std::fs::read_dir(kept.parent().unwrap()).unwrap().count(),
        2
    );
}

// Red if a build's report wrote over the rows of the other build that reports in turn with it, if a third stamp took the last used rows and not
// the older, or if the older and the files kept before there were directories stayed for good.
#[test]
fn the_rows_of_the_last_two_stamps_are_kept_apart() {
    let d = crate::checks::scratch("where-kept-stamps");
    let (path, session) = (d.join("s.jsonl"), d.join("s"));
    let all = session.join("karo-kept-rows");
    std::fs::create_dir_all(&all).unwrap();
    std::fs::write(all.join("s"), "before").unwrap();
    std::fs::write(&path, every_kind() + "\n").unwrap();
    let whole = std::fs::metadata(&path).unwrap().len();
    let read = |stamp: &str| {
        READS.with(|r| r.borrow_mut().clear());
        assert!(under(stamp, &path, &session, true).is_some());
        READS.with(|r| r.borrow()[&path])
    };
    // each stamp's directory last used at the second given, so that the order is no matter of the clock's step
    let used = |stamp: &str, sec: u64| {
        let at = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(sec);
        File::open(all.join(stamp))
            .unwrap()
            .set_modified(at)
            .unwrap();
    };
    let kept = || {
        let mut names: Vec<_> = std::fs::read_dir(&all)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    };
    assert_eq!((read("a"), read("b")), (whole, whole));
    assert_eq!((read("a"), read("b"), read("a")), (0, 0, 0));
    assert_eq!(kept(), ["a", "b"]);
    // "a" was made first and used last: its use alone, with nothing read, keeps it
    used("a", 1);
    used("b", 2);
    assert_eq!((read("a"), read("c")), (0, whole));
    assert_eq!(kept(), ["a", "c"]);
    assert_eq!((read("a"), read("c"), read("b")), (0, 0, whole));
}

// Red if a report's window were cut into the kept rows: a report of an earlier window would then miss them.
#[test]
fn each_report_cuts_its_own_window() {
    let rows = rows_of(&every_kind(), "s.jsonl", true);
    let calls = |window: (f64, f64)| {
        let mut t = Tokens::default();
        t.add(Path::new("s.jsonl"), &rows, window);
        t.session()["s"].len()
    };
    let at = |sec: u32| ts(&format!("2026-12-25T08:00:{sec:02}Z")).unwrap();
    assert_eq!(calls((at(3), at(4))), 1);
    assert_eq!(calls((at(0), at(9))), 2);
}

// Red if a definition that decides a row stood in no stamped source, as after a move to another file: an edit of it would then leave the
// rows of the old one trusted, and no report would say so. Each source's own change gives another stamp.
#[test]
fn every_definition_that_decides_a_row_is_stamped() {
    for decides in [
        // which lines are read, and their fields
        "const WORDS: [(&str, u8)",
        "pub fn lines(text: &str)",
        "pub fn usage_row(",
        "pub fn tool_row(",
        "static TOOL_USE:",
        "pub fn ts(text: &str)",
        "pub fn moment(text: &str)",
        "fn of_usage(",
        "pub const NO_MODEL",
        // a command as it is kept
        "pub fn kept(command: &str)",
        "pub fn class(command: &str)",
        "pub const MAPS",
        "pub fn invoked(cmd: &str)",
        "pub fn strip_heredocs(",
        "pub fn strip_quotes(",
        "pub fn build(",
        // the tasks a call names
        "pub fn session_names(",
        "gated!(TASK_NAMED",
        "fn names_task(",
        "    T_ARGS,",
        "    HAND_IN_REF,",
        "pattern!(A_TASK",
        "pattern!(BLOCKS_LINE",
        "fn first_group(",
        "fn text_of(",
        "pub fn names(refname: &str)",
        "pub const TASK_BRANCHES",
        "pub const DONE_REFS",
    ] {
        let mut held = SOURCES.iter().skip(1).filter(|s| s.contains(decides));
        assert!(held.next().is_some(), "{decides}");
    }
    for i in 0..SOURCES.len() {
        let mut other = SOURCES.to_vec();
        other[i] = "edited";
        assert_ne!(grown::stamp(&other), *STAMP, "{i}");
    }
}
