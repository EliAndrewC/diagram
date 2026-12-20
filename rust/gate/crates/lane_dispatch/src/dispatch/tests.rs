// The runner's own dispatch (468 T78): nothing started at the knob's default; at `runner` the agent started detached with the
// batch's marker, its end read as ended; and a moved line whose agent ended with no reply written again unmoved, once, which wakes.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use l7r_base::tempdir::TempDir;
use l7r_lane::lane_wake::agent::lives;
use l7r_lane::lane_wake::take_unread;
use l7r_lane::tiers::{set, By, LANE_DISPATCH};
use serde_json::json;

use super::{cache_flags, command, logged, moved, program, send, start, wake, PROGRAM, TEST};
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

// A clone at `dir`, its common directory made.
fn clone(tag: &str) -> (TempDir, PathBuf) {
    let t = TempDir::new(tag);
    let common = t.path().join(".git");
    std::fs::create_dir_all(&common).unwrap();
    (t, common)
}

// Whether `done` holds within `limit`, asked every 20 ms.
fn within(limit: Duration, done: impl Fn() -> bool) -> bool {
    let start = Instant::now();
    let mut held = done();
    while !held && start.elapsed() < limit {
        std::thread::sleep(Duration::from_millis(20));
        held = done();
    }
    held
}

const FIVE_S: Duration = Duration::from_secs(5);

#[test]
fn the_wait_gives_up_at_its_limit() {
    assert!(!within(Duration::from_millis(30), || false));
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
    let (t, common) = clone("t78-send");
    let stub = t.path().join("stub");
    l7r_gate_core::write_executable(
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
    // the program started with the batch's marker, as it says itself (its liveness is read on a scratch `/proc` by the shared crate's
    // tests: on 2026-12-02 one whole-crate run under load read the stand-in already gone, `kill` finding no process, cause not found)
    assert!(within(FIVE_S, || std::fs::read_to_string(&sent.log)
        .is_ok_and(|t| t.contains("started lane-9"))));
    let fields = sent.fields();
    assert_eq!(fields["moved"], true);
    assert_eq!(fields["pid"], sent.pid);
    let _ = std::process::Command::new("kill")
        .arg(sent.pid.to_string())
        .status();
    assert!(within(FIVE_S, || !lives(
        Path::new("/proc"),
        u64::from(sent.pid),
        "lane-9"
    )));
    // a program that cannot start: no agent, the line the session's
    let none = |k: &str| (k == PROGRAM).then(|| "/no/such/program".to_owned());
    assert_eq!(send(&common, &none, "lane-9", "p"), None);
    assert_eq!(start(&common, "lane-9", &[]), None);
}

#[test]
fn an_agent_that_ended_with_no_reply_is_written_again_unmoved_once() {
    let (t, common) = clone("t78-wake");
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

// The argv a stand-in `claude` was started with, one argument a line, once its output holds `last`.
fn argv_of(log: &Path, last: &str) -> Vec<String> {
    assert!(within(FIVE_S, || std::fs::read_to_string(log)
        .is_ok_and(|t| t.lines().any(|l| l == last))));
    let text = std::fs::read_to_string(log).unwrap();
    text.lines().map(str::to_owned).collect()
}

#[test]
fn the_tier_cycle_launch_carries_the_prompt_cache_s_flags() {
    // 470 T109: the user CLAUDE.md moved into the cached system prompt, the skills list and claude.ai connectors dropped
    let (t, common) = clone("t109-send");
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let home = t.path().join("home");
    let user = home.join(".claude/CLAUDE.md");
    std::fs::create_dir_all(user.parent().unwrap()).unwrap();
    std::fs::write(&user, "the user's rules\n").unwrap();
    let stub = t.path().join("stub");
    l7r_gate_core::write_executable(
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
    let argv = argv_of(&sent.log, "END");
    let _ = std::process::Command::new("kill")
        .arg(sent.pid.to_string())
        .status();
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

#[test]
fn the_cache_s_flags_trim_always_and_move_the_user_claude_md_only_where_it_is() {
    let trim = ["--disable-slash-commands", "--strict-mcp-config"];
    let (t, _) = clone("t109-flags");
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
    // 470 T115: no append - the user file excluded alone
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

#[test]
fn a_test_s_runner_dispatch_names_its_program_or_starts_none() {
    // 468 T158: a test at `runner` whose environment names no program started the real `claude` (468 T157's kept-carry test, twice)
    let (t, common) = clone("t158-send");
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

// 477 T02: the spawn returns before the kernel sets where the new program's environment lies, so an agent read at once read as
// ended - 203 of 400 on the old code; [`super::start_in`] waits for its marker.
#[test]
fn a_started_agent_reads_alive_at_once() {
    let (t, common) = clone("lane-dispatch-settle");
    let sleep = ["sleep".to_owned(), "5".to_owned()];
    let missed = (0..100)
        .filter(|_| {
            let s = super::start_in(&common, t.path(), "lane-1", &sleep).unwrap();
            let alive = lives(Path::new("/proc"), u64::from(s.pid), "lane-1");
            super::builder::stop(&[s.pid]);
            !alive
        })
        .count();
    assert_eq!(missed, 0);
}

// An agent that ends at once is not waited on to [`super::SETTLE`]: its end reads as ended.
#[test]
fn an_agent_that_ends_at_once_is_not_waited_on() {
    let (t, common) = clone("lane-dispatch-settle-ended");
    let begun = Instant::now();
    let s = super::start_in(&common, t.path(), "lane-1", &["true".to_owned()]).unwrap();
    let took = begun.elapsed();
    assert!(took < Duration::from_secs(1), "{took:?}");
    assert!(within(FIVE_S, || !lives(
        Path::new("/proc"),
        u64::from(s.pid),
        "lane-1"
    )));
}

// 477 T12 (f310): an agent's stderr goes to `<output>.err`, its output file holding its stdout alone, so the reap's `ran_out`
// never reads `claude -p`'s startup stderr line as its run's end.
#[test]
fn an_agents_stderr_is_kept_beside_its_output() {
    let (t, common) = clone("lane-dispatch-stderr");
    let sh = [
        "sh".to_owned(),
        "-c".to_owned(),
        "echo started >&2; echo said".to_owned(),
    ];
    let s = super::start_in(&common, t.path(), "lane-1", &sh).unwrap();
    let err = super::stderr_of(&s.log);
    assert!(within(FIVE_S, || std::fs::read_to_string(&s.log)
        .is_ok_and(|o| o == "said\n")
        && std::fs::read_to_string(&err)
            .is_ok_and(|e| e == "started\n")));
}

// 477 T513: a start that fails says why - an output file it cannot make (a name past the file system's 255 bytes, r512's), a
// program that does not start - where it read as none, the lane's line saying only that the builder did not start.
#[test]
fn a_failed_start_says_why() {
    let (t, common) = clone("lane-dispatch-start-said");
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

// 477 T586: a builder's prompt past one argument's 128 KiB limit still starts it and reaches it whole - r554's brief carried an
// 857 KB refusal and its `claude -p` failed `Argument list too long (os error 7)`, holding b2 with no builder.
#[test]
fn a_builder_s_long_prompt_starts_it_and_reaches_it_whole() {
    let (t, common) = clone("lane-dispatch-long-prompt");
    let got = t.path().join("got");
    let stand_in = t.path().join("claude");
    l7r_gate_core::write_executable(
        &stand_in,
        &format!("#!/bin/sh\nwc -c > {}\n", got.display()),
    );
    let prompt = "x".repeat(300_000);
    let cmd = super::builder::command(&stand_in.to_string_lossy());
    assert!(cmd.iter().all(|a| a.len() < 1_000), "{cmd:?}");
    let s = super::alone::start(
        &common,
        t.path(),
        "run-477-T586",
        &cmd,
        (&prompt, &super::account::Chosen::inherit()),
    )
    .unwrap();
    assert!(within(FIVE_S, || std::fs::read_to_string(&got)
        .is_ok_and(|n| n.trim() == "300000")));
    assert_eq!(
        std::fs::read_to_string(super::prompt_of(&s.log)).unwrap(),
        prompt
    );
}

// 477 T586: a prompt file that cannot be written starts nothing and says why - here its name past the file system's 255 bytes
// where the output's and the stderr's fit (`<batch>-<stamp>.log`, its stamp 18 bytes: 227 + 23 = 250, `.err` 254, `.prompt` 257).
#[test]
fn a_prompt_file_that_cannot_be_written_says_why() {
    let (t, common) = clone("lane-dispatch-prompt-unwritten");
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
