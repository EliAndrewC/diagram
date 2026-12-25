// The tests' Chromium: a thread of the test's own that speaks the protocol as Chromium does ([`fake`]), answering each command the crate
// sends from a table, so that nearly every path of the crate runs without a browser, a process or a network. What a page does is read from
// its URL ([`fake`] lists the cases). A browser that ends, hangs or shuts its pipe as a process does is a script ([`script`]).

use std::io::{PipeReader, PipeWriter};
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;

use crate::cdp::Running;

pub mod fake;

// The text of the file that stands for the fake browser: [`crate::cdp::Cdp::launch_with`] given such a file runs the fake on a thread.
const FAKE: &str = "the tests' Chromium";

// The fake browser's file written into `dir`; its path. The crop's waits on this test thread are then none: the fake draws nothing,
// so a wait for it to settle proves nothing.
#[must_use]
pub fn fake_chrome(dir: &Path) -> PathBuf {
    crate::crop::WAIT_DIVISOR.set(u64::MAX);
    let at = dir.join("fake-chrome");
    std::fs::write(&at, FAKE).unwrap();
    at
}

impl Running for JoinHandle<()> {
    fn gone(&mut self) -> bool {
        self.is_finished()
    }
    // nothing ends a thread from outside: the fake ends itself once its pipe in is shut, as every close shuts it
    fn kill(&mut self) {
        while !self.is_finished() {
            std::thread::yield_now();
        }
    }
}

// The fake running on a thread, with the pipe its commands go in by and the one its answers come out by, where `exe` is the file
// [`fake_chrome`] wrote; none for a program that is to be started.
#[must_use]
pub fn on_a_thread(exe: &Path) -> Option<(Box<dyn Running>, PipeWriter, PipeReader)> {
    std::fs::read_to_string(exe).ok().filter(|t| t == FAKE)?;
    let (inp, to) = std::io::pipe().unwrap();
    let (from, out) = std::io::pipe().unwrap();
    let run = std::thread::spawn(move || fake::run(inp, out));
    Some((Box::new(run), to, from))
}

// `text` written to `at` as a program by `install`, as the gate's `core::write_executable` writes one: a file this process wrote itself
// stays open for writing in any child that another test thread forks meanwhile, until that child's `exec`, and running it then can fail
// with "Text file busy".
pub fn executable(at: &Path, text: &str) {
    let draft = at.with_extension("draft");
    std::fs::write(&draft, text).unwrap();
    let done = std::process::Command::new("install")
        .args(["-m", "755"])
        .arg(&draft)
        .arg(at)
        .status();
    assert!(done.unwrap().success());
    std::fs::remove_file(&draft).unwrap();
}

// A program at `dir/name` running `body` as a shell script.
#[must_use]
pub fn script(dir: &Path, name: &str, body: &str) -> PathBuf {
    let at = dir.join(name);
    executable(&at, &format!("#!/bin/sh\n{body}\n"));
    at
}

// The environment a test hands the crate: `L7R_CHROMIUM` the fake, every other name empty.
pub fn var_for(exe: &Path) -> impl Fn(&str) -> String + '_ {
    move |k: &str| {
        (k == "L7R_CHROMIUM")
            .then(|| exe.to_string_lossy().into_owned())
            .unwrap_or_default()
    }
}
