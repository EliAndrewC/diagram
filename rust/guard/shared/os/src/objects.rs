// A REPOSITORY'S OBJECTS READ BY ONE GIT A READING. A ranking reads the spec files of `staging` and `develop` some 45 times, a few objects
// each, and every read started a `git cat-file --batch` of its own: over a third of the 120 processes of one `make builder-next` (S1790,
// 2026-12-25). So while a [`crate::ref_tips::Reading`] stands on a thread, the first read of a directory starts one, which answers the later
// ones too. It ends with the outermost reading; outside one each read starts its own, so no long-lived process keeps a git.
//
// What it answers is as fresh as a new git's: it looks each name up when asked, and an object it has not seen is looked for again on disk.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{self, BufRead as _, BufReader, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

// The bytes of names written before their replies are read. The smallest pipe Linux gives holds a page, so git can always take this much
// while it waits on us to read, and neither waits on the other.
// PROCESS: NONE
const AT_ONCE: usize = 4096;

thread_local! {
    // The gits kept, by the directory each runs in.
    static OPEN: RefCell<HashMap<PathBuf, Session>> = RefCell::default();
}

struct Session {
    child: Child,
    // None once it is being ended.
    asks: Option<ChildStdin>,
    replies: BufReader<ChildStdout>,
}

impl Drop for Session {
    // The end of its input ends git, which is waited for, so that no reading leaves a process behind.
    fn drop(&mut self) {
        drop(self.asks.take());
        // a git with a reply unread would wait on its reader
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn command(dir: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir).args(["cat-file", "--batch"]);
    cmd
}

impl Session {
    fn start(dir: &Path) -> io::Result<Self> {
        let mut cmd = command(dir);
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = crate::spawn::spawn(&mut cmd)?;
        let (asks, replies) = (child.stdin.take(), child.stdout.take());
        let replies = replies
            .map(BufReader::new)
            .ok_or(io::ErrorKind::BrokenPipe)?;
        Ok(Self {
            child,
            asks,
            replies,
        })
    }

    // Git's replies to `names`, one a line, as `git cat-file --batch` prints them.
    fn ask(&mut self, names: &str) -> io::Result<Vec<u8>> {
        let mut out = Vec::new();
        let mut rest = names;
        while !rest.is_empty() {
            let room = rest.len().min(AT_ONCE);
            // whole names; one longer than a page is written alone
            let ends = |b: &u8| *b == b'\n';
            let end = rest.as_bytes()[..room]
                .iter()
                .rposition(ends)
                .or_else(|| rest.bytes().position(|b| ends(&b)))
                .map_or(rest.len(), |i| i + 1);
            let (some, later) = rest.split_at(end);
            let asks = self.asks.as_mut().ok_or(io::ErrorKind::BrokenPipe)?;
            asks.write_all(some.as_bytes())?;
            for _ in some.lines() {
                self.reply(&mut out)?;
            }
            rest = later;
        }
        Ok(out)
    }

    // One reply, onto `out`: its head, and the body where the head gives a size (`<oid> <type> <size>`, else `<name> missing`).
    fn reply(&mut self, out: &mut Vec<u8>) -> io::Result<()> {
        let from = out.len();
        if self.replies.read_until(b'\n', out)? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        let head = String::from_utf8_lossy(&out[from..]);
        let size = head.trim_end().rsplit(' ').next().unwrap_or_default();
        if let Ok(size) = size.parse::<u64>() {
            // the body and the line end after it
            if self.replies.by_ref().take(size + 1).read_to_end(out)? as u64 <= size {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
        }
        Ok(())
    }
}

// What `git cat-file --batch` under `dir` prints for `names`, a name a line, each line ended; none where git could not be asked.
#[must_use]
pub fn batch(dir: &Path, names: String) -> Option<Vec<u8>> {
    if !crate::ref_tips::standing() {
        return alone(dir, names);
    }
    if let Some(given) = crate::spawn::given(&command(dir), &names) {
        return given.status.success().then_some(given.stdout);
    }
    // a kept git that fails is ended, and a new one asked, as if none had been kept
    kept(dir, &names).or_else(|| alone(dir, names))
}

// [`batch`] of a git started for these names alone.
fn alone(dir: &Path, names: String) -> Option<Vec<u8>> {
    let done = crate::spawn::fed(&mut command(dir), names).ok()?;
    done.status.success().then_some(done.stdout)
}

// [`batch`] of the git kept for `dir`, started where there is none.
fn kept(dir: &Path, names: &str) -> Option<Vec<u8>> {
    OPEN.with_borrow_mut(|open| {
        let mut git = match open.remove(dir) {
            Some(git) => git,
            None => Session::start(dir).ok()?,
        };
        let said = git.ask(names).ok()?;
        open.insert(dir.to_path_buf(), git);
        Some(said)
    })
}

// Every git kept on this thread ended: the outermost reading's end.
pub(crate) fn end() {
    OPEN.with_borrow_mut(HashMap::clear);
}

#[cfg(test)]
mod tests;
