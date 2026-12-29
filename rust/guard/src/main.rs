// `karo-guard`: the guards' one process. `lib::cli` decides; this prints its reply and exits with its code.

use std::io::{Read, Write};

use karo_os::bounded::{bound, Bounded, OVER};
use karo_os::tempdir::TempDir;

#[global_allocator]
static MEMORY: Bounded = Bounded::new(over);

fn main() {
    karo_text::env::started();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let set = std::env::var("KARO_GUARD_MOST_MB").ok();
    if let Some(most) = bound(args.first().map(String::as_str), set.as_deref()) {
        MEMORY.hold_to(most);
    }
    let mut stdin = String::new();
    if karo_guard::reads_input(args.first().map(String::as_str)) {
        let _ = std::io::stdin().read_to_string(&mut stdin);
    }
    let sandbox = (args.first().map(String::as_str) == Some("--self-check")).then(sandbox);
    let reply = karo_guard::cli(&args, &stdin, &karo_guard::guards());
    print!("{}", reply.stdout);
    eprint!("{}", reply.stderr);
    // `exit` runs no destructor, so the self-check's directory goes first
    drop(sandbox);
    std::process::exit(reply.code);
}

// The end of a hook's call that would hold more memory than its bound; its launcher (scripts/hooks/karo-guard.sh) says and logs it.
fn over() {
    let _ = std::io::stderr().write_all(b"karo-guard: past its memory bound\n");
    std::process::exit(OVER);
}

// The self-check leaves nothing behind: it runs every guard on a fixed input, and the event log would write that input into the log of
// the tree it runs in. So it runs from a fresh empty directory, where every guard's log and state go.
fn sandbox() -> TempDir {
    let dir = TempDir::new("guard-self-check");
    let _ = std::env::set_current_dir(&dir);
    for k in ["GUARD_LOG_DIR", "KARO_EVENTS_DIR", "MEASURE_STATE_DIR"] {
        std::env::set_var(k, dir.path());
    }
    std::env::set_var("HOME", dir.path());
    std::env::set_var("KARO_SELF_CHECK", "1"); // no guard starts a daemon from here
    dir
}
