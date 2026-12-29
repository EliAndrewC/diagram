// The queue's loop end to end over a scratch tree of the develop branch layout, its agent step a stand-in `claude` on the queue's `PATH`
// (a shell script that logs its call and does what the files in its directory name: continue, fail once or fail with words): a
// continuation, a retry, a `then` step's plan, a refusal that stops the queue, and every error that ends the queue without `ALL DONE`.
// A stall resumed to its cap and the retries run out, which run a session many times, hand in the session's run itself. No real session
// starts.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

use serde_json::{json, Value};

use super::super::tests::{checkout, ctx, executable, put, tree, unset_var, write_brief};
use super::super::watch::Times;
use super::super::{plan, Ctx};
use super::{
    dispatcher, end_gate, headless_env, ledger_rows, rows_committed, session_env, to_its_end, work,
    Run,
};
use crate::escape_log;

const STUB: &str = r#"#!/bin/sh
echo "$KARO_PAGE_SESSION|${L7R_KEY_CAP:-}|${KARO_FEATURE_DIRECTORY:-}|$KARO_DISPATCHER|${TMUX:-}|$1 $2" >> "$STUB/calls"
if [ -f "$STUB/fail-with" ]; then cat "$STUB/fail-with" >&2; exit 1; fi
case "$*" in *continue.md*) if [ -f "$STUB/fail-once" ]; then rm "$STUB/fail-once"; echo 'limit reached' >&2; exit 1; fi;; esac
if [ -f "$STUB/continue" ]; then mv "$STUB/continue" "$L7R_CONTINUE"; fi
echo '{"subtype": "success"}'
"#;

// The gate's stand-in at the queue's end: logs where it ran and its words, says one line - the rulings' answer's or the filing's.
const GATE: &str = "#!/bin/sh\necho \"$PWD $*\" >> \"$STUB/gate-calls\"\ncase $1 in record) echo 'ruled: stub';; *) echo 'file-staged: stub filed';; esac\n";

struct World {
    _d: karo_os::tempdir::TempDir,
    root: String,
    // The main checkout's git common directory, where the sessions' logs and the event log are made.
    common: PathBuf,
    stub: PathBuf,
    home: String,
}

fn world(tag: &str) -> World {
    let d = karo_gate_core::ci::fixtures::scratch(tag);
    let root = tree(&d);
    let common = Path::new(checkout(&root)).join(".git");
    let stub = std::fs::canonicalize(&*d).unwrap().join("stub");
    executable(&stub.join("bin/claude"), STUB);
    executable(&stub.join("bin/karo-gate"), GATE);
    let home = std::fs::canonicalize(&*d)
        .unwrap()
        .join("home")
        .to_string_lossy()
        .into_owned();
    World {
        _d: d,
        root,
        common,
        stub,
        home,
    }
}

fn environ(w: &World, path: &str) -> Vec<(String, String)> {
    [
        ("PATH", path.to_owned()),
        ("STUB", w.stub.to_string_lossy().into_owned()),
        ("TMUX", "/tmp/tmux-1".to_owned()),
        ("L7R_KEY_CAP", "99".to_owned()),
        ("CLAUDE_CODE_SESSION_ID", "own-sid".to_owned()),
    ]
    .map(|(k, v)| (k.to_owned(), v))
    .to_vec()
}

// No wait the loop takes is real time in a test: a stall is seen at the first millisecond's check (every check is past an `after` of
// none) and a failure's wait is capped at none, so the 9 stalls and 44 retries cost their stub runs alone, within the tenth of a second a
// test may take. The logged waits still read "0 min".
fn quick() -> Times {
    Times {
        check: 0.001,
        after: 0.0,
        returned: 60.0,
        retry_every: 0.0,
    }
}

fn stub_path(w: &World) -> String {
    format!("{}/bin:/usr/bin:/bin", w.stub.display())
}

// The run log with each session id read back as `<n>`, in the order they first appear.
fn log_of(path: &Path) -> String {
    let mut text = std::fs::read_to_string(path).unwrap();
    let ids: Vec<String> = text
        .split_whitespace()
        .filter(|w| w.len() == 36 && w.chars().filter(|c| *c == '-').count() == 4)
        .map(str::to_owned)
        .collect();
    let mut seen: Vec<String> = Vec::new();
    for id in ids {
        if !seen.contains(&id) {
            seen.push(id);
        }
    }
    for (i, id) in seen.iter().enumerate() {
        text = text.replace(id, &format!("<{i}>"));
    }
    text
}

fn queue_of(c: &Ctx, items: &[String]) -> Vec<Value> {
    let mut out = String::new();
    plan(c, "/p", items, &mut out).unwrap()
}

#[test]
fn a_queue_continues_retries_plans_and_stops_on_a_refusal() {
    let w = world("work-queue");
    let mapdir = Path::new(checkout(&w.root)).join(".tooling/session-claims");
    put(&mapdir.join("own-sid"), &w.root);
    let esc = escape_log::Env {
        var: &unset_var,
        cwd: PathBuf::from(&w.root),
        command: String::new(),
    };
    let c = ctx(&w.root, &esc);
    let a = format!("{}/specs/open/features/1-x/briefs/w.md", w.root);
    put(
        Path::new(&a),
        &write_brief(1).replace("Blocks: none", "Blocks: 449 T2"),
    );
    put(
        &Path::new(&w.root).join("b.md"),
        "<!-- page-load: kind=assertions -->\nBlocks: 451 T9\n",
    );
    put(&w.stub.join("continue"), "<!-- page-load: kind=check -->");
    put(&w.stub.join("fail-once"), "");
    executable(
        &Path::new(&w.root).join("plan.sh"),
        &format!("#!/bin/sh\nprintf '\\n  {}/b.md  \\n\\n'\n", w.root),
    );
    executable(
        &Path::new(&w.root).join("stop.sh"),
        "#!/bin/sh\necho /missing.md\n",
    );
    let items = [
        a.clone(),
        format!("then:{}/plan.sh", w.root),
        format!("then:{}/stop.sh", w.root),
    ];
    let queue = queue_of(&c, &items);
    let run = Run {
        ctx: &c,
        environ: environ(&w, &stub_path(&w)),
        home: w.home.clone(),
        proc: w.stub.join("proc"),
        times: quick(),
        gate: w.stub.join("bin/karo-gate"),
        session: &to_its_end,
    };
    let log = w.common.join("page-sessions/run-x.log");
    work(&run, queue, &log.to_string_lossy()).unwrap();
    assert_eq!(
        log_of(&log),
        "started <0> w.md\nended <0> rc=0\ncontinued <0> -> <1>\nstarted <1> continue.md\n\
         failed <1> rc=1 - waiting 0 min (reset in 15), then resuming it (limit reached)\nended <1> rc=0\n\
         planned 1 session(s) from plan.sh\nstarted <2> b.md\nended <2> rc=0\nSTOPPED /missing.md: no such brief\nruled rc=0: ruled: stub\nfiled rc=0: file-staged: stub filed\nALL DONE\n"
    );
    let calls = std::fs::read_to_string(w.stub.join("calls")).unwrap();
    let rows: Vec<Vec<&str>> = calls.lines().map(|l| l.split('|').collect()).collect();
    assert_eq!(rows.len(), 4);
    // the write session and its continuation are told the key cap, the assertions brief too; none keeps the caller's TMUX or cap
    assert_eq!(
        (rows[0][1], rows[0][2], rows[0][3], rows[0][4]),
        ("10", "specs/open/features/1-x", "own-sid", "")
    );
    assert_eq!((rows[1][1], rows[3][1]), ("10", "10"));
    assert!(
        rows[2][5].starts_with("-p Continue the work")
            && rows[1][5].starts_with("-p You are a fresh session")
    );
    let index = std::fs::read_to_string(w.common.join("page-sessions/index.txt")).unwrap();
    assert_eq!(index.lines().count(), 3);
    assert!(index.lines().next().unwrap().ends_with(&format!(" {a}")));
    // each session run to its end is one Phase line, its kind its step, its id its name
    let events = std::fs::read_dir(w.common.join("karo-events")).unwrap();
    let mut phases: Vec<(String, String, i64)> = Vec::new();
    let mut blocks: Vec<Option<String>> = Vec::new();
    for f in events.flatten() {
        for l in std::fs::read_to_string(f.path()).unwrap().lines() {
            let v: Value = serde_json::from_str(l).unwrap();
            if v["ev"] == "Phase" {
                phases.push((
                    v["src"].as_str().unwrap().to_owned(),
                    v["step"].as_str().unwrap().to_owned(),
                    v["code"].as_i64().unwrap(),
                ));
                blocks.push(v["blocks"].as_str().map(str::to_owned));
            }
        }
    }
    let want = [
        ("page-session", "write", 0),
        ("page-session", "write", 0),
        ("page-session", "check", 0),
    ]
    .map(|(a, b, c)| (a.to_owned(), b.to_owned(), c));
    assert_eq!(phases, want);
    // a brief's waiter rides on its session's Phase line, a continuation that names none carrying the session's before it
    let want = ["449 T2", "449 T2", "451 T9"].map(|b| Some(b.to_owned()));
    assert_eq!(blocks, want);
    let named = index
        .lines()
        .map(|l| l.split(' ').next().unwrap().to_owned())
        .collect::<Vec<_>>();
    assert_eq!(named.len(), 3);
}

// Catches a queue that opens with a `then:` step stopped though its start said which task waits on it.
#[test]
fn a_then_step_s_first_brief_takes_the_waiter_the_start_gave() {
    let w = world("work-then-first");
    let esc = escape_log::Env {
        var: &unset_var,
        cwd: PathBuf::from(&w.root),
        command: String::new(),
    };
    let c = ctx(&w.root, &esc);
    let root = Path::new(&w.root);
    put(&root.join("c.md"), "<!-- page-load: kind=check -->");
    executable(
        &root.join("plan.sh"),
        &format!("#!/bin/sh\necho {}/c.md\n", w.root),
    );
    let log = w.common.join("page-sessions/run-t.log");
    // it stands in any repository a session has run in
    std::fs::create_dir_all(log.parent().unwrap()).unwrap();
    for (given, said) in [
        ("507 T10", "started <0> c.md"),
        ("", "STOPPED c.md: it does not say"),
    ] {
        let mut environ = environ(&w, &stub_path(&w));
        environ.push(("L7R_PAGE_BLOCKS".to_owned(), given.to_owned()));
        let run = Run {
            ctx: &c,
            environ,
            home: w.home.clone(),
            proc: w.stub.join("proc"),
            times: quick(),
            gate: w.stub.join("bin/karo-gate"),
            session: &to_its_end,
        };
        let _ = std::fs::remove_file(&log);
        let queue = queue_of(&c, &[format!("then:{}/plan.sh", w.root)]);
        work(&run, queue, &log.to_string_lossy()).unwrap();
        assert!(log_of(&log).contains(said), "{}", log_of(&log));
    }
}

// Asserts HEADLESS_SESSION_RESUMED.stall_resumed.
// Asserts HEADLESS_SESSION_RESUMED.resumes_capped.
// Asserts HEADLESS_SESSION_RESUMED.reports_handed.
#[test]
fn a_stalled_session_is_resumed_to_its_cap_with_its_returned_reports() {
    let w = world("work-stall");
    let esc = escape_log::Env {
        var: &unset_var,
        cwd: PathBuf::from(&w.root),
        command: String::new(),
    };
    let c = ctx(&w.root, &esc);
    let b = format!("{}/c.md", w.root);
    put(
        Path::new(&b),
        "<!-- page-load: kind=check -->\nBlocks: none",
    );
    let queue = queue_of(&c, std::slice::from_ref(&b));
    let sid = queue[0]["sid"].as_str().unwrap().to_owned();
    let projects = super::super::watch::projects_dir(&w.root, &w.home);
    put(
        &Path::new(&projects).join(format!("{sid}.jsonl")),
        &format!(
            "{}\n",
            json!({"type": "queue-operation", "operation": "enqueue", "content": "<task-notification>r</task-notification>"})
        ),
    );
    // each session is a `sleep` the watch must end, named in the test's `/proc` as its `claude`; its entry goes before the next session's
    // watch starts, or that watch would find the dead one and end nothing
    let asked = std::cell::RefCell::new(Vec::new());
    let session = |cmd: &mut Command| {
        asked.borrow_mut().push(format!("{:?}", cmd.get_args()));
        let mut child = Command::new("sleep").arg("30").spawn()?;
        let entry = w.stub.join("proc").join(child.id().to_string());
        put(
            &entry.join("cmdline"),
            &format!("claude\0--session-id\0{sid}\0"),
        );
        let ended = child.wait();
        std::fs::remove_dir_all(entry)?;
        ended
    };
    let run = Run {
        ctx: &c,
        environ: environ(&w, &stub_path(&w)),
        home: w.home.clone(),
        proc: w.stub.join("proc"),
        times: quick(),
        gate: w.stub.join("bin/karo-gate"),
        session: &session,
    };
    let log = Path::new(&w.root).join("run.log");
    work(&run, queue, &log.to_string_lossy()).unwrap();
    let text = log_of(&log);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 14, "{text}");
    assert_eq!(lines[1], "stalled <0> - idle 0 min, resuming it (1 of 8)");
    assert_eq!(
        lines[9],
        "stalled <0> - idle 0 min, resumed 8 times already; moving on"
    );
    assert_eq!(lines[10], "ended <0> rc=-15");
    let asked = asked.borrow();
    assert_eq!(asked.len(), 9);
    assert!(asked[1].contains("returned.md"), "{asked:?}");
}

// Asserts HEADLESS_SESSION_RESUMED.failure_resumed.
#[test]
fn a_session_that_fails_every_time_is_resumed_until_the_retries_run_out() {
    let w = world("work-retries");
    let esc = escape_log::Env {
        var: &unset_var,
        cwd: PathBuf::from(&w.root),
        command: String::new(),
    };
    let c = ctx(&w.root, &esc);
    let b = format!("{}/c.md", w.root);
    put(
        Path::new(&b),
        "<!-- page-load: kind=check -->\nBlocks: none",
    );
    let queue = queue_of(&c, std::slice::from_ref(&b));
    // each session ends 0 and says it failed, no process started
    let said = Path::new(queue[0]["log"].as_str().unwrap()).join("result.json");
    let asked = std::cell::Cell::new(0);
    let session = |_: &mut Command| {
        asked.set(asked.get() + 1);
        put(&said, "{\"is_error\": true}\n");
        Ok(ExitStatus::default())
    };
    let run = Run {
        ctx: &c,
        environ: environ(&w, &stub_path(&w)),
        home: w.home.clone(),
        proc: w.stub.join("proc"),
        times: quick(),
        gate: w.stub.join("bin/karo-gate"),
        session: &session,
    };
    let log = Path::new(&w.root).join("run.log");
    work(&run, queue, &log.to_string_lossy()).unwrap();
    let text = log_of(&log);
    assert_eq!(
        text.matches("failed <0> rc=0 - waiting 0 min (reset in 15)")
            .count(),
        1
    );
    assert_eq!(text.matches(" - waiting 0 min ").count(), 44);
    assert_eq!(asked.get(), 45);
    assert!(text.ends_with(
        "ended <0> rc=0\nruled rc=0: ruled: stub\nfiled rc=0: file-staged: stub filed\nALL DONE\n"
    ));
}

// A usage limit whose reset is days away (the weekly limit) stops the queue at its first failure, naming the reset, and resumes nothing:
// each resume would fail as the first did.
// Asserts HEADLESS_SESSION_RESUMED.far_reset_stops.
#[test]
fn a_reset_past_the_bound_stops_the_queue_naming_it() {
    let w = world("work-weekly");
    let esc = escape_log::Env {
        var: &unset_var,
        cwd: PathBuf::from(&w.root),
        command: String::new(),
    };
    let c = ctx(&w.root, &esc);
    let (b, d) = (format!("{}/c.md", w.root), format!("{}/d.md", w.root));
    put(
        Path::new(&b),
        "<!-- page-load: kind=check -->\nBlocks: none",
    );
    put(
        Path::new(&d),
        "<!-- page-load: kind=check -->\nBlocks: none",
    );
    #[allow(
        clippy::cast_sign_loss,
        clippy::cast_possible_truncation,
        reason = "now, in whole seconds"
    )]
    let (_, mo, day, _, _, _) = karo_os::log::civil(super::super::watch::now() as u64 + 3 * 86_400);
    let month = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ][mo as usize - 1];
    let reset = format!("resets {month} {day}, 10pm (America/New_York)");
    put(
        &w.stub.join("fail-with"),
        &format!("You've hit your weekly limit \u{b7} {reset}\n"),
    );
    let queue = queue_of(&c, &[b, d]);
    let run = Run {
        ctx: &c,
        environ: environ(&w, &stub_path(&w)),
        home: w.home.clone(),
        proc: w.stub.join("proc"),
        times: quick(),
        gate: w.stub.join("bin/karo-gate"),
        session: &to_its_end,
    };
    let log = Path::new(&w.root).join("run.log");
    work(&run, queue, &log.to_string_lossy()).unwrap();
    let text = log_of(&log);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 7, "{text}");
    assert_eq!(lines[0], "started <0> c.md");
    let (head, stop) = (
        format!("failed <0> rc=1 - the usage limit {reset}, about "),
        format!("STOPPED the usage limit {reset}, about "),
    );
    let failed_ok = lines[1].starts_with(&head)
        && lines[1].ends_with(" h away, past the 6 h bound: not resuming it");
    assert!(failed_ok, "{text}");
    assert_eq!(lines[2], "ended <0> rc=1");
    let stopped_ok = lines[3].starts_with(&stop);
    assert!(stopped_ok, "{text}");
    assert_eq!(
        (lines[4], lines[5], lines[6]),
        (
            "ruled rc=0: ruled: stub",
            "filed rc=0: file-staged: stub filed",
            "ALL DONE"
        )
    );
    // one call: the session was not resumed, and the queue's next brief never started
    let calls = std::fs::read_to_string(w.stub.join("calls")).unwrap();
    assert_eq!(calls.lines().count(), 1);
}

#[test]
fn a_raise_ends_the_queue_without_all_done() {
    let w = world("work-raise");
    let esc = escape_log::Env {
        var: &unset_var,
        cwd: PathBuf::from(&w.root),
        command: String::new(),
    };
    let c = ctx(&w.root, &esc);
    let root = Path::new(&w.root);
    let b = format!("{}/c.md", w.root);
    put(
        Path::new(&b),
        "<!-- page-load: kind=check -->\nBlocks: none",
    );
    let run_with = |path: &str| Run {
        ctx: &c,
        environ: environ(&w, path),
        home: w.home.clone(),
        proc: w.stub.join("proc"),
        times: quick(),
        gate: w.stub.join("bin/karo-gate"),
        session: &to_its_end,
    };
    let run = run_with(&stub_path(&w));
    let log = root.join("run.log");
    let at = log.to_string_lossy().into_owned();
    let then = |script: &str| vec![json!({"then": script})];
    put(&root.join("plain.sh"), "#!/bin/sh\n");
    assert!(work(&run, then(&format!("{}/plain.sh", w.root)), &at).is_err());
    executable(&root.join("bytes.sh"), "#!/bin/sh\nprintf '\\377\\n'\n");
    // what `work` said, shown where it is not the decode error
    let said = work(&run, then(&format!("{}/bytes.sh", w.root)), &at).unwrap_err();
    assert!(said.starts_with("UnicodeDecodeError"), "{said}");
    put(&root.join("raise.md"), "## Your items\n- \n");
    executable(
        &root.join("raise.sh"),
        &format!("#!/bin/sh\necho {}/raise.md\n", w.root),
    );
    assert!(work(&run, then(&format!("{}/raise.sh", w.root)), &at)
        .unwrap_err()
        .starts_with("IndexError"));
    assert!(!std::fs::read_to_string(&log).unwrap().contains("ALL DONE"));
    // no `claude` on the queue's PATH; the index a directory; a run log that takes no write
    assert!(work(
        &run_with("/nowhere"),
        queue_of(&c, std::slice::from_ref(&b)),
        &at
    )
    .is_err());
    let _ = std::fs::remove_file(w.common.join("page-sessions/index.txt"));
    std::fs::create_dir_all(w.common.join("page-sessions/index.txt")).unwrap();
    assert!(work(&run, queue_of(&c, std::slice::from_ref(&b)), &at).is_err());
    std::fs::remove_dir(w.common.join("page-sessions/index.txt")).unwrap();
    std::os::unix::fs::symlink("/dev/full", w.common.join("page-sessions/index.txt")).unwrap();
    assert!(work(&run, queue_of(&c, std::slice::from_ref(&b)), &at)
        .unwrap_err()
        .contains("index.txt"));
    std::fs::remove_file(w.common.join("page-sessions/index.txt")).unwrap();
    assert!(
        work(&run, queue_of(&c, std::slice::from_ref(&b)), "/dev/full")
            .unwrap_err()
            .starts_with("the run log")
    );
    assert!(work(&run, Vec::new(), "/no/such/dir/run.log").is_err());
    // a continuation over the cap stops the queue; one the count raises on ends it
    put(&w.stub.join("continue"), &write_brief(5));
    work(&run, queue_of(&c, std::slice::from_ref(&b)), &at).unwrap();
    assert!(std::fs::read_to_string(&log)
        .unwrap()
        .contains("STOPPED continue.md: it assigns 5 questions"));
    put(&w.stub.join("continue"), "## Your items\n- \n");
    assert!(work(&run, queue_of(&c, std::slice::from_ref(&b)), &at)
        .unwrap_err()
        .starts_with("IndexError"));
}

#[test]
fn the_dispatcher_and_each_session_s_environment() {
    let d = karo_gate_core::ci::fixtures::scratch("work-dispatcher");
    let root = tree(&d);
    // the pages tree is `<checkout>/.worktrees/<role>`, and the claim map stays the checkout's `.tooling/session-claims`, where the
    // guard's `Session::clone_dir` reads it
    let mapdir = Path::new(checkout(&root)).join(".tooling/session-claims");
    put(&mapdir.join("old"), &format!("{root}\n"));
    std::thread::sleep(std::time::Duration::from_millis(20));
    put(&mapdir.join(".newer"), &root);
    put(&mapdir.join("elsewhere"), "/other");
    std::fs::create_dir_all(mapdir.join("a-dir")).unwrap();
    assert_eq!(dispatcher(&root, ""), ".newer");
    assert_eq!(dispatcher(&format!("{root}/"), "old"), "old");
    assert_eq!(dispatcher(&root, "elsewhere"), ".newer");
    // a claim written before the map moved (503 T53) counts while the session has written none since
    let before = Path::new(checkout(&root)).join(".clones/.session-clones");
    put(&before.join("alive"), &root);
    put(&before.join("elsewhere"), &root);
    assert_eq!(dispatcher(&root, "alive"), "alive");
    assert_ne!(dispatcher(&root, "elsewhere"), "elsewhere");
    // a path in no repository has no claim map
    assert_eq!(dispatcher("/no/clones/here", "x"), "");
    let parent = [("TMUX", "t"), ("TMUX_PANE", "%1"), ("A", "1")]
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .to_vec();
    let env = headless_env(&parent, "disp");
    assert_eq!(
        env,
        BTreeMap::from([
            ("A".to_owned(), "1".to_owned()),
            ("KARO_DISPATCHER".to_owned(), "disp".to_owned())
        ])
    );
    let s = session_env(
        &env,
        &json!({"sid": "s", "log": "/l", "brief": "", "write": false, "blocks": "451 T9"}),
        "/",
    );
    // its own waiter, for the prompts it writes
    assert_eq!(s["L7R_PAGE_BLOCKS"], "451 T9");
    assert_eq!(
        s.get("L7R_CONTINUE").map(String::as_str),
        Some("/l/continue.md")
    );
    assert!(!s.contains_key("L7R_KEY_CAP") && !s.contains_key("KARO_FEATURE_DIRECTORY"));
}

#[test]
fn the_ledger_rows_are_owed_only_where_the_root_has_its_gate() {
    let d = karo_gate_core::ci::fixtures::scratch("work-ledger");
    let root = tree(&d);
    let esc = escape_log::Env {
        var: &unset_var,
        cwd: PathBuf::from(&root),
        command: String::new(),
    };
    let c = ctx(&root, &esc);
    let run = Run {
        ctx: &c,
        environ: vec![("KARO_CACHE_OFF".to_owned(), "1".to_owned())],
        home: root.clone(),
        proc: PathBuf::from("/proc"),
        times: quick(),
        gate: PathBuf::from("/bin/true"),
        session: &to_its_end,
    };
    ledger_rows(
        &run,
        &json!({"sid": "s", "brief": format!("{root}/specs/open/features/1-x/b.md")}),
    );
    assert!(!Path::new(&root)
        .join(".tooling/logs/review-ledger")
        .exists());
    put(&Path::new(&root).join("scripts/gates/karo-gate.sh"), "");
    for brief in [
        format!("{root}/specs/open/features/1-x/b.md"),
        "specs/open/features/2-y/b.md".to_owned(),
        "b.md".to_owned(),
    ] {
        ledger_rows(&run, &json!({"sid": "s", "brief": brief}));
    }
    // a root with its gate but no repository above it has no passes' log, so no row is written
    let bare = std::fs::canonicalize(&*d).unwrap().join("bare");
    put(&bare.join("scripts/gates/karo-gate.sh"), "");
    let bare = bare.to_string_lossy().into_owned();
    let c = ctx(&bare, &esc);
    let run = Run { ctx: &c, ..run };
    ledger_rows(&run, &json!({"sid": "s", "brief": "b.md"}));
    assert!(!Path::new(&bare)
        .join(".tooling/logs/review-ledger")
        .exists());
}

// Catches a tree filed and still counted as unfiled, for the ledger's rows written into it after its session's last commit.
#[test]
fn the_ledger_s_rows_are_committed_and_nothing_else_is() {
    let d = karo_gate_core::ci::fixtures::scratch("work-rows");
    let root = std::fs::canonicalize(&*d).unwrap();
    let git = |args: &[&str]| {
        let out = Command::new("git").arg("-C").arg(&root).args(args).output();
        String::from_utf8(out.unwrap().stdout).unwrap()
    };
    git(&["init", "-q"]);
    git(&["config", "user.name", "t"]);
    git(&["config", "user.email", "t@t"]);
    put(&root.join("page.html"), "one");
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "a page"]);
    let at = root.to_string_lossy().into_owned();
    let esc = escape_log::Env {
        var: &unset_var,
        cwd: root.clone(),
        command: String::new(),
    };
    let c = ctx(&at, &esc);
    let run = Run {
        ctx: &c,
        environ: vec![("PATH".to_owned(), "/usr/bin:/bin".to_owned())],
        home: at.clone(),
        proc: PathBuf::from("/proc"),
        times: quick(),
        gate: PathBuf::from("/bin/true"),
        session: &to_its_end,
    };
    // no rows: no commit
    rows_committed(&run);
    assert_eq!(git(&["rev-list", "--count", "HEAD"]), "1\n");
    // rows in a file made for them, beside a page left changed
    put(
        &root.join(".tooling/logs/review-ledger/2026-12.md"),
        "| a |",
    );
    put(&root.join("page.html"), "two");
    rows_committed(&run);
    assert_eq!(git(&["status", "--porcelain"]), " M page.html\n");
    assert_eq!(git(&["rev-list", "--count", "HEAD"]), "2\n");
}

// The queue's end files its tree onto `staging` - the gate's `land --file-own` run in the tree once the last session has ended, before
// `ALL DONE`, its words on one line of the run log - so a queue's commits never sit in the pages tree alone. A filing that fails, or a
// gate that cannot start, is said and the queue still ends.
// Asserts RECORD_CHECKS_OWED_BY_WORDS.accepted_round_answers.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.queue_files_at_end.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.current_build_at_end.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.outcome_in_last_line.
#[test]
fn the_queue_s_end_files_its_tree_and_says_how_it_went() {
    let w = world("work-file-pages");
    let esc = escape_log::Env {
        var: &unset_var,
        cwd: PathBuf::from(&w.root),
        command: String::new(),
    };
    let c = ctx(&w.root, &esc);
    let b = format!("{}/c.md", w.root);
    put(
        Path::new(&b),
        "<!-- page-load: kind=check -->\nBlocks: none",
    );
    let run = Run {
        ctx: &c,
        environ: environ(&w, &stub_path(&w)),
        home: w.home.clone(),
        proc: w.stub.join("proc"),
        times: quick(),
        gate: w.stub.join("bin/karo-gate"),
        session: &to_its_end,
    };
    let log = Path::new(&w.root).join("run.log");
    let at = log.to_string_lossy().into_owned();
    work(&run, queue_of(&c, std::slice::from_ref(&b)), &at).unwrap();
    let calls = std::fs::read_to_string(w.stub.join("gate-calls")).unwrap();
    let here = std::fs::canonicalize(&w.root).unwrap();
    let (first, second) = calls.split_once('\n').unwrap();
    let ruled_call = format!(
        "{} record record-owed --root {} --ruled-since ",
        here.display(),
        w.root
    );
    assert!(first.starts_with(&ruled_call), "{calls}");
    assert_eq!(second, format!("{} land --file-own\n", here.display()));
    assert!(log_of(&log).ends_with(
        "ended <0> rc=0\nruled rc=0: ruled: stub\nfiled rc=0: file-staged: stub filed\nALL DONE\n"
    ));
    // a refusal's words, both streams, on the one line
    let refusing = w.stub.join("refusing");
    executable(
        &refusing,
        "#!/bin/sh\necho 'file-staged: STOPPED - one'\necho 'file-staged: refused - two' >&2\nexit 2\n",
    );
    let run = Run {
        gate: refusing,
        ..run
    };
    std::fs::remove_file(&log).unwrap();
    work(&run, Vec::new(), &at).unwrap();
    assert_eq!(
        std::fs::read_to_string(&log).unwrap(),
        "ruled rc=2: file-staged: STOPPED - one | file-staged: refused - two\nfiled rc=2: file-staged: STOPPED - one | file-staged: refused - two\nALL DONE - NOT FILED: filed rc=2: file-staged: STOPPED - one | file-staged: refused - two\n"
    );
    // both steps ask for the tools' build that stands now, never the one the runner's start named; a long refusal is cut in the last line
    let asked = w.stub.join("asked");
    executable(
        &asked,
        "#!/bin/sh\necho \"$1 tools=$KARO_GATE_TOOLS fresh=${KARO_GATE_FRESH:-none}\"\n[ $1 = record ] || { printf '%0300d' 0; exit 1; }\n",
    );
    let mut environ = run.environ.clone();
    environ.push((
        "KARO_GATE_FRESH".to_owned(),
        "/t/good.1/karo-gate".to_owned(),
    ));
    let run = Run {
        gate: asked,
        environ,
        ..run
    };
    std::fs::remove_file(&log).unwrap();
    work(&run, Vec::new(), &at).unwrap();
    let text = std::fs::read_to_string(&log).unwrap();
    let filed = format!("filed rc=1: land tools=1 fresh=none | {}", "0".repeat(300));
    assert_eq!(
        text,
        format!(
            "ruled rc=0: record tools=1 fresh=none\n{filed}\nALL DONE - NOT FILED: {}\n",
            &filed[..200]
        )
    );
    let run = Run {
        gate: PathBuf::from("/no/such/karo-gate"),
        ..run
    };
    std::fs::remove_file(&log).unwrap();
    work(&run, Vec::new(), &at).unwrap();
    let text = std::fs::read_to_string(&log).unwrap();
    let unrun = text.starts_with("ruled: not run - /no/such/karo-gate: ")
        && text.contains("\nfiled: not run - /no/such/karo-gate: ");
    assert!(unrun, "{text}");
    let last = text.lines().last().unwrap_or_default();
    let named = last.starts_with("ALL DONE - NOT FILED: filed: not run - /no/such/karo-gate: ");
    assert!(named, "{text}");
}

// A queue that cited a source and holds no copy of it says so in its last line, asked of the commit it started on and before the filing;
// the filing runs all the same, and one that fails too is said after it.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.outcome_in_last_line.
#[test]
fn the_queue_s_end_names_the_sources_it_holds_no_copy_of() {
    let w = world("work-no-copy");
    let esc = escape_log::Env {
        var: &unset_var,
        cwd: PathBuf::from(&w.root),
        command: String::new(),
    };
    let c = ctx(&w.root, &esc);
    // git is the stub's too: the tree stands on one commit
    executable(&w.stub.join("bin/git"), "#!/bin/sh\necho abc123\n");
    let gate = w.stub.join("no-copy");
    executable(
        &gate,
        "#!/bin/sh\necho \"$*\" >> \"$STUB/gate-calls\"\ncase \"$*\" in *\" unheld \"*) echo 'archive: https://e.org/x has no copy'; exit 1;; *file-own*) [ ! -e \"$STUB/refuse\" ] || { echo stopped; exit 2; };; esac\n",
    );
    let run = Run {
        ctx: &c,
        environ: environ(&w, &stub_path(&w)),
        home: w.home.clone(),
        proc: w.stub.join("proc"),
        times: quick(),
        gate,
        session: &to_its_end,
    };
    let log = Path::new(&w.root).join("run.log");
    let at = log.to_string_lossy().into_owned();
    work(&run, Vec::new(), &at).unwrap();
    let said = "unheld rc=1: archive: https://e.org/x has no copy";
    assert_eq!(
        std::fs::read_to_string(&log).unwrap(),
        format!("ruled rc=0\n{said}\nfiled rc=0\nALL DONE - NOT ARCHIVED: {said}\n")
    );
    let calls = std::fs::read_to_string(w.stub.join("gate-calls")).unwrap();
    assert!(calls.ends_with("record archive unheld --since abc123\nland --file-own\n"));
    put(&w.stub.join("refuse"), "");
    std::fs::remove_file(&log).unwrap();
    work(&run, Vec::new(), &at).unwrap();
    let last = format!("ALL DONE - NOT ARCHIVED: {said}; NOT FILED: filed rc=2: stopped\n");
    assert!(std::fs::read_to_string(&log).unwrap().ends_with(&last));
}

// The end of a queue hours long must not run the binary its runner started on, a kept build removed or old by then: whichever program
// of the gate that is, its tree's launcher is run in its place. A stand-in is itself.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.current_build_at_end.
#[test]
fn the_queue_s_end_runs_its_tree_s_launcher_for_any_gate_program() {
    let launcher = Path::new("/r/pages9/scripts/gates/karo-gate.sh");
    for exe in [
        "/h/l7r-tools/good.0a1b/karo-gate",
        "/t/tool/karo-gate-rest",
        "/t/tool/karo-gate (deleted)",
    ] {
        let got = end_gate(Path::new(exe), "/r/pages9");
        assert_eq!(got, launcher, "{exe}");
    }
    assert_eq!(
        end_gate(Path::new("/bin/true"), "/r/pages9"),
        Path::new("/bin/true")
    );
}

// The runner marks its queue running in its tree's own git directory (`page-queue.running`: its pid and run log) from its start to its
// end - a session sees the mark, and the gate's filing at the end sees it too, told by `L7R_PAGE_QUEUE_END` that the filing is the
// queue's own - and the mark is gone once the queue has ended, so `make file-pages` refuses a hand run under a running queue and lets one
// through after it.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.running_queue_held.
#[test]
fn the_queue_is_marked_running_from_its_start_to_its_end() {
    let w = world("work-running");
    let mark = karo_text::layout::own_git_dir(Path::new(&w.root)).join("page-queue.running");
    let seen = |what: &str| {
        format!(
            "cat \"{}\" >> \"$STUB/{what}\" 2>/dev/null || echo none >> \"$STUB/{what}\"\n",
            mark.display()
        )
    };
    executable(
        &w.stub.join("bin/claude"),
        &format!(
            "#!/bin/sh\n{}echo '{{\"subtype\": \"success\"}}'\n",
            seen("in-session")
        ),
    );
    executable(
        &w.stub.join("bin/karo-gate"),
        &format!(
            "#!/bin/sh\n{}echo \"$L7R_PAGE_QUEUE_END\" > \"$STUB/end\"\n",
            seen("at-end")
        ),
    );
    let esc = escape_log::Env {
        var: &unset_var,
        cwd: PathBuf::from(&w.root),
        command: String::new(),
    };
    let c = ctx(&w.root, &esc);
    let b = format!("{}/c.md", w.root);
    put(
        Path::new(&b),
        "<!-- page-load: kind=check -->\nBlocks: none",
    );
    let run = Run {
        ctx: &c,
        environ: environ(&w, &stub_path(&w)),
        home: w.home.clone(),
        proc: w.stub.join("proc"),
        times: quick(),
        gate: w.stub.join("bin/karo-gate"),
        session: &to_its_end,
    };
    let at = Path::new(&w.root)
        .join("run.log")
        .to_string_lossy()
        .into_owned();
    work(&run, queue_of(&c, std::slice::from_ref(&b)), &at).unwrap();
    let held = format!("{} {at}\n", std::process::id());
    let read = |n: &str| std::fs::read_to_string(w.stub.join(n)).unwrap();
    assert_eq!(read("in-session"), held);
    // the rulings' answer and the filing both run under the mark
    assert_eq!(read("at-end"), held.repeat(2));
    assert_eq!(read("end"), format!("{}\n", std::process::id()));
    assert!(!mark.exists());
    // a queue that raises (a `then` step that cannot run) takes its mark down too
    assert!(work(&run, vec![json!({"then": "/no/such/step"})], &at).is_err());
    assert!(!mark.exists());
}

// Catches a queue that starts its next page after research was put off, one that leaves its page half done, and one begun under the
// deferral that is stopped by it.
// Asserts RESEARCH_WAITS_ON_SWITCH.work_ends_at_its_page.
#[test]
fn a_queue_ends_its_page_and_starts_no_other_once_research_is_put_off() {
    for (tag, later, documents) in [
        ("work-put-off", true, false),
        ("work-let-through", false, false),
        ("work-documentation", true, true),
    ] {
        let w = world(tag);
        let esc = escape_log::Env {
            var: &unset_var,
            cwd: PathBuf::from(&w.root),
            command: String::new(),
        };
        let c = ctx(&w.root, &esc);
        let (a, b) = (format!("{}/a.md", w.root), format!("{}/b.md", w.root));
        for brief in [&a, &b] {
            put(
                Path::new(brief),
                "<!-- page-load: kind=check -->\nBlocks: none",
            );
        }
        put(&w.stub.join("continue"), "<!-- page-load: kind=check -->");
        let queue = queue_of(&c, &[a, b]);
        let home = karo_text::layout::Layout::from_common(&w.common).switch_home();
        let utc = if later {
            "2999-01-01T00:00:00Z"
        } else {
            "2026-12-25T19:17:29Z"
        };
        let thrown =
            serde_json::json!({"research": {"state": "deferred", "why": "tokens", "utc": utc}});
        // thrown while the first session runs, or before the queue's start
        let throw = || karo_os::testkit::knobs::write(&home, &thrown.to_string());
        if !later {
            throw();
        }
        let mut own = environ(&w, &stub_path(&w));
        if documents {
            own.push(("L7R_PAGE_WORK".to_owned(), "documentation".to_owned()));
        }
        let stops = later && !documents;
        let session = |cmd: &mut Command| {
            throw();
            to_its_end(cmd)
        };
        let run = Run {
            ctx: &c,
            environ: own,
            home: w.home.clone(),
            proc: w.stub.join("proc"),
            times: quick(),
            gate: w.stub.join("bin/karo-gate"),
            session: &session,
        };
        let log = Path::new(&w.root).join("run.log");
        work(&run, queue, &log.to_string_lossy()).unwrap();
        let text = log_of(&log);
        assert!(text.contains("started <1> continue.md"), "{text}");
        assert_eq!(text.contains(" b.md\n"), !stops, "{text}");
        let stop = "STOPPED research put off since 2999-01-01T00:00:00Z (tokens): the page at hand is ended";
        assert_eq!(text.contains(stop), stops, "{text}");
        assert!(text.contains("filed rc=0"), "{text}");
    }
}

// Catches a stopped queue whose session is resumed as a failed one, at once or out of its wait, one that starts its next brief, and one
// that leaves its log with no reason or its tree unfiled.
// Asserts PAGES_TREE_FILED_AT_QUEUE_END.stopped_by_command.
#[test]
fn a_queue_asked_to_stop_resumes_nothing_and_ends_with_its_reason() {
    // asked as the session runs, in the wait after its failure, and before the queue's first session
    for (tag, during, sessions) in [
        ("work-stop", true, 1),
        ("work-stop-wait", false, 1),
        ("work-stop-first", false, 0),
    ] {
        let w = world(tag);
        let esc = escape_log::Env {
            var: &unset_var,
            cwd: PathBuf::from(&w.root),
            command: String::new(),
        };
        let c = ctx(&w.root, &esc);
        let (a, b) = (format!("{}/a.md", w.root), format!("{}/b.md", w.root));
        for brief in [&a, &b] {
            put(
                Path::new(brief),
                "<!-- page-load: kind=check -->\nBlocks: none",
            );
        }
        let queue = queue_of(&c, &[a, b]);
        let log = Path::new(&w.root).join("run.log");
        let at = log.to_string_lossy().into_owned();
        let ask = || {
            karo_maps_shared::page_queue::ask_stop(Path::new(&w.root), &at, "by x: a tenth")
                .unwrap()
        };
        if sessions == 0 {
            ask();
        }
        let ran = std::cell::Cell::new(0);
        let session = |_: &mut Command| {
            ran.set(ran.get() + 1);
            if during {
                ask();
            }
            Command::new("false").status()
        };
        let mut times = quick();
        times.after = 60.0;
        times.retry_every = 60.0;
        let run = Run {
            ctx: &c,
            environ: environ(&w, &stub_path(&w)),
            home: w.home.clone(),
            proc: w.stub.join("proc"),
            times,
            gate: w.stub.join("bin/karo-gate"),
            session: &session,
        };
        std::thread::scope(|s| {
            if !during && sessions == 1 {
                s.spawn(|| {
                    while !std::fs::read_to_string(&at).is_ok_and(|t| t.contains("waiting")) {
                        std::thread::sleep(std::time::Duration::from_millis(1));
                    }
                    ask();
                });
            }
            work(&run, queue, &at).unwrap();
        });
        let text = log_of(&log);
        assert_eq!(ran.get(), sessions, "{text}");
        let said = text.lines().any(|l| l == "STOPPED by x: a tenth");
        assert!(said, "{text}");
        assert!(!text.contains(" b.md"), "{text}");
        let last = text.lines().last().unwrap();
        assert!(last.starts_with("ALL DONE"), "{text}");
        let filed = std::fs::read_to_string(w.stub.join("gate-calls")).unwrap();
        assert!(filed.contains("--file-own"), "{filed}");
    }
}

// Catches a queue in a project with no launcher of its own that ends unfiled.
// Asserts HOOK_AND_GUARD_BRANCH.running_build_named.
#[test]
fn the_queue_s_end_runs_the_running_build_s_launcher_where_the_tree_has_none() {
    let d = karo_gate_core::ci::fixtures::scratch("work-kept");
    put(&d.join("tree/scripts/gates/karo-gate.sh"), "");
    karo_os::testkit::tools_elsewhere(&d.join("tree"), &d.join("kept"));
    let got = end_gate(
        Path::new("/t/tool/karo-gate-rest"),
        &d.join("tree").to_string_lossy(),
    );
    assert_eq!(got, d.join("kept/scripts/gates/karo-gate.sh"));
}
