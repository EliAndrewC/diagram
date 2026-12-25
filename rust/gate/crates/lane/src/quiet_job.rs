// `make quiet-job SCRIPT=<file> WHAT="<what it does>"`: a script run apart from the session, for work whose good end asks nothing of it
// (a landing, a filing, a sweep). A command run in the session's background always wakes it at its end, whatever that end is. This one
// runs detached: a good end is a line that owes nothing, kept in the lane's log alone, and a failure or a death wakes the session
// (`l7r_lane::quiet_job`). Work whose result the session needs is still run in its background.
// PROCESS: `COORDINATOR_KEPT_AWAKE.quiet_job`

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use l7r_gate_core::Reply;
use l7r_lane::quiet_job::{ended, output, write, FLAG};

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// The job's id: when it started and its script's name.
fn id(script: &Path, now: &str) -> String {
    let stem = script.file_stem().unwrap_or_default().to_string_lossy();
    format!("{}-{stem}", now.replace([':', '-'], ""))
}

// Starts the job from `cwd`: this program again as the job's own process ([`work`]), under `launcher` (`setsid`). It waits on its
// input until its record stands, so that a short job cannot end before it.
pub(crate) fn start(
    common: &Path,
    cwd: &Path,
    (exe, launcher): (&Path, &str),
    (script, what): (Option<String>, Option<String>),
    now: &str,
) -> Reply {
    let said = |v: Option<String>| v.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
    let (Some(script), Some(what)) = (said(script), said(what)) else {
        let usage = "quiet-job: SCRIPT=<a file of shell commands> and WHAT=\"<what it does>\" are both required\n";
        return reply(String::new(), usage.to_owned(), 2);
    };
    let script: PathBuf = cwd.join(script);
    if !script.is_file() {
        let none = format!("quiet-job: no file {}\n", script.display());
        return reply(String::new(), none, 2);
    }
    let id = id(&script, now);
    let mut job = Command::new(launcher);
    // `make quiet-job`'s own words (`SCRIPT`, `WHAT`, `MAKEFLAGS`) would reach every `make` of the script
    l7r_gate_lane_base::ask::no_caller_words(&mut job);
    job.arg(exe)
        .args(["lane", FLAG, &id])
        .arg(&script)
        .arg(&what)
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let started = job
        .spawn()
        .map_err(|e| format!("{launcher} could not start: {e}"))
        .and_then(|c| recorded(common, (&id, &what), c));
    match started {
        Ok(()) => reply(
            format!(
                "quiet job started: {what} - a good end wakes nobody, a failure does; its output {}\n",
                output(common, &id).display()
            ),
            String::new(),
            0,
        ),
        Err(e) => reply(String::new(), format!("quiet-job: {e}\n"), 1),
    }
}

// The record of the job that `child` runs written, and the job let go; ended where it cannot be written, since nobody would hear of it.
fn recorded(common: &Path, (id, what): (&str, &str), mut child: Child) -> Result<(), String> {
    let kept = write(common, id, what, child.id());
    if kept.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    kept
}

// The job's own process: once `go` ends, `bash <script>` run with its output kept, and its end said.
pub(crate) fn work(
    common: &Path,
    (id, script, what): (&str, &str, &str),
    go: &mut dyn std::io::Read,
    now: &dyn Fn() -> String,
) -> Reply {
    let _ = go.read_to_end(&mut Vec::new());
    let ran = std::fs::File::create(output(common, id))
        .and_then(|out| Ok((out.try_clone()?, out)))
        .and_then(|(out, err)| {
            Command::new("bash")
                .arg(script)
                .stdin(Stdio::null())
                .stdout(out)
                .stderr(err)
                .status()
        });
    let code = ran.ok().and_then(|s| s.code());
    match ended(common, id, what, code, &now()) {
        Ok(()) => reply(String::new(), String::new(), 0),
        Err(e) => reply(String::new(), format!("quiet-job: {e}\n"), 1),
    }
}

#[cfg(test)]
mod tests;
