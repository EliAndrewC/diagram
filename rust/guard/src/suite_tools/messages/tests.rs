// The budget and review check over a fixture corpus (451 T170): an unreviewed change fires, a reviewed or baselined one passes, a
// fixture's paths, ids and numbers do not move a key.

use std::path::Path;

use serde_json::json;

use super::{cli, corpus, record, NOTICE_BUDGET, REFUSE_BUDGET};
use l7r_base::tempdir::TempDir;

fn put(dir: &Path, name: &str, lines: &[(&str, &str, String)]) {
    std::fs::create_dir_all(dir).unwrap();
    let text: String = lines
        .iter()
        .map(|(g, k, t)| {
            json!({"guard": g, "kind": k, "event": "PreToolUse", "text": t}).to_string() + "\n"
        })
        .collect();
    std::fs::write(dir.join(name), text).unwrap();
}

fn run(args: &[&str]) -> l7r_hooks::protocol::Reply {
    cli(&args.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())
}

// 451 T282: the line an escalation refusal quotes from the session's message is the case under test, not the guard's wording - two
// quoted lines are one message, a changed sentence of the guard's is another, and no other text's key moves.
// Asserts GUARD_MESSAGE_TERSE.review_owed.
#[test]
fn the_line_an_escalation_refusal_quotes_does_not_move_its_key() {
    let d = TempDir::new("messages-quoted");
    let c = d.join("c");
    let said = |head: &str, line: &str, tail: &str| {
        (
            "escalation-hooks",
            "refuse",
            format!("{head} UNFILTERED: your final message puts it to the GM:\n  {line}\n{tail}"),
        )
    };
    put(
        &c,
        "a.jsonl",
        &[
            said("QUESTION", "Shall I file it?", "Dispatch the check."),
            said(
                "QUESTION",
                "It is waiting on your budget answer, the longer line.",
                "Dispatch the check.",
            ),
            said("OFFER", "I can revert it.", "Dispatch the check."),
            said(
                "OFFER",
                "Say if you want them moved.",
                "Dispatch the check.",
            ),
            said(
                "QUESTION",
                "Shall I file it?",
                "Dispatch the check, then go on.",
            ),
            (
                "g-hooks",
                "refuse",
                "KEPT: these are his:\n  Shall I file it?\nName each.".to_owned(),
            ),
            (
                "g-hooks",
                "refuse",
                "KEPT: these are his:\n  I can revert it.\nName each.".to_owned(),
            ),
        ],
    );
    let got = corpus(&c);
    assert_eq!(got.len(), 5, "{got:?}");
    assert!(got.values().any(|m| m.text.contains("the longer line")));
    let masks = &*super::MASKS;
    assert_eq!(
        masks
            .wording("QUESTION UNFILTERED: no check has read it:\n  Shall I file 3?\nDispatch it."),
        "QUESTION UNFILTERED: no check has read it: <the line> Dispatch it."
    );
    // 461 T143: the promise rules' quoted line is masked the same way
    assert_eq!(
        masks.wording("OWED, DUE:\n  #1 tag it (when: r9 lands)\nDo each."),
        "OWED, DUE: <the line> Do each."
    );
    assert_eq!(
        masks.wording(
            "PROMISED FOR LATER, NOT OWED: this turn:\n  I'll tag it once that lands.\nWrite each."
        ),
        "PROMISED FOR LATER, NOT OWED: this turn: <the line> Write each."
    );
    assert_eq!(
        masks.wording("OWED, DUE:\n  #1 tag it\n  #2 file it\nDo each."),
        "OWED, DUE: <the line> Do each."
    );
    // the prompt's note of the open items and the lost check's refusal quote one too
    assert_eq!(
        masks.wording(
            "OWED, DUE - do each, then `make owed-done ID=<n>`:\n  #2 add it (when: later)"
        ),
        "OWED, DUE - do each, then `make owed-done ID=<n>`: <the line>"
    );
    assert_eq!(
        masks.wording("STANDING PROMISE, ITS CHECK NOT BACK: no ruling on:\n  From now on, I check.\nDispatch it."),
        "STANDING PROMISE, ITS CHECK NOT BACK: no ruling on: <the line> Dispatch it."
    );
}

// Asserts GUARD_MESSAGE_TERSE.review_owed.
#[test]
fn a_fixtures_paths_ids_and_numbers_do_not_move_a_wording_and_its_longest_rendering_is_kept() {
    let _none = l7r_base::testkit::git::elsewhere();
    let d = TempDir::new("messages-corpus");
    let c = d.join("c");
    put(
        &c,
        "a.jsonl",
        &[
            ("g-hooks", "refuse", "BLOCKED: /tmp/tmp.Ab3/x.log is 12 s old, pid 4005496, \x1b[1mdeadbeef12\x1b[0m".to_owned()),
            ("g-hooks", "refuse", "BLOCKED:  /home/agent/.claude/jobs/c6/tmp/long-name.log is 3 s old, pid 7, cafe0123".to_owned()),
            ("g-hooks", "notice", "BLOCKED: /tmp/x is 1 s old, pid 1, abcdef0".to_owned()),
            ("g-hooks", "notice", "   ".to_owned()),
        ],
    );
    std::fs::write(c.join("b.jsonl"), "not json\n").unwrap();
    std::fs::write(c.join("ignored.txt"), "{}").unwrap();
    let got = corpus(&c);
    assert_eq!(got.len(), 2, "{got:?}");
    let refuse = got.values().find(|m| m.kind == "refuse").unwrap();
    assert!(refuse.text.contains("long-name.log"));
    assert_eq!(refuse.chars, refuse.text.chars().count());
    assert!(corpus(&d.join("none")).is_empty());
    // the record's head is the wording as keyed: a suite's temporary paths, pids and ids never reach it
    let rec = d.join("r.tsv");
    let (cs, rs) = (
        c.to_string_lossy().into_owned(),
        rec.to_string_lossy().into_owned(),
    );
    assert_eq!(run(&["baseline", &cs, &rs, "x"]).code, 0);
    let heads: Vec<String> = record(&rec).into_values().map(|r| r.head).collect();
    assert_eq!(heads, ["BLOCKED: <path> is N s old, pid N, N"; 2]);
    // ...and never ends inside a code span, which would pair with the next row's backticks
    let c2 = d.join("c2");
    put(
        &c2,
        "a.jsonl",
        &[(
            "g-hooks",
            "refuse",
            "BLOCKED: one two three four five six seven eight nine ten `make x` now".to_owned(),
        )],
    );
    let rec2 = d.join("r2.tsv");
    assert_eq!(
        run(&[
            "baseline",
            &c2.to_string_lossy(),
            &rec2.to_string_lossy(),
            "x"
        ])
        .code,
        0
    );
    let cut: Vec<String> = record(&rec2).into_values().map(|r| r.head).collect();
    assert_eq!(
        cut,
        ["BLOCKED: one two three four five six seven eight nine ten"]
    );
}

// Asserts GUARD_MESSAGE_TERSE.review_owed.
#[test]
fn an_unreviewed_change_fires_and_a_reviewed_or_baselined_wording_passes() {
    let _none = l7r_base::testkit::git::elsewhere();
    let d = TempDir::new("messages-check");
    let (c, rec) = (d.join("c"), d.join("guard-messages.tsv"));
    let (cs, rs) = (
        c.to_string_lossy().into_owned(),
        rec.to_string_lossy().into_owned(),
    );
    // nothing rendered is a failure, never a pass
    let none = run(&["check", &cs, &rs]);
    assert!(none.code == 1 && none.stderr.contains("HOOKS_ALL=1"));
    put(
        &c,
        "s.jsonl",
        &[("g-hooks", "refuse", "BLOCKED: no. Fix: make x".to_owned())],
    );
    assert!(run(&["baseline", &cs, &rs, "before T170"])
        .stdout
        .contains("1 wordings baselined"));
    let rows = record(&rec);
    let (k0, r0) = rows.iter().next().unwrap();
    assert!(
        r0.verdict == "BASELINE"
            && r0.by == "unreviewed - before T170"
            && r0.head == "BLOCKED: no. Fix: make x"
    );
    assert_eq!(run(&["check", &cs, &rs]).code, 0);
    // a second baseline is refused: a later wording is reviewed
    assert!(run(&["baseline", &cs, &rs, "again"])
        .stderr
        .contains("already holds the baseline"));
    // THE PROOF: the same guard's message changed, with no recorded PASS, fails, printing the message, its length, budget and fix
    put(
        &c,
        "s.jsonl",
        &[(
            "g-hooks",
            "refuse",
            "BLOCKED: no, not that. Fix: make x".to_owned(),
        )],
    );
    let changed = run(&["check", &cs, &rs]);
    assert_eq!(changed.code, 1);
    assert!(
        changed
            .stderr
            .contains("GUARD MESSAGE NEW OR CHANGED, NOT REVIEWED: g-hooks refuse")
            && changed
                .stderr
                .contains("  | BLOCKED: no, not that. Fix: make x")
            && changed
                .stderr
                .contains(&format!("34 characters, budget {REFUSE_BUDGET}"))
            && changed.stderr.contains("make guard-messages KEY=")
            && changed.stderr.contains("1 of 1 wordings"),
        "{}",
        changed.stderr
    );
    // the owed bundle names the unit and the wording it replaced
    let bundle = d.join("bundle.md");
    let owed = run(&["owed", &cs, &rs, &bundle.to_string_lossy()]);
    assert!(owed.stdout.contains("message-check:") && owed.stdout.contains("1 unit(s)"));
    let b = std::fs::read_to_string(&bundle).unwrap();
    assert!(b.contains("BLOCKED: no, not that.") && b.contains("- BLOCKED: no. Fix: make x"));
    assert!(run(&[
        "owed",
        &cs,
        &rs,
        &d.join("no/such/dir/b.md").to_string_lossy()
    ])
    .stderr
    .contains("cannot write"));
    let k = owed
        .stdout
        .split(['\n', ' '])
        .find_map(|w| w.strip_prefix("message-check:"))
        .unwrap()
        .to_owned();
    assert_ne!(&k, k0);
    // a FAIL stays a failure; a PASS passes
    assert!(run(&["verdict", &cs, &rs, &k, "FAIL", "agent-1"])
        .stdout
        .contains("recorded FAIL"));
    assert!(run(&["check", &cs, &rs])
        .stderr
        .contains("FAILED ITS REVIEW"));
    assert!(run(&["verdict", &cs, &rs, &k, "PASS", " "])
        .stderr
        .contains("BY= names"));
    assert!(run(&["verdict", &cs, &rs, "0000", "PASS", "a"])
        .stderr
        .contains("no message rendered has key 0000"));
    assert_eq!(run(&["verdict", &cs, &rs, &k, "PASS", "agent-2"]).code, 0);
    let ok = run(&["check", &cs, &rs]);
    assert!(
        ok.code == 0 && ok.stdout.contains("1 wordings"),
        "{}",
        ok.stderr
    );
    assert_eq!(
        run(&["owed", &cs, &rs, &bundle.to_string_lossy()]).stdout,
        "guard-messages: nothing owed\n"
    );
}

// 451 T177, the round arbiter's tooling fix (ask:guard-wordings-sleep-and-slot): a SECOND review failing on brevity alone - a failed
// wording of the same guard and kind superseded in the record - leaves the text as reviewed and passes it; a first review's is refused.
// Asserts GUARD_MESSAGE_TERSE.review_owed.
#[test]
fn a_second_review_failing_on_brevity_alone_passes_and_a_first_is_refused() {
    let _none = l7r_base::testkit::git::elsewhere();
    let d = TempDir::new("messages-brevity");
    let (c, rec) = (d.join("c"), d.join("guard-messages.tsv"));
    let (cs, rs) = (
        c.to_string_lossy().into_owned(),
        rec.to_string_lossy().into_owned(),
    );
    let one = |text: &str| put(&c, "s.jsonl", &[("g-hooks", "refuse", text.to_owned())]);
    let key = || {
        let owed = run(&["owed", &cs, &rs, &d.join("b.md").to_string_lossy()]);
        owed.stdout
            .split(['\n', ' '])
            .find_map(|w| w.strip_prefix("message-check:"))
            .unwrap()
            .to_owned()
    };
    one("BLOCKED: no, since the rule says so at length. Fix: make x");
    let k1 = key();
    let first = run(&["verdict", &cs, &rs, &k1, "BREVITY", "agent-1"]);
    assert!(
        first.code == 1
            && first
                .stderr
                .contains("a first review's failure is recorded: make guard-messages KEY=")
            && first.stderr.contains("VERDICT=FAIL BY=\"agent-1\""),
        "{}",
        first.stderr
    );
    assert_eq!(run(&["verdict", &cs, &rs, &k1, "FAIL", "agent-1"]).code, 0);
    // the FAILED tip names the form with the failed key the fixed wording's second review will name
    let tip = format!("VERDICT=BREVITY:{k1} - the text stands");
    assert!(run(&["check", &cs, &rs]).stderr.contains(&tip));
    one("BLOCKED: no. Fix: make x");
    let k2 = key();
    // a bare BREVITY names no failed wording, so no second review: refused with the form (MODE 4 on T177's plan, round 2, D6c)
    let bare = run(&["verdict", &cs, &rs, &k2, "BREVITY", "agent-2"]);
    let form = "VERDICT=BREVITY:<the key of the failed wording this text replaced>";
    assert!(
        bare.code == 1 && bare.stderr.contains(form),
        "{}",
        bare.stderr
    );
    let brevity = format!("BREVITY:{k1}");
    let second = run(&["verdict", &cs, &rs, &k2, &brevity, "agent-2"]);
    let passed = second.code == 0 && second.stdout.contains("recorded PASS");
    assert!(passed, "{}", second.stderr);
    let rows = record(&rec);
    let by = &rows[&k2].by;
    let first = format!("the first: agent-1, key {k1})");
    assert!(
        rows[&k2].verdict == "PASS"
            && by.starts_with("agent-2 (a second review")
            && by.ends_with(&first)
    );
    // the row names the ruling that set the rule, as the rows it ruled by hand do (MODE 4 on T177's plan, round 1, D6b)
    assert!(by.contains("the round arbiter's standing rule, ask:guard-wordings-sleep-and-slot"));
    assert_eq!(run(&["check", &cs, &rs]).code, 0);
    // a sibling wording of the same guard and kind is no second review of k1: its first FAIL was another's, now spent (D6c)
    put(
        &c,
        "s.jsonl",
        &[
            ("g-hooks", "refuse", "BLOCKED: no. Fix: make x".to_owned()),
            (
                "g-hooks",
                "refuse",
                "BLOCKED: also no, at length. Fix: make y".to_owned(),
            ),
        ],
    );
    let k3 = key();
    let spent = run(&["verdict", &cs, &rs, &k3, &brevity, "agent-3"]);
    assert!(
        spent.code == 1 && spent.stderr.contains(form),
        "{}",
        spent.stderr
    );
    // nor is a key whose row passed, or one a suite still renders
    for not_failed in [&k2, &k3] {
        let other = run(&[
            "verdict",
            &cs,
            &rs,
            &k3,
            &format!("BREVITY:{not_failed}"),
            "agent-3",
        ]);
        assert_eq!(other.code, 1, "{}", other.stderr);
    }
}

// 451 T174: a wording a suite renders newly - one sessions already read, brought to the check - is baselined where T177's break-even
// says its review would not repay, with the measured figure; a reviewed wording, or one past its budget, is not.
// Asserts GUARD_MESSAGE_TERSE.review_owed.
#[test]
fn a_newly_rendered_wording_is_baselined_with_its_figure_and_a_reviewed_or_long_one_is_not() {
    let _none = l7r_base::testkit::git::elsewhere();
    let d = TempDir::new("messages-new-baseline");
    let (c, rec) = (d.join("c"), d.join("r.tsv"));
    let (cs, rs) = (
        c.to_string_lossy().into_owned(),
        rec.to_string_lossy().into_owned(),
    );
    let (reviewed, fresh) = ("BLOCKED: no. Fix: make x", "BLOCKED: also no. Fix: make y");
    put(&c, "s.jsonl", &[("g-hooks", "refuse", reviewed.to_owned())]);
    let k1 = super::key("g-hooks", "refuse", reviewed);
    assert_eq!(run(&["verdict", &cs, &rs, &k1, "PASS", "agent-1"]).code, 0);
    put(
        &c,
        "s.jsonl",
        &[
            ("g-hooks", "refuse", reviewed.to_owned()),
            ("g-hooks", "refuse", fresh.to_owned()),
        ],
    );
    let k2 = super::key("g-hooks", "refuse", fresh);
    let figure = "1,200 characters a session, under the break-even 31,680 a key (451 T177)";
    // a reason with no measured figure is refused, naming the form
    let bare = run(&["verdict", &cs, &rs, &k2, "BASELINE", "not worth it"]);
    assert!(
        bare.code == 1
            && bare
                .stderr
                .contains("BY=\"<its measured characters a session"),
        "{}",
        bare.stderr
    );
    let unknown = run(&["verdict", &cs, &rs, "0000", "BASELINE", figure]);
    assert!(unknown.code == 1 && unknown.stderr.contains("no message rendered has key 0000"));
    // a reviewed wording keeps its verdict
    let undone = run(&["verdict", &cs, &rs, &k1, "BASELINE", figure]);
    assert!(
        undone.code == 1 && undone.stderr.contains("already holds PASS"),
        "{}",
        undone.stderr
    );
    let said = run(&["verdict", &cs, &rs, &k2, "BASELINE", figure]);
    assert!(
        said.code == 0 && said.stdout.contains("recorded BASELINE"),
        "{}",
        said.stderr
    );
    let rows = record(&rec);
    assert!(rows[&k2].verdict == "BASELINE" && rows[&k2].by == format!("unreviewed - {figure}"));
    assert_eq!(rows[&k1].verdict, "PASS");
    assert_eq!(run(&["check", &cs, &rs]).code, 0);
    // past its budget a wording is cut or ruled needed, never baselined
    let long = "word ".repeat(REFUSE_BUDGET / 5 + 1);
    put(&c, "s.jsonl", &[("g-hooks", "refuse", long.clone())]);
    let k3 = super::key("g-hooks", "refuse", long.trim());
    let over = run(&["verdict", &cs, &rs, &k3, "BASELINE", figure]);
    assert!(
        over.code == 1 && over.stderr.contains(&format!("budget {REFUSE_BUDGET}")),
        "{}",
        over.stderr
    );
}

// Asserts GUARD_MESSAGE_TERSE.budget_by_kind.
// Asserts GUARD_MESSAGE_TERSE.review_owed.
#[test]
fn past_its_budget_a_wording_passes_only_on_a_review_that_ruled_every_word_needed() {
    let _none = l7r_base::testkit::git::elsewhere();
    let d = TempDir::new("messages-budget");
    let (c, rec) = (d.join("c"), d.join("r.tsv"));
    let (cs, rs) = (
        c.to_string_lossy().into_owned(),
        rec.to_string_lossy().into_owned(),
    );
    let long = "word ".repeat(NOTICE_BUDGET / 5 + 1);
    put(&c, "s.jsonl", &[("g-hooks", "notice", long.clone())]);
    let new = run(&["check", &cs, &rs]);
    assert!(
        new.stderr.contains("NEW OR CHANGED AND OVER BUDGET")
            && new.stderr.contains(&format!("budget {NOTICE_BUDGET}"))
    );
    let k = super::key("g-hooks", "notice", long.trim());
    assert_eq!(run(&["verdict", &cs, &rs, &k, "PASS", "agent-3"]).code, 0);
    assert!(run(&["check", &cs, &rs])
        .stderr
        .contains("OVER BUDGET: g-hooks notice"));
    assert_eq!(
        run(&[
            "verdict",
            &cs,
            &rs,
            &k,
            "PASS",
            "agent-3",
            "a list of every step"
        ])
        .code,
        0
    );
    assert_eq!(run(&["check", &cs, &rs]).code, 0);
    assert_eq!(record(&rec)[&k].over, "a list of every step");
    // a record that cannot be written is said; a short or extra column row is not a row
    std::fs::write(&rec, "key\tverdict\nshort\trow\n").unwrap();
    assert!(record(&rec).is_empty());
    let dir_rec = d.join("a-dir");
    std::fs::create_dir_all(&dir_rec).unwrap();
    assert!(run(&["baseline", &cs, &dir_rec.to_string_lossy(), "why"])
        .stderr
        .contains("cannot write"));
    let bads: [&[&str]; 5] = [
        &["check"],
        &["check", &cs],
        &["nope", &cs, &rs],
        &["verdict", &cs, &rs, &k, "MAYBE", "a"],
        &["check", &cs, &rs, "extra"],
    ];
    for bad in bads {
        assert_eq!(run(bad).code, 64, "{bad:?}");
    }
}

// 451 T170, MODE 4's N3: a message that grows with a list is held at its worst case, many items, not at the few its suite renders -
// static-runs' refusal reached builders at 7,909 characters over 25 crates while its suite rendered 738. Each is within its kind's
// budget, shows few of its many items, and keeps its fix command and escape.
// Asserts GUARD_MESSAGE_TERSE.worst_case_held.
#[test]
fn every_list_growing_message_at_its_worst_case_is_within_its_budget() {
    let _none = l7r_base::testkit::git::elsewhere();
    let d = TempDir::new("messages-worst");
    let crates: Vec<String> = (1..=super::worst::MANY)
        .map(|i| format!("rust/gate/crates/crate_{i:02}"))
        .collect();
    let said = super::worst::worst(&crates, &d);
    assert_eq!(said.len(), 10);
    for (m, keyed) in &said {
        let budget = if m.kind == "notice" {
            NOTICE_BUDGET
        } else {
            REFUSE_BUDGET
        };
        let (n, text) = (m.chars, &m.text);
        assert!(n <= budget, "{n}: {text}");
        assert_eq!(m.chars, m.text.chars().count());
        if m.guard == "static-runs-hooks" {
            assert!(m.text.contains("crate_40\"\n") && m.text.contains("STATIC_OK"));
            assert!(keyed.contains("CRATE=\"rust/a rust/b rust/c\""));
        } else if m.guard == "check-bundle-hooks" {
            // 451 T177: the pop-ups' batch refusal names every pop-up, its list its fix command's argument
            assert!(
                m.text.contains("common40\" FOR=modal-depiction, batched")
                    && m.text.contains("BATCH_OK="),
                "{}",
                m.text
            );
            assert_eq!(&m.text, keyed);
        } else {
            assert!(m.text.contains(" more: `"), "{}", m.text);
            // 451 T177 (the round arbiter's ask:guard-wordings-third-round): a run with no output file is held here, waited on by
            // its pid, a line no suite renders
            assert!(
                m.guard != "finished-run-hooks"
                    || m.text.contains("  pid 950002 `make static`, no output file: wait on it in the background: while kill -0 950002"),
                "{}",
                m.text
            );
            assert_eq!(&m.text, keyed);
        }
    }
}

// 463 T025 (FR-008): in the develop branch layout the coordinator's tree is a worktree whose `.git` is a FILE; the lists a worst
// case keeps go under the git common directory the resolver names, never under a `.git` joined onto the tree.
// Asserts GUARD_MESSAGE_TERSE.worst_case_held.
#[test]
fn a_worktree_s_worst_cases_keep_their_lists_in_the_common_dir() {
    let d = TempDir::new("messages-layout");
    let common = d.join("m/.git");
    let coordinator = d.join("m/.worktrees/coordinator");
    std::fs::create_dir_all(common.join("worktrees/coordinator")).unwrap();
    std::fs::write(common.join("worktrees/coordinator/commondir"), "../..\n").unwrap();
    std::fs::create_dir_all(&coordinator).unwrap();
    std::fs::write(
        coordinator.join(".git"),
        format!(
            "gitdir: {}\n",
            common.join("worktrees/coordinator").display()
        ),
    )
    .unwrap();
    let said = super::worst::worst(&["rust/a".to_owned()], &coordinator);
    let lists = common.canonicalize().unwrap().join("l7r-lists");
    let kept: Vec<_> = said
        .iter()
        .filter(|(m, _)| m.guard == "pair-hooks" || m.guard == "finished-run-hooks")
        .collect();
    assert_eq!(kept.len(), 3);
    for (m, _) in kept {
        assert!(m.text.contains(&lists.display().to_string()), "{}", m.text);
    }
    assert!(lists.is_dir());
    assert!(!coordinator.join(".git").is_dir());
}

// The check holds the worst cases of the tree holding its record - static-runs' over every crate it has - and none outside a repository.
// Asserts GUARD_MESSAGE_TERSE.worst_case_held.
#[test]
fn the_worst_cases_are_checked_in_the_tree_holding_the_record() {
    let d = TempDir::new("messages-tree");
    let git = |args: &[&str]| {
        assert!(l7r_base::testkit::git::run(&d.to_string_lossy(), args).ok());
    };
    git(&["init", "-q"]);
    std::fs::create_dir_all(d.join("rust/x/src")).unwrap();
    std::fs::write(d.join("rust/x/Cargo.toml"), "[package]\nname = \"x\"\n").unwrap();
    std::fs::write(d.join("rust/x/src/lib.rs"), "").unwrap();
    git(&["add", "."]);
    std::fs::create_dir_all(d.join("docs/records")).unwrap();
    let (c, r) = (d.join("c"), d.join("docs/records/guard-messages.tsv"));
    std::fs::create_dir_all(&c).unwrap();
    let (c, r) = (
        c.to_string_lossy().into_owned(),
        r.to_string_lossy().into_owned(),
    );
    let first = run(&["check", &c, &r]);
    assert_eq!(first.code, 1);
    assert!(
        first.stderr.contains("make crate-checks CRATE=\"rust/x\"")
            && first.stderr.contains("10 of 10 wordings"),
        "{}",
        first.stderr
    );
    assert_eq!(run(&["baseline", &c, &r, "a fixture"]).code, 0);
    assert_eq!(run(&["check", &c, &r]).code, 0);
}

// A stored head names no path (451 T170, at its landing): record-edit's notice rendered with its fixture's edited path, a built
// page, put a research pointer in the record that the gate's pointer check refused. The key leaves a relative path in the wording,
// so two such messages keep their two keys; the record's head masks it, and `rehead` re-masks a record written before.
// Asserts GUARD_MESSAGE_TERSE.review_owed.
#[test]
fn a_stored_head_masks_a_relative_path_and_its_key_does_not_move() {
    let _none = l7r_base::testkit::git::elsewhere();
    let d = TempDir::new("messages-head-path");
    let (c, rec) = (d.join("c"), d.join("guard-messages.tsv"));
    let (cs, rs) = (
        c.to_string_lossy().into_owned(),
        rec.to_string_lossy().into_owned(),
    );
    // the built page's path assembled, so this file carries no pointer of its own
    let page = concat!("research", "/fields.html");
    put(
        &c,
        "s.jsonl",
        &[
            (
                "g-hooks",
                "notice",
                format!("{page} is assembled from `research/questions/`, never hand-edited"),
            ),
            (
                "g-hooks",
                "notice",
                "docs/guidance/maps/usage.md is assembled from `research/questions/`, never hand-edited"
                    .to_owned(),
            ),
            (
                "g-hooks",
                "refuse",
                "BLOCKED: N/N passed, PASS/FAIL, see https://x.org/a/b and ~/.claude/x".to_owned(),
            ),
        ],
    );
    assert_eq!(run(&["baseline", &cs, &rs, "x"]).code, 0);
    let rows = record(&rec);
    let heads: Vec<&str> = rows.values().map(|r| r.head.as_str()).collect();
    assert_eq!(rows.len(), 3, "a relative path stays in the key: {heads:?}");
    let masked = "<path> is assembled from `<path>`, never hand-edited";
    let words = "BLOCKED: N/N passed, PASS/FAIL, see https:/<path> and <path>";
    let (n, kept) = (
        heads.iter().filter(|h| **h == masked).count(),
        heads.contains(&words),
    );
    assert!(n == 2 && kept, "{heads:?}");
    assert!(!std::fs::read_to_string(&rec).unwrap().contains(page));
    // a record written before the mask: `rehead` re-masks its heads and moves no other column
    let text = std::fs::read_to_string(&rec).unwrap();
    let old = text.replacen("<path> is assembled", &format!("{page} is assembled"), 1);
    std::fs::write(&rec, &old).unwrap();
    let said = run(&["rehead", &cs, &rs]);
    assert_eq!(
        (said.code, said.stdout.as_str()),
        (0, "guard-messages: 3 heads written, their paths masked\n")
    );
    let now = std::fs::read_to_string(&rec).unwrap();
    assert_eq!(now, text);
    let cut = |t: &str| {
        t.lines()
            .map(|l| l.rsplit_once('\t').unwrap().0.to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(cut(&now), cut(&old));
}

// 470 T09: `make guard-messages SUITE=<guard>` judges one suite's renderings alone, so the worst cases rendered beside them are
// that guard's only (`--only=<guard>`): another guard's unreviewed worst case - discard's of 467 T05 on 2026-12-01 - is not the
// builder's who changed this one. Without the flag every worst case is held, as before.
// Asserts GUARD_MESSAGE_TERSE.worst_case_held.
#[test]
fn a_check_of_one_guard_holds_that_guard_s_worst_cases_alone() {
    let d = TempDir::new("messages-only");
    assert!(l7r_base::testkit::git::run(&d.to_string_lossy(), &["init", "-q"]).ok());
    std::fs::create_dir_all(d.join("docs/records")).unwrap();
    let (c, r) = (d.join("c"), d.join("docs/records/guard-messages.tsv"));
    put(
        &c,
        "fx-hooks.sh.jsonl",
        &[("fx-hooks", "refuse", "the wording of fx".to_owned())],
    );
    let (c, r) = (
        c.to_string_lossy().into_owned(),
        r.to_string_lossy().into_owned(),
    );
    let all = run(&["check", &c, &r]);
    assert!(all.stderr.contains("discard-hooks"), "{}", all.stderr);
    let one = run(&["check", &c, &r, "--only=fx-hooks"]);
    assert_eq!(one.code, 1);
    assert!(
        one.stderr.contains("1 of 1 wordings") && !one.stderr.contains("discard-hooks"),
        "{}",
        one.stderr
    );
    let held = run(&["check", &c, &r, "--only=discard-hooks"]);
    assert!(
        held.stderr.contains("discard-hooks refuse"),
        "{}",
        held.stderr
    );
    let b = d.join("bundle.md").to_string_lossy().into_owned();
    let owed = run(&["owed", &c, &r, &b, "--only=fx-hooks"]);
    assert!(owed.stdout.contains("1 unit(s)"), "{}", owed.stdout);
}

// 474 T33: a wording only a suite another tree ran has rendered - `test-layout-world.sh`'s, absent from a store filled before that
// suite was rostered - is recorded from the clone's keyed renderings, the common dir's `hooks-test/rendered`, so a tree whose own
// store lacks it can still settle the key every other tree's gate names; a key no rendering holds is still refused.
// Asserts GUARD_MESSAGE_TERSE.review_owed.
#[test]
fn a_verdict_finds_a_wording_another_tree_rendered_in_the_common_dir() {
    let d = TempDir::new("messages-elsewhere");
    let (clone, tree) = (d.join("clone"), d.join("clone-t"));
    let (cs, ts) = (clone.display().to_string(), tree.display().to_string());
    let git = |args: &[&str]| {
        let ok = l7r_base::testkit::git::run("/", args).ok();
        assert!(ok, "{args:?}");
    };
    git(&["init", "-q", &cs]);
    std::fs::write(clone.join("a.md"), "a\n").unwrap();
    git(&["-C", &cs, "add", "-A"]);
    git(&[
        "-C",
        &cs,
        "-c",
        "user.email=t@t",
        "-c",
        "user.name=t",
        "commit",
        "-qm",
        "base",
    ]);
    git(&["-C", &cs, "worktree", "add", "-q", "--detach", &ts]);
    let rendered = clone.join(".git/hooks-test/rendered");
    let text = "BLOCKED (x): a push from /tmp/w/diagram/.worktrees/coordinator".to_owned();
    put(
        &rendered,
        "layout-world.sh@0123abcd.jsonl",
        &[("x-hooks", "refuse", text)],
    );
    let key = corpus(&rendered).into_keys().next().unwrap();
    let store = super::store::store(&tree).unwrap();
    put(
        &store,
        "other.sh.jsonl",
        &[("y-hooks", "notice", "hi".to_owned())],
    );
    let (st, rec) = (
        store.to_string_lossy().into_owned(),
        d.join("r.tsv").to_string_lossy().into_owned(),
    );
    let said = run(&["verdict", &st, &rec, &key, "PASS", "agent-1"]);
    let (ok, why) = (
        said.code == 0 && said.stdout.contains("recorded PASS"),
        said.stderr,
    );
    assert!(ok, "{why}");
    assert_eq!(record(Path::new(&rec))[&key].guard, "x-hooks");
    assert!(run(&["verdict", &st, &rec, "0000", "PASS", "a"])
        .stderr
        .contains("no message rendered has key 0000"));
}

// 477 T21: `make guard-messages BUNDLE=1` wrote every bundle to the one path `/tmp/l7r-check/guard-messages/MANIFEST.md`, so a
// second builder's bundle, written while the first's message-check had yet to read it, replaced it (476 T15's builder copied
// each to scratch). Given a bundles root and its tree, `owed` writes under a directory of that tree and suite: two bundles written
// back to back - two trees, then one tree's two suites - each keep their own units, and each run names its own path.
// Asserts GUARD_MESSAGE_TERSE.review_owed.
#[test]
fn two_bundles_written_back_to_back_each_keep_their_own_units() {
    let _none = l7r_base::testkit::git::elsewhere();
    let d = TempDir::new("messages-bundle-dirs");
    // each suite's run judges its own renderings (the Makefile's SUITE= corpus, a directory of its own)
    let (c, r) = (d.join("c"), d.join("r.tsv"));
    for g in ["fx-hooks", "fy-hooks"] {
        put(
            &c.join(g),
            "s.jsonl",
            &[(g, "refuse", format!("the wording of {g}"))],
        );
    }
    let rs = r.display().to_string();
    let root = d.join("bundles").display().to_string();
    let owe = |tree: &str, only: &str| {
        let one = c.join(only).display().to_string();
        let said = run(&["owed", &one, &rs, &root, tree, &format!("--only={only}")]);
        assert_eq!(said.code, 0, "{}", said.stderr);
        let path = said
            .stdout
            .split_whitespace()
            .find(|w| w.ends_with("/MANIFEST.md"))
            .unwrap_or_default()
            .to_owned();
        let out = &said.stdout;
        assert!(path.starts_with(&root), "{out}");
        path
    };
    let (b1, b2) = (
        owe("/w/.worktrees/b1", "fx-hooks"),
        owe("/w/.worktrees/b2", "fy-hooks"),
    );
    let b3 = owe("/w/.worktrees/b1", "fy-hooks");
    assert!(b1 != b2 && b1 != b3 && b2 != b3, "{b1} {b2} {b3}");
    let read = |p: &str| std::fs::read_to_string(p).unwrap();
    assert!(read(&b1).contains("fx-hooks") && !read(&b1).contains("fy-hooks"));
    assert!(read(&b2).contains("fy-hooks") && !read(&b2).contains("fx-hooks"));
    assert!(read(&b3).contains("fy-hooks"));
    // the directory never spells the tree's own path, which the ledger's pool rung reads in a pass's subject as the tree it ran from
    assert!(!b1.contains("/w/.worktrees/b1"), "{b1}");
    // with no suite the tree's bundle is its own too
    let fx = c.join("fx-hooks").display().to_string();
    let all = run(&["owed", &fx, &rs, &root, "/w/.worktrees/b1"]);
    assert!(all.stdout.contains("/all/MANIFEST.md"), "{}", all.stdout);
    // a bundles dir that cannot be made is said, nothing written
    let file = d.join("a-file");
    std::fs::write(&file, "").unwrap();
    let under = run(&["owed", &fx, &rs, &file.display().to_string(), "/w/b1"]);
    assert!(
        under.code == 1 && under.stderr.contains("cannot write"),
        "{}",
        under.stderr
    );
}

// 477 T137: `prune`'s kept dir - another suite's rendering at no key of this tree's content, a guess - keeps the rows it renders,
// and its own unreviewed wording owes nothing there and is recorded nowhere.
// Asserts GUARD_MESSAGE_TERSE.review_owed.
#[test]
fn a_kept_dir_keeps_its_rows_and_owes_nothing() {
    let _none = l7r_base::testkit::git::elsewhere();
    let d = TempDir::new("messages-kept");
    let (c, k, rec) = (d.join("c"), d.join("k"), d.join("guard-messages.tsv"));
    let [cs, ks, rs] = [&c, &k, &rec].map(|p| p.to_string_lossy().into_owned());
    let said = |t: &str| ("g-hooks", "refuse", t.to_owned());
    put(&c, "g.jsonl", &[said("own"), said("another suite's")]);
    assert_eq!(run(&["baseline", &cs, &rs, "before T137"]).code, 0);
    put(&c, "g.jsonl", &[said("own")]);
    put(
        &k,
        "also.jsonl",
        &[said("another suite's"), said("a guess's own")],
    );
    let kept = run(&["prune", &cs, &rs, &ks, "--only=g-hooks"]);
    let (code, out) = (kept.code, kept.stdout);
    assert!(code == 0 && out.contains("0 row(s) dropped"), "{out}");
    assert!(record(&rec).values().all(|r| r.head != "a guess's own"));
    let dropped = run(&["prune", &cs, &rs, "--only=g-hooks"]).stdout;
    assert!(dropped.contains("1 row(s) dropped"), "{dropped}");
}

// 477 T101: a recorded wording no suite renders now - workflow-hooks' three UNTYPED BASELINE rows from before 451 T216's cut, which
// 477 T96's audit read as live findings - is named by the check, of a guard the store holds (one it lacks is unknown here, never
// stale), and `prune` drops such rows once the guard owes nothing, so the record holds live wordings alone.
// Asserts GUARD_MESSAGE_TERSE.review_owed.
#[test]
fn a_recorded_wording_no_suite_renders_is_named_and_pruned_once_nothing_is_owed() {
    let _none = l7r_base::testkit::git::elsewhere();
    let d = TempDir::new("messages-stale");
    let (c, rec) = (d.join("c"), d.join("guard-messages.tsv"));
    let (cs, rs) = (
        c.to_string_lossy().into_owned(),
        rec.to_string_lossy().into_owned(),
    );
    let said = |t: &str| ("g-hooks", "refuse", t.to_owned());
    put(&c, "g.jsonl", &[said("the old wording"), said("kept")]);
    put(
        &c,
        "h.jsonl",
        &[("h-hooks", "notice", "h's wording".to_owned())],
    );
    assert_eq!(run(&["baseline", &cs, &rs, "before T170"]).code, 0);
    std::fs::remove_file(c.join("h.jsonl")).unwrap();
    put(&c, "g.jsonl", &[said("kept")]);
    let named = run(&["check", &cs, &rs]);
    let out = named.stdout;
    assert_eq!(named.code, 0, "{}", named.stderr);
    for want in [
        "1 recorded wording(s) no suite renders now",
        "g-hooks refuse",
        "the old wording",
        "make guard-messages SUITE=<guard> PRUNE=1",
    ] {
        assert!(out.contains(want), "{want}: {out}");
    }
    assert!(!out.contains("h's wording"), "{out}");
    let one = run(&["check", &cs, &rs, "--only=g-hooks"]).stdout;
    assert!(one.contains("1 recorded wording(s)"), "{one}");
    // a guard owing a review keeps its old rows: the bundle shows its reviewer the text replaced
    put(&c, "g.jsonl", &[said("kept, changed")]);
    let held = run(&["prune", &cs, &rs, "--only=g-hooks"]);
    let why = held.stderr;
    assert!(held.code == 1 && why.contains("owes a review"), "{why}");
    assert_eq!(record(&rec).len(), 3);
    put(&c, "g.jsonl", &[said("kept")]);
    let pruned = run(&["prune", &cs, &rs, "--only=g-hooks"]);
    let (code, out) = (pruned.code, pruned.stdout);
    assert!(code == 0 && out.contains("1 row(s) dropped"), "{out}");
    let left = record(&rec);
    assert_eq!(left.len(), 2);
    assert!(left.values().all(|r| r.head != "the old wording"));
    let clean = run(&["check", &cs, &rs]).stdout;
    assert!(clean.ends_with("within its budget\n"), "{clean}");
    let none = run(&["prune", &cs, &rs]).stdout;
    assert!(none.contains("0 row(s) dropped"), "{none}");
    // a long list names its first five and the count of the rest
    let r = record(&rec).into_values().next().unwrap();
    let keys: Vec<String> = (0..7).map(|i| format!("k{i}")).collect();
    let many: Vec<(&String, &super::Row)> = keys.iter().map(|k| (k, &r)).collect();
    let got = super::named(&many);
    let shown = got.contains("  k4 ") && !got.contains("  k5 ");
    let counted = got.starts_with("guard-messages: 7 recorded");
    assert!(counted && shown, "{got}");
    assert!(got.contains("  and 2 more\n"), "{got}");
}
