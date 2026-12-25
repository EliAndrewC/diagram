// The files a loop waits on, over the loops of 2026-12-24 and the ones the notice is for.

use super::files;

// Asserts WAIT_BOUNDED_BY_PRODUCER.dead_waiter_reported.
#[test]
fn a_loop_waits_on_the_files_its_end_reads() {
    for (cmd, want) in [
        ("until grep -q X /t/a.log; do sleep 3; done", &["/t/a.log"][..]),
        ("D=/t/a.log; until grep -q X $D /t/b.log $D\ndo sleep 3; done", &["/t/a.log", "/t/b.log"]),
        ("while true; do grep -q X /t/a.log && break; sleep 3; done; tail /t/b.log", &["/t/a.log"]),
        ("while sleep 5; do grep -q X /t/a.log && exit; done", &["/t/a.log"]),
        // a process ends it, and the log is read after
        ("while pgrep -f 'tmp/pa[.]sh' >/dev/null; do sleep 3; done; tail -6 /t/a.log; grep -q ok /t/a.log", &[]),
        // a clock ends it, whatever its body reads
        ("while [ $(date +%s) -lt $e ]; do awk 1 /sys/fs/cgroup/memory.stat | grep x /t/a.log; sleep 15; done", &[]),
        ("until grep -q '^full' /proc/pressure/memory.x; do sleep 3; done", &[]),
        ("grep x /t/a.log; sleep 3", &[]),
    ] {
        assert_eq!(files(cmd), want, "{cmd}");
    }
}
