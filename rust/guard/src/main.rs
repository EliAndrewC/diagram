// `l7r-guard`: the guards' one process. `lib::cli` decides; this prints its reply and exits with its code.

use std::io::Read;

use l7r_base::tempdir::TempDir;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut stdin = String::new();
    if !matches!(
        args.first().map(String::as_str),
        Some(
            "--version"
                | "--self-check"
                | "--idle-tests"
                | "--agent-stall"
                | "--escalation"
                | "--review-round"
                | "--stall-watchdog"
                | "--scratch-sweep"
                | "--finished-run"
                | "permit"
                | "dropped"
                | "deps"
                | "trace"
                | "bench"
                | "messages"
        )
    ) {
        let _ = std::io::stdin().read_to_string(&mut stdin);
    }
    let sandbox = (args.first().map(String::as_str) == Some("--self-check")).then(sandbox);
    let reply = l7r_guard::cli(&args, &stdin, &l7r_guard::guards());
    print!("{}", reply.stdout);
    eprint!("{}", reply.stderr);
    // `exit` runs no destructor, so the self-check's directory goes first
    drop(sandbox);
    std::process::exit(reply.code);
}

// The self-check leaves nothing behind: it runs every guard on a fixed input, and the event log would write that input into the log of
// the tree it runs in. So it runs from a fresh empty directory, where every guard's log and state go.
fn sandbox() -> TempDir {
    let dir = TempDir::new("guard-self-check");
    let _ = std::env::set_current_dir(&dir);
    for k in ["GUARD_LOG_DIR", "L7R_EVENTS_DIR", "MEASURE_STATE_DIR"] {
        std::env::set_var(k, dir.path());
    }
    std::env::set_var("HOME", dir.path());
    std::env::set_var("L7R_SELF_CHECK", "1"); // no guard starts a daemon from here
    dir
}
