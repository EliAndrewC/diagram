// The browser run as a program, with a stand-in for `karo-gate.sh browser serve` that speaks its protocol. The stand-in is this test binary
// started again to run [`the_stand_in_server`] alone.

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::{launcher, netloc, Polite, Process, HOST_GAP};
use crate::fetch::Client;

// Set in the environment of the second copy of this binary, which knows by it that it is the stand-in.
const MARKER: &str = "L7R_TEST_SERVE_STAND_IN";

// The stand-in answers by a word in the URL: `slow` is 429 and then 200, `shy` a 406 but to the archive's own name, `shut` a 403 to every name, `boom` a failure, `fail` a page that will not render, `junk` an
// answer that is no JSON, and at `die` it ends without an answer. It writes to fd 3, which the launcher joins to the stdout the client
// reads. This binary's own stdout, which carries the test harness's lines, the launcher sends to `/dev/null`.
#[test]
fn the_stand_in_server() {
    if std::env::var_os(MARKER).is_none() {
        return;
    }
    let mut out = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/fd/3")
        .unwrap();
    let mut say = |line: &str| {
        let _ = writeln!(out, "{line}");
    };
    say(&json!({"ready": true}).to_string());
    let mut seen: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let m: Value = serde_json::from_str(&line).unwrap();
        let op = m["op"].as_str().unwrap_or_default();
        let url = m["url"].as_str().unwrap_or_default();
        if op == "close" {
            break;
        }
        if url.contains("junk") {
            say("not json");
            continue;
        }
        if url.contains("die") {
            std::process::exit(0);
        }
        if op == "get" {
            let count = seen.entry(url.to_owned()).or_default();
            *count += 1;
            if url.contains("boom") {
                say(&json!({"error": "APIRequestContext.get: boom\nCall log:\n - x"}).to_string());
                continue;
            }
            let status = if url.contains("slow") && *count == 1 {
                429
            } else if url.contains("shy") && !m["headers"].to_string().contains(super::OWN_UA) {
                406
            } else if url.contains("shut") {
                403
            } else {
                200
            };
            std::fs::write(
                m["out"].as_str().unwrap_or_default(),
                format!("body of {url}"),
            )
            .unwrap();
            say(&json!({"status": status, "url": format!("{url}#final"), "content_type": "text/html"}).to_string());
        } else {
            // of the client's three requests, `get`, `render` and `close`, only a render comes here
            let answer = if url.contains("fail") {
                json!({"error": "nope"})
            } else {
                json!({"mhtml": format!("M {url}"), "text": "T"})
            };
            say(&answer.to_string());
        }
    }
}

// The launcher: a shell script that starts this test binary as the stand-in, with fd 3 for its answers.
fn stand_in() -> String {
    let exe = std::env::current_exe().unwrap();
    format!("#!/bin/sh\n{MARKER}=1 exec '{}' --exact client::tests::the_stand_in_server --nocapture -q 3>&1 >/dev/null\n", exe.display())
}

fn launcher_at(dir: &Path, body: &str) -> PathBuf {
    let at = dir.join("serve");
    // not written by this process: a script it wrote itself can fail to run with "Text file busy", while a child that another test's thread
    // forked still holds it open
    karo_gate_core::write_executable(&at, body);
    at
}

// The gap in place of `HOST_GAP`: long enough to measure, and short beside the tenth of a second a test may take.
const GAP: Duration = Duration::from_millis(5);

#[test]
fn a_request_and_a_render_through_the_browser_retried_and_spaced() {
    let dir = TempDir::new("archive-client");
    let mut p = Process::start_with(&launcher_at(dir.path(), &stand_in())).unwrap();
    // no wait before a retry, so that the time measured below is the gap's alone
    p.retry_wait = Duration::ZERO;
    p.polite.gap = GAP;
    let got = p.get("http://h/page");
    assert_eq!(
        (got.status, got.final_url.as_str(), got.body.as_slice()),
        (
            Some(200),
            "http://h/page#final",
            &b"body of http://h/page"[..]
        )
    );
    // the same host again waits out the gap, of which nine tenths are asked, since the clock starts a little after the first request
    let start = Instant::now();
    assert_eq!(p.get("http://h/slow").status, Some(200));
    assert!(start.elapsed() >= GAP * 9 / 10);
    // a site that turns the browser's name away is asked again under the archive's own; one that refuses both keeps its first answer
    assert_eq!(p.get("http://h/shy").status, Some(200));
    assert_eq!(p.get("http://h/shut").status, Some(403));
    assert_eq!(p.get("http://h/boom").error, "APIRequestContext.get: boom");
    assert_eq!(
        p.render("http://g/r"),
        ("M http://g/r".to_owned(), "T".to_owned())
    );
    assert_eq!(p.render("http://g/fail"), (String::new(), String::new()));
    assert_eq!(p.get("http://h/junk").error, "the browser answered no JSON");
    assert_eq!(p.get("http://h/die").error, "the browser has closed");
    assert_eq!(
        p.render_once("http://h/x").unwrap_err(),
        "the browser has closed"
    );
    p.close();
    drop(p);
}

// Apart from the test above, so that neither starts two browsers.
#[test]
fn a_browser_dropped_while_running_is_closed_then() {
    let dir = TempDir::new("archive-client-drop");
    let running = Process::start_with(&launcher_at(dir.path(), &stand_in())).unwrap();
    drop(running);
}

#[test]
fn the_gap_between_two_asks_of_a_host_is_a_second() {
    assert_eq!(HOST_GAP, Duration::from_secs(1));
    assert_eq!(Polite::default().gap, HOST_GAP);
}

#[test]
fn a_browser_that_will_not_start_is_an_error() {
    let dir = TempDir::new("archive-client-dead");
    let err = Process::start_with(&launcher_at(
        dir.path(),
        "#!/bin/sh\necho 'no chromium here' >&2\nexit 1\n",
    ))
    .err()
    .unwrap();
    assert_eq!(
        (err.kind, err.message.as_str()),
        ("Error", "BrowserType.launch: no chromium here")
    );
    assert!(Process::start_with(&dir.path().join("missing")).is_err());
    assert_eq!(
        launcher(Path::new("/r")).file_name().unwrap(),
        "karo-gate.sh"
    );
    assert_eq!(
        (netloc("http://u@h:8/x"), netloc("not a url")),
        ("u@h:8".to_owned(), String::new())
    );
    let mut polite = Polite::default();
    polite.wait("http://a/");
    polite.wait("http://b/");
}
