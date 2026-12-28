// The runner's own dispatch: nothing is started at the knob's default; at `runner` the agent is started detached with the batch's
// marker and its end is read. A moved line whose agent ended with no reply is written again unmoved, once, which wakes the
// session.

use std::path::Path;

use l7r_lane::lane_wake::take_unread;
use l7r_lane::tiers::{set, By, LANE_DISPATCH};
use serde_json::json;

use super::{
    cache_flags, command, logged, moved, program, send, stand, start, wake, PROGRAM, TEST,
};
use crate::log;

const BY: By = By {
    why: "the trial of 468 T78",
    who: "test",
    utc: "2026-12-02T12:00:00Z",
};

// An environment that names no knob.
pub(crate) fn no_env(_: &str) -> Option<String> {
    None
}

#[test]
fn the_command_is_the_tier_cycle_agent_headless_on_the_prompt() {
    let cmd = command("claude", "MODE review: TREE=/c BATCH=lane-1 BUNDLE=/b.md");
    assert_eq!(
        cmd,
        [
            "claude",
            "-p",
            "MODE review: TREE=/c BATCH=lane-1 BUNDLE=/b.md",
            "--agent",
            "tier-cycle",
            "--permission-mode",
            "bypassPermissions"
        ]
    );
}

#[test]
fn nothing_is_started_at_the_knob_s_default_and_the_agent_is_at_runner() {
    let (t, common) = stand::repo("t78-send");
    let stub = t.path().join("stub");
    stand::script(
        &stub,
        "#!/bin/sh\necho \"started $L7R_LANE_AGENT\"\nexec sleep 30\n",
    );
    let program = stub.to_string_lossy().into_owned();
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    assert_eq!(send(&common, &env, "lane-9", "MODE review: x"), None);
    // the owed line left as it stood, and no move logged
    let mut fields = json!({"batch": "lane-9"});
    assert_eq!(
        moved(&common, &env, "lane-9", "MODE review: x", &mut fields),
        None
    );
    assert_eq!(fields, json!({"batch": "lane-9"}));
    logged(&common, "lane-9", None, "/b.md").unwrap();
    assert!(log::read(&common).to_vec().is_empty());
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let sent = moved(&common, &env, "lane-9", "MODE review: x", &mut fields).unwrap();
    assert!(sent.log.starts_with(common.join("l7r-lane/agents")));
    // the owed line carries the agent, and the dispatch is a move of the lane's log
    assert_eq!(fields["moved"], true);
    assert_eq!(fields["pid"], sent.pid);
    logged(&common, "lane-9", Some(&sent), "/b.md").unwrap();
    let last = log::read(&common).to_vec().pop().unwrap();
    assert_eq!(last["move"], "dispatch");
    assert_eq!(last["pid"], sent.pid);
    assert_eq!(last["bundle"], "/b.md");
    // the program started with the batch's marker, as it says itself, and lives
    assert_eq!(
        std::fs::read_to_string(&sent.log).unwrap(),
        "started lane-9\n"
    );
    assert!(stand::lives(sent.pid, "lane-9"));
    let fields = sent.fields();
    assert_eq!(fields["moved"], true);
    assert_eq!(fields["pid"], sent.pid);
    // a program that cannot start: no agent, the line the session's
    let none = |k: &str| (k == PROGRAM).then(|| "/no/such/program".to_owned());
    assert_eq!(send(&common, &none, "lane-9", "p"), None);
    assert_eq!(start(&common, "lane-9", &[]), None);
}

#[test]
fn an_agent_that_ended_with_no_reply_is_written_again_unmoved_once() {
    let (t, common) = stand::repo("t78-wake");
    let proc = t.path().join("proc");
    log::append(
        &common,
        "2026-12-02T10:00:00Z",
        "batch",
        &json!({"batch": "lane-9", "changes": ["a"]}),
    )
    .unwrap();
    log::append(&common, "2026-12-02T10:01:00Z", "owed", &json!({"batch": "lane-9", "line": "lane: batch lane-9 waits - its tier review is owed", "review": "/r/lane-9.md", "moved": true, "pid": 4242, "agent_log": "/a/lane-9.log"})).unwrap();
    // the moved line wakes nothing
    assert!(take_unread(&common).is_empty());
    let made = wake(&common, "2026-12-02T10:30:00Z", &proc);
    assert_eq!(made.len(), 1);
    assert_eq!(made[0]["move"], "woke");
    assert_eq!(made[0]["agent_log"], "/a/lane-9.log");
    let lines = take_unread(&common);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].starts_with("lane: the runner's tier-cycle agent ended with no reply recorded (its output: /a/lane-9.log, its stderr /a/lane-9.log.err) - lane: batch lane-9 waits"), "{}", lines[0]);
    // the line written again holds the batch for the review as the first did, and is no longer the runner's to wake
    let again = log::read(&common).to_vec();
    let owed = again.iter().rev().find(|l| l["event"] == "owed").unwrap();
    assert_eq!(owed["review"], "/r/lane-9.md");
    assert!(owed.get("moved").is_none());
    assert!(wake(&common, "2026-12-02T10:31:00Z", &proc).is_empty());
}

// The argv a stand-in `claude` was started with, one argument a line.
fn argv_of(log: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(log).unwrap();
    text.lines().map(str::to_owned).collect()
}

// Asserts AGENT_SHARED_PROMPT_IN_FILE.unchanging_first.
#[test]
fn the_tier_cycle_launch_carries_the_prompt_cache_s_flags() {
    // the user's CLAUDE.md is moved into the cached system prompt, and the skills list and claude.ai connectors are dropped
    let (t, common) = stand::repo("t109-send");
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let home = t.path().join("home");
    let user = home.join(".claude/CLAUDE.md");
    std::fs::create_dir_all(user.parent().unwrap()).unwrap();
    std::fs::write(&user, "the user's rules\n").unwrap();
    let stub = t.path().join("stub");
    stand::script(
        &stub,
        "#!/bin/sh\nprintf '%s\\n' \"$@\" END\nexec sleep 30\n",
    );
    let program = stub.to_string_lossy().into_owned();
    let home_s = home.to_string_lossy().into_owned();
    let env = |k: &str| match k {
        PROGRAM => Some(program.clone()),
        "HOME" => Some(home_s.clone()),
        _ => None,
    };
    // the launch reads no other variable here; the fixture's own answer for one
    assert_eq!(env("L7R_UNSET"), None);
    let sent = send(&common, &env, "lane-9", "MODE review: x").unwrap();
    let argv = argv_of(&sent.log);
    let user_s = user.to_string_lossy().into_owned();
    let has = |a: &str| argv.iter().any(|x| x == a);
    let trimmed = has("--disable-slash-commands") && has("--strict-mcp-config");
    assert!(trimmed, "{argv:?}");
    let at = argv
        .iter()
        .position(|x| x == "--append-system-prompt-file")
        .unwrap();
    assert_eq!(argv[at + 1], user_s);
    let at = argv.iter().position(|x| x == "--settings").unwrap();
    let settings: serde_json::Value = serde_json::from_str(&argv[at + 1]).unwrap();
    assert_eq!(settings["claudeMdExcludes"][0], user_s.as_str());
}

// Asserts AGENT_SHARED_PROMPT_IN_FILE.unchanging_first.
#[test]
fn the_cache_s_flags_trim_always_and_move_the_user_claude_md_only_where_it_is() {
    let trim = ["--disable-slash-commands", "--strict-mcp-config"];
    let (t, _) = stand::repo("t109-flags");
    let tree = t.path();
    assert_eq!(cache_flags(None, tree, true), trim);
    let home = t.path().join("home");
    let home_s = home.to_string_lossy().into_owned();
    assert_eq!(cache_flags(Some(&home_s), tree, true), trim);
    let user = home.join(".claude/CLAUDE.md");
    std::fs::create_dir_all(user.parent().unwrap()).unwrap();
    std::fs::write(&user, "x\n").unwrap();
    let flags = cache_flags(Some(&home_s), tree, true);
    assert_eq!(flags[..2], trim);
    assert_eq!(flags[2], "--settings");
    let settings: serde_json::Value = serde_json::from_str(&flags[3]).unwrap();
    // the tree is its own main checkout here: named once
    let want = [user.clone(), tree.join("CLAUDE.md")].map(|p| p.to_string_lossy().into_owned());
    assert_eq!(settings, json!({"claudeMdExcludes": want}));
    assert_eq!(
        flags[4..],
        [
            "--append-system-prompt-file".to_owned(),
            user.to_string_lossy().into_owned()
        ]
    );
    // with no append, the user's file is excluded alone
    let bare = cache_flags(Some(&home_s), tree, false);
    assert_eq!(bare[..], flags[..4]);
    // a pool tree under the main checkout: the main checkout's own CLAUDE.md excluded too
    let pool = tree.join(".worktrees/b1");
    std::fs::create_dir_all(&pool).unwrap();
    let flags = cache_flags(Some(&home_s), &pool, true);
    let settings: serde_json::Value = serde_json::from_str(&flags[3]).unwrap();
    assert_eq!(
        settings["claudeMdExcludes"].as_array().map(Vec::len),
        Some(3)
    );
    assert_eq!(
        settings["claudeMdExcludes"][2],
        tree.join("CLAUDE.md").to_string_lossy().as_ref()
    );
}

// Catches a short agent whose cache is written for an hour, and a builder whose cache is lost in its waits, its launcher's own
// variable inherited.
// Asserts AGENT_SHARED_PROMPT_IN_FILE.cache_kept_as_needed.
#[test]
fn only_an_agent_that_waits_long_keeps_its_cache_an_hour() {
    let kept = |agent: &str| {
        let mut c = std::process::Command::new("sh");
        c.args(["-c", "echo ${FORCE_PROMPT_CACHING_5M-an hour}"])
            .env(super::SHORT_CACHE, "inherited");
        super::keep_cache(&mut c, &["--agent".to_owned(), agent.to_owned()]);
        String::from_utf8(c.output().unwrap().stdout).unwrap()
    };
    assert_eq!(["builder", "tier-cycle"].map(kept), ["an hour\n"; 2]);
    let short = ["session-desk", "pace-look", "spec-fidelity", "x"].map(kept);
    assert_eq!(short, ["1\n"; 4]);
    // and the launch itself sets it
    let (t, common) = stand::repo("s2556-start");
    let stub = t.path().join("stub");
    stand::script(&stub, "#!/bin/sh\necho \"kept $FORCE_PROMPT_CACHING_5M\"\n");
    let argv = [&stub.to_string_lossy(), "--agent", "pace-look"].map(str::to_owned);
    let sent = start(&common, "pace-look", &argv).unwrap();
    assert_eq!(argv_of(&sent.log), ["kept 1"]);
}

#[test]
fn a_test_s_runner_dispatch_names_its_program_or_starts_none() {
    // without this a test at `runner` whose environment names no program would start the real `claude`
    let (t, common) = stand::repo("t158-send");
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let none = |_: &str| None;
    assert_eq!(send(&common, &none, "lane-9", "MODE review: x"), None);
    assert!(!common.join("l7r-lane/agents").exists());
}

#[test]
fn the_program_is_the_named_one_else_claude_but_never_claude_under_a_test() {
    let named = |k: &str| (k == PROGRAM).then(|| "/stub".to_owned());
    let marked = |k: &str| (k == TEST).then(|| "1".to_owned());
    let none = |_: &str| None;
    assert_eq!(program(&named, true).as_deref(), Some("/stub"));
    assert_eq!(program(&named, false).as_deref(), Some("/stub"));
    assert_eq!(program(&none, false).as_deref(), Some("claude"));
    assert_eq!(program(&none, true), None);
    assert_eq!(program(&marked, false), None);
}

// A start that fails says why: an output file it cannot make (a name past the file system's 255 bytes), or a program that does
// not start.
#[test]
fn a_failed_start_says_why() {
    let (t, common) = stand::repo("lane-dispatch-start-said");
    let long = "x".repeat(300);
    let made = super::start_said(&common, t.path(), &long, &["true".to_owned()]).unwrap_err();
    assert!(made.starts_with("its output file "), "{made}");
    assert!(made.contains("could not be made: "), "{made}");
    let gone = super::start_said(&common, t.path(), "lane-1", &["/no/such/claude".to_owned()])
        .unwrap_err();
    let started = gone.starts_with("/no/such/claude could not start: ");
    assert!(started, "{gone}");
    assert_eq!(
        super::start_said(&common, t.path(), "lane-1", &[]).unwrap_err(),
        "no program to start"
    );
}

// A prompt file that cannot be written starts nothing and says why. Here its name is past the file system's 255 bytes where the
// output's and the stderr's fit (`<batch>-<stamp>.log`, its stamp 18 bytes: 227 + 23 = 250, `.err` 254, `.prompt` 257).
#[test]
fn a_prompt_file_that_cannot_be_written_says_why() {
    let (t, common) = stand::repo("lane-dispatch-prompt-unwritten");
    let batch = "x".repeat(227);
    let said = super::start_fed(
        &common,
        t.path(),
        &batch,
        &["true".to_owned()],
        ("P", &super::account::Chosen::inherit()),
    )
    .unwrap_err();
    assert!(said.starts_with("its prompt file "), "{said}");
    assert!(said.contains("could not be written: "), "{said}");
}

// A builder is started without the words of the `make` that its starter ran under. This test runs itself again under one,
// `PROCEDURE`; the child, which holds it, starts the stand-in builder and reads what reached it.
#[test]
fn a_word_of_the_caller_s_make_reaches_no_builder() {
    if std::env::var_os("PROCEDURE").is_none() {
        let name = "dispatch::tests::a_word_of_the_caller_s_make_reaches_no_builder";
        let (passed, said) = l7r_os::testkit::passes_in_time(name, "PROCEDURE", 60);
        assert!(passed && said.contains("1 passed"), "{said}");
        return;
    }
    let t = l7r_os::tempdir::TempDir::new("dispatch-words");
    let common = t.path().join(".git");
    let script = "echo \"[$PROCEDURE] [$L7R_LANE_AGENT]\"".to_owned();
    let sh = ["sh".to_owned(), "-c".to_owned(), script];
    let s = super::start_in(&common, t.path(), "lane-1", &sh).unwrap();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let mut read = String::new();
    while !read.ends_with('\n') && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(1));
        read = std::fs::read_to_string(&s.log).unwrap();
    }
    assert_eq!(read, "[] [lane-1]\n");
}

// the programs really started
mod e2e;
