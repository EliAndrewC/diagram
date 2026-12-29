// The compiler cache's servers and the process slots they hold (`cache_servers.rs`): one whose run was stopped is ended by the
// next run to start one, no other is, and each is started on few cores.

use std::collections::BTreeMap;
use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use karo_os::signal::SIGTERM;

use super::scratch;
use super::shared::{Place, SERVED};
use crate::rustc::cache_servers::{started, stranded};

const SOCKET: &str = "SCCACHE_SERVER_UDS";

// A process in `proc` by its name and its environment.
fn process(proc: &Path, pid: u32, comm: &str, env: &[String]) {
    let at = proc.join(pid.to_string());
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("comm"), format!("{comm}\n")).unwrap();
    std::fs::write(at.join("environ"), env.join("\0")).unwrap();
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.action_throttled_not_workers.
// Catches a server a build still asks ended, a compile through the cache ended with it, or another program that has its variables.
#[test]
fn only_a_server_whose_socket_s_directory_is_gone_is_stranded() {
    let dir = scratch("stranded");
    let serves = || "SCCACHE_START_SERVER=1".to_owned();
    let at = |run: &str| format!("{SOCKET}={}", dir.join(run).join("socket").display());
    std::fs::create_dir_all(dir.join("live")).unwrap();
    let proc = dir.join("proc");
    process(&proc, 11, "sccache", &[serves(), at("gone")]);
    process(&proc, 12, "sccache", &[serves(), at("live")]);
    process(&proc, 13, "sccache", &[at("gone")]);
    process(&proc, 14, "rustc", &[serves(), at("gone")]);
    process(&proc, 15, "sccache", &[serves()]);
    std::fs::create_dir_all(proc.join("16")).unwrap();
    assert_eq!(stranded(&proc, SOCKET), [11]);
}

// A child of this test that looks like a server on a socket in `dir`, seen in `proc`.
fn server(proc: &Path, beside: &Path, dir: &Path) -> Child {
    let exe = beside.join("sccache");
    if !exe.exists() {
        std::os::unix::fs::symlink("/bin/bash", &exe).unwrap();
    }
    let mut child = Command::new(exe);
    // it waits for a word this test never says, and ends with the test
    child.args(["-c", "read -r _"]).stdin(Stdio::piped());
    child.env("SCCACHE_START_SERVER", "1");
    let child = child.env(SOCKET, dir.join("socket")).spawn().unwrap();
    std::fs::create_dir_all(proc).unwrap();
    let pid = child.id().to_string();
    std::os::unix::fs::symlink(Path::new("/proc").join(&pid), proc.join(&pid)).unwrap();
    child
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.action_throttled_not_workers.
// Catches the threads of a stopped run's server held until it has been idle for half an hour (S2265).
#[test]
fn a_run_that_starts_a_server_ends_the_one_a_stopped_run_left() {
    let place = Place::new(0, SERVED);
    let world = place.world();
    let beside = scratch("stranded-run");
    let mut left = server(&place.proc(), &beside, &beside.join("gone"));
    let mut live = server(&place.proc(), &beside, &beside);
    assert!(place.has(&world));
    assert_eq!(left.wait().unwrap().signal(), Some(SIGTERM));
    let stands = live.try_wait().unwrap().is_none();
    live.kill().unwrap();
    live.wait().unwrap();
    assert!(stands);
}

// The cores the process `pid` may run on.
fn cores(pid: &str) -> String {
    let status = std::fs::read_to_string(format!("/proc/{pid}/status")).unwrap();
    let line = status.lines().find(|l| l.starts_with("Cpus_allowed_list"));
    line.unwrap().to_owned()
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.action_throttled_not_workers.
// Catches a server left on the few cores it was started on, where it waits behind the compilers; and another run's server moved with it.
#[test]
fn a_server_just_started_is_given_every_core() {
    let dir = scratch("cache-cores");
    let (proc, mine) = (dir.join("proc"), dir.join("mine"));
    let mut both = [&mine, &dir.join("other")].map(|of| {
        let child = server(&proc, &dir, of);
        let pid = child.id().to_string();
        let kept = Command::new("taskset")
            .args(["-c", "-p", "0", &pid])
            .output();
        assert!(kept.unwrap().status.success());
        child
    });
    let socket = mine.join("socket").display().to_string();
    let settings = BTreeMap::from([(SOCKET.to_owned(), socket)]);
    let ran = started(&proc, Path::new("/bin/true"), &settings, SOCKET);
    let after = both.each_ref().map(|c| cores(&c.id().to_string()));
    for child in &mut both {
        child.kill().unwrap();
        child.wait().unwrap();
    }
    assert_eq!(ran.code, 0, "{}", ran.stderr);
    assert_eq!(after, [cores("self"), "Cpus_allowed_list:\t0".to_owned()]);
}

// Asserts SETTING_CHANGED_WITHOUT_TASK.action_throttled_not_workers.
// Catches a server started on every core, which has two threads for each.
#[test]
fn a_server_is_started_on_four_cores_at_most() {
    let place = Place::new(0, SERVED);
    let world = place.world();
    let script = "#!/bin/sh\necho \"$1 $(nproc)\" >> \"$0.asked\"\n";
    std::fs::write(&place.exe, script).unwrap();
    let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
    std::fs::set_permissions(&place.exe, mode).unwrap();
    assert!(place.has(&world));
    let asked = std::fs::read_to_string(place.exe.with_extension("asked")).unwrap();
    let cores = asked.trim().strip_prefix("--start-server ").unwrap();
    assert!((1..=4).contains(&cores.parse::<u32>().unwrap()), "{asked}");
}
