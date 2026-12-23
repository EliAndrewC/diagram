// CASE: A PROMOTION'S RUNNER STANDS ON A LOCK (502 T38): on 2026-12-22 promotion's runner waited 981.9 s for the shared tools' lock and
// nothing but its `rebuild` line said so. The wait on the lane's log names the lock and its holder, `make lane` prints it while it
// stands, and the wait's end takes it away.

use l7r_gate_lane_base::log;
use serde_json::json;

use super::{handed, World};
use crate::lane::tests::ask;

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
