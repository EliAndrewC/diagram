// The pipe, against the tests' Chromium and a few scripts that misbehave.

use std::path::Path;
use std::time::{Duration, Instant};

use l7r_base::tempdir::TempDir;
use serde_json::{json, Value};

use super::Cdp;
use crate::testkit::{fake_chrome, on_a_thread, script};

#[test]
fn a_command_gets_its_reply_and_the_events_wait_for_whoever_asks() {
    let dir = TempDir::new("browser-cdp");
    let mut cdp = Cdp::launch(&fake_chrome(dir.path()), &[]).unwrap();
    let v = cdp.call("Browser.getVersion", json!({}), None).unwrap();
    assert_eq!(v["product"], "FakeChrome/1");
    assert_eq!(
        cdp.call("Fail.me", json!({}), None).unwrap_err(),
        "Fail.me: no such method"
    );
    assert_eq!(
        cdp.call_within("Silent.me", &json!({}), None, Duration::from_millis(10))
            .unwrap_err(),
        "Silent.me: no answer within 0s"
    );
    // a navigation's reply comes before its events; the last two are kept for a later wait, the older ones dropped past the cap
    cdp.call("Page.navigate", json!({"url": "http://x/"}), Some("S1"))
        .unwrap();
    cdp.call("Browser.getVersion", json!({}), None).unwrap();
    let soon = Instant::now() + Duration::from_secs(5);
    let is = |name: &'static str| move |e: &Value| e["params"]["name"] == name;
    // the first load (of loader L0) was dropped past the cap of two kept events
    assert!(cdp
        .wait_event(Instant::now() + Duration::from_millis(5), |e| e["params"]
            ["loaderId"]
            == "L0")
        .is_none());
    assert!(cdp.wait_event(soon, is("networkIdle")).is_some());
    cdp.call("Page.navigate", json!({"url": "http://y/"}), Some("S1"))
        .unwrap();
    assert!(cdp.wait_event(soon, is("networkIdle")).is_some());
    assert!(cdp.wait_event(Instant::now(), is("never")).is_none());
    cdp.close();
    assert_eq!(
        cdp.call("Browser.getVersion", json!({}), None).unwrap_err(),
        "Browser.getVersion: the browser has closed"
    );
}

// A browser that reads the command and dies before it answers: the write goes through and the reply never comes, the second of the two
// ways in which a call finds the browser closed.
#[test]
fn a_browser_that_dies_under_a_command_has_closed() {
    let dir = TempDir::new("browser-cdp-dies");
    let dies = script(dir.path(), "dies", "head -c 1 <&3 >/dev/null; exit 0");
    let mut cdp = Cdp::launch(&dies, &[]).unwrap();
    assert_eq!(
        cdp.call("Browser.getVersion", json!({}), None).unwrap_err(),
        "Browser.getVersion: the browser has closed"
    );
}

#[test]
fn a_browser_that_dies_or_never_starts_is_an_error() {
    let dir = TempDir::new("browser-cdp-dead");
    let gone = script(
        dir.path(),
        "gone",
        r#"printf '{"method":"E"}\0' >&4; exit 0"#,
    );
    let mut cdp = Cdp::launch(&gone, &[]).unwrap();
    // the script is gone before the call, waited for rather than slept on: its pipe out has ended (the wait's end), so its pipe in, which
    // a process closes first, is shut and the write fails. After a fixed sleep the machine's load would decide which of the call's two
    // "closed" paths ran
    assert!(cdp
        .wait_event(Instant::now() + Duration::from_secs(1), |e| e["method"]
            == "X")
        .is_none());
    let said = cdp.call("Browser.getVersion", json!({}), None).unwrap_err();
    assert!(said.ends_with("the browser has closed"), "{said}");
    drop(cdp);
    let err = Cdp::launch_with(Path::new("/no/such/shell"), &gone, &[], None)
        .err()
        .unwrap();
    assert!(err.starts_with("could not start"), "{err}");
}

// The messages are read from bytes in place of a browser's pipe: how they are taken apart is the same whoever sent them.
#[test]
fn a_message_that_is_not_json_is_dropped_and_the_last_needs_no_terminator() {
    let said = || {
        let bytes: &[u8] =
            b"{\"id\":1,\"result\":{\"a\":1}}\0not json\0{\"method\":\"E\"}\0{\"id\":2,\"result\":{\"b\":2}}";
        let ended = Box::new(std::thread::spawn(|| ()));
        Cdp::over(ended, Some(Box::new(std::io::sink())), Some(bytes))
    };
    let far = Duration::from_secs(60);
    let mut cdp = said();
    assert_eq!(cdp.call("One", json!({}), None).unwrap(), json!({"a": 1}));
    assert!(cdp
        .wait_event(Instant::now() + far, |e| e["method"] == "E")
        .is_some());
    let mut later = said();
    later.call("One", json!({}), None).unwrap();
    // id 2 has no terminator after it: read when the stream ends
    assert_eq!(
        later.call_within("Two", &json!({}), None, far).unwrap(),
        json!({"b": 2})
    );
}

#[test]
fn a_browser_that_will_not_close_is_killed() {
    let dir = TempDir::new("browser-cdp-stubborn");
    let stubborn = script(dir.path(), "stubborn", "exec sleep 30");
    let mut cdp = Cdp::launch(&stubborn, &[]).unwrap();
    // its own short wait, where every other close waits `CLOSE_WAIT`
    cdp.close_wait = Duration::from_millis(20);
    let start = Instant::now();
    cdp.close();
    assert!(start.elapsed() < Duration::from_secs(5));
    // dropped once closed: nothing more to do
    drop(cdp);
    let mut still = Cdp::launch(&stubborn, &[]).unwrap();
    still.close_wait = Duration::from_millis(20);
    drop(still);
}

// A closing browser is waited for by its exit, never by a short clock: the test build's wait is a ceiling of a minute, of which a browser
// that exits pays nothing. [`super::CLOSE_WAIT`] says what a short one breaks.
#[test]
fn a_closing_browser_is_waited_for_by_its_exit_under_a_ceiling_no_load_reaches() {
    let dir = TempDir::new("browser-cdp-late");
    let left = dir.path().join("left");
    // it answers its close, then takes its time leaving, as a fake writing its profile does
    let late = dir.path().join("late");
    let body =
        r#"exec 0<&3; read -r -d '' _; printf '{"id":1,"result":{}}\0' >&4; sleep 0.03; : > "#;
    crate::testkit::executable(&late, &format!("#!/bin/bash\n{body}'{}'\n", left.display()));
    let mut cdp = Cdp::launch(&late, &[]).unwrap();
    assert!(cdp.close_wait >= Duration::from_secs(60));
    cdp.close();
    assert!(left.exists());
}

// A browser that shuts its pipe and lives on: the pipe's end is not its exit, so it is still asked for to the wait's end and killed.
#[test]
fn a_browser_that_shuts_its_pipe_and_lives_on_is_killed() {
    let dir = TempDir::new("browser-cdp-shut");
    let said = r#"printf '{"method":"E"}\0' >&4"#;
    let shut = script(
        dir.path(),
        "shut",
        &format!("{said}\nexec 4>&-\nexec sleep 30"),
    );
    let mut cdp = Cdp::launch(&shut, &[]).unwrap();
    // the pipe's end is waited for before the close, so that the close always finds it ended and the browser alive: closed at once, the
    // script's start would race the short wait below, and the machine's load would decide which lines of `close` ran
    let far = Instant::now() + Duration::from_secs(60);
    assert!(cdp.wait_event(far, |e| e["method"] == "X").is_none());
    assert!(!cdp.child.gone());
    cdp.close_wait = Duration::from_millis(20);
    cdp.close();
    assert!(cdp.child.gone());
}

// Would catch a fake that outlives its test: its pipe shut, it ends with no command to close, as a browser does.
#[test]
fn the_fake_ends_when_its_pipe_is_shut_and_a_program_is_no_fake() {
    let dir = TempDir::new("browser-fake-ends");
    let (mut run, to, _from) = on_a_thread(&fake_chrome(dir.path())).unwrap();
    assert!(!run.gone());
    drop(to);
    run.kill();
    assert!(run.gone());
    assert!(on_a_thread(Path::new("/bin/sh")).is_none());
}
