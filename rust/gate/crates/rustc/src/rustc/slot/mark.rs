// THE HOLD'S START MARK. A step's `Phase` line is written at its end, so a holder killed mid-run - memguard's kill of the compile
// that put the machine past its line - writes none, and a census of holders read from the event logs misses exactly the holder that
// mattered.
//
// So each slot TAKEN writes one JSON line at its take, before the cargo starts, to `holds.jsonl` beside the slot files - in the
// slot directory, so it is machine-wide as the slots are, and a scratch directory's holds (a test's, a measurement script's) stay
// in that directory: `{"ev": "Hold", "src", "t0", "clone", "make", "step", "crates", "pid", "slot"}`. `slot` is one of `wide`,
// `every` (a workspace coverage build's every counted slot), `small` (the lane), `critical` (`critical.rs`), `overflow` (a wide
// slot the lane overflowed into) or `room` (a room slot past the count, `room.rs`, whichever path took it, `Hold::mark_as`;
// `room-2` any past the first). The shell's tool builds write
// the same line (`scripts/hooks/lib/build-slot.sh`: step `tool-build`, `name` the binary, `who` the slot's signature). THE JOIN: a
// mark is closed by the first `Phase` line of its `clone`, `make`, `step` and `crates` (a tool build's by its `name`) whose `t1` is
// at or after the mark's `t0`; a mark no such line closes is a holder killed, or one still running. A call that holds no slot (past
// the ceiling, no slots, under a holder's mark) writes none: the mark is a hold's, not a compile's.
//
// THE TOKEN A HOLD STARTED ON: the start mark is written before the call's first compiler token is taken (`pool.rs`), so it cannot
// name it, and could not say whether the short builds' own token (`token-quick`) is ever used. So each FIRST token a call joins the
// pool on writes a second line, `{"ev": "Token", "src", "t0", "clone", "make", "pid", "token"}`, to the `FILE` of the tokens'
// directory (the machine's, wherever the slots are), `token` the file's name - `token-quick` or `token-<i>` - read back from the
// open file; a token whose name cannot be read writes none. It follows its hold's mark, the same `pid`, which is the join: a hold's
// token is the first `Token` line of its pid at or after its `t0`. The shell's tool builds write the same line (`build-slot.sh`'s
// `_build_slot_join`). A token a running build grew by writes none: the question is what it started on.
//
// THE WAIT OF A BUILD THAT HAS STARTED: a `slot-wait` `Phase` line is the wait for a call's slot or first token, and says nothing of one
// that runs on one token while the rest are held. So a call that had no further token to take for a second or more writes a third line
// at its end, `{"ev": "Lack", "src", "t0", "pid", "s"}`: `t0` the end, `s` the seconds (`pool.rs`'s `Broker::lacked`, at most what it
// waited). `make sampler-report` sums them. The shell's tool builds write none.
//
// THE FILE'S SIZE (GUESS, a knob in this constant): past 4 MiB, about 20,000 lines of about 200 bytes, the writer moves it aside to
// `holds.1.jsonl` over the last such file and begins again. A hold writes two lines, its mark and its token's, so at 4,000 holds a
// day a file lasts two to three days, and a reader has at least the last of them. Never a refusal: a mark that cannot be written is
// skipped.

use std::fs::File;
use std::io::Write as _;
use std::os::unix::io::AsRawFd as _;
use std::path::Path;
use std::time::{Duration, SystemTime};

use karo_event_log::guards::event_log_hooks::now_stamp;
use serde_json::json;

use super::super::{shown, World};

// The marks' file in the slot directory.
pub(in crate::rustc) const FILE: &str = "holds.jsonl";
// The file moved aside once it passes `ROTATE_BYTES`.
pub(in crate::rustc) const OLD: &str = "holds.1.jsonl";
// The size past which the file is moved aside (the module's GUESS).
pub(in crate::rustc) const ROTATE_BYTES: u64 = 4 << 20;

// The `Phase` step a cargo call's words will write: a clippy pass `lint`, a `--no-run` test build `build`, a `cargo test` `test`,
// any other its subcommand. A coverage build names its own (`around_as`).
pub(in crate::rustc) fn step_of(args: &[String]) -> String {
    match args.first().map(String::as_str) {
        Some("clippy") => "lint".to_owned(),
        Some("test") if args.iter().any(|a| a == "--no-run") => "build".to_owned(),
        Some(word) => word.to_owned(),
        None => String::new(),
    }
}

// The crate the call's `--manifest-path` names, as its `Phase` line shows it; none where it names none.
pub(in crate::rustc) fn crates_of(world: &World, args: &[String]) -> Vec<String> {
    args.iter()
        .position(|a| a == "--manifest-path")
        .and_then(|i| args.get(i + 1))
        .map(|m| vec![shown(world, Path::new(m))])
        .unwrap_or_default()
}

// One hold's mark, written to `dir`'s `FILE` at this instant.
pub(in crate::rustc) fn held(world: &World, dir: &Path, slot: &str, step: &str, crates: &[String]) {
    let row = json!({
        "ev": "Hold",
        "src": "rust",
        "t0": now_stamp(SystemTime::now()),
        "clone": world.root.display().to_string(),
        "make": world.make,
        "step": step,
        "crates": crates,
        "pid": std::process::id(),
        "slot": slot,
    });
    append(dir, &format!("{row}\n"));
}

// The first token a call took, `first`, named by one `Token` line in `dir`'s `FILE`; none where its name cannot be read.
pub(in crate::rustc) fn token(world: &World, dir: &Path, first: &File) {
    if let Some(name) = token_name(first) {
        let row = json!({
            "ev": "Token",
            "src": "rust",
            "t0": now_stamp(SystemTime::now()),
            "clone": world.root.display().to_string(),
            "make": world.make,
            "pid": std::process::id(),
            "token": name,
        });
        append(dir, &format!("{row}\n"));
    }
}

// How long the call whose fifo was `fifo`, in the tokens' directory, had no further token to take, as one `Lack` line in that directory's
// `FILE`; none under a second.
pub(in crate::rustc) fn lacked(fifo: &Path, lacked: Duration) {
    if let Some(dir) = fifo.parent().filter(|_| lacked.as_secs() > 0) {
        let row = json!({
            "ev": "Lack",
            "src": "rust",
            "t0": now_stamp(SystemTime::now()),
            "pid": std::process::id(),
            "s": lacked.as_secs(),
        });
        append(dir, &format!("{row}\n"));
    }
}

// The name of the token file `file` holds open (`token-quick`, `token-3`), read from this process's descriptor table.
pub(in crate::rustc) fn token_name(file: &File) -> Option<String> {
    let path = std::fs::read_link(format!("/proc/self/fd/{}", file.as_raw_fd())).ok()?;
    path.file_name()?.to_str().map(str::to_owned)
}

// `line` appended to `dir`'s `FILE`, the file moved aside first where it has passed `ROTATE_BYTES`; nothing said where it fails.
fn append(dir: &Path, line: &str) {
    let path = dir.join(FILE);
    if std::fs::metadata(&path).is_ok_and(|m| m.len() >= ROTATE_BYTES) {
        let _ = std::fs::rename(&path, dir.join(OLD));
    }
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path);
    if let Ok(mut file) = file {
        let _ = file.write_all(line.as_bytes());
    }
}
