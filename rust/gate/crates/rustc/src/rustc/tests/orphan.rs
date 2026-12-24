// A token nobody builds on is taken back (`slot/orphan.rs`): a holder with a deleted working directory and no compiler is ended by the
// call waiting for its token, at that call's second look; any other holder is left alone.

use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;

use super::pool::pool_at;
use super::procs::{holds, link, process};
use crate::checks::scratch;
use crate::rustc::slot::orphan::{idle, swept};
use crate::rustc::slot::pool::Wait;

const FIVE_S: Duration = Duration::from_secs(5);
const LOOK: Duration = Duration::from_millis(1);

// A child of this test holding `token` under `dir`, its working directory `cwd`, running `then` with the lock open. It says itself that
// it holds: the token found taken may be another's, as a probe's own descriptor is for the instant a child another test starts holds
// a copy of it.
fn holder(dir: &Path, token: &str, cwd: &Path, then: &str) -> Child {
    let script = format!("exec 9<> \"$1\" && flock 9 && echo held && {then}");
    let mut child = Command::new("bash")
        .args(["-c", &script, "_"])
        .arg(dir.join(token))
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut said = String::new();
    let out = child.stdout.as_mut().unwrap();
    BufReader::new(out).read_line(&mut said).unwrap();
    assert_eq!(said, "held\n");
    child
}

fn world(dir: &Path) -> PathBuf {
    let at = dir.join("world");
    std::fs::create_dir_all(&at).unwrap();
    at
}

fn ended(mut child: Child) {
    let _ = child.kill();
    let _ = child.wait();
}

// Without the taking back, the waiter waits to its ceiling and the token is held for good.
#[test]
fn a_waiter_takes_back_a_token_whose_holder_has_no_compiler_and_no_directory() {
    let dir = scratch("orphan-taken");
    let at = world(&dir);
    let mut child = holder(&dir, "token-0", &at, "exec sleep 60");
    std::fs::remove_dir(&at).unwrap();
    let said = Mutex::new(Vec::new());
    let say = |l: &str| said.lock().unwrap().push(l.to_owned());
    let w = Wait {
        ceiling: FIVE_S,
        notice: Duration::from_millis(1),
        poll: LOOK,
        say: &say,
    };
    let (got, _) = pool_at(&dir, 1, 0).take_first(Some(&w));
    let _ = child.kill();
    let status = child.wait().unwrap();
    assert!(got.is_some());
    // ended by the waiter's SIGTERM, not by this test's kill
    assert_eq!(
        std::os::unix::process::ExitStatusExt::signal(&status),
        Some(15)
    );
    let lines = said.lock().unwrap().join("");
    assert!(
        lines.contains("a compiler token taken back: pid "),
        "{lines}"
    );
}

// A token found taken may be another's for an instant; a holder believed too soon would let the waiter take a token that no holder had.
#[test]
fn a_holder_stands_only_once_it_holds_the_token_itself() {
    let dir = scratch("orphan-holder");
    let other = pool_at(&dir, 1, 0).take_free().unwrap();
    let freed = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(20));
        drop(other);
    });
    let child = holder(&dir, "token-0", &dir, "exec sleep 60");
    let waited = pool_at(&dir, 1, 0).take_free().is_none() && freed.is_finished();
    freed.join().unwrap();
    ended(child);
    assert!(waited);
}

// Over a `/proc` of the test's own, its pids past any the kernel gives, so no look here can end a process.
#[test]
fn a_holder_with_its_directory_or_a_compiler_is_left_alone() {
    let (dir, proc) = (scratch("orphan-spared"), scratch("orphan-proc"));
    let gone = PathBuf::from(format!("{}/world (deleted)", dir.display()));
    let (locked, looked) = ("lock:\t1: FLOCK  ADVISORY  WRITE 1\n", "pos:\t0\n");
    let p = 5_000_000;
    // `pid`, its parent, its working directory, and the file beside the tokens it has open
    let stands = |pid: u32, comm: &str, parent: u32, cwd: &Path, token: &str, lock: &str| {
        let at = process(&proc, pid, comm, parent);
        link(&at, "cwd", cwd);
        holds(&at, 9, &dir.join(token), lock);
    };
    // its directory stands
    stands(p, "bash", 1, &dir, "token-0", locked);
    // its directory is gone: a launcher, its broker - a child holding a token of its own, no compiler under it - and its cargo, with
    // a linker two below that inherited the launcher's token
    stands(p + 1, "bash", 1, &gone, "token-1", locked);
    stands(p + 2, "sleep", p + 1, &gone, "token-2", locked);
    stands(p + 3, "cargo", p + 1, &gone, "token-1", locked);
    stands(p + 4, "bash", p + 3, &gone, "token-1", locked);
    stands(p + 5, "ld", p + 4, &gone, "token-1", locked);
    // its directory gone too, but it only looks at a token, or holds what is no token
    stands(p + 6, "bash", 1, &gone, "token-1", looked);
    stands(p + 7, "bash", 1, &gone, "token-want", locked);
    assert_eq!(idle(&proc, &dir), Vec::<u32>::new());
    // the cargo gone, and what ran under it: the launcher and its broker are idle, and a first look ends nothing
    for pid in [p + 3, p + 4, p + 5] {
        std::fs::remove_dir_all(proc.join(pid.to_string())).unwrap();
    }
    let said = Mutex::new(0);
    let first = swept(&proc, &dir, &[], &|_| *said.lock().unwrap() += 1);
    assert_eq!(first, [p + 1, p + 2]);
    assert_eq!(*said.lock().unwrap(), 0);
}
