// The box lines a patch log of git's holds: what the reports read of `git log -p` when they ask which tasks were filed or ticked.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::Command;

use karo_event_log::guards::event_log_hooks::read::universal;
use karo_os::spawn::Started;
use karo_records::features::task_diff;

use super::Raised;

// The line that opens a commit in a log [`box_log`] reads, before its committer time.
const COMMIT: &str = "@@commit ";

// The box lines (`- [ ] ...`, `- [x] ...`) that each commit of `git log <args>` added or took out, each under its file's `diff --git` line,
// with the commit's time: a task that is a file of its own as its line's ([`task_diff::as_lines`]). `args` ask for a patch; the
// format is given here. Empty where git exits with an error.
//
// The log is read a file's diff at a time and all but the box lines let go: a week's is 71 MB, and held whole beside its copy as lines it
// was the most a report held.
//
// # Errors
//
// There is no git to run, or its output is not UTF-8.
pub fn box_log(root: &Path, args: &[&str]) -> Result<Vec<(f64, String)>, Raised> {
    let format = format!("--format={COMMIT}%ct");
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(root).args(["log", &format]).args(args);
    let failed = |e: std::io::Error| format!("FileNotFoundError: git: {e}");
    let started = karo_os::spawn::started(&mut cmd).map_err(failed)?;
    let mut out: Vec<(f64, String)> = Vec::new();
    let done = match started {
        Started::Given(o) => {
            file_diffs(&o.stdout[..], &mut out)?;
            o
        }
        Started::Running(mut child) => {
            let read = child
                .stdout
                .take()
                .map(|o| file_diffs(BufReader::new(o), &mut out));
            let done = child.wait_with_output().map_err(failed)?;
            read.transpose()?;
            done
        }
    };
    Ok(if done.status.success() {
        out
    } else {
        Vec::new()
    })
}

// `log` read into `out` for [`box_log`], a commit's line or a file's diff at a time.
fn file_diffs(mut log: impl BufRead, out: &mut Vec<(f64, String)>) -> Result<(), Raised> {
    let (mut piece, mut line) = (Vec::new(), Vec::new());
    loop {
        line.clear();
        let more = log
            .read_until(b'\n', &mut line)
            .map_err(|e| e.to_string())?
            > 0;
        // no line of a diff's body opens so: each has its sign first
        if !more || line.starts_with(b"diff --git ") || line.starts_with(COMMIT.as_bytes()) {
            let text = std::str::from_utf8(&piece)
                .map_err(|e| format!("UnicodeDecodeError: git's output: {e}"))?;
            boxes(&universal(text), out);
            piece.clear();
        }
        if !more {
            return Ok(());
        }
        piece.extend_from_slice(&line);
    }
}

// A piece of [`file_diffs`]: a commit's line opens the next of `out`, and a file's diff gives the last its box lines.
fn boxes(piece: &str, out: &mut Vec<(f64, String)>) {
    if let Some(at) = piece.strip_prefix(COMMIT) {
        let at = at.lines().next().unwrap_or_default();
        // a time that is no number is in no window
        out.push((at.trim().parse().unwrap_or(f64::NAN), String::new()));
        return;
    }
    let Some((_, kept)) = out.last_mut() else {
        return;
    };
    for line in task_diff::as_lines(piece).lines() {
        let boxed = |l: &str| l.starts_with("- [");
        if line.starts_with("diff --git ") || line.strip_prefix(['+', '-']).is_some_and(boxed) {
            kept.push_str(line);
            kept.push('\n');
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(log: &[u8]) -> Result<Vec<(f64, String)>, Raised> {
        let mut out = Vec::new();
        file_diffs(log, &mut out).map(|()| out)
    }

    // Red if a commit's box lines went under another commit or file, if a line that is no box were kept, or if a task file that was added
    // were not read as its line.
    #[test]
    fn each_commit_s_box_lines_stand_under_their_file() {
        let log = "diff --git a/lost b/lost\n+- [ ] T9 before any commit\n\
            @@commit 20\n\ndiff --git a/specs/open/features/470-x/tasks.md b/specs/open/features/470-x/tasks.md\n--- a/x\n+++ b/x\n@@ -1 +1 @@\n\
            -- [ ] T1 one\n+- [x] T1 one\r\n+prose, not a box\n+@@commit 99\n\
            diff --git a/specs/open/standalone-tasks/S7.md b/specs/open/standalone-tasks/S7.md\nnew file mode 100644\n--- /dev/null\n\
            +++ b/specs/open/standalone-tasks/S7.md\n@@ -0,0 +1,4 @@\n+---\n+id: S7\n+title: seven\n+---\n\
            @@commit no time\n@@commit 10\n";
        let got = read(log.as_bytes()).unwrap();
        let one = "diff --git a/specs/open/features/470-x/tasks.md b/specs/open/features/470-x/tasks.md\n-- [ ] T1 one\n+- [x] T1 one\n";
        assert_eq!(got.len(), 3);
        assert_eq!(got[0].0, 20.0);
        let filed = got[0].1.strip_prefix(one).unwrap();
        let named = "diff --git a/specs/open/standalone-tasks/tasks.md ";
        assert!(filed.starts_with(named), "{filed}");
        assert!(filed.contains("\n+- [ ] S7 "), "{filed}");
        assert!(got[1].0.is_nan() && got[1].1.is_empty());
        assert_eq!(got[2], (10.0, String::new()));
        assert!(read(b"@@commit 1\n\xff\n")
            .unwrap_err()
            .contains("UnicodeDecodeError"));
    }

    // Red if what a git that fails printed were taken for a log.
    #[test]
    fn a_log_git_refuses_is_empty() {
        let none = Path::new("/no/such/root");
        assert_eq!(box_log(none, &["-p"]).unwrap(), []);
    }
}
