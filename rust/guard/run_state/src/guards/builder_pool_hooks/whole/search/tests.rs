// A kill that reaches the container's keep-alive by name or pid, judged over a made `/proc` and never run.

use std::path::Path;

use super::super::{refusal, WHOLE};
use super::keep_alive;

// A process `pid` of `parent` under `dir`, its command line's words apart by spaces here.
fn add(dir: &Path, pid: &str, parent: &str, line: &str, comm: &str) {
    let at = dir.join(pid);
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("cmdline"), line.replace(' ', "\0") + "\0").unwrap();
    std::fs::write(at.join("comm"), format!("{comm}\n")).unwrap();
    std::fs::write(
        at.join("stat"),
        format!("{pid} ({comm}) S {parent} {pid} {pid} 0"),
    )
    .unwrap();
}

// The container's own: init 1 and its sleep 7, beside another child of 1's, a session's sleep under 40, and one that lost its parent.
fn proc(tag: &str) -> l7r_base::tempdir::TempDir {
    let p = l7r_base::tempdir::TempDir::new(tag);
    add(&p, "1", "0", "tini -- sleep infinity", "tini");
    add(&p, "7", "1", "sleep infinity", "sleep");
    add(&p, "9", "1", "pulseaudio -n", "pulseaudio");
    add(&p, "41", "40", "sleep 300", "sleep");
    add(&p, "60", "1", "sleep infinity", "sleep");
    p
}

// Whether `cmd` is refused naming the keep-alive.
fn names_the_sleep(cmd: &str, proc: &Path) -> bool {
    let said = refusal(cmd, proc).unwrap_or_default();
    said.contains("reaches pid 7 (sleep infinity)")
}

// Asserts CONTAINER_KILL_REFUSED.keep_alive.
#[test]
fn the_keep_alive_is_init_s_first_child_that_runs_its_command() {
    let pids = |p: &Path| -> Vec<String> { keep_alive(p).into_iter().map(|s| s.live.0).collect() };
    let p = proc("t71-keep");
    assert_eq!(pids(&p), ["7", "1"]);
    for gone in ["7", "60"] {
        std::fs::remove_dir_all(p.join(gone)).unwrap();
    }
    assert_eq!(pids(&p), ["1"]);
    assert!(pids(&p.join("none")).is_empty());
}

// Asserts CONTAINER_KILL_REFUSED.keep_alive.
#[test]
fn a_kill_reaching_the_keep_alive_is_refused_naming_it() {
    let p = proc("t71-refused");
    for cmd in [
        "pkill sleep",
        "pkill -9 slee",
        "pkill -f infinity",
        "pkill -f 'sleep infinity$'",
        "pkill -f '[s]leep inf'",
        "pkill -x sleep 2>/dev/null",
        "pkill -fx 'sleep infinity'",
        "pkill -i SLEEP",
        "pkill --ignore-case --signal TERM SLEEP",
        "pkill -term sleep",
        "pkill -TRAP sleep",
        "pkill --queue 5 sleep",
        "pkill --ns 5",
        "killall --older-than 5m sleep",
        "pkill -n sleep",
        "pkill -u agent 2> /dev/null",
        "pkill -v python",
        "pkill -v -P 40 sleep",
        "pkill -g 7",
        "pkill -s7 sleep",
        "pkill --session=7",
        "pkill -f -- infinity",
        "pkill -f '(sleep infinity'; pkill sleep",
        "n=sleep; pkill \"$n\"",
        "pkill -f \"${n:-}\"",
        "sudo /usr/bin/pkill sleep",
        "killall sleep",
        "killall -9 python sleep",
        "killall /bin/sleep",
        "killall -I SLEEP",
        "killall -r '^sl'",
        "killall --regexp --ignore-case '^SL'",
        "killall -s TERM sleep",
        "killall -u agent",
        "kill 7",
        "kill -9 7",
        "kill -- -7",
        "kill 41 7",
        "p=7; kill $p",
        "p='41 7'; kill $p",
        "kill $(pgrep x || echo 7)",
        "kill $(pgrep sleep)",
        "kill $(pgrep -d, -f infinity)",
        "kill $(pgrep -P 1)",
        "p=$(pgrep -x sleep | head -n 1) && kill $p",
        "kill $(pidof sleep)",
    ] {
        let right = names_the_sleep(cmd, &p);
        assert!(right, "{cmd}");
    }
    let init = refusal("pkill tini", &p).unwrap_or_default();
    assert!(init.contains("reaches pid 1 (tini -- sleep infinity)"));
    let parent = refusal("pkill -P $(pgrep x || echo 0)", &p).unwrap_or_default();
    assert!(parent.contains("reaches pid 1 "));
    assert_eq!(refusal("pkill -P 1 x", &p).as_deref(), Some(WHOLE));
    assert_eq!(refusal("kill $(pidof tini)", &p).as_deref(), Some(WHOLE));
}

// Asserts CONTAINER_KILL_REFUSED.carried_kill.
#[test]
fn a_kill_carried_by_a_pipe_or_another_shell_is_refused_too() {
    let p = proc("t71-carried");
    for cmd in [
        "pgrep sleep | xargs kill",
        "pgrep -f infinity | grep -v 41 | head -n 1 | xargs -r kill -9",
        "pidof sleep | xargs -I{} kill {}",
        "(pgrep sleep) | xargs kill",
        "pgrep sleep | while read -r p; do kill $p; done",
        "echo sleep | xargs pkill",
        "echo 7 | xargs sh -c 'kill 7'",
        "bash -c 'pkill sleep'",
        "sudo sh -xc \"kill 7\"",
        "p=7; bash -c \"kill $p\"",
        "bash -c \"kill $(pgrep sleep)\"",
        "bash -c 'sh -c \"pkill sleep\"'",
        "eval pkill sleep",
        "eval 'kill 7'",
        "bash <<'E'\npkill sleep\nE",
        "echo 'pkill sleep' | sh",
        "echo pkill sleep | bash -s",
    ] {
        let right = names_the_sleep(cmd, &p);
        assert!(right, "{cmd}");
    }
}

// Asserts CONTAINER_KILL_REFUSED.keep_alive.
#[test]
fn a_kill_of_another_process_or_a_question_passes() {
    let p = proc("t71-passes");
    for cmd in [
        "pkill -f 'sleep 300'",
        "pkill -x slee",
        "pkill SLEEP",
        "pkill -P 40 sleep",
        "pkill -P40",
        "pkill --parent 40 sleep",
        "pkill -t pts/3",
        "pkill -F /tmp/x.pid",
        "pkill -f \"$unknown\"",
        "pkill -f '(unclosed'",
        "pkill",
        "pkill -9",
        "pkill -P",
        "pkill --echo python",
        "pkill -0 sleep",
        "pkill --signal 0 sleep",
        "pgrep sleep",
        "pgrep -af infinity; kill 41",
        "pidof sleep",
        "killall python",
        "killall -r '^py'",
        "killall SLEEP",
        "killall -0 sleep",
        "killall -s 0 sleep",
        "killall",
        "kill 41",
        "kill -7 41",
        "kill -0 7",
        "kill 41 7>/dev/null",
        "kill 41 7> /dev/null",
        "kill %7",
        "sleep 100 & p=$!; kill $p",
        "kill $(pgrep -P 40 sleep)",
        "kill $(pgrep -f 'sleep 300')",
        "kill $(pidof -o 7 python)",
        "echo pkill sleep",
        "pgrep -f 'sleep 300' | xargs kill",
        "echo 7; cat /tmp/x.pid | xargs kill",
        "echo 7; ls | while read p; do kill $p; done",
        "bash -c 'kill 41'",
        "bash -c 'pkill -f \"sleep 300\"'",
        "bash pkill sleep",
        "bash --rcfile pkill",
        "p='sh -c \"$p\"; kill'; sh -c \"$p\"",
        "eval \"$setup\"; kill 41",
        "git commit -m 'pkill sleep'",
    ] {
        assert_eq!(refusal(cmd, &p), None, "{cmd}");
    }
    // `-v` spares the sleep and ends its init
    let init = refusal("pkill -v sleep", &p).unwrap_or_default();
    assert!(init.contains("reaches pid 1 "));
    // no /proc to read: only the pids 1 and -1 are known
    assert_eq!(refusal("pkill sleep; kill 7", &p.join("none")), None);
}

// Asserts CONTAINER_KILL_REFUSED.fallback_target.
// A name built from itself stays bounded, and a target of 1 is still seen through it.
#[test]
fn a_name_doubled_many_times_is_judged_in_bounds() {
    let p = proc("t71-bounds");
    let long = format!("p=1{}; kill $p", "; p=$p$p".repeat(40));
    assert_eq!(refusal(&long, &p).as_deref(), Some(WHOLE));
}
