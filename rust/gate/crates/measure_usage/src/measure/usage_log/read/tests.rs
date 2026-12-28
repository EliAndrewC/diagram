// Which transcripts are a task's, and what each holds.

use super::super::tests::{brief_at, put, result, row, said as prompt, tasks, turn_at, NOW};
use super::*;
use l7r_os::tempdir::TempDir;

fn names(found: &[&(PathBuf, Head)]) -> Vec<String> {
    let stem = |p: &Path| p.file_stem().unwrap().to_string_lossy().into_owned();
    found.iter().map(|(p, _)| stem(p)).collect()
}

#[test]
fn a_close_out_s_agents_are_its_task_s_and_its_builder_a_fix_round() {
    let dir = TempDir::new("usage-read-head");
    let flow = |n: &str| {
        dir.join(format!(
            "-diagram/co/subagents/workflows/w1/agent-{n}.jsonl"
        ))
    };
    // the harness relays the user's request first, the agent's own task after it
    let step = "\n  CLOSE-OUT 494-lane T86 IDENT: run the checks\n  more";
    put(
        &flow("a"),
        &[prompt(NOW, "the user's words"), prompt(NOW, step)].join("\n"),
    );
    put(&flow("b"), &brief_at(NOW, "494", "T90"));
    // a prompt that quotes the words is no close-out's, nor one after the first answer, nor one of no task
    put(
        &flow("c"),
        &prompt(NOW, "one\ntwo\nthree\nCLOSE-OUT 494 T86 x"),
    );
    let late = [turn_at((NOW, "m"), (1, 0, 0, 0), &[]), prompt(NOW, step)];
    put(&flow("d"), &late.join("\n"));
    put(&flow("e"), &prompt(NOW, "CLOSE-OUT 494"));
    put(
        &flow("f"),
        &row(NOW, json!({"type": "user", "message": {}})),
    );
    std::fs::create_dir_all(flow("gone")).unwrap();
    let index = Index::new(&dir, 0.0);
    let own = index.of("494", &tasks(&["T86"]));
    assert_eq!(names(&own), ["agent-a"]);
    let want = Head::CloseOut("494".into(), "T86".into(), "IDENT: run the checks".into());
    assert_eq!(own[0].1, want);
    let mended = Some(("494".to_owned(), "T86".to_owned()));
    assert_eq!(index.fix_round_of(&flow("b")), mended);
    assert_eq!(index.fix_round_of(&dir.join("-diagram/co.jsonl")), None);
    let other = dir.join("-diagram/co/subagents/workflows/w2/agent-z.jsonl");
    assert_eq!(index.fix_round_of(&other), None);
    assert_eq!(
        index.briefed(),
        [("494".to_owned(), "T90".to_owned())].into()
    );
    // one task's transcripts last written since a time: a builder's workflow is read whole, an agent done before it among them
    let old = std::time::UNIX_EPOCH + std::time::Duration::from_secs(NOW - 9000);
    for path in [flow("a"), dir.join("-diagram/old.jsonl")] {
        put(&path, &std::fs::read_to_string(&path).unwrap_or_default());
        let file = std::fs::File::options().append(true).open(&path).unwrap();
        file.set_modified(old).unwrap();
    }
    put(
        &dir.join("-diagram/new.jsonl"),
        &brief_at(NOW, "494", "T91"),
    );
    #[expect(clippy::cast_precision_loss, reason = "epoch seconds")]
    let since = (NOW - 5000) as f64;
    for n in ["b", "c", "d", "e", "f"] {
        let file = std::fs::File::options().append(true).open(flow(n));
        let now = std::time::UNIX_EPOCH + std::time::Duration::from_secs(NOW);
        file.unwrap().set_modified(now).unwrap();
    }
    assert_eq!(Index::new(&dir, since).fix_round_of(&flow("b")), None);
    let with_flows = Index::with_flows(&dir, since);
    assert_eq!(with_flows.fix_round_of(&flow("b")), mended);
    assert!(with_flows
        .all
        .iter()
        .all(|(p, _)| !p.ends_with("old.jsonl")));
    assert!(with_flows.all.is_sorted_by(|a, b| a.0 < b.0));
    std::fs::remove_file(dir.join("-diagram/old.jsonl")).unwrap();
    std::fs::remove_file(dir.join("-diagram/new.jsonl")).unwrap();
    // none written since, and the oldest
    assert!(Index::new(&dir, f64::MAX)
        .of("494", &tasks(&["T86"]))
        .is_empty());
    assert!(index.oldest() > 0.0 && index.oldest() < f64::MAX);
    assert_eq!(head(&dir.join("none.jsonl")), Head::Other);
    assert!(written(&dir.join("none.jsonl")).abs() < f64::EPSILON);
}

#[test]
fn a_transcript_gives_its_turns_and_its_calls_with_their_ends() {
    let dir = TempDir::new("usage-read-rows");
    let path = dir.join("-diagram/co/subagents/agent-a.jsonl");
    let done = json!({"command": "make builder-done T=T1 F=494 MSG=x"});
    let text = [
        brief_at(NOW, "494", "T1"),
        turn_at(
            (NOW + 10, "m1"),
            (1, 2, 3, 4),
            &[("c1", "Bash", done.clone())],
        ),
        turn_at(
            (NOW + 12, "m1"),
            (1, 2, 3, 9),
            &[("c2", "Read", json!({"file_path": "/t/a"}))],
        ),
        result(NOW + 13, "c2", "text", false),
        result(
            NOW + 20,
            "c1",
            "builder-done: refused - not committed as asked",
            true,
        ),
        turn_at((NOW + 30, "m2"), (1, 0, 0, 1), &[("c3", "Bash", done)]),
        // a result of several texts, and one of a call this transcript never made
        row(
            NOW + 40,
            json!({"type": "user", "message": {"content": [
            {"type": "tool_result", "tool_use_id": "c3", "content": [{"type": "text", "text": "builder-done: /t/b2 committed as 1a2b (\"x\")"}]},
            {"type": "tool_result", "tool_use_id": "far", "content": []}]}}),
        ),
        turn_at(
            (NOW + 50, "m3"),
            (1, 0, 0, 1),
            &[("c4", "Agent", json!({}))],
        ),
        // no id, no usage, no time, cut short
        row(NOW, json!({"type": "assistant", "message": {"usage": {}}})),
        row(NOW, json!({"type": "assistant", "message": {"id": "m9"}})),
        json!({"type": "assistant", "message": {"id": "m9", "usage": {}}}).to_string(),
        "{\"type\":\"assistant\"".to_owned(),
    ];
    put(&path, &text.join("\n"));
    put(
        &path.with_extension("meta.json"),
        "{\"agentType\": \"builder\"}",
    );
    let index = Index::new(&dir, 0.0);
    let found = index.of("494", &tasks(&["T1"]));
    let one = read(found[0]);
    #[expect(clippy::cast_precision_loss, reason = "epoch seconds")]
    let since = |t: f64| t - NOW as f64;
    assert_eq!((one.kind.as_str(), one.sid.as_str()), ("builder", "co"));
    let turns: Vec<_> = one
        .turns
        .iter()
        .map(|t| (&*t.id, since(t.from), since(t.at), since(t.to), t.after_red))
        .collect();
    assert_eq!(
        turns,
        [
            ("m1", 0.0, 10.0, 12.0, false),
            ("m2", 20.0, 30.0, 30.0, true),
            ("m3", 40.0, 50.0, 50.0, false)
        ]
    );
    assert_eq!((one.turns[0].tok.output, one.turns[0].tok.total()), (9, 15));
    assert_eq!(one.turns[0].uses.len(), 2);
    let calls: Vec<_> = one
        .calls
        .iter()
        .map(|c| (&*c.tool, c.t1.map(since), c.handed_in))
        .collect();
    assert_eq!(
        calls,
        [
            ("Bash", Some(20.0), false),
            ("Read", Some(13.0), false),
            ("Bash", Some(40.0), true),
            ("Agent", None, false)
        ]
    );
}

// Catches a wait that the rules ask for counted as a red (S2398: 20 of 162 such turns in nine tasks), and a red let through as a wait:
// a failure that is told in another way, or that names a stopped call inside a line of its own.
// Asserts TASK_USAGE_LOGGED.spend_by_rule.
#[test]
fn a_call_that_waits_on_is_no_red_and_a_failure_is() {
    let dir = TempDir::new("usage-waits");
    let path = dir.join("-diagram/w.jsonl");
    let told = [
        ("Exit code 124\nfmt ok\nlast-run: this call was stopped, its check goes on - the same command again follows it", false),
        ("Exit code 1\nlast-run: this call was stopped, the hand-in goes on - the same command again follows it", false),
        ("Exit code 2\nwait-reply: no final reply yet in /t/a (x)\nmake: *** Error 3", false),
        ("Exit code 124", true),
        ("Exit code 2\nerror: test failed", true),
        ("BLOCKED: the words last-run: this call was stopped, are quoted", true),
    ];
    let mut text = vec![brief_at(NOW, "494", "T1")];
    for (n, (said, _)) in (1_u64..).zip(told) {
        let (id, at) = (format!("c{n}"), NOW + n * 10);
        let ask = json!({"command": "timeout 170 make x"});
        text.push(turn_at(
            (at, &format!("m{n}")),
            (1, 0, 0, 1),
            &[(&id, "Bash", ask)],
        ));
        text.push(result(at + 5, &id, said, true));
    }
    text.push(turn_at((NOW + 99, "last"), (1, 0, 0, 1), &[]));
    put(&path, &text.join("\n"));
    let index = Index::new(&dir, 0.0);
    let one = read(index.of("494", &tasks(&["T1"]))[0]);
    let reds: Vec<bool> = one.turns.iter().skip(1).map(|t| t.after_red).collect();
    assert_eq!(reds, told.map(|(_, red)| red));
}

#[test]
fn a_hand_in_that_finished_is_known_by_its_own_line() {
    for (text, want) in [
        (
            "hand-in: x\nbuilder-done: /t/b2 committed as 1a2b (\"x\"), the batch's ONE fix-up",
            true,
        ),
        (
            "builder-done: 494 T1 withdrawn as already built, committed as 1a2b; /t/b2 freed",
            true,
        ),
        (
            "builder-done: repair r5 answered moot as already built (y); /t/b2 freed",
            true,
        ),
        (
            "builder-done: refused - the message for /t/b2 committed as is",
            false,
        ),
        ("the batch's fix-up committed as ONE commit on /t/b2", false),
        ("builder-done: /t/b7 committed as 1a2b", false),
    ] {
        assert_eq!(finished(text, "/t/b2"), want, "{text}");
    }
    assert!(finished("builder-done: /t/b7 committed as 1a2b", ""));
    assert!(asks("cd /t && make builder-done T=T1 F=494"));
    for command in [
        "make builder-done T=T1 ONTO_STAGING=1",
        "cat builder-done.log",
    ] {
        assert!(!asks(command), "{command}");
    }
}

// A hand-in the harness moved to the background says nothing in its own result.
#[test]
fn a_hand_in_moved_to_the_background_is_found_where_its_end_is_told() {
    let dir = TempDir::new("usage-read-background");
    let index = |rows: &[String]| {
        put(&dir.join("-diagram/s1.jsonl"), &rows.join("\n"));
        let index = Index::new(&dir, 0.0);
        let one = read(index.of("494", &tasks(&["T1"]))[0]);
        one.calls.iter().map(|c| c.handed_in).collect::<Vec<_>>()
    };
    let line = "builder-done: /t/b2 committed as 1a2b";
    let bash = |command: &str| json!({"command": command});
    let mut rows = vec![
        brief_at(NOW, "494", "T1"),
        // a line read before any hand-in was asked is another's
        turn_at(
            (NOW + 1, "m1"),
            (1, 0, 0, 1),
            &[("c1", "Bash", bash("cat old"))],
        ),
        result(NOW + 2, "c1", line, false),
        turn_at(
            (NOW + 3, "m2"),
            (1, 0, 0, 1),
            &[("c2", "Bash", bash("make builder-done T=T1"))],
        ),
        result(NOW + 9, "c2", "moved to the background", false),
    ];
    assert_eq!(index(&rows), [false, false]);
    let mut read_it = rows.clone();
    read_it.push(turn_at(
        (NOW + 10, "m3"),
        (1, 0, 0, 1),
        &[("c3", "Bash", bash("cat out"))],
    ));
    read_it.push(result(NOW + 11, "c3", line, false));
    assert_eq!(index(&read_it), [false, false, true]);
    // never read: the headline tells, and one that says it was refused does not
    let says = |text: &str| {
        row(
            NOW + 12,
            json!({"type": "assistant", "message": {"id": "m4", "usage": {}, "content": [{"type": "text", "text": text}]}}),
        )
    };
    rows.push(says("STATE: 494 T1; STOP POINT met; refused: x"));
    assert_eq!(index(&rows), [false, false]);
    rows.push(says(
        "STATE: 494 T1; STOP POINT met; handed in: task/494-T1 1a2b",
    ));
    assert_eq!(index(&rows), [false, true]);
}

#[test]
fn a_session_resumed_into_a_new_transcript_counts_the_rows_it_copied_once() {
    let dir = TempDir::new("usage-read-resumed");
    let first = [
        brief_at(NOW, "494", "T1"),
        turn_at((NOW + 1, "m1"), (1, 0, 0, 1), &[]),
    ]
    .join("\n");
    put(&dir.join("-diagram/s2.jsonl"), &first);
    let more = turn_at((NOW + 9, "m2"), (1, 0, 0, 1), &[]);
    put(&dir.join("-diagram/s1.jsonl"), &format!("{first}\n{more}"));
    let index = Index::new(&dir, 0.0);
    let got = agents(&index.of("494", &tasks(&["T1"])));
    let turns: Vec<usize> = got.iter().map(|a| a.turns.len()).collect();
    assert_eq!(turns.iter().sum::<usize>(), 2);
    assert_eq!(got[0].sid, "s1");
}

// A transcript is known by its brief or its close-out wherever that stands before the first answer, and by nothing after it. Would catch
// a row passed over unparsed that held the head, or the first answer passed over, so that a brief quoted later is taken for the agent's own.
#[test]
fn a_head_is_found_past_rows_that_tell_nothing_and_never_past_the_first_answer() {
    let dir = TempDir::new("usage-read-opening");
    let at = dir.join("a.jsonl");
    let said = |who: &str, text: &str| {
        json!({"type": who, "message": {"role": who, "content": text}}).to_string()
    };
    let of = |rows: &[String]| {
        std::fs::write(&at, rows.join("\n")).unwrap();
        head(&at)
    };
    let rules = said("user", "the rules every agent holds to");
    let brief = said("user", "BUILDER-BRIEF 9001 T01 KIND=fix JOBS=1 TREE=/b9");
    let close = said("user", "CLOSE-OUT 9001 T01 fix");
    let answer = said("assistant", "read");
    let found = of(&[rules.clone(), "{torn".to_owned(), brief.clone()]);
    assert!(matches!(found, Head::Builder(m) if m.task == "T01"));
    assert!(matches!(of(&[rules.clone(), close]), Head::CloseOut(..)));
    assert_eq!(of(&[rules, answer, brief]), Head::Other);
}
