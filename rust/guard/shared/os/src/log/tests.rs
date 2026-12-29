use std::time::{Duration, UNIX_EPOCH};

use serde_json::{json, Value};

use super::{
    a_test_log, civil, dir_from, fire, python_surrogates, surrogate_escaped, write_at, write_entry,
    Entry,
};

// Asserts GUARD_FIRINGS_LOGGED.audit_fields.
// Asserts GUARD_FIRINGS_LOGGED.one_file_each.
#[test]
fn a_firing_is_one_file_with_todays_fields() {
    let d = crate::tempdir::TempDir::new("guard-log");
    let input = json!({"session_id": "sid", "cwd": "/c", "tool_name": "Bash", "transcript_path": "/t", "tool_input": {"command": "ls"}});
    let e = Entry {
        guard: "make-only",
        event: "blocked",
        detail: &"x".repeat(250),
        rule: "r",
        context: Some(json!({"why": 1})),
        input: &input,
        session_name: "",
    };
    let at = UNIX_EPOCH + Duration::from_micros(1_794_112_496_123_456);
    let p = write_at(&d, &e, at).unwrap();
    assert!(p
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("20261108T043456123456-"));
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap();
    assert_eq!(v["utc"], "2026-11-08T04:34:56Z");
    assert_eq!(
        (
            v["rule"].as_str(),
            v["session_name"].as_str(),
            v["command"].as_str()
        ),
        (Some("r"), Some("sid"), Some("ls"))
    );
    assert_eq!(v["detail"].as_str().unwrap().len(), 200);
    let bare = json!({});
    let e2 = Entry {
        guard: "g",
        event: "escaped",
        detail: "",
        rule: "r",
        context: None,
        input: &bare,
        session_name: "named",
    };
    let v2: Value =
        serde_json::from_str(&std::fs::read_to_string(write_at(&d, &e2, at).unwrap()).unwrap())
            .unwrap();
    assert_eq!(
        (
            v2["session"].as_str(),
            v2["session_name"].as_str(),
            v2["context"].clone()
        ),
        (Some("unknown"), Some("named"), Value::Null)
    );
    std::fs::write(d.join("a-file"), "").unwrap();
    assert!(write_at(&d.join("a-file"), &e2, at).is_none());
    assert_eq!(civil(951_782_400), (2000, 2, 29, 0, 0, 0), "a leap day");
    assert_eq!(civil(0), (1970, 1, 1, 0, 0, 0));
    assert_eq!(
        dir_from(None, "/h"),
        std::path::Path::new("/h/.claude/guard-log")
    );
    assert_eq!(
        dir_from(Some(String::new()), "/h"),
        std::path::Path::new("/h/.claude/guard-log"),
        // an empty `GUARD_LOG_DIR` counts as unset
    );
    assert_eq!(
        dir_from(Some("/x".to_owned()), "/h"),
        std::path::Path::new("/x")
    );
}

// Catches a branch that gives no rule: once it was logged under its event's name, in silence. Under a test it is refused; a program's
// entry is kept and says that it names none.
// Asserts GUARD_FIRINGS_LOGGED.rule_named.
#[test]
fn an_entry_with_no_rule_fails_a_test_and_says_so_in_a_program() {
    let d = crate::tempdir::TempDir::new("guard-log-no-rule");
    let input = json!({});
    let e = Entry {
        guard: "g",
        event: "blocked",
        detail: "",
        rule: "",
        context: None,
        input: &input,
        session_name: "",
    };
    let write = || write_at(&d, &e, UNIX_EPOCH);
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(write)).unwrap_err();
    assert_eq!(
        refused.downcast_ref::<String>().unwrap(),
        "g blocked: no rule"
    );
    assert_eq!(std::fs::read_dir(&*d).unwrap().count(), 0);
    let kept = karo_text::env::as_program(write).unwrap();
    let row: Value = serde_json::from_str(&std::fs::read_to_string(kept).unwrap()).unwrap();
    assert_eq!(row["rule"], super::NO_RULE);
}

// An entry's text, byte for byte that of Python's `json.dumps(indent=2)` with these fields in this order.
// Asserts GUARD_FIRINGS_LOGGED.audit_fields.
#[test]
fn the_shells_entry_is_pythons_text() {
    let d = crate::tempdir::TempDir::new("guard-log-text");
    let at = UNIX_EPOCH + Duration::from_secs(1_794_112_496);
    let input = json!({"session_id": 7, "cwd": ["/a"], "tool_name": "", "transcript_path": null,
        "tool_input": {"command": "", "file_path": "caf\u{e9}\u{7f}"}});
    let e = Entry {
        guard: "g",
        event: "blocked",
        detail: "d",
        rule: "r",
        context: Some(json!([1, 2.0])),
        input: &input,
        session_name: "",
    };
    let text = std::fs::read_to_string(write_entry(&d, &e, "S", at).unwrap()).unwrap();
    assert_eq!(
        text,
        "{\n  \"utc\": \"2026-11-08T04:34:56Z\",\n  \"guard\": \"g\",\n  \"event\": \"blocked\",\n  \"rule\": \"r\",\n  \"session\": 7,\n  \"session_name\": 7,\n  \"cwd\": [\n    \"/a\"\n  ],\n  \"tool\": \"\",\n  \"transcript\": \"\",\n  \"detail\": \"d\",\n  \"command\": \"caf\\u00e9\\u007f\",\n  \"context\": [\n    1,\n    2.0\n  ]\n}"
    );
    // the caller's session where the input names none; `unknown` and `nosession` are none
    let session = |input: &Value, sid: &str| {
        let e = Entry {
            guard: "g",
            event: "e",
            detail: "",
            rule: "r",
            context: None,
            input,
            session_name: "",
        };
        let v: Value = serde_json::from_str(
            &std::fs::read_to_string(write_entry(&d, &e, sid, at).unwrap()).unwrap(),
        )
        .unwrap();
        (v["session"].clone(), v["command"].clone(), v["cwd"].clone())
    };
    assert_eq!(session(&json!("not a dict"), "S").0, json!("S"));
    assert_eq!(session(&json!({}), "nosession").0, json!("unknown"));
    assert_eq!(session(&json!({}), "unknown").0, json!("unknown"));
    assert_eq!(session(&json!({"session_id": ""}), "").0, json!("unknown"));
    let odd = json!({"tool_input": [1], "cwd": 0});
    assert_eq!(
        session(&odd, "").1,
        json!(""),
        // a tool_input that is no dict
    );
    assert_eq!(session(&odd, "").2, json!(""), "a zero is false");
    assert_eq!(
        session(&json!({"tool_input": {"command": "ls"}}), "").1,
        json!("ls")
    );
}

#[test]
fn a_byte_utf8_cannot_take_is_written_as_pythons_surrogate() {
    assert_eq!(surrogate_escaped(b"plain"), "plain");
    let cut = surrogate_escaped(b"a\xe2\x82");
    assert_eq!(cut.chars().count(), 3, "each byte one character");
    let mid = surrogate_escaped(b"\xff-\xc3\xa9");
    assert_eq!(mid.chars().count(), 3);
    assert!(mid.ends_with("-\u{e9}"));
    let text = karo_text::pyjson::dumps(&json!(cut), None, true);
    assert_eq!(python_surrogates(&text), "\"a\\udce2\\udc82\"");
    // an escaped backslash before the same letters, a stand-in below 0x80 and a plain escape are left as they are
    assert_eq!(
        python_surrogates("\"\\\\udbff\\udf80\\udbff\\udf7f\\n\""),
        "\"\\\\udbff\\udf80\\udbff\\udf7f\\n\""
    );
}

// A hang pin runs this test binary again as its child (`passes_in_time`). The child's `quiet()` must not empty the log that its
// parent's tests are still reading.
// Asserts GUARD_FIRINGS_LOGGED.suites_log_apart.
#[test]
fn a_child_run_of_the_tests_keeps_its_parents_log() {
    const CHILD: &str = "KARO_LOG_QUIET_CHILD";
    super::quiet();
    if std::env::var_os(CHILD).is_some() {
        return;
    }
    let kept = super::dir().join("a-parents-record.json");
    std::fs::write(&kept, "{}").unwrap();
    let ran = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "log::tests::a_child_run_of_the_tests_keeps_its_parents_log",
        ])
        .env(CHILD, "1")
        .output()
        .unwrap();
    assert!(ran.status.success(), "{ran:?}");
    assert!(kept.exists(), "the child emptied its parent's log");
    std::fs::remove_file(&kept).unwrap();
}

// The guard, though built as the tests are, logs where its environment says: `quiet` moves no log of a program's. Asked in a child, since
// the log is the process's.
// Asserts GUARD_FIRINGS_LOGGED.suites_log_apart.
#[test]
fn a_programs_log_is_never_moved() {
    const CHILD: &str = "KARO_LOG_PROGRAM_CHILD";
    const SESSIONS: &str = "/nonexistent/a-sessions-log";
    if std::env::var_os(CHILD).is_some() {
        karo_text::env::as_program(super::quiet);
        assert_eq!(std::env::var("GUARD_LOG_DIR").as_deref(), Ok(SESSIONS));
        super::quiet();
        assert_ne!(std::env::var("GUARD_LOG_DIR").as_deref(), Ok(SESSIONS));
        return;
    }
    let ran = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "log::tests::a_programs_log_is_never_moved"])
        .env(CHILD, "1")
        .env("GUARD_LOG_DIR", SESSIONS)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&ran.stdout);
    assert!(ran.status.success() && said.contains("1 passed"), "{said}");
}

// A test that names no log and asks for none still logs apart from the session's, whose log its process was started with. Asked in a
// child, since the log is the process's and another test here may have asked for it already; and in a child that runs a copy of this
// program under another name and out of cargo's `deps/`, which was taken for the guard itself (S1123: 348 rows of 2026-12-26).
// Asserts GUARD_FIRINGS_LOGGED.suites_log_apart.
#[test]
fn a_test_that_asks_for_no_log_writes_to_none_of_a_sessions() {
    const CHILD: &str = "KARO_LOG_UNASKED_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let input = json!({});
        let e = Entry {
            guard: "g",
            event: "blocked",
            detail: "",
            rule: "r",
            context: None,
            input: &input,
            session_name: "",
        };
        let row = super::write(&e).unwrap();
        assert!(super::a_test_log(row.parent().unwrap()), "{row:?}");
        return;
    }
    let own = std::env::current_exe().unwrap();
    let away = crate::tempdir::TempDir::new("a-copied-test");
    let copy = away.join("kept-red");
    // by `cp`, not in this process: a file one of its threads holds open to write cannot be run (ETXTBSY)
    let mut cp = std::process::Command::new("cp");
    assert!(cp.args([&own, &copy]).status().unwrap().success());
    for exe in [own, copy] {
        let sessions = crate::tempdir::TempDir::new("a-sessions-log");
        let ran = std::process::Command::new(&exe)
            .args([
                "--exact",
                "log::tests::a_test_that_asks_for_no_log_writes_to_none_of_a_sessions",
            ])
            .env(CHILD, "1")
            .env("GUARD_LOG_DIR", &*sessions)
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&ran.stdout);
        assert!(ran.status.success() && said.contains("1 passed"), "{said}");
        assert_eq!(std::fs::read_dir(&*sessions).unwrap().count(), 0);
    }
}

// A test owns its log: the directory it names in its own thread's environment is read before the process's.
// Asserts GUARD_FIRINGS_LOGGED.suites_log_apart.
#[test]
fn a_test_names_its_own_log() {
    super::quiet();
    let own = crate::tempdir::TempDir::new("own-log");
    karo_text::env::set("GUARD_LOG_DIR", &*own);
    assert_eq!(super::dir(), own.to_path_buf());
    karo_text::env::unset("GUARD_LOG_DIR");
    assert_ne!(super::dir(), own.to_path_buf());
}

// The log a child keeps is a test process's own under this run's temp directory - its parent's, with another pid in its name -
// and nothing else: a session's real log, a name of another form, a path gone or a file is replaced.
// Asserts GUARD_FIRINGS_LOGGED.suites_log_apart.
#[test]
fn a_child_keeps_only_a_test_processs_log() {
    // this process's own number in the accepted form: another copy of this binary under one TMPDIR never meets these fixtures
    let n = 1_000_000_000 + std::process::id();
    let shared = std::env::temp_dir().join(crate::tempdir::SHARED);
    let parents = shared.join(format!("karo-guard-tests-log-p{n}-0"));
    std::fs::create_dir_all(&parents).unwrap();
    assert!(a_test_log(&parents), "another process's");
    let _ = std::fs::remove_dir_all(&parents);
    assert!(!a_test_log(&parents), "gone");
    let held = crate::tempdir::TempDir::new("log-forms");
    let outside = held.join("karo-guard-tests-log-p1-0");
    std::fs::create_dir_all(&outside).unwrap();
    assert!(!a_test_log(&outside), "not under the shared directory");
    for name in [
        format!("guard-tests-log-{n}"),
        format!("karo-guard-tests-log-px{n}-0"),
        format!("karo-guard-tests-log-p{n}-1"),
        format!("karo-other-p{n}-0"),
    ] {
        let d = shared.join(&name);
        std::fs::create_dir_all(&d).unwrap();
        assert!(!a_test_log(&d), "{name}");
        let _ = std::fs::remove_dir_all(&d);
    }
    assert!(!a_test_log(&super::dir().join("a-file-not-a-dir")));
    assert!(!a_test_log(std::path::Path::new("/")));
}

// Two entries that one process places in one microsecond must not share a name or a temporary, or one of them is lost. Each is
// kept, the later one at the next free microsecond, the name's form unchanged.
// Asserts GUARD_FIRINGS_LOGGED.one_file_each.
#[test]
fn two_entries_placed_in_one_microsecond_are_both_kept() {
    let d = crate::tempdir::TempDir::new("guard-log-same-instant");
    let at = UNIX_EPOCH + Duration::from_micros(1_794_112_496_123_456);
    let first = super::place(&d, "the first", at).unwrap();
    let second = super::place(&d, "the second", at).unwrap();
    assert_ne!(first, second);
    assert_eq!(std::fs::read_to_string(&first).unwrap(), "the first");
    assert_eq!(std::fs::read_to_string(&second).unwrap(), "the second");
    let pid = std::process::id();
    assert_eq!(
        second.file_name().unwrap().to_string_lossy(),
        format!("20261108T043456123457-{pid}.json")
    );
    // nothing but the two entries is left: no temporary
    assert_eq!(std::fs::read_dir(&*d).unwrap().count(), 2);
}

// A firing is recorded in the log the test names, its fields the guard's own.
// Asserts GUARD_FIRINGS_LOGGED.act_logged.
// Asserts GUARD_FIRINGS_LOGGED.rule_named.
#[test]
fn a_fired_guard_is_one_record_in_the_log() {
    let d = crate::tempdir::TempDir::new("guard-log-fire");
    karo_text::env::set("GUARD_LOG_DIR", d.path());
    let input = json!({"session_id": "sid", "tool_name": "Bash"});
    let session = crate::session::Session::from_input(&input);
    fire("make-only", "blocked", "why", "a-rule", &input, &session);
    let files: Vec<_> = std::fs::read_dir(d.path()).unwrap().flatten().collect();
    assert_eq!(files.len(), 1);
    let v: Value =
        serde_json::from_str(&std::fs::read_to_string(files[0].path()).unwrap()).unwrap();
    let field = |k: &str| v[k].as_str().unwrap().to_owned();
    let got = ["guard", "event", "detail", "rule", "session"].map(field);
    assert_eq!(got, ["make-only", "blocked", "why", "a-rule", "sid"]);
}
