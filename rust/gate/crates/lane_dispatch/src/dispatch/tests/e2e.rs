// The dispatch's tests on real processes: what the kernel, and not this crate, answers. Every other dispatch test stands on described
// ones (`dispatch::stand`), which these hold to what a real one does.

use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use karo_base::poll::until;
use karo_lane_facts::agent;
use karo_lane_facts::agent::lives;
use karo_os::tempdir::TempDir;

use crate::dispatch::builder::{descendants, stop};
use crate::dispatch::{account, alone, builder, prompt_of, start_in, stderr_of};

// A scratch directory with a common directory in it.
fn clone(tag: &str) -> (TempDir, PathBuf) {
    let t = TempDir::new(tag);
    let common = t.path().join(".git");
    std::fs::create_dir_all(&common).unwrap();
    (t, common)
}

const PROC: &str = "/proc";

fn alive(pid: u32) -> bool {
    lives(Path::new(PROC), u64::from(pid), "lane-1")
}

fn within(done: impl FnMut() -> bool) -> bool {
    until(Duration::from_secs(15), Duration::from_millis(1), done)
}

// Real because the gap is the kernel's: the spawn returns before the new program's environment can be read, so an agent read at once
// can read as ended, and `start_in` waits for its marker.
#[test]
fn a_started_agent_reads_alive_at_once() {
    let (t, common) = clone("lane-dispatch-settle");
    let sleep = ["sleep".to_owned(), "5".to_owned()];
    for _ in 0..3 {
        let s = start_in(&common, t.path(), "lane-1", &sleep).unwrap();
        let read = alive(s.pid);
        stop(&[s.pid]);
        assert!(read);
    }
}

// Real because the end is read from a zombie, or from a process already gone: an agent that ends at once is not waited on to
// `SETTLE`.
#[test]
fn an_agent_that_ends_at_once_is_not_waited_on() {
    let (t, common) = clone("lane-dispatch-settle-ended");
    let begun = Instant::now();
    let s = start_in(&common, t.path(), "lane-1", &["true".to_owned()]).unwrap();
    let took = begun.elapsed();
    assert!(took < Duration::from_secs(1), "{took:?}");
    assert!(within(|| !alive(s.pid)));
}

// Real because the streams are the system's: an agent's prompt, longer than the 128 KiB one argument may hold (a brief that carries a
// long refusal), starts it and reaches it whole on its stdin; and its stderr goes to `<output>.err`, its output file holding its stdout
// alone, so that the reap's `ran_out` never reads a line `claude -p` writes to stderr as it starts as the end of its run.
#[test]
fn an_agent_s_long_prompt_reaches_it_whole_and_its_stderr_is_kept_beside_its_output() {
    let (t, common) = clone("lane-dispatch-streams");
    let stand_in = t.path().join("claude");
    karo_gate_core::write_executable(&stand_in, "#!/bin/sh\necho started >&2\nexec wc -c\n");
    let prompt = "x".repeat(300_000);
    let cmd = builder::command(&stand_in.to_string_lossy());
    assert!(cmd.iter().all(|a| a.len() < 1_000), "{cmd:?}");
    let account = account::Chosen::inherit();
    let s = alone::start(&common, t.path(), "lane-1", &cmd, (&prompt, &account)).unwrap();
    let read = |p: &Path| std::fs::read_to_string(p).unwrap_or_default();
    assert!(within(|| read(&s.log).trim() == "300000"));
    assert_eq!(read(&stderr_of(&s.log)), "started\n");
    assert_eq!(read(&prompt_of(&s.log)), prompt);
}

// Real because the environment is the one a started program inherits: an agent is not told the runner's launcher's tree, or its scripts
// would run from there, validation's own tree, and not from the agent's. The test's process is given the variable, which nothing in
// this crate reads.
#[test]
fn an_agent_is_not_handed_the_runner_s_launcher_s_tree() {
    let (t, common) = clone("lane-dispatch-tree");
    std::env::set_var(karo_gate_core::build::TREE, "/the/runner's");
    let sh = ["sh", "-c", "echo \"tree ${KARO_GATE_TREE-none}\""].map(str::to_owned);
    let s = start_in(&common, t.path(), "lane-1", &sh).unwrap();
    assert!(within(
        || std::fs::read_to_string(&s.log).is_ok_and(|o| o == "tree none\n")
    ));
}

// Real because the signal is: a stop ends the agent, and with it a process under it in its group.
#[test]
fn a_stop_ends_the_agent_and_its_whole_group() {
    let t = TempDir::new("lane-dispatch-stop");
    let mut child = Command::new("sh")
        .args(["-c", "sleep 300 & wait"])
        .env(agent::ENV, "lane-1")
        .current_dir(t.path())
        .process_group(0)
        .spawn()
        .unwrap();
    let pid = child.id();
    let below = || descendants(Path::new(PROC), pid);
    assert!(within(|| below().iter().any(|p| alive(*p))));
    let sleeper = below()[0];
    // nothing named, or an id no process can have, sends nothing
    stop(&[]);
    stop(&[u32::MAX]);
    stop(&[pid]);
    assert!(!child.wait().unwrap().success());
    assert!(within(|| !alive(sleeper)));
}
