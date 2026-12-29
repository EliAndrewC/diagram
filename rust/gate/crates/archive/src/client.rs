// The browser, run as a program: `l7r-browser serve` (`rust/browser/`), started through `scripts/gates/karo-gate.sh browser` so that
// building the gate never compiles a browser.
//
// The politeness and the retries are here. One browser asks a host for one thing at a time, [`HOST_GAP`] apart. A 429 or 503 is
// asked again once, after [`RETRY_WAIT`]. A 403 or 406 is asked again once under the archive's own name ([`OWN_UA`]). A page that will not render is tried a second time, because under load a few pages in a
// thousand fail to render and then render at once when tried again.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::fetch::{Client, Fetched};
use crate::{Error, Result};

// The gap between two requests to one host, and the wait before a 429 or 503 is asked again. Both are for politeness.
pub const HOST_GAP: Duration = Duration::from_secs(1);
pub const RETRY_WAIT: Duration = Duration::from_secs(30);
// The most time one request may take in all; its wait for a connection or for the next byte has a limit of its own, 60 s. A large scan
// is slow but steady: one of 174.8 MB came in 291 s, at 0.6 MB/s. Half an hour holds six times that.
// PROCESS: GUESS - the margin over the one measured fetch is chosen; no process decision sets it.
pub const WHOLE: Duration = Duration::from_secs(1_800);
pub const UA: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36";
// The archive's own name, given to a site that turned the browser's away with one of [`UA_REFUSED`]. WHY: the repositories on `repo.nii.ac.jp`
// answer [`UA`] with HTTP 406 and serve the same PDF to a client that says what it is (2026-12-25); 44 cited sources had no copy for it.
pub const OWN_UA: &str = "l7r-source-archive/1.0";
// The statuses that can be a refusal of the client's name. A 401 asks for a login, a 429 for less traffic, and a 451 is the law's.
// PROCESS: NONE
const UA_REFUSED: [i64; 2] = [403, 406];
// The headers sent with each request, beside the user agent.
const HEADERS: [(&str, &str); 2] = [
    ("Accept", "*/*"),
    ("Accept-Language", "en,ja;q=0.8,zh;q=0.6"),
];

// The host of a URL, with its user and port as written, by which the gap is kept.
#[must_use]
pub fn netloc(url: &str) -> String {
    l7r_gate_research::verbatim::fetch::urlsplit(url)
        .map(|p| p[1].clone())
        .unwrap_or_default()
}

// When each host was last asked, so that the next request to it can wait out the gap.
#[derive(Debug)]
pub struct Polite {
    last: HashMap<String, Instant>,
    // A field, and [`Process::retry_wait`] another, so that a test waits milliseconds where the archive waits seconds.
    pub gap: Duration,
}

impl Default for Polite {
    fn default() -> Self {
        Self {
            last: HashMap::new(),
            gap: HOST_GAP,
        }
    }
}

impl Polite {
    // Waits out what is left of the gap for this URL's host, then records the request.
    pub fn wait(&mut self, url: &str) {
        let host = netloc(url);
        if let Some(at) = self.last.get(&host) {
            let left = self.gap.saturating_sub(at.elapsed());
            if !left.is_zero() {
                std::thread::sleep(left);
            }
        }
        self.last.insert(host, Instant::now());
    }
}

// A running `l7r-browser serve`, and the scratch directory where it writes the bodies it fetches.
pub struct Process {
    child: Child,
    to: Option<ChildStdin>,
    from: BufReader<ChildStdout>,
    scratch: PathBuf,
    asked: u64,
    pub polite: Polite,
    pub retry_wait: Duration,
}

// The program that starts the browser: the launcher for the tree `root` is in.
#[must_use]
pub fn launcher(root: &Path) -> PathBuf {
    karo_os::kept_build::launcher(&karo_gate_core::record::repo::tree_of(root))
}

impl Process {
    // Starts the browser, set to ignore certificate errors, and waits until it says it is ready.
    //
    // # Errors
    // The browser could not start.
    #[cfg(not(test))]
    pub fn start(root: &Path) -> Result<Self> {
        Self::start_with(&launcher(root))
    }

    // [`Process::start`] with the launcher named, so that a test can give a stand-in.
    //
    // # Errors
    // As [`Process::start`].
    pub fn start_with(launcher: &Path) -> Result<Self> {
        let mut child = Command::new(launcher)
            .args([
                "browser",
                "serve",
                "--user-agent",
                UA,
                "--ignore-https-errors",
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| Error::new("Error", format!("BrowserType.launch: {e}")))?;
        let to = child.stdin.take();
        let out = child.stdout.take().ok_or(Error::new("Error", "no pipe"))?;
        let mut from = BufReader::new(out);
        let mut ready = String::new();
        let _ = from.read_line(&mut ready);
        if !ready.contains("\"ready\"") {
            let mut said = String::new();
            if let Some(mut e) = child.stderr.take() {
                let _ = e.read_to_string(&mut said);
            }
            let _ = child.kill();
            let _ = child.wait();
            return Err(Error::new(
                "Error",
                format!("BrowserType.launch: {}", karo_text::py_text::strip(&said)),
            ));
        }
        let scratch = std::env::temp_dir().join(format!(
            "l7r-archive-bodies-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        // a directory that cannot be made fails each body's write, which the browser reports as the request's failure
        let _ = std::fs::create_dir_all(&scratch);
        Ok(Self {
            child,
            to,
            from,
            scratch,
            asked: 0,
            polite: Polite::default(),
            retry_wait: RETRY_WAIT,
        })
    }

    fn ask(&mut self, asked: &Value) -> Value {
        let sent = self
            .to
            .as_mut()
            .is_some_and(|to| writeln!(to, "{asked}").and_then(|()| to.flush()).is_ok());
        let mut line = String::new();
        if !sent || self.from.read_line(&mut line).unwrap_or(0) == 0 {
            return json!({"error": "the browser has closed"});
        }
        serde_json::from_str(&line)
            .unwrap_or_else(|_| json!({"error": "the browser answered no JSON"}))
    }

    // One request, with no gap and no retry, under the browser's name or the archive's `own`.
    pub fn get_once(&mut self, url: &str, own: bool) -> Fetched {
        let mut headers = HEADERS.to_vec();
        if own {
            // curl sends a `User-Agent` header it is given in place of the browser's
            headers.push(("User-Agent", OWN_UA));
        }
        self.asked += 1;
        let out = self.scratch.join(format!("body-{}", self.asked));
        let got = self.ask(
            &json!({"op": "get", "url": url, "headers": headers, "timeout_ms": 60_000,
                                   "whole_ms": WHOLE.as_millis(), "max_redirects": 10, "out": out}),
        );
        let body = std::fs::read(&out).unwrap_or_default();
        let _ = std::fs::remove_file(&out);
        if let Some(e) = got.get("error").and_then(Value::as_str) {
            let first = e.lines().next().unwrap_or_default();
            return Fetched::failed(url, &crate::store::first_chars(first, 200));
        }
        Fetched {
            url: url.to_owned(),
            status: got.get("status").and_then(Value::as_i64),
            final_url: got
                .get("url")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            content_type: got
                .get("content_type")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            body,
            ..Fetched::default()
        }
    }

    // One render, with no gap and no retry: the page's MHTML and its visible text.
    //
    // # Errors
    // The browser's own words for why the page would not render.
    pub fn render_once(&mut self, url: &str) -> std::result::Result<(String, String), String> {
        let got =
            self.ask(&json!({"op": "render", "url": url, "timeout_ms": 60_000, "idle_ms": 10_000}));
        if let Some(e) = got.get("error").and_then(Value::as_str) {
            return Err(e.to_owned());
        }
        let text = |k: &str| {
            got.get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        Ok((text("mhtml"), text("text")))
    }

    pub fn close(&mut self) {
        let _ = self.ask(&json!({"op": "close"}));
        self.to = None;
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.scratch);
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        if self.to.is_some() {
            self.close();
        }
    }
}

impl Client for Process {
    fn get(&mut self, url: &str) -> Fetched {
        let mut first = true;
        loop {
            self.polite.wait(url);
            let got = self.get_once(url, false);
            if first && matches!(got.status, Some(429 | 503)) {
                first = false;
                std::thread::sleep(self.retry_wait);
                continue;
            }
            if got.status.is_some_and(|s| UA_REFUSED.contains(&s)) {
                self.polite.wait(url);
                let own = self.get_once(url, true);
                if own.error.is_empty() && own.status.is_some_and(|s| s < 400) {
                    return own;
                }
            }
            return got;
        }
    }

    fn render(&mut self, url: &str) -> (String, String) {
        for _attempt in 1..=2 {
            self.polite.wait(url);
            if let Ok(done) = self.render_once(url) {
                return done;
            }
        }
        (String::new(), String::new())
    }
}

#[cfg(test)]
mod tests;
