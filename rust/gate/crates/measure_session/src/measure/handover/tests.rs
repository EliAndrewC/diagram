// `make coordinator-handover`: the handover written from the sections, the briefs and the GM's messages, its log line, and each place a
// reading fails said in its place.

use std::path::Path;

use serde_json::json;

use super::{cli, GM_MESSAGES, SECTIONS, SECTION_LINES};
use karo_lane::handover;

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

// A make that prints its target; `lane` past the cut, `tiers` on stderr.
const MAKE: &str = "#!/bin/sh\ncase \"$4\" in\n  lane) seq 1 200 ;;\n  tiers) echo knobs >&2 ;;\n  *) echo \"ran $4 SPECIFY=${SPECIFY_FEATURE:-none}\" ;;\nesac\n";

fn user(text: &str, at: &str) -> String {
    json!({"type": "user", "timestamp": at, "message": {"role": "user", "content": text}})
        .to_string()
}

// Asserts COORDINATOR_HANDOVER_NOTE.handover_by_hand.
// Asserts COORDINATOR_HANDOVER_NOTE.states_from_targets.
// Asserts COORDINATOR_HANDOVER_NOTE.gm_words_carried.
#[test]
fn the_handover_holds_every_section_the_briefs_and_the_gm_s_words_and_is_logged() {
    let t = crate::checks::scratch("handover-written");
    let root = t.path().join("clone");
    let common = root.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let make = t.path().join("make");
    karo_gate_core::write_executable(&make, MAKE);
    // the pool: two held trees, one free
    let pool = json!({"trees": [
        {"tree": "/c-t1", "feature": "470", "tasks": ["T59"], "since": "2026-12-02T19:00:00Z"},
        {"tree": "/c-t2", "feature": "467", "tasks": ["T55"], "since": "2026-12-02T19:10:00Z"},
        {"tree": "/c-b1", "feature": "", "tasks": [], "since": ""},
    ]});
    put(&common.join("builder-pool.json"), &pool.to_string());
    let tmp = t.path().join("tmp");
    let briefs = tmp.join("claude-1/-p/s1/scratchpad/briefs");
    put(
        &briefs.join("b-470-T59.txt"),
        "BUILDER-BRIEF 470 T59 KIND=build-half\nmore\n",
    );
    put(&briefs.join("w-T5.txt"), "BUILDER-BRIEF 470 T5 KIND=fix\n");
    put(&briefs.join("empty.txt"), "");
    std::fs::create_dir_all(briefs.join("adir.txt")).unwrap();
    put(&tmp.join("other/x"), "");
    // the transcript: a call of 230k, the GM's messages before and after the last handover
    let transcript = t.path().join("s1.jsonl");
    let mut rows = vec![
        user("before the handover", "2026-12-02T10:00:00Z"),
        user("keep the builders at four", "2026-12-02T12:00:00Z"),
        "not json".to_owned(),
        json!({"type": "assistant", "message": {"usage": {"input_tokens": 230_000}}}).to_string(),
    ];
    rows.push(user(&"x".repeat(2100), "2026-12-02T12:30:00Z"));
    put(&transcript, &(rows.join("\n") + "\n"));
    handover::note(
        &common,
        &handover::Seen {
            session: "s1".to_owned(),
            transcript: transcript.display().to_string(),
            tokens: 230_000,
            utc: String::new(),
        },
    );
    handover::logged(
        &common,
        &json!({"session": "s1", "utc": "2026-12-02T11:00:00Z", "tokens": 1}),
    )
    .unwrap();
    let r = cli(
        &words(&[
            "--root",
            &root.display().to_string(),
            "--make",
            &make.display().to_string(),
            "--tmp",
            &tmp.display().to_string(),
        ]),
        1_764_705_600,
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let file = handover::dir(&common).join("20251202T200000Z.md");
    assert_eq!(
        r.stdout,
        format!("handover written: {}\nRead it after a compaction that lost a state or the GM's words.\n", file.display())
    );
    let doc = std::fs::read_to_string(&file).unwrap();
    assert!(doc.starts_with("# Coordinator handover, 2025-12-02T20:00:00Z\n\nThe coordinating session s1 wrote this at 230k tokens of context."), "{doc}");
    for (heading, target) in SECTIONS {
        let want = format!("\n## {heading} (make {target})\n");
        assert!(doc.contains(&want), "{want}");
    }
    // the session's feature never narrows a section
    assert!(doc.contains("ran owed SPECIFY=none\n"));
    assert!(doc.contains(&format!("{SECTION_LINES}\n(50 more lines: make lane)\n")));
    assert!(doc.contains("knobs\n"));
    let b = format!(
        "- 470 T59 on /c-t1, since 2026-12-02T19:00:00Z: {}\n",
        briefs.join("b-470-T59.txt").display()
    );
    assert!(doc.contains(&b), "{doc}");
    assert!(doc.contains("- 467 T55 on /c-t2, since 2026-12-02T19:10:00Z: no brief file found in the session's scratchpad\n"));
    assert!(doc.contains("## The GM's messages to the session since its last handover (2026-12-02T11:00:00Z)\n\n- keep the builders at four\n"));
    assert!(!doc.contains("before the handover"));
    assert!(doc.contains(&format!("- {} (cut)\n", "x".repeat(2000))));
    let last = handover::last_of(&common, "s1").unwrap();
    assert_eq!(last["tokens"], 230_000);
    // no threshold: a handover is asked for, never due at a number of tokens
    assert!(last.get("at").is_none());
    assert_eq!(last["file"], file.display().to_string());
}

// Asserts COORDINATOR_HANDOVER_NOTE.states_from_targets.
// Asserts COORDINATOR_HANDOVER_NOTE.gm_words_carried.
#[test]
fn no_session_noted_no_held_tree_and_no_make_are_each_said_in_place() {
    let t = crate::checks::scratch("handover-bare");
    let root = t.path().join("clone");
    std::fs::create_dir_all(root.join(".git")).unwrap();
    let gone = t.path().join("no-make").display().to_string();
    let r = cli(
        &words(&["--root", &root.display().to_string(), "--make", &gone]),
        0,
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let doc =
        std::fs::read_to_string(handover::dir(&root.join(".git")).join("19700101T000000Z.md"))
            .unwrap();
    assert!(doc.contains(&format!("({gone} owed did not run: ")));
    assert!(doc.contains("## Briefs of the builders in flight\n\nnone: no pool tree is held.\n"));
    assert!(doc.contains("## The GM's messages to the session\n\nnone read: no transcript"));
    // a transcript with no message of the GM's, the many cut to the last
    let transcript = t.path().join("s.jsonl");
    put(&transcript, "{}\n");
    let p = transcript.display().to_string();
    let r = cli(
        &words(&[
            "--root",
            &root.display().to_string(),
            "--make",
            &gone,
            "--transcript",
            &p,
            "--session",
            "s",
        ]),
        1,
    );
    assert_eq!(r.code, 0);
    let doc =
        std::fs::read_to_string(handover::dir(&root.join(".git")).join("19700101T000001Z.md"))
            .unwrap();
    assert!(doc.contains("## The GM's messages to the session\n\nnone.\n"));
    let many: Vec<String> = (0..GM_MESSAGES + 2)
        .map(|i| user(&format!("m{i}"), "2026-12-02T12:00:00Z"))
        .collect();
    put(&transcript, &(many.join("\n") + "\n"));
    let r = cli(
        &words(&[
            "--root",
            &root.display().to_string(),
            "--make",
            &gone,
            "--transcript",
            &p,
            "--session",
            "s",
        ]),
        2,
    );
    assert_eq!(r.code, 0);
    let doc =
        std::fs::read_to_string(handover::dir(&root.join(".git")).join("19700101T000002Z.md"))
            .unwrap();
    assert!(doc.contains("since its last handover (1970-01-01T00:00:01Z)\n\n(2 earlier messages left out)\n\n- m2\n"), "{doc}");
}

#[test]
fn a_bad_ask_is_refused_with_its_usage_and_an_unwritable_record_fails() {
    for ask in [&[][..], &["--root"][..], &["--nope", "x"][..]] {
        let r = cli(&words(ask), 0);
        assert_eq!(r.code, 2);
        assert!(
            r.stderr
                .contains("usage: karo-gate measure handover --root <clone>"),
            "{}",
            r.stderr
        );
    }
    let t = crate::checks::scratch("handover-unwritable");
    let root = t.path().join("clone");
    std::fs::create_dir_all(root.join(".git")).unwrap();
    // a file where the record's directory would be
    std::fs::write(root.join(".git/karo-handover"), "").unwrap();
    let r = cli(
        &words(&[
            "--root",
            &root.display().to_string(),
            "--make",
            "/nonexistent",
        ]),
        0,
    );
    assert_eq!(r.code, 1);
    assert!(r.stderr.contains("not written: "), "{}", r.stderr);
}

// The GM's standing directions outlive a `/clear`: session s2's handover (a new id, a new transcript) carries s1's handover's messages
// ahead of its own, under the same bound, and a third with no transcript read still carries them. Each handover is stamped after its own
// session's last words (12:30, 13:30, 14:30), so no session's transcript is read past its handover.
// Asserts COORDINATOR_HANDOVER_NOTE.gm_words_carried.
#[test]
fn the_previous_handover_s_gm_messages_are_carried_into_the_next_session_s() {
    let t = crate::checks::scratch("handover-carried");
    let root = t.path().join("clone");
    std::fs::create_dir_all(root.join(".git")).unwrap();
    let gone = t.path().join("no-make").display().to_string();
    let run = |transcript: &Path, session: &str, now: u64| {
        let r = cli(
            &words(&[
                "--root",
                &root.display().to_string(),
                "--make",
                &gone,
                "--transcript",
                &transcript.display().to_string(),
                "--session",
                session,
            ]),
            now,
        );
        assert_eq!(r.code, 0, "{}", r.stderr);
        let name = format!("{}.md", karo_os::iso::utc(now).replace([':', '-'], ""));
        std::fs::read_to_string(handover::dir(&root.join(".git")).join(name)).unwrap()
    };
    let first = t.path().join("s1.jsonl");
    put(
        &first,
        &(user("keep the builders at four", "2026-12-02T12:00:00Z") + "\n"),
    );
    let doc = run(&first, "s1", 1_796_214_600);
    assert!(doc.ends_with("\n\n- keep the builders at four\n"));
    // after /clear: a new session, a new transcript holding only its own words
    let second = t.path().join("s2.jsonl");
    let many: Vec<String> = (0..GM_MESSAGES - 1)
        .map(|i| user(&format!("n{i}"), "2026-12-02T13:00:00Z"))
        .collect();
    put(&second, &(many.join("\n") + "\n"));
    let doc = run(&second, "s2", 1_796_218_200);
    let want =
        "(the first 1 carried from the previous handover)\n\n- keep the builders at four\n- n0\n";
    assert!(doc.contains(want));
    // the next session's one message pushes the oldest carried one past the bound
    let third = t.path().join("s3.jsonl");
    put(&third, &(user("n-last", "2026-12-02T14:00:00Z") + "\n"));
    let doc = run(&third, "s3", 1_796_221_800);
    let want = "(1 earlier messages left out)\n\n(the first 29 carried from the previous handover)\n\n- n0\n";
    assert!(doc.contains(want));
    assert!(doc.ends_with("- n28\n- n-last\n"));
    assert!(!doc.contains("keep the builders at four"));
    // no transcript read: the carried messages still stand
    let doc = run(&t.path().join("none.jsonl"), "s4", 1_796_223_600);
    let want = "none read: no transcript of the session was noted (its Stop writes it; --transcript names one).\n\n(the first 30 carried from the previous handover)\n\n- n0\n";
    assert!(doc.contains(want));
    assert_eq!(
        handover::log(&root.join(".git")).last().unwrap()["gm"]
            .as_array()
            .unwrap()
            .len(),
        GM_MESSAGES
    );
}

// The GM's words to session s1 after its handover was written and before `/clear` reach the next handover: s2's carries s1's handover's
// messages, then s1's transcript from that handover's time on (named by its log line), then its own.
// Asserts COORDINATOR_HANDOVER_NOTE.gm_words_carried.
#[test]
fn the_previous_session_s_words_after_its_handover_are_carried_too() {
    let t = crate::checks::scratch("handover-after");
    let root = t.path().join("clone");
    std::fs::create_dir_all(root.join(".git")).unwrap();
    let gone = t.path().join("no-make").display().to_string();
    let run = |transcript: &Path, session: &str, now: u64| {
        let r = cli(
            &words(&[
                "--root",
                &root.display().to_string(),
                "--make",
                &gone,
                "--transcript",
                &transcript.display().to_string(),
                "--session",
                session,
            ]),
            now,
        );
        assert_eq!(r.code, 0, "{}", r.stderr);
        let name = format!("{}.md", karo_os::iso::utc(now).replace([':', '-'], ""));
        std::fs::read_to_string(handover::dir(&root.join(".git")).join(name)).unwrap()
    };
    // s1 hands over at 20:00, then the GM speaks to it again before `/clear`
    let first = t.path().join("s1.jsonl");
    put(
        &first,
        &(user("keep the builders at four", "2026-12-02T19:00:00Z") + "\n"),
    );
    run(&first, "s1", 1_796_241_600);
    assert_eq!(
        handover::log(&root.join(".git")).last().unwrap()["transcript"],
        first.display().to_string()
    );
    put(
        &first,
        &[
            user("keep the builders at four", "2026-12-02T19:00:00Z"),
            user("and land nothing tonight", "2026-12-02T20:30:00Z"),
        ]
        .join("\n"),
    );
    let second = t.path().join("s2.jsonl");
    put(&second, &(user("s2's own", "2026-12-02T21:00:00Z") + "\n"));
    let doc = run(&second, "s2", 1_796_248_800);
    let want = "(the first 2 carried from the previous handover)\n\n- keep the builders at four\n- and land nothing tonight\n- s2's own\n";
    assert!(doc.contains(want), "{doc}");
    // s2 handing over again reads its own transcript since its handover, never s1's a second time
    let doc = run(&second, "s2", 1_796_252_400);
    assert!(doc.ends_with("(the first 3 carried from the previous handover)\n\n- keep the builders at four\n- and land nothing tonight\n- s2's own\n"), "{doc}");
    // s1 is resumed and hands over again. Its words up to s2's first handover (22:00) came in s2's `gm`, so its own read starts there:
    // its 20:30 words once, its 22:30 ones (after s2's first handover, before its second) and 23:30 ones kept
    put(
        &first,
        &[
            user("keep the builders at four", "2026-12-02T19:00:00Z"),
            user("and land nothing tonight", "2026-12-02T20:30:00Z"),
            user("between s2's handovers", "2026-12-02T22:30:00Z"),
            user("after s2's last", "2026-12-02T23:30:00Z"),
        ]
        .join("\n"),
    );
    let doc = run(&first, "s1", 1_796_256_000);
    let since = "since its last handover (2026-12-02T20:00:00Z)";
    assert!(doc.contains(since), "{doc}");
    assert!(doc.ends_with("(the first 3 carried from the previous handover)\n\n- keep the builders at four\n- and land nothing tonight\n- s2's own\n- between s2's handovers\n- after s2's last\n"), "{doc}");
}

// Where a session's log line names no `transcript`, the next session's handover could not read that session's later words and carried
// none of them. The session resumed reads its own transcript from its own handover's time, not the later handover's, and so keeps its
// words between the two.
// Asserts COORDINATOR_HANDOVER_NOTE.gm_words_carried.
#[test]
fn a_resumed_session_whose_own_line_names_no_transcript_reads_from_its_own_handover() {
    let t = crate::checks::scratch("handover-untranscribed");
    let root = t.path().join("clone");
    let common = root.join(".git");
    std::fs::create_dir_all(&common).unwrap();
    // s1's line with no `transcript`, then s2's, which therefore carried none of s1's words after 20:00
    handover::logged(&common, &json!({"utc": "2026-12-02T20:00:00Z", "session": "s1", "gm": ["keep the builders at four"]})).unwrap();
    handover::logged(&common, &json!({"utc": "2026-12-02T22:00:00Z", "session": "s2", "gm": ["keep the builders at four"]})).unwrap();
    let first = t.path().join("s1.jsonl");
    put(
        &first,
        &[
            user("keep the builders at four", "2026-12-02T19:00:00Z"),
            user("and land nothing tonight", "2026-12-02T20:30:00Z"),
            user("after s2's handover", "2026-12-02T22:30:00Z"),
        ]
        .join("\n"),
    );
    let gone = t.path().join("no-make").display().to_string();
    let now = 1_796_256_000;
    let r = cli(
        &words(&[
            "--root",
            &root.display().to_string(),
            "--make",
            &gone,
            "--transcript",
            &first.display().to_string(),
            "--session",
            "s1",
        ]),
        now,
    );
    assert_eq!(r.code, 0, "{}", r.stderr);
    let name = format!("{}.md", karo_os::iso::utc(now).replace([':', '-'], ""));
    let doc = std::fs::read_to_string(handover::dir(&common).join(name)).unwrap();
    assert!(doc.ends_with("(the first 1 carried from the previous handover)\n\n- keep the builders at four\n- and land nothing tonight\n- after s2's handover\n"), "{doc}");
}
