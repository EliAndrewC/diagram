// The record's site and its small tools as commands: `make record` and render-sync's stamped build ([`site`]), `make glossary`
// ([`glossary`]), `make footnote-census` ([`census`]), `make source-tags-contract` ([`contract`]), and the checks whose last pass is
// kept ([`memo`]). `karo-gate record <verb>` (the `record` crate) dispatches here, and the push asks [`memo::cli`] in process, which runs
// [`site::check`] and [`glossary::check`] or replays their last pass.
//
// Each command returns [`Run`]: `Ok` the reply it means to give, a refusal included; `Err` a failure it does not handle, which [`reply`]
// prints as one line, exit 1.

use std::path::{Path, PathBuf};

use karo_gate_core::Reply;

use crate::Error;

pub mod census;
pub mod contract;
pub mod glossary;
pub mod memo;
pub mod site;

// A command's outcome: its reply, or a failure it does not handle.
pub type Run = std::result::Result<Reply, Error>;

#[must_use]
pub fn said(stdout: impl Into<String>, stderr: impl Into<String>, code: i32) -> Reply {
    Reply {
        stdout: stdout.into(),
        stderr: stderr.into(),
        code,
    }
}

// The refusal of arguments a verb cannot read: exit 2, nothing on stdout, one line naming the verb and the complaint.
#[must_use]
pub fn usage(verb: &str, complaint: &str) -> Reply {
    said(
        "",
        format!("karo-gate record {verb}: error: {complaint}\n"),
        2,
    )
}

// A run as the command prints it: a failure it did not handle is one line on stderr naming its kind, exit 1.
#[must_use]
pub fn reply(run: Run) -> Reply {
    run.unwrap_or_else(|e| said("", format!("{}: {}\n", e.kind, py_str(&e)), 1))
}

// The error's words as Python's `str` would give them: a `KeyError` is printed in quotes. This library's messages already have them where
// the message is a key, and lack them where it is a sentence.
#[must_use]
pub fn py_str(e: &Error) -> String {
    let quoted = e.message.len() >= 2
        && ((e.message.starts_with('\'') && e.message.ends_with('\''))
            || (e.message.starts_with('"') && e.message.ends_with('"')));
    if e.kind == "KeyError" && !quoted {
        karo_text::py_text::repr(&e.message)
    } else {
        e.message.clone()
    }
}

// The program that runs, as a key of what it would answer: its path and its file's inode, size and time, which a rebuild writes anew.
// Hashing the whole binary, tens of megabytes, at each run would cost more than it saves.
#[must_use]
pub fn program_id() -> String {
    use std::os::unix::fs::MetadataExt as _;
    let exe = std::env::current_exe().unwrap_or_default();
    let meta = std::fs::metadata(&exe)
        .map(|m| format!("{} {} {} {}", m.ino(), m.len(), m.mtime(), m.mtime_nsec()))
        .unwrap_or_default();
    format!("{}\0{meta}", exe.display())
}

// The repository a command runs in: `git rev-parse --show-toplevel` from `cwd`, or `cwd` outside one.
#[must_use]
pub fn tree_of(cwd: &Path) -> PathBuf {
    let mut ask = std::process::Command::new("git");
    ask.args(["rev-parse", "--show-toplevel"]).current_dir(cwd);
    let out = karo_os::spawn::output(&mut ask);
    out.ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
        .filter(|t| !t.is_empty())
        .map_or_else(|| cwd.to_path_buf(), PathBuf::from)
}

#[cfg(test)]
mod tests;
