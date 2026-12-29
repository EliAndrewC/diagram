// `make quiet-job SCRIPT=<file> WHAT="<what it does>"`: a script run apart from the session, for work whose good end asks nothing of it
// (a landing, a filing, a sweep). A command run in the session's background always wakes it at its end, whatever that end is. This one
// runs detached: a good end is a line that owes nothing, kept in the lane's log alone, and a failure or a death wakes the session
// (`karo_lane::quiet_job`). Work whose result the session needs is still run in its background.
//
// The session's scripts often go on past a filing that failed, say so in words and exit 0, which would hide it. So the script's `make` is
// a stand-in ([`stand_in`]) that notes each make of a filing that failed, and strikes the note where the same is made again and goes well: a
// note left at the end is a failure, whatever the exit code, and so is a filing sent by the hook in which none was made. A make reached by
// its path is not seen, and the hook leaves such a command in the background.
//
// The hook reads a filing before it runs, and cannot see what a program will write into its script. So the stand-in also notes, of a filing
// the hook sent, a make that is none and a `sleep` after the last filing: the session may want what came of these, and is woken for it.
// PROCESS: `COORDINATOR_KEPT_AWAKE.quiet_job`

use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use karo_gate_core::Reply;
use karo_lane::quiet_job::{dir, ended, output, write, End, FILING, FILINGS, FLAG, RECORDS};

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
    karo_gate_lane_base::ask::no_caller_words(&mut job);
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

// The variable that names the job's notes to the stand-in.
const NOTES: &str = "KARO_QUIET_NOTES";

// How each stand-in opens: itself and the notes gone from what it runs.
const HEAD: &str = r#"#!/usr/bin/env bash
# for the script of a quiet job (karo-gate's quiet_job.rs): it notes what the job's end is to say
here=${0%/*}; path=":$PATH:"; path=${path//":$here:"/:}; path=${path#:}; export PATH=${path%:}
notes=${KARO_QUIET_NOTES:-}; unset KARO_QUIET_NOTES
"#;

// The program `name` of `text`, written into `bin`.
fn program(bin: &Path, name: &str, text: &str) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt as _;
    let new = bin.join(format!("{name}.{}", std::process::id()));
    std::fs::write(&new, text)?;
    std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755))?;
    std::fs::rename(new, bin.join(name))
}

// The stand-ins `make` and `sleep`, written into `bin`. The make: the make itself, itself and the notes gone from what that make runs, and then the note. A
// `file-staged` is noted by its name alone, since any later one files all that waits. It starts a program beside that make only where a note
// is written or struck: its test runs it seven times.
// PROCESS: `COORDINATOR_KEPT_AWAKE.quiet_job`, `TESTS_DECIDE_ON_VALUES.slow_test_rewritten`
fn stand_in(bin: &Path) -> std::io::Result<()> {
    let noted: Vec<&str> = FILINGS.into_iter().chain(RECORDS).collect();
    let text = format!(
        r#"{HEAD}make "$@"; code=$?
[ -f "$notes" ] || exit "$code"
for word in "$@"; do
  case $word in {}) ;; *) continue ;; esac
  key=${{*//$'\n'/ }}; [ "$word" != file-staged ] || key=$word
  [ "$code" != 0 ] || {{ : > "$notes.made"; : > "$notes.slept"; }}
  [ "$code" != 0 ] || [ -s "$notes" ] || exit 0
  {{ grep -vxF -e "$key" "$notes"; [ "$code" = 0 ] || printf '%s\n' "$key"; }} > "$notes.$$"; mv "$notes.$$" "$notes"
  exit "$code"
done
printf 'make %s\n' "${{*//$'\n'/ }}" >> "$notes.beside"
exit "$code"
"#,
        noted.join("|")
    );
    std::fs::create_dir_all(bin)?;
    program(bin, "make", &text)?;
    let sleep = "[ ! -f \"$notes.made\" ] || echo 'a sleep after the last filing' > \"$notes.slept\"\nexec sleep \"$@\"\n";
    program(bin, "sleep", &format!("{HEAD}{sleep}"))
}

// The job's own process: once `go` ends, `bash <script>` run with its output kept, and its end said.
pub(crate) fn work(
    common: &Path,
    (id, script, what): (&str, &str, &str),
    go: &mut dyn std::io::Read,
    now: &dyn Fn() -> String,
) -> Reply {
    let _ = go.read_to_end(&mut Vec::new());
    let (bin, notes) = (
        dir(common).join("bin"),
        dir(common).join(format!("{id}.unfiled")),
    );
    let path = std::env::var("PATH").unwrap_or_default();
    let ran = stand_in(&bin)
        .and_then(|()| std::fs::write(&notes, ""))
        .and_then(|()| std::fs::File::create(output(common, id)))
        .and_then(|out| Ok((out.try_clone()?, out)))
        .and_then(|(out, err)| {
            Command::new("bash")
                .arg(script)
                .env("PATH", format!("{}:{path}", bin.display()))
                .env(NOTES, &notes)
                .stdin(Stdio::null())
                .stdout(out)
                .stderr(err)
                .status()
        });
    let code = ran.ok().and_then(|s| s.code());
    let left = std::fs::read_to_string(&notes).unwrap_or_default();
    let _ = std::fs::remove_file(&notes);
    let taken = |what: &str| {
        let at = dir(common).join(format!("{id}.unfiled.{what}"));
        let text = std::fs::read_to_string(&at).ok();
        let _ = std::fs::remove_file(at);
        text
    };
    let made = taken("made").is_some();
    let beside = ["beside", "slept"].map(|w| taken(w).unwrap_or_default());
    let beside = beside.concat();
    let name = Path::new(script).file_name().unwrap_or_default();
    let filing = name.to_string_lossy().starts_with(FILING);
    let end = if code != Some(0) {
        End::Code(code)
    } else if !left.is_empty() {
        End::Unfiled(&left)
    } else if filing && !made {
        End::Idle
    } else if filing && !beside.is_empty() {
        End::Beside(&beside)
    } else {
        End::Code(code)
    };
    match ended(common, id, what, &end, &now()) {
        Ok(()) => reply(String::new(), String::new(), 0),
        Err(e) => reply(String::new(), format!("quiet-job: {e}\n"), 1),
    }
}

#[cfg(test)]
mod tests;
