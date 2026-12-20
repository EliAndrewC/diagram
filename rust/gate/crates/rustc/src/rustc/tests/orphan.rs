// A TOKEN NOBODY BUILDS ON IS TAKEN BACK (497 T12, `slot/orphan.rs`): a holder with a deleted working directory and no compiler is
// ended by the call waiting for its token, at its second look; any other holder is left alone.

use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;

use l7r_base::poll::until;

use super::pool::{comes_to, pool_at};
use crate::checks::scratch;
use crate::rustc::slot::orphan::{idle, swept};
use crate::rustc::slot::pool::Wait;

const FIVE_S: Duration = Duration::from_secs(5);
const LOOK: Duration = Duration::from_millis(5);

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

// RED ON THE OLD CODE: the waiter waited to its ceiling, the token held for good.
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
        notice: Duration::from_millis(20),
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

// 497 r658, 2026-12-20: the token was held by another for an instant, the holder was taken to have it, and the waiter took a token no
// holder had.
#[test]
fn a_holder_stands_only_once_it_holds_the_token_itself() {
    let dir = scratch("orphan-holder");
    let other = pool_at(&dir, 1, 0).take_free().unwrap();
    let freed = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        drop(other);
    });
    let child = holder(&dir, "token-0", &dir, "exec sleep 60");
    let waited = pool_at(&dir, 1, 0).take_free().is_none() && freed.is_finished();
    freed.join().unwrap();
    ended(child);
    assert!(waited);
}

#[test]
fn a_holder_with_its_directory_or_a_compiler_is_left_alone() {
    let dir = scratch("orphan-spared");
    let proc = Path::new("/proc");
    let kill = |pid: u32| l7r_base::signal::send(l7r_base::signal::Target::Process(pid), 9);
    // its directory stands
    let live = holder(&dir, "token-0", &dir, "exec sleep 60");
    // its directory is gone: a launcher, its broker - a child holding a token of its own, no compiler under it - and its cargo, with
    // a linker two below that inherited the launcher's token
    let at = world(&dir);
    let cargo = dir.join("cargo");
    // copied by a child, never this process: a file it wrote itself can be "Text file busy" when run, another test's fork holding it
    // open (451 T268's form; met here by 497 T09's check, 2026-12-20)
    let copy = Command::new("cp").arg("/bin/bash").arg(&cargo).status();
    assert!(copy.unwrap().success());
    let then = format!(
        "{{ (exec 9>&- 8<> '{}'; flock 8; exec sleep 60) & '{}' -c 'bash -c \"sleep 60; :\"; :'; sleep 60; :; }}",
        dir.join("token-2").display(),
        cargo.display()
    );
    let launcher = holder(&dir, "token-1", &at, &then);
    let comm = |pid: u32| std::fs::read_to_string(proc.join(pid.to_string()).join("comm"));
    let under = || crate::rustc::alive::tree(proc, launcher.id());
    // the launcher, the broker, the cargo, its shell and the linker
    assert!(until(FIVE_S, LOOK, || under().len() == 5));
    assert!(comes_to(&dir, 3, 3));
    std::fs::remove_dir(&at).unwrap();
    assert_eq!(idle(proc, &dir), Vec::<u32>::new());
    // the cargo gone, the launcher is idle; its first look ends nothing
    let is_cargo = |pid: &u32| comm(*pid).is_ok_and(|c| c.trim() == "cargo");
    assert!(kill(under().into_iter().find(is_cargo).unwrap()));
    let stands = || idle(proc, &dir).contains(&launcher.id());
    assert!(until(FIVE_S, LOOK, stands));
    let first = swept(proc, &dir, &[], &|_| {});
    assert!(stands());
    assert!(!first.contains(&live.id()));
    for pid in first {
        kill(pid);
    }
    ended(launcher);
    ended(live);
}
