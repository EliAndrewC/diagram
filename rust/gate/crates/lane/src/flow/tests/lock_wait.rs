// A PROMOTION'S RUNNER STANDS ON A LOCK: the wait on the lane's log names the lock and its holder, `make lane` prints it while it stands,
// and the wait's end takes it away. Without the line, a runner waiting many minutes on the shared tools' lock looks as if it were doing
// nothing.

use l7r_gate_lane_base::log;
use serde_json::json;

use super::{handed, World};
use crate::lane::tests::ask_git as ask;

#[test]
fn make_lane_names_the_holder_of_the_lock_a_runner_waits_on_until_it_has_it() {
    let w = World::new("flow-lock-wait");
    handed(&w.hand_in());
    let pid = std::process::id();
    let line = |event: &str| {
        let v = json!({"tier": "check", "pid": pid, "lock": "/t/tools/lock", "holder": 7, "who": "tool-source.sh refresh", "seconds": 121.0});
        log::append(&w.common, "2026-12-22T18:33:40Z", event, &v).unwrap();
    };
    let said = || ask(&["status"], &w.root).stdout;
    let want = format!("lane: promotion's runner (pid {pid}) waits on /t/tools/lock, 121.0 s at 2026-12-22T18:33:40Z, held by pid 7: tool-source.sh refresh\n");
    line("lock-wait");
    assert!(said().contains(&want), "{}", said());
    line("lock-waited");
    assert!(!said().contains("waits on"), "{}", said());
}

// It would catch promotion said to wait on a builder tree's guard build: the builder it started waits there, and it does not (S110).
#[test]
fn a_builder_s_wait_under_the_runner_is_not_said_as_the_runner_s() {
    let w = World::new("flow-lock-wait-builder");
    let proc = w.root.join("fake-proc");
    let process = |pid: u32, parent: u32, line: &str| {
        let at = proc.join(pid.to_string());
        std::fs::create_dir_all(&at).unwrap();
        std::fs::write(at.join("stat"), format!("{pid} (x) S {parent} 0")).unwrap();
        std::fs::write(at.join("cmdline"), line.replace(' ', "\0")).unwrap();
    };
    let runner = 4_100_000_000;
    process(runner + 1, runner, "/opt/bin/claude -p");
    process(runner + 2, runner + 1, "bash l7r-guard.sh");
    process(runner + 3, runner + 2, "flock -w 600 /t/b3/guard.lock true");
    process(runner + 4, runner, "flock -w 600 /t/tools/lock true");
    let mut waits = crate::lock_wait::Waits::default();
    assert_eq!(crate::lock_wait::look(&mut waits, &proc, runner, 0.0), []);
    let mut said = Vec::new();
    for now in 1..=13 {
        said.extend(crate::lock_wait::look(
            &mut waits,
            &proc,
            runner,
            f64::from(now) * 10.0,
        ));
    }
    let locks: Vec<_> = said.iter().map(|(event, v)| (*event, &v["lock"])).collect();
    assert_eq!(locks, [("lock-wait", &json!("/t/tools/lock"))]);
}
