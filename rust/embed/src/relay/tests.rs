// The way to the container's one server.

use std::cell::Cell;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixListener};
use std::process::Command;
use std::sync::Mutex;

use karo_os::tempdir::TempDir;

use super::{command, Relay};
use crate::testkit::{in_a_thread, own, stand, Stand};
use crate::{Network, Options};

fn texts(t: &[&str]) -> Vec<String> {
    t.iter().map(|s| (*s).to_owned()).collect()
}

#[expect(clippy::unnecessary_wraps, reason = "an opener's signature")]
fn refusing(_: &Options) -> Result<Box<dyn Network>, String> {
    Ok(Box::new(Stand {
        fail: true,
        batches: Vec::new(),
    }))
}

fn sh(script: &str) -> Command {
    let mut c = Command::new("bash");
    c.args(["-c", script]).stderr(std::process::Stdio::piped());
    c
}

#[test]
fn searches_at_once_share_one_server_and_get_the_vectors_of_one_process() {
    let dir = TempDir::new("embed-relay");
    let o = own(dir.path(), 1);
    let t = crate::tok::load(dir.path()).unwrap();
    let asked = texts(&["a", "b", "a b", "b a b", "c"]);
    let alone = crate::serve::embed(&t, stand(&o).unwrap().as_mut(), &asked, o.batch).unwrap();
    std::thread::scope(|s| {
        for _ in 0..3 {
            s.spawn(|| {
                let start = || in_a_thread(&o, stand);
                let mut r = Relay::new(&o, &start, |_| ());
                assert_eq!(r.ask(&[]), Ok((Vec::new(), 0)));
                assert_eq!(r.ask(&asked).as_ref(), Ok(&alone));
            });
        }
    });
}

#[test]
fn a_server_that_refuses_ends_or_cannot_start_is_said_in_its_words() {
    let dir = TempDir::new("embed-lost");
    let o = own(&dir.path().join("refuses"), 1);
    let start = || in_a_thread(&o, refusing);
    let said = Relay::new(&o, &start, |_| ()).ask(&texts(&["a"]));
    assert_eq!(said, Err("refused whole".to_owned()));
    let o = own(&dir.path().join("ends"), 1);
    static SAID: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let start = || sh("echo no runtime >&2; exit 3");
    let mut r = Relay::new(&o, &start, |l| SAID.lock().unwrap().push(l.to_owned()));
    assert!(r.ask(&[]).unwrap_err().contains("exit status: 3"));
    assert_eq!(*SAID.lock().unwrap(), ["no runtime"]);
    let start = || Command::new("/no/such/program");
    let said = Relay::new(&o, &start, |_| ()).ask(&[]).unwrap_err();
    assert!(said.starts_with("the server could not be started"));
    let mut r = Relay::new(&o, &start, |_| ());
    r.wait = std::time::Duration::ZERO;
    assert_eq!(r.ask(&[]), Err("no server answered in 0 s".to_owned()));
}

// A server killed, as the memory guard kills one: the search ends, and no second server is started at the same size.
#[test]
fn a_server_killed_is_said_and_never_started_again() {
    let dir = TempDir::new("embed-gone");
    let o = own(&dir.path().join("killed"), 1);
    let starts = Cell::new(0);
    let start = || {
        starts.set(starts.get() + 1);
        sh("kill -9 $$")
    };
    let said = Relay::new(&o, &start, |_| ())
        .ask(&texts(&["a"]))
        .unwrap_err();
    assert!(said.contains("signal: 9"), "{said}");
    assert_eq!(starts.get(), 1);

    // another search's server, gone with this one's request
    let o = own(&dir.path().join("mute"), 1);
    let at = SocketAddr::from_abstract_name(crate::host::name(&o)).unwrap();
    let mute = UnixListener::bind_addr(&at).unwrap();
    let hung_up = std::thread::spawn(move || mute.accept().is_ok());
    let said = Relay::new(&o, &start, |_| ())
        .ask(&texts(&["a"]))
        .unwrap_err();
    assert!(said.contains("stopped before it answered"), "{said}");
    assert!(hung_up.join().unwrap());
    assert_eq!(starts.get(), 1);
}

// The server outlives the search, so nothing its starter held may stay open in it: here a file the test's shell holds on 9 and 12.
#[test]
fn a_server_starts_with_no_file_of_its_starter_in_a_group_of_its_own() {
    let dir = TempDir::new("embed-command");
    let o = own(dir.path(), 5);
    let exe = dir.path().join("server");
    std::fs::write(
        &exe,
        "#!/bin/bash\n{ echo \"$@\"; pwd; for f in 9 12; do [ -e /proc/$$/fd/$f ] && echo held $f; done; } >&2\n",
    )
    .unwrap();
    std::fs::set_permissions(&exe, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let c = command(&exe, &o);
    // it is told which cgroup to ask for room, the container's own unless one is named
    let cgroup = std::env::var_os(crate::room::CGROUP).unwrap_or("/sys/fs/cgroup".into());
    let told = (crate::room::CGROUP.as_ref(), Some(cgroup.as_ref()));
    assert!(c.get_envs().any(|e| e == told));
    let args: Vec<_> = c.get_args().collect();
    let held = dir.path().join("held");
    let out = Command::new("bash")
        .args(["-c", "exec 9> \"$0\" 12>&9; cd /; exec bash \"$@\""])
        .arg(&held)
        .args(&args)
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    let m = o.model_dir.display();
    assert_eq!(
        said,
        format!("host --model-dir {m} --runtime none --threads 1 --batch 2 --idle 5\n/\n")
    );
    // as the relay starts it: its words come on the pipe
    let done = command(&exe, &o).spawn().unwrap().wait_with_output();
    assert_eq!(String::from_utf8_lossy(&done.unwrap().stderr), said);
}
