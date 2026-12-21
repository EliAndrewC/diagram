// The cap against a temporary tree of the develop branch layout and a builder's transcript; the payloads are the real ones pinned in `payloads.json`. The suite
// (`tests/hooks/test-context-cap-hooks.sh`, replayed through the shim and, for the handoff, the whole chain) drives the binary.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{
    answer, band_refusal, context, is_handoff, judge, now, own_transcript, permit_key, plain,
    refusal, tree_of, usage_of, Said, Stale, CONTEXT_CAP_TOKENS, TAIL_BYTES,
    WRAP_UP_CEILING_TOKENS,
};
use crate::guards::guard_file_hooks::cli;
use l7r_base::session::Session;
use l7r_base::tempdir::TempDir;
use l7r_base::testkit::worktree;
use l7r_hooks::protocol::{run, Answer, Event};

const PINNED: &str = include_str!("payloads.json");
const AID: &str = "af3dc58915037d8d6";

fn pinned(which: &str) -> Value {
    serde_json::from_str::<Value>(PINNED).unwrap()[which].clone()
}

fn none(_: &str) -> Option<String> {
    None
}

// No session tree resolved: the call's cwd gives the tree.
fn no_tree() -> Option<PathBuf> {
    None
}

// An assistant row of one model call whose context is `tokens`.
fn call(tokens: u64) -> Value {
    json!({"type": "assistant", "message": {"id": "msg_x", "usage": {
        "input_tokens": 2, "cache_read_input_tokens": tokens - 102, "cache_creation_input_tokens": 100, "output_tokens": 50}}})
}

// The develop branch layout from the files alone (463 T014): a checkout `diagram/` whose `.git` is the common directory and the one
// registry, its coordinator's entry naming the session's tree `diagram/.worktrees/coordinator` (`tree`), which holds a defined
// agent `review-x`; and the session's transcript directory holding the builder's own transcript of `rows`. `task` puts a started
// task in force for feature 451-x (its start in the common directory).
struct Fixture {
    dir: TempDir,
}

impl Fixture {
    fn new(tag: &str, rows: &[Value], task: Option<&str>) -> Self {
        let dir = TempDir::new(&format!("guard-context-cap-{tag}"));
        let checkout = std::fs::canonicalize(dir.path()).unwrap().join("diagram");
        let (common, tree) = (
            checkout.join(".git"),
            checkout.join(".worktrees/coordinator"),
        );
        worktree(&common, &tree, "coordinator");
        let entry = l7r_base::builder_pool::Tree {
            tree: tree.clone(),
            feature: String::new(),
            tasks: vec![l7r_base::builder_pool::COORDINATOR.to_owned()],
            since: String::new(),
        };
        l7r_base::builder_pool::write(&common, &[entry]).unwrap();
        std::fs::create_dir_all(tree.join(".claude/agents")).unwrap();
        std::fs::write(tree.join(".claude/agents/review-x.md"), "---\n").unwrap();
        if let Some(t) = task {
            std::fs::create_dir_all(tree.join("specs/451-x")).unwrap();
            std::fs::create_dir_all(tree.join(".tooling")).unwrap();
            std::fs::write(
                tree.join(".tooling/feature.json"),
                r#"{"feature_directory": "specs/451-x"}"#,
            )
            .unwrap();
            std::fs::write(
                common.join("task-starts.jsonl"),
                format!("{{\"feature\": \"451-x\", \"task\": \"{t}\", \"utc\": \"2026-11-20T10:00:00Z\"}}\n"),
            )
            .unwrap();
        }
        let f = Self { dir };
        f.transcript(AID, rows);
        f
    }

    // The main checkout, `/diagram`'s place.
    fn checkout(&self) -> PathBuf {
        std::fs::canonicalize(self.dir.join("diagram")).unwrap()
    }

    // The session's tree, the coordinator's.
    fn tree(&self) -> PathBuf {
        self.checkout().join(".worktrees/coordinator")
    }

    // The git common directory every tree shares.
    fn common(&self) -> PathBuf {
        self.checkout().join(".git")
    }

    // The coordinator's tree made one git reads (a permit's store is found by `git rev-parse --absolute-git-dir`): the checkout's
    // repository initialized and the tree's own git directory given its `HEAD` and `gitdir`, as `git worktree add` writes them.
    fn git(&self) {
        let said = l7r_base::tool::ask(
            Path::new("/"),
            "git",
            &["init", "-q", &self.checkout().to_string_lossy()],
            "",
        );
        assert!(said.ok(), "{}", said.err);
        let own = self.common().join("worktrees/coordinator");
        std::fs::write(own.join("HEAD"), "ref: refs/heads/coordinator\n").unwrap();
        std::fs::write(
            own.join("gitdir"),
            format!("{}\n", self.tree().join(".git").display()),
        )
        .unwrap();
    }

    fn session(&self) -> PathBuf {
        self.dir.join("proj/sess.jsonl")
    }

    fn transcript(&self, aid: &str, rows: &[Value]) {
        let d = self.dir.join("proj/sess/subagents");
        std::fs::create_dir_all(&d).unwrap();
        let text: String = rows.iter().map(|r| r.to_string() + "\n").collect();
        std::fs::write(d.join(format!("agent-{aid}.jsonl")), text).unwrap();
    }

    // The builder's transcript: its brief's marker naming 451's `task` (the one task it serves, 494 T59), then a call at `tokens`.
    fn briefed(&self, task: &str, tokens: u64) {
        self.transcript(AID, &[marker_row(&format!("451 {task}")), call(tokens)]);
    }

    fn handoffs(&self) -> PathBuf {
        self.common().join("l7r-handoffs")
    }

    // The pinned `which` payload, its `cwd` and `transcript_path` this fixture's, its tool `tool` with `tool_input`.
    fn input(&self, which: &str, tool: &str, tool_input: Value) -> Value {
        let mut p = pinned(which);
        p["cwd"] = json!(self.tree());
        p["transcript_path"] = json!(self.session());
        p["tool_name"] = json!(tool);
        p["tool_input"] = tool_input;
        p
    }

    fn bash(&self, which: &str, cmd: &str) -> Value {
        self.input(which, "Bash", json!({"command": cmd}))
    }
}

// The verdict on `input` against the cap, the process's environment unread.
fn verdict(input: &Value) -> Option<Said> {
    judge(input, Path::new("/"), &none, CONTEXT_CAP_TOKENS, &no_tree)
}

// THE PINNED PAYLOADS (D8's first step): a builder's call carries `agent_id` and `agent_type` `general-purpose`, a defined agent's
// its own name, the main session's neither; the transcript path is the session's, the builder's own derived beside it.
#[test]
fn the_pinned_payloads_carry_the_fields_the_guard_reads() {
    // Asserts BUILDER_CONTEXT_CAP.builders_only.
    let (b, d, m) = (pinned("builder"), pinned("defined"), pinned("main"));
    assert_eq!(b["hook_event_name"], "PreToolUse");
    assert_eq!(b["agent_id"], AID);
    assert_eq!(b["agent_type"], "general-purpose");
    assert_eq!(d["agent_type"], "probe-check");
    assert!(m.get("agent_id").is_none() && m.get("agent_type").is_none());
    let t = b["transcript_path"].as_str().unwrap();
    // the payload's transcript is the session's
    assert!(!t.contains("subagents"));
    assert_eq!(
        own_transcript(t, AID).unwrap(),
        PathBuf::from(format!(
            "{}/subagents/agent-{AID}.jsonl",
            t.trim_end_matches(".jsonl")
        ))
    );
    assert_eq!(own_transcript("/x/sess.json", AID), None);
}

#[test]
fn the_context_is_the_last_assistant_rows_usage() {
    // Asserts BUILDER_CONTEXT_CAP.own_iteration.
    let f = Fixture::new("read", &[call(100_000), call(350_000)], None);
    let own = f.dir.join(format!("proj/sess/subagents/agent-{AID}.jsonl"));
    assert_eq!(context(&own), Some(350_000));
    // a later user row holding an Agent call's result carries the child's usage; a synthetic row of zero is no call; bad JSON skipped
    let child = json!({"type": "user", "toolUseResult": {"usage": {"input_tokens": 900_000}}, "message": {"usage": {"input_tokens": 900_000}}});
    let synthetic =
        json!({"type": "assistant", "message": {"usage": {"input_tokens": 0, "output_tokens": 0}}});
    f.transcript(AID, &[call(120_000), child, synthetic, json!("x")]);
    std::fs::write(
        &own,
        std::fs::read_to_string(&own).unwrap() + "{\"usage\" not json\n",
    )
    .unwrap();
    assert_eq!(context(&own), Some(120_000));
    // a last row longer than a read step, with no trailing newline
    let big = json!({"type": "assistant", "pad": "p".repeat(200_000), "message": {"usage": {"input_tokens": 400_000}}});
    std::fs::write(&own, format!("{}\n{big}", call(5_000))).unwrap();
    assert_eq!(context(&own), Some(400_000));
    // none at all, no file, and a call deeper than the tail
    f.transcript(AID, &[json!({"type": "user"})]);
    assert_eq!(context(&own), None);
    assert_eq!(context(&f.dir.join("nothing.jsonl")), None);
    let deep = format!(
        "{}\n{}\n",
        call(500_000),
        "x".repeat(usize::try_from(TAIL_BYTES).unwrap() + 10)
    );
    std::fs::write(&own, deep).unwrap();
    assert_eq!(context(&own), None);
    assert_eq!(usage_of(b"{\"type\": \"assistant\"}"), None);
}

// RED FIRST, the five cases: a builder past the cap refused, naming its handoff; its handoff's Write passing; a builder under the
// cap passing; the main session passing; the escape passing, a bare one refused. And a defined agent past the cap passing.
#[test]
fn a_builder_past_the_cap_is_refused_but_for_its_handoff() {
    // Asserts BUILDER_CONTEXT_CAP.cap.
    let f = Fixture::new("cap", &[call(350_000)], None);
    let handoff = f.handoffs().join(format!("{AID}.md"));
    // refused, every tool, naming the file
    for input in [
        f.bash("builder", "make quick"),
        f.input(
            "builder",
            "Edit",
            json!({"file_path": f.tree().join("x.rs")}),
        ),
        f.input("builder", "Grep", json!({"pattern": "x"})),
    ] {
        assert_eq!(
            verdict(&input),
            Some(Said::Refused {
                agent: AID.to_owned(),
                tokens: 350_000,
                handoff: handoff.clone(),
                code: false
            })
        );
    }
    // the handoff's Write, Edit and Read pass, its path recorded; another agent's handoff, or this one's name elsewhere, does not
    for tool in ["Write", "Edit", "Read"] {
        let input = f.input(
            "builder",
            tool,
            json!({"file_path": handoff, "content": "done; left"}),
        );
        assert_eq!(
            verdict(&input),
            Some(Said::Handoff(handoff.display().to_string()))
        );
    }
    let other = f.handoffs().join("a0000000000000000.md");
    let elsewhere = f.tree().join(format!("{AID}.md"));
    for file in [other, elsewhere] {
        let input = f.input(
            "builder",
            "Write",
            json!({"file_path": file, "content": "x"}),
        );
        assert!(matches!(verdict(&input), Some(Said::Refused { .. })));
    }
    // a builder under the cap, and at it, pass
    f.transcript(AID, &[call(310_000), call(250_000)]);
    assert_eq!(verdict(&f.bash("builder", "make quick")), None);
    f.transcript(AID, &[call(CONTEXT_CAP_TOKENS)]);
    assert_eq!(verdict(&f.bash("builder", "make quick")), None);
    // the main session, and a defined agent past the cap, pass without a read
    f.transcript(AID, &[call(900_000)]);
    assert_eq!(verdict(&f.bash("main", "make quick")), None);
    let mut defined = f.bash("builder", "make quick");
    defined["agent_type"] = json!("review-x");
    assert_eq!(verdict(&defined), None);
    // 470 T103: the builder's own defined agent is a builder whatever its file, held to the cap
    std::fs::write(f.tree().join(".claude/agents/builder.md"), "---\n").unwrap();
    defined["agent_type"] = json!("builder");
    assert!(matches!(verdict(&defined), Some(Said::Refused { .. })));
    // the escape, and a bare one
    assert_eq!(
        verdict(&f.bash("builder", "CONTEXT_OK=\"the landing needs it\" make land")),
        Some(Said::Escaped("the landing needs it".to_owned()))
    );
    assert!(matches!(
        verdict(&f.bash("builder", "make quick CONTEXT_OK")),
        Some(Said::NoReason(t)) if t.contains("CONTEXT_OK with no reason")
    ));
}

// A row carrying an advisor call: the top level sums the builder's own two iterations, `before` and `after` the call; the
// advisor's own iteration is in neither (451 T68, measured 2026-11-21 on 581 such rows).
fn advisor_call(before: u64, after: u64) -> Value {
    let own = |n: u64| json!({"type": "message", "input_tokens": 2, "cache_read_input_tokens": n - 1002, "cache_creation_input_tokens": 1000, "output_tokens": 50});
    json!({"type": "assistant", "message": {"id": "msg_a", "usage": {
        "input_tokens": 4, "cache_read_input_tokens": before + after - 2004, "cache_creation_input_tokens": 2000, "output_tokens": 100,
        "iterations": [own(before),
            {"type": "advisor_message", "input_tokens": 140_114, "cache_read_input_tokens": 0, "cache_creation_input_tokens": 0,
             "output_tokens": 10_489, "model": "claude-fable-5-2"},
            own(after)]}}})
}

// RED FIRST (451 T68): the cap's first refusal of the window, a builder at 149,686 and 151,198 either side of its advisor call,
// read 300,884 and was refused; it passes on its own context. One past the cap on its own last iteration is still refused at it.
#[test]
fn a_builder_just_past_an_advisor_call_is_judged_on_its_own_context() {
    // Asserts BUILDER_CONTEXT_CAP.own_iteration.
    let f = Fixture::new(
        "advisor",
        &[call(148_153), advisor_call(149_686, 151_198)],
        None,
    );
    assert_eq!(verdict(&f.bash("builder", "make quick")), None);
    f.transcript(AID, &[advisor_call(290_000, 350_000)]);
    assert_eq!(
        verdict(&f.bash("builder", "make quick")),
        Some(Said::Refused {
            agent: AID.to_owned(),
            tokens: 350_000,
            handoff: f.handoffs().join(format!("{AID}.md")),
            code: false
        })
    );
}

// A builder's brief row, its marker line `BUILDER-BRIEF <served> ...` whole and no `STOP POINT` (no code builder's).
fn marker_row(served: &str) -> Value {
    let brief = format!("BUILDER-BRIEF {served} KIND=fix JOBS=1 TREE=/pool/b1\nTHE TASK: x");
    json!({"type": "user", "message": {"role": "user", "content": brief}})
}

// 494 T59: the handoff is named for the task the builder's own brief names, the tree's start in force (T08 here) never standing in;
// a repair's brief (`main r635`), or none, names it by the agent alone.
#[test]
fn the_handoff_is_named_for_the_task_its_brief_names() {
    // Asserts BUILDER_CONTEXT_CAP.handoff_exit.
    let f = Fixture::new("task", &[call(400_000)], Some("T08"));
    f.briefed("T12", 400_000);
    let handoff = f.handoffs().join(format!("T12-{AID}.md"));
    assert!(matches!(
        verdict(&f.bash("builder", "ls")),
        Some(Said::Refused { handoff: named, .. }) if named == handoff
    ));
    let write = f.input(
        "builder",
        "Write",
        json!({"file_path": handoff, "content": "x"}),
    );
    assert!(matches!(verdict(&write), Some(Said::Handoff(_))));
    // the file the task-less name gives is this agent's too
    let bare = f.input(
        "builder",
        "Write",
        json!({"file_path": f.handoffs().join(format!("{AID}.md"))}),
    );
    assert!(matches!(verdict(&bare), Some(Said::Handoff(_))));
    // a repair's brief, and no brief at all, name none: the agent alone
    for rows in [
        vec![marker_row("main r635"), call(400_000)],
        vec![call(400_000)],
    ] {
        f.transcript(AID, &rows);
        assert!(matches!(
            verdict(&f.bash("builder", "ls")),
            Some(Said::Refused { handoff, .. }) if handoff == f.handoffs().join(format!("{AID}.md"))
        ));
    }
}

// A builder's brief: its transcript's first row, the prompt naming `names` as handoff files under `dir`.
fn brief_row(dir: &Path, files: &[&str]) -> Value {
    let ends = files.iter().fold(String::new(), |mut out, n| {
        let _ = writeln!(out, "END at a handoff, `{}`.", dir.join(n).display());
        out
    });
    json!({"type": "user", "message": {"role": "user", "content": format!("BUILDER-BRIEF 451 T12 KIND=fix\nSTOP POINT (fix): ...\n{ends}If your context passes 200k, stop with a handoff at {}.", dir.join("done-pending-T12.md").display())}})
}

// RED FIRST (451 T352): past the cap the exit takes any `.md` of the handoffs directory the builder's own brief names - a build
// half's `<task>-build.md`, a bundle's, a `done-pending-<task>.md` - and the refusal names the brief's first such file; a file there
// the brief does not name, or the brief's name in another directory, stays refused. The `<agent>.md` rule stands beside it.
#[test]
fn the_exit_takes_the_handoff_the_brief_names() {
    // Asserts BUILDER_CONTEXT_CAP.handoff_exit.
    let f = Fixture::new("briefed", &[], None);
    let dir = f.handoffs();
    f.transcript(
        AID,
        &[brief_row(&dir, &["T12-T13-build.md"]), call(350_000)],
    );
    for name in [
        "T12-T13-build.md",
        "done-pending-T12.md",
        &format!("{AID}.md"),
    ] {
        let input = f.input(
            "builder",
            "Write",
            json!({"file_path": dir.join(name), "content": "x"}),
        );
        assert!(matches!(verdict(&input), Some(Said::Handoff(_))), "{name}");
    }
    for file in [
        dir.join("T12-other.md"),
        f.tree().join("done-pending-T12.md"),
    ] {
        let input = f.input(
            "builder",
            "Write",
            json!({"file_path": file, "content": "x"}),
        );
        assert!(matches!(verdict(&input), Some(Said::Refused { .. })));
    }
    assert!(matches!(
        verdict(&f.bash("builder", "ls")),
        Some(Said::Refused { handoff, .. }) if handoff == dir.join("T12-T13-build.md")
    ));
}

// 451 T417, THE WRAP-UP BAND: from the cap to the ceiling (both edges: 300,001 and 340,000 in it, 340,001 past it) a stop point's
// steps pass and every other kind is refused naming what and the handoff; past the ceiling the cap's own refusal; the handoff, the
// escape and the permit judged before the band as before.
#[test]
fn a_builder_in_its_wrap_up_band_finishes_its_stop_point() {
    // Asserts BUILDER_CONTEXT_CAP.wrap_up_band.
    let f = Fixture::new("band", &[], None);
    let handoff = f.handoffs().join(format!("{AID}.md"));
    let review = json!({"subagent_type": "spec-fidelity", "prompt": "MODE 4: PLAN REVIEW of one task's section"});
    for tokens in [CONTEXT_CAP_TOKENS + 1, WRAP_UP_CEILING_TOKENS] {
        f.transcript(AID, &[call(tokens)]);
        for input in [
            f.bash(
                "builder",
                "cd /t && export SPECIFY_FEATURE=451-x && make decide F=451 T=T1",
            ),
            f.bash("builder", "git status --short"),
            f.input("builder", "Read", json!({"file_path": "/t/x.rs"})),
            f.input("builder", "Grep", json!({"pattern": "x"})),
            f.input("builder", "Agent", review.clone()),
            // 451 T427: an append to the handoff is the exit's file
            f.bash("builder", &format!("grep -c x a >> {}", handoff.display())),
        ] {
            assert!(matches!(verdict(&input), Some(Said::Band(_))), "{input}");
        }
        let outside = "a redirect writing /t/a.rs (in the band a redirect lands only under /tmp or in the handoff)";
        for (input, what) in [
            (f.bash("builder", "make quick"), "make quick"),
            (f.bash("builder", "grep x a > /t/a.rs"), outside),
            (
                f.input("builder", "Edit", json!({"file_path": "/t/x.rs"})),
                "an Edit of /t/x.rs",
            ),
            (
                f.input(
                    "builder",
                    "Agent",
                    json!({"subagent_type": "general-purpose", "prompt": "go"}),
                ),
                "a dispatch of `general-purpose`",
            ),
        ] {
            assert_eq!(
                verdict(&input),
                Some(Said::BandRefused {
                    agent: AID.to_owned(),
                    tokens,
                    handoff: handoff.clone(),
                    what: what.to_owned()
                })
            );
        }
        let write = f.input(
            "builder",
            "Write",
            json!({"file_path": handoff, "content": "x"}),
        );
        assert!(matches!(verdict(&write), Some(Said::Handoff(_))));
        assert!(matches!(
            verdict(&f.bash("builder", "CONTEXT_OK=\"the landing needs it\" make land")),
            Some(Said::Escaped(_))
        ));
    }
    f.transcript(AID, &[call(WRAP_UP_CEILING_TOKENS + 1)]);
    for input in [
        f.bash("builder", "make decide F=451 T=T1"),
        f.input("builder", "Agent", review),
        f.input("builder", "Read", json!({"file_path": "/t/x.rs"})),
    ] {
        assert!(matches!(verdict(&input), Some(Said::Refused { .. })));
    }
}

// The band's answers and records: a step passes recorded `wrap-up`, a refusal's text says the band, what was refused, what is
// still allowed and the handoff (451 T417).
#[test]
fn the_bands_answers_and_records() {
    // Asserts BUILDER_CONTEXT_CAP.wrap_up_band.
    l7r_base::log::quiet();
    let f = Fixture::new("band-answer", &[call(320_000)], None);
    let ask = |input: Value| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input,
        };
        answer(&e, &Session::from_input(&e.input), Path::new("/"), &none)
    };
    assert!(ask(f.bash("builder", "make claims-owed")).is_empty());
    let handoff = f.handoffs().join(format!("{AID}.md"));
    let text = band_refusal(320_000, &handoff, "make quick");
    assert_eq!(
        ask(f.bash("builder", "make quick")),
        vec![Answer::Refuse(text.clone())]
    );
    let kept = [
        "BLOCKED: this builder's context is 320000 tokens, past the cap of 300000: in its wrap-up band, up to 340000",
        "Refused: make quick.\nStill allowed:",
        "make decide, plan-delta, wait-reply, plan-verdict, claims-triage, claims-owed, task-add, task-withdraw, builder-checks, builder-done",
        "git status or git diff",
        "MODE 4: PLAN REVIEW",
        &handoff.display().to_string(),
        "for a fresh builder",
        "CONTEXT_OK=\"<reason>\"",
    ];
    let missing: Vec<&str> = kept.into_iter().filter(|k| !text.contains(k)).collect();
    assert_eq!(missing, Vec::<&str>::new(), "{text}");
}

#[test]
fn what_it_cannot_read_it_passes() {
    // Asserts BUILDER_CONTEXT_CAP.own_iteration.
    let f = Fixture::new("blind", &[call(900_000)], None);
    // an unsafe agent id, an agent type that is no plain name, a transcript path with no `.jsonl`, outside any clone
    let mut bad = f.bash("builder", "ls");
    bad["agent_id"] = json!("../x");
    assert_eq!(verdict(&bad), None);
    let mut odd = f.bash("builder", "ls");
    odd["agent_type"] = json!("../review-x");
    // a type that names no file is a builder's
    assert!(matches!(verdict(&odd), Some(Said::Refused { .. })));
    let mut path = f.bash("builder", "ls");
    path["transcript_path"] = json!(f.dir.join("proj/sess"));
    assert_eq!(verdict(&path), None);
    let mut outside = f.bash("builder", "ls");
    outside["cwd"] = json!(f.dir.join("proj"));
    assert_eq!(verdict(&outside), None);
    assert!(plain("a1-b_2") && !plain("") && !plain("a/b") && !plain(".."));
}

// 464 T104: a builder's report file, `<git common dir>/l7r-reports/<feature>-<task>.md`, is the exit's too - past the ceiling and
// in the band - so a builder near the cap still leaves the report its final message points at; a file beside it, or a report's
// name elsewhere, is not.
#[test]
fn the_report_file_passes_as_the_handoff_does() {
    // Asserts BUILDER_CONTEXT_CAP.handoff_exit.
    let reports = |f: &Fixture| f.common().join("l7r-reports");
    for tokens in [WRAP_UP_CEILING_TOKENS + 10_000, CONTEXT_CAP_TOKENS + 10_000] {
        let f = Fixture::new("report", &[call(tokens)], None);
        let report = reports(&f).join("464-T104.md");
        for tool in ["Write", "Edit", "Read"] {
            let input = f.input(
                "builder",
                tool,
                json!({"file_path": report, "content": "STATE: x"}),
            );
            assert_eq!(
                verdict(&input),
                Some(Said::Handoff(report.display().to_string()))
            );
        }
        for file in [
            reports(&f).join("464-T104.txt"),
            reports(&f).join("sub/464-T104.md"),
            f.tree().join("464-T104.md"),
        ] {
            let input = f.input(
                "builder",
                "Write",
                json!({"file_path": file, "content": "x"}),
            );
            assert!(!matches!(verdict(&input), Some(Said::Handoff(_)) | None));
        }
    }
}

#[test]
fn the_handoff_path_compares_by_its_real_directory() {
    // Asserts BUILDER_CONTEXT_CAP.handoff_exit.
    let f = Fixture::new("real", &[], None);
    std::fs::create_dir_all(f.handoffs()).unwrap();
    let dotted = f
        .common()
        .join("../.git/l7r-handoffs")
        .join(format!("x-{AID}.md"));
    assert!(is_handoff(
        &dotted.display().to_string(),
        &f.handoffs(),
        AID
    ));
    assert!(!is_handoff("/", &f.handoffs(), AID));
    // a cwd that is no directory walks up from itself as written
    assert_eq!(tree_of(Path::new("/no/such/dir")), None);
}

// The hook's own entry, the process's environment and directory read: the main session passes, a builder past the cap is refused.
#[test]
fn the_hook_entry_passes_the_main_session() {
    // Asserts BUILDER_CONTEXT_CAP.builders_only.
    l7r_base::log::quiet();
    let f = Fixture::new("entry", &[call(900_000)], None);
    let mut e = Event {
        name: "PreToolUse".to_owned(),
        input: f.bash("main", "make quick"),
    };
    assert_eq!(run(&mut e, &[super::GUARD]).code, 0);
    let mut e = Event {
        name: "PreToolUse".to_owned(),
        input: f.bash("builder", "make quick"),
    };
    assert_eq!(run(&mut e, &[super::GUARD]).code, 2);
}

// The answers, each firing written to the guard log: the refusal's text names the file, the next step and the escape.
#[test]
fn the_answers_and_their_records() {
    // Asserts BUILDER_CONTEXT_CAP.cap.
    l7r_base::log::quiet();
    let f = Fixture::new("answer", &[call(350_000)], None);
    let ask = |input: Value| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input,
        };
        answer(&e, &Session::from_input(&e.input), Path::new("/"), &none)
    };
    let handoff = f.handoffs().join(format!("{AID}.md"));
    let text = refusal(350_000, &handoff, false);
    assert_eq!(
        ask(f.bash("builder", "make quick")),
        vec![Answer::Refuse(text.clone())]
    );
    assert!(text.contains(&handoff.display().to_string()));
    assert!(text.contains("350000 tokens, past the cap of 300000"));
    assert!(
        text.contains("Stop, and reply with that path") && text.contains("CONTEXT_OK=\"<reason>\"")
    );
    // 451 T177 (message-check): the why is one clause, its figures and its feature the code's
    assert!(text.contains("Long contexts slow model calls, so the task goes on in a fresh builder:\n\n1. Write the handoff file"), "{text}");
    let kept = [
        "Stop, and reply with that path; the main session dispatches a fresh builder from it.",
        "Escape: CONTEXT_OK=\"<reason>\" (two words or more) in a Bash command",
    ];
    let missing: Vec<&str> = kept.into_iter().filter(|k| !text.contains(k)).collect();
    assert_eq!(missing, Vec::<&str>::new(), "{text}");
    let cut = ["FR-006", "700k", "The next step"]
        .iter()
        .all(|w| !text.contains(w));
    assert!(cut, "{text}");
    let write = f.input(
        "builder",
        "Write",
        json!({"file_path": handoff, "content": "x"}),
    );
    assert!(ask(write).is_empty());
    assert!(ask(f.bash("builder", "CONTEXT_OK=\"the landing needs it\" ls")).is_empty());
    assert!(matches!(
        ask(f.bash("builder", "ls CONTEXT_OK")).as_slice(),
        [Answer::Refuse(_)]
    ));
    assert!(ask(f.bash("main", "ls")).is_empty());
}

// ---- D10: a builder resumed (451 T13) ----

const DISPATCH: &str = "toolu_dispatch";

// The verdict on a `SendMessage`, its handoff path blanked (the refusal's text is tested for it).
fn sent(input: &Value) -> Option<Said> {
    match verdict(input) {
        Some(Said::Resume { agent, stale, .. }) => Some(Said::Resume {
            agent,
            stale,
            handoff: PathBuf::new(),
        }),
        other => other,
    }
}

impl Fixture {
    // The agent's meta file beside its transcript: its type, its brief's description, the Agent call that dispatched it.
    fn meta(&self, aid: &str, kind: &str, description: &str) {
        let d = self.dir.join("proj/sess/subagents");
        std::fs::create_dir_all(&d).unwrap();
        let m = json!({"agentType": kind, "isBuiltIn": kind == "general-purpose", "description": description, "toolUseId": DISPATCH});
        std::fs::write(d.join(format!("agent-{aid}.meta.json")), m.to_string()).unwrap();
    }

    // The feature's event log (451-x's, under the clone's git dir).
    fn events(&self, lines: &[Value]) {
        let d = self.common().join("l7r-events");
        std::fs::create_dir_all(&d).unwrap();
        let text: String = lines.iter().map(|r| r.to_string() + "\n").collect();
        std::fs::write(d.join("451-x.jsonl"), text).unwrap();
    }

    // The clone's task starts for 451-x, (task, utc) in order.
    fn starts(&self, rows: &[(&str, &str)]) {
        let text = rows.iter().fold(String::new(), |mut out, (t, u)| {
            let _ = writeln!(
                out,
                "{{\"feature\": \"451-x\", \"task\": \"{t}\", \"utc\": \"{u}\"}}"
            );
            out
        });
        std::fs::write(self.common().join("task-starts.jsonl"), text).unwrap();
    }

    fn tasks(&self, text: &str) {
        std::fs::write(self.tree().join("specs/451-x/tasks.md"), text).unwrap();
    }

    // The main session's `SendMessage` to `to`, with `summary`.
    fn send(&self, to: &str, summary: &str) -> Value {
        self.input(
            "main",
            "SendMessage",
            json!({"to": to, "summary": summary, "message": "go on"}),
        )
    }
}

// A resume fixture: a builder at `tokens`, dispatched at 10:05 by the Agent call `DISPATCH`, its brief's marker naming 451's `task`
// (none: no brief), 451-x's T05 and T06 open in tasks.md.
fn resumed(tag: &str, tokens: u64, task: Option<&str>) -> Fixture {
    let f = Fixture::new(tag, &[call(tokens)], Some("T05"));
    f.meta(AID, "general-purpose", "a builder");
    if let Some(t) = task {
        f.briefed(t, tokens);
    }
    f.tasks("- [ ] T05 a\n- [ ] T06 b\n");
    f.starts(&[("T05", "2026-11-20T10:00:00Z")]);
    f
}

fn agent_call() -> Value {
    json!({"ev": "PreToolUse", "tool": "Agent", "id": DISPATCH, "task": "T06", "t": "2026-11-20T10:05:00.000Z"})
}

fn end(task: &str, landed: bool, t: &str) -> Value {
    json!({"ev": "Phase", "step": "end", "landed": landed, "tasks": [task], "code": 0, "t": t})
}

fn landed(task: &str) -> Said {
    Said::Resume {
        agent: AID.to_owned(),
        stale: Stale::Landed(task.to_owned()),
        handoff: PathBuf::new(),
    }
}

// RED FIRST, D10's cases: a `SendMessage` to a builder past the cap, or to one whose task has landed since its dispatch or is ticked,
// refused; a landing refused or before the dispatch, an open task, a defined agent, passing.
mod resume;

// THE NEW LAYOUT (463 T016, plan D2): a builder's tree `<checkout>/.worktrees/b1` beside the coordinator's, each `.git` a gitdir
// FILE, the checkout's `.git` the common directory. Its handoff and its report are the common directory's, from either seat - the
// call's own tree or the session's coordinator tree - and never a path under a tree's `.git` file.
#[test]
fn a_builder_of_the_new_layout_hands_off_into_the_common_directory() {
    // Asserts BUILDER_CONTEXT_CAP.handoff_exit.
    let f = Fixture::new("layout", &[call(350_000)], None);
    let (common, coord) = (f.common(), f.tree());
    let b1 = f.checkout().join(".worktrees/b1");
    worktree(&common, &b1, "b1");
    let handoff = common.join("l7r-handoffs").join(format!("{AID}.md"));
    let report = common.join("l7r-reports/463-T016.md");
    let at = |tool: &str, ti: Value| {
        let mut input = f.input("builder", tool, ti);
        input["cwd"] = json!(b1);
        input
    };
    let seated = coord.clone();
    let coordinator = move || Some(seated.clone());
    for clone in [&no_tree as &dyn Fn() -> Option<PathBuf>, &coordinator] {
        let judged = |input: &Value| judge(input, Path::new("/"), &none, CONTEXT_CAP_TOKENS, clone);
        assert_eq!(
            judged(&at("Bash", json!({"command": "make quick"}))),
            Some(Said::Refused {
                agent: AID.to_owned(),
                tokens: 350_000,
                handoff: handoff.clone(),
                code: false
            })
        );
        for file in [&handoff, &report] {
            let input = at("Write", json!({"file_path": file, "content": "x"}));
            assert_eq!(
                judged(&input),
                Some(Said::Handoff(file.display().to_string()))
            );
        }
        let under_the_file = b1.join(".git/l7r-reports/463-T016.md");
        let input = at(
            "Write",
            json!({"file_path": under_the_file, "content": "x"}),
        );
        assert!(matches!(judged(&input), Some(Said::Refused { .. })));
    }
}

// lane-72's fix-up r112 (463 T016's resolver): a tree with no `.git` of its own is never resolved upward - its common directory is
// `event_log_hooks::common_git_dir`'s answer.
#[test]
fn a_tree_with_no_git_of_its_own_takes_the_event_log_s_common_directory() {
    // Asserts BUILDER_CONTEXT_CAP.handoff_exit.
    let d = TempDir::new("context-cap-common-of");
    let bare = d.path().join("no-git");
    std::fs::create_dir_all(&bare).unwrap();
    assert_eq!(
        super::common_of(&bare),
        l7r_base::layout::common_git_dir(&bare)
    );
}

// THE HEADLESS BUILDER (468 T92): the lane runner's fix-up builder is a top-level `claude -p` - no `agent_id`, its transcript the
// session's, its brief the first prompt after rows that carry no message - started with `L7R_LANE_AGENT`. Past the cap it is held
// as a dispatched builder is, its handoff named for its brief's task and its session id (494 T59: the tree's T08 start never stands in); in the band it finishes its stop point; its dispatch of a claims
// agent is refused. The same session without the marker (the main session), or a lane agent whose prompt holds no `BUILDER-BRIEF`
// marker (the tier-cycle agent), passes.
#[test]
fn a_headless_lane_builder_is_held_as_a_dispatched_one() {
    // Asserts BUILDER_CONTEXT_CAP.builders_only.
    const SID: &str = "9dc7a22a-f5b1-4da4-a5dd-a0d377bb604a";
    let brief = "BUILDER-BRIEF 468 T92 KIND=fixup JOBS=1 TREE=/pool/b1\nSTOP POINT (fixup): the checks\nTHE TASK: x";
    let f = Fixture::new("headless", &[], Some("T08"));
    let write = |first: &str, tokens: u64| {
        let rows = [
            json!({"type": "session-owner", "sessionId": SID}),
            json!({"type": "queue-operation", "operation": "enqueue"}),
            json!({"type": "user", "message": {"content": first}}),
            call(tokens),
        ];
        let text: String = rows.iter().map(|r| r.to_string() + "\n").collect();
        std::fs::write(f.session(), text).unwrap();
    };
    std::fs::create_dir_all(f.dir.join("proj")).unwrap();
    write(brief, 350_000);
    let lane = |k: &str| (k == "L7R_LANE_AGENT").then(|| "lane-9".to_owned());
    let at = |input: &Value, env: &dyn Fn(&str) -> Option<String>| {
        judge(input, Path::new("/"), env, CONTEXT_CAP_TOKENS, &no_tree)
    };
    let headless = |tool: &str, ti: Value| {
        let mut p = f.input("main", tool, ti);
        p["session_id"] = json!(SID);
        p
    };
    let handoff = f.handoffs().join(format!("T92-{SID}.md"));
    let quick = headless("Bash", json!({"command": "make quick"}));
    assert_eq!(
        at(&quick, &lane),
        Some(Said::Refused {
            agent: SID.to_owned(),
            tokens: 350_000,
            handoff: handoff.clone(),
            code: true
        })
    );
    let exit = headless("Write", json!({"file_path": handoff, "content": "left"}));
    assert_eq!(
        at(&exit, &lane),
        Some(Said::Handoff(handoff.display().to_string()))
    );
    // a child session (`claude -p --agent builder`, no lane marker, 500 T25) is held the same
    let child = |k: &str| (k == "CLAUDE_CODE_CHILD_SESSION").then(|| "1".to_owned());
    assert_eq!(at(&quick, &child), at(&quick, &lane));
    // not the runner's (the main session), or no marker in its first prompt (the tier-cycle agent): nothing read, nothing said
    assert_eq!(at(&quick, &none), None);
    write("Run the tier review of lane-9", 350_000);
    assert_eq!(at(&quick, &lane), None);
    // in its wrap-up band: its stop point's make target through, a source edit refused
    write(brief, CONTEXT_CAP_TOKENS + 10_000);
    assert!(matches!(
        at(
            &headless(
                "Bash",
                json!({"command": "make builder-done T=T92 F=468 MSG=x"})
            ),
            &lane
        ),
        Some(Said::Band(_))
    ));
    assert!(matches!(
        at(
            &headless("Edit", json!({"file_path": f.tree().join("x.rs")})),
            &lane
        ),
        Some(Said::BandRefused { .. })
    ));
    // under the cap: the split refuses its claims agent's dispatch
    write(brief, 100_000);
    let claims = headless(
        "Agent",
        json!({"subagent_type": "claims-triage", "prompt": "triage"}),
    );
    assert!(matches!(at(&claims, &lane), Some(Said::Split(_))));
    assert_eq!(at(&claims, &none), None);
}
