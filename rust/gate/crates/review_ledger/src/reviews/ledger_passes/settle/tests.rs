// The log read, the passes costed and kept, the repeats folded, the answered ones dropped.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::super::super::tests::put;
use super::super::tests::{as_pass, pass, world};
use super::{distinct, load_passes, same_stat, settled, unanswered, Pass, Transcripts};

fn passes(lines: &[String]) -> Vec<Pass> {
    lines.iter().map(|l| as_pass(l)).collect()
}

fn projects(env: &super::super::Env) -> PathBuf {
    Path::new(&env.home).join(".claude/projects")
}

#[test]
fn a_logged_line_is_a_pass_only_with_its_check_and_wall() {
    let (_d, env) = world("settle-load", &[]);
    let log = env.cwd.join("log.jsonl");
    assert!(load_passes(&log).unwrap().is_empty());
    put(&env.cwd, "log.jsonl", "[1]\nnot json\n{\"check\": \"\", \"wall\": 1}\n{\"check\": \"c\", \"wall\": 5, \"n\": null, \"l\": [1, \"a\"]}\n");
    let got = load_passes(&log).unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(
        Value::Object(got[0].clone()),
        json!({"check": "c", "wall": "5", "n": "None", "l": "[1, 'a']"})
    );
}

#[test]
fn a_kept_cost_is_served_while_its_transcript_stands() {
    let (_d, env) = world("settle-kept", &[]);
    let root = projects(&env);
    let t = root.join("p/s/subagents/agent-a1.jsonl");
    let meta = std::fs::metadata(&t).unwrap();
    let stat = json!([meta.len(), karo_records::ledger::cost::py_mtime(&meta)]);
    let kept_file = env.cwd.join(".git/karo-cache/ledger-settled.json");
    let ps = passes(&[
        pass("quote-check", "a1", "s", &json!({})),
        pass("glyph-check", "a1", "s", &json!({})),
        pass("record-format", "a1", "s", &json!({})),
        pass("intro-check", "a1", "s", &json!({})),
        pass("fix-check", "", "s", &json!({})),
    ]);
    let kept = json!({
        "a1#0#quote-check#5 s": {"path": t.to_string_lossy(), "stat": stat, "cells": {"wall": "kept"}},
        "a1#0#glyph-check#5 s": {"path": "/gone/x", "cells": {}},
        "a1#0#record-format#5 s": {"path": t.to_string_lossy(), "stat": [meta.len(), true], "cells": {"wall": "stale"}},
        "a1#0#intro-check#5 s": 3,
    });
    put(
        &env.cwd,
        ".git/karo-cache/ledger-settled.json",
        &kept.to_string(),
    );
    let got = settled(&ps, &root, Some(&kept_file)).unwrap();
    assert_eq!(got[0]["wall"], json!("kept"));
    assert_eq!(got[1]["wall"], json!("5 s"));
    assert_eq!(got[2]["wall"], json!("12 s"));
    assert_eq!(
        got[3]["logged"],
        json!("5 s | 1k in (0k cached) / 0.5k out")
    );
    assert!(!got[4].contains_key("logged"));
    let now: Value = serde_json::from_str(&std::fs::read_to_string(&kept_file).unwrap()).unwrap();
    assert_eq!(
        now["a1#0#record-format#5 s"]["cells"]["wall"],
        json!("12 s")
    );
    let bad = |entry: Value| {
        put(
            &env.cwd,
            ".git/karo-cache/ledger-settled.json",
            &json!({"a1#0#quote-check#5 s": entry}).to_string(),
        );
        settled(&ps[..1], &root, Some(&kept_file))
    };
    assert!(bad(json!({"path": 5})).unwrap_err().contains("TypeError"));
    assert!(bad(json!({"path": "/gone", "cells": [1]}))
        .unwrap_err()
        .contains("TypeError"));
    // an entry with no path reads as the working directory, which stands but whose stat matches nothing: the pass is costed again
    assert_eq!(
        bad(json!({"cells": {"wall": "here"}})).unwrap()[0]["wall"],
        json!("12 s")
    );
    put(&env.cwd, ".git/karo-cache/ledger-settled.json", "[1]");
    assert_eq!(
        settled(&ps[..1], &root, Some(&kept_file)).unwrap()[0]["wall"],
        json!("12 s")
    );
    let blocked = env.cwd.join(".tooling/logs/review-ledger.md/kept.json");
    assert_eq!(settled(&ps[..1], &root, Some(&blocked)).unwrap().len(), 1);
    assert!(!same_stat(&[json!(1)], Some(&json!(["1"]))));
}

#[test]
fn the_newest_transcript_its_segment_and_a_raise() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_answers_pass.
    let (_d, env) = world("settle-find", &[]);
    let root = projects(&env);
    let older = root.join("q/t/subagents/agent-a1.jsonl");
    put(&root, "q/t/subagents/agent-a1.jsonl", "x\n");
    std::fs::File::options()
        .write(true)
        .open(&older)
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH)
        .unwrap();
    put(&root, "q/t/subagents/notes.txt", "x");
    put(&root, "q/t/subagents/agent-bad.jsonl", "[1]\n");
    std::fs::create_dir_all(root.join("q/t/subagents/agent-dir.jsonl")).unwrap();
    let ps = passes(&[
        pass("quote-check", "a1", "s", &json!({"segment": "7x"})),
        pass(
            "quote-check",
            "a1",
            "s",
            &json!({"segment": "99999999999999999999999"}),
        ),
        pass("quote-check", "nobody", "s", &json!({})),
    ]);
    let got = settled(&ps, &root, None).unwrap();
    assert_eq!(got[0]["wall"], json!("12 s"));
    assert_eq!(got[1]["wall"], json!("5 s"));
    assert!(settled(&passes(&[pass("c", "bad", "s", &json!({}))]), &root, None).is_err());
    assert!(settled(&passes(&[pass("c", "dir", "s", &json!({}))]), &root, None).is_err());
}

#[test]
fn a_repeat_is_one_pass_and_a_row_answers_by_its_cells() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_answers_pass.
    let ps = passes(&[
        pass("c", "a", "s", &json!({})),
        pass("c", "a", "other", &json!({})),
        pass("c", "a", "s", &json!({"segment": null, "wall": " 5   s"})),
        pass("c", "a", "s", &json!({"segment": null, "wall": "5 s"})),
    ]);
    let mut legacy = ps.clone();
    for p in &mut legacy[2..] {
        p.remove("segment");
    }
    assert_eq!(distinct(&legacy).len(), 2);
    // a segment that is no string (a pass made in process) is its own key, apart from the same segment as a string
    let mut numbered = ps[0].clone();
    numbered.insert("segment".to_owned(), json!(0));
    assert_eq!(
        distinct(&[ps[0].clone(), numbered.clone(), numbered]).len(),
        2
    );
    let row = "| d | c | s | v | f | nothing | - | - | 9 s | t |\n| short |\n";
    let text = format!("{}{row}", super::super::tests::HEAD);
    let mut logged = ps[0].clone();
    logged.insert("wall".to_owned(), json!("9 s"));
    logged.insert("tokens".to_owned(), json!("u"));
    logged.insert("logged".to_owned(), json!("9 s | t"));
    assert!(unanswered(&[logged], &text).unwrap().is_empty());
    assert_eq!(unanswered(&ps[..1], &text).unwrap().len(), 1);
}

#[test]
fn a_row_answers_one_pass_of_its_cells_not_every_one() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_answers_pass.
    // passes of one check with the same cells: each row of those cells answers one pass, oldest first, never all of them
    let cost = json!({"wall": "6 s", "tokens": "16k in (11k cached) / 0.5k out"});
    let ps = passes(&[
        pass("message-check", "a1", "s", &cost),
        pass("message-check", "a2", "s", &cost),
        pass("message-check", "a3", "s", &cost),
    ]);
    let row = "| d | message-check | s | v | f | nothing | - | - | 6 s | 16k in (11k cached) / 0.5k out |\n";
    let ledger = |rows: usize| format!("{}{}", super::super::tests::HEAD, row.repeat(rows));
    let owed = |rows: usize| -> Vec<String> {
        unanswered(&ps, &ledger(rows))
            .unwrap()
            .iter()
            .map(|p| p["agent"].to_string())
            .collect()
    };
    assert_eq!(owed(0).len(), 3);
    assert_eq!(owed(1), [json!("a2").to_string(), json!("a3").to_string()]);
    assert_eq!(owed(2), [json!("a3").to_string()]);
    assert!(owed(3).is_empty() && owed(4).is_empty());
    // a row a pass's logged cells answer is spent on it too: the next pass of those cells is owed
    let mut logged = ps[0].clone();
    logged.insert("wall".to_owned(), json!("9 s"));
    logged.insert(
        "logged".to_owned(),
        json!("6 s | 16k in (11k cached) / 0.5k out"),
    );
    let got = unanswered(&[logged, ps[1].clone()], &ledger(1)).unwrap();
    assert_eq!((got.len(), got[0]["agent"].clone()), (1, json!("a2")));
}

#[test]
fn a_row_with_its_subject_cut_at_80_answers_its_pass() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_answers_pass.
    // a row holds its pass's subject cut at 80 characters, where the pass logged the whole prompt: it answers the pass of its cost
    // cells all the same, and the other pass of that subject stays owed
    let subject =
        "MODE 4, batched: read /project/.git/the-lane/reviews/lane-331.md and reply as it says";
    let cost =
        |wall: &str, tokens: &str| json!({"subject": subject, "wall": wall, "tokens": tokens});
    let ps = passes(&[
        pass(
            "spec-fidelity",
            "a1",
            subject,
            &cost("870 s", "10917k in (10474k cached) / 41.3k out"),
        ),
        pass(
            "spec-fidelity",
            "a2",
            subject,
            &cost("993 s", "6951k in (6723k cached) / 29.4k out"),
        ),
    ]);
    let cut = &subject[..80];
    assert!(cut.ends_with("reply as it"));
    let row = format!("| 2026-12-08 | spec-fidelity | {cut} | findings | f | judgment | - | - | 870 s | 10917k in (10474k cached) / 41.3k out |\n");
    let got = unanswered(&ps, &format!("{}{row}", super::super::tests::HEAD)).unwrap();
    assert_eq!((got.len(), got[0]["agent"].clone()), (1, json!("a2")));
}

#[test]
fn a_line_is_its_pass_by_check_and_cost_whatever_its_other_cells() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_answers_pass.
    // a merge of two ledgers asks the writer's own identity of a row, line by line
    let row = |acted: &str, cost: &str| {
        format!("| 2026-11-28 | spec-fidelity | a plan | CLEAR | words | judgment | - | {acted} | {cost} |")
    };
    let key = super::line_key(&row("applied", "67 s | 115k in (95k cached) /  5.9k out"));
    let cells = ["spec-fidelity", "67 s", "115k in (95k cached) / 5.9k out"];
    assert_eq!(key, Some(cells.map(str::to_owned).into()));
    // the same pass written with another `acted on` cell is that pass; another cost is another
    assert_eq!(
        super::line_key(&row("filed", "67 s | 115k in (95k cached) / 5.9k out")),
        key
    );
    assert_ne!(
        super::line_key(&row("applied", "68 s | 115k in (95k cached) / 5.9k out")),
        key
    );
    // no whole row: one short of a cell, the table's head and rule, a heading, prose
    for line in [
        "| 2026-11-28 | spec-fidelity | a plan | CLEAR | 67 s | 1k in / 1k out |",
        "| date | check | subject | verdict | finding | class | author missed? | acted on | wall | tokens |",
        "|---|---|---|---|---|---|---|---|---|---|",
        "## Another heading",
        "words",
    ] {
        assert_eq!(super::line_key(line), None, "{line}");
    }
}

#[test]
fn a_pass_whose_transcript_was_not_found_is_not_looked_up_again() {
    // a pass whose transcript is not where the costing looks (a wave unit's, one that is gone) would have every run list every subagent
    // transcript to find it again, so the miss is kept, under its root
    let (_d, env) = world("settle-absent", &[]);
    let root = projects(&env);
    let kept_file = env.cwd.join(".git/karo-cache/ledger-settled.json");
    let ps = passes(&[pass("quote-check", "gone", "s", &json!({}))]);
    let first = settled(&ps, &root, Some(&kept_file)).unwrap();
    assert!(!first[0].contains_key("logged"));
    // its transcript put there after: the kept miss stands, no listing made
    put(
        &root,
        "p/s/subagents/agent-gone.jsonl",
        &super::super::tests::transcript(&json!("x"), "y"),
    );
    let again = settled(&ps, &root, Some(&kept_file)).unwrap();
    assert_eq!(again, first);
    // another root's lookup is its own: the miss was kept under the root it was made under
    let other = env.cwd.join("other");
    put(
        &other,
        "p/s/subagents/agent-gone.jsonl",
        &super::super::tests::transcript(&json!("x"), "y"),
    );
    let there = settled(&ps, &other, Some(&kept_file)).unwrap();
    assert_eq!(there[0]["wall"], json!("12 s"));
}

// Every wave unit's transcript is found by one listing a run: with the directory gone, the next ask is answered all the same. Where two
// runs hold one id the last by path is taken, and `any` takes a wave's before a hand-dispatched agent's.
#[test]
fn the_wave_transcripts_are_listed_once_a_run() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let (_d, env) = world("settle-waves", &[]);
    let root = Path::new(&env.home).join("waves");
    for at in [
        "p/s/subagents/workflows/wf_a/agent-w1.jsonl",
        "p/s/subagents/workflows/wf_b/agent-w1.jsonl",
        "p/s/subagents/workflows/wf_b/journal.jsonl",
        "p/s/subagents/workflows/wf_b/agent-w2.meta.json",
        "p/s/subagents/agent-w1.jsonl",
        "p/s/subagents/agent-h1.jsonl",
    ] {
        put(&root, at, "");
    }
    let mut index = Transcripts::new(&root);
    let last = root.join("p/s/subagents/workflows/wf_b/agent-w1.jsonl");
    assert_eq!(index.wave("w1"), Some(last.clone()));
    assert_eq!(index.wave("w2"), None);
    assert_eq!(index.any("w1"), Some(last.clone()));
    assert_eq!(
        index.any("h1"),
        Some(root.join("p/s/subagents/agent-h1.jsonl"))
    );
    assert_eq!(index.any(""), None);
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(index.wave("w1"), Some(last));
}

// The transcript of an agent the costing has found is answered with no wave listed for it.
#[test]
fn a_transcript_the_costing_found_lists_no_wave() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let (_d, env) = world("settle-known", &[]);
    let root = Path::new(&env.home).join("known");
    let at = "p/s/subagents/agent-h1.jsonl";
    put(&root, at, "");
    let mut index = Transcripts::new(&root);
    assert_eq!(index.find("h1"), Some(root.join(at)));
    put(&root, "p/s/subagents/workflows/wf_a/agent-w1.jsonl", "");
    assert_eq!(index.any("h1"), Some(root.join(at)));
    // the waves are listed only now, so one put there since is found
    assert!(index.wave("w1").is_some());
}

// Would catch the pass of a reviewer that `make spec-cycle` started, a session of its own, left with no row for want of a transcript.
#[test]
fn a_headless_reviewer_s_transcript_is_found() {
    // Asserts CHECK_PASS_OWES_LEDGER_ROW.row_from_reply.
    let (_d, env) = world("settle-headless", &[]);
    let root = Path::new(&env.home).join("headless");
    put(&root, "p/0a-1b.jsonl", "");
    let mut index = Transcripts::new(&root);
    assert_eq!(index.find("0a-1b"), Some(root.join("p/0a-1b.jsonl")));
    assert_eq!(index.find("0a-2c"), None);
    assert_eq!(index.find("h1"), None);
}
