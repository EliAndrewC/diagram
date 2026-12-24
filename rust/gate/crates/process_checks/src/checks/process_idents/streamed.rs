// A git call's lines read as git writes them, for an output too long to hold.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::Command;

use l7r_base::spawn::{started, Started};

// `each` given every line `git -C <root> <args>` prints, in order and as `str::lines` cuts them; whether git started and ended well,
// which is known only once `each` has had them all.
pub(super) fn git_each(root: &Path, args: &[&str], each: &mut dyn FnMut(&str)) -> bool {
    let mut child = match started(Command::new("git").arg("-C").arg(root).args(args)) {
        Ok(Started::Running(child)) => child,
        // a test's answer, given whole
        given => {
            let Some(o) = given.ok().and_then(|g| g.ended().ok()) else {
                return false;
            };
            String::from_utf8_lossy(&o.stdout).lines().for_each(each);
            return o.status.success();
        }
    };
    // read beside the lines and dropped: git stops where the pipe of its complaints is full
    let said = child.stderr.take();
    let said = std::thread::spawn(move || {
        said.map(|mut said| std::io::copy(&mut said, &mut std::io::sink()))
    });
    let mut line = Vec::new();
    if let Some(mut out) = child.stdout.take().map(BufReader::new) {
        while out.read_until(b'\n', &mut line).unwrap_or(0) > 0 {
            String::from_utf8_lossy(&line).lines().for_each(&mut *each);
            line.clear();
        }
    }
    let _ = said.join();
    child.wait().is_ok_and(|status| status.success())
}
