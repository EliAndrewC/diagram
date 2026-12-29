// Who runs the compilers outside the machine's token pool, a sample's `off_pool`. A sample counts every rustc and the pool's
// `holds.jsonl` names the pool's own builds alone, so a burst past the pool's count could not be named once it had ended.
//
// It is read only where a sample holds more rustc than the pool has tokens. Each entry is one cargo: its `pid` and `comm`, how many
// `rustc` it runs outside the pool, its command line (`args`), its `target` directory and the `jobserver` those rustc were named. A
// rustc is in the pool where its `CARGO_MAKEFLAGS` names a fifo under the build slots' directory (the rustc crate's `slot/pool.rs`),
// and by that alone: a cargo that holds a token and compiles at its own `-j 1` is named here too, told apart by its command line.
//
// The count is without the pool's `token-quick`, which is given only at times: a sample one over it with every rustc in the pool
// has no entry. The same read by hand is `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-20/497-t69-cargo-outside-pool/look.sh`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{args_of, read};

// The jobserver of a rustc that was named none.
const NONE: &str = "none";

// The entries for `rustc` (the pids of the sample's compilers) under `proc`, by pid of their cargo, where they are more than the pool
// under `slots` has tokens at the memory `limit`; empty where they are not, or where each is in the pool.
#[must_use]
pub fn of(proc: &Path, slots: &Path, limit: Option<u64>, rustc: &[u32]) -> Vec<Value> {
    use karo_gate_memory::mem_limit;
    use karo_lane::compiler_places;
    let set = compiler_places::read(slots).unwrap_or(compiler_places::TOKENS);
    if rustc.len() <= mem_limit::tokens(limit, set) {
        return Vec::new();
    }
    let pool = format!("fifo:{}/", slots.display());
    let mut runs: BTreeMap<(u32, String, String), usize> = BTreeMap::new();
    for &pid in rustc {
        let env = environ(proc, pid);
        // gone since it was counted: not one that was named no jobserver
        if env.is_empty() {
            continue;
        }
        let server = jobserver(&env);
        if server.starts_with(&pool) {
            continue;
        }
        let by = runner(proc, pid);
        let target = value(&environ(proc, by), "CARGO_TARGET_DIR")
            .or_else(|| out_dir(proc, pid))
            .unwrap_or_default();
        *runs.entry((by, target, server)).or_insert(0) += 1;
    }
    runs.into_iter()
        .map(|((by, target, server), count)| {
            let dir = at(proc, by);
            json!({
                "pid": by, "comm": read(&dir.join("comm")).trim(), "rustc": count, "args": args_of(&dir),
                "target": target, "jobserver": server
            })
        })
        .collect()
}

fn at(proc: &Path, pid: u32) -> PathBuf {
    proc.join(pid.to_string())
}

// The NUL-separated words of a process's `file`; none where it is gone.
fn words(proc: &Path, pid: u32, file: &str) -> Vec<String> {
    let raw = std::fs::read(at(proc, pid).join(file)).unwrap_or_default();
    String::from_utf8_lossy(&raw)
        .split('\0')
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .collect()
}

fn environ(proc: &Path, pid: u32) -> Vec<String> {
    words(proc, pid, "environ")
}

fn value(env: &[String], name: &str) -> Option<String> {
    env.iter()
        .find_map(|w| w.strip_prefix(name)?.strip_prefix('='))
        .map(str::to_owned)
}

// The jobserver `env` names, the last where it names several, as make reads them.
fn jobserver(env: &[String]) -> String {
    value(env, "CARGO_MAKEFLAGS")
        .unwrap_or_default()
        .split_whitespace()
        .filter_map(|w| w.strip_prefix("--jobserver-auth="))
        .next_back()
        .unwrap_or(NONE)
        .to_owned()
}

// Where a rustc writes, which stands for the target directory of a cargo that was given none in its environment.
fn out_dir(proc: &Path, pid: u32) -> Option<String> {
    let args = words(proc, pid, "cmdline");
    args.into_iter().skip_while(|a| a != "--out-dir").nth(1)
}

// The process above `pid`; none at the top, or where either is gone.
fn parent(proc: &Path, pid: u32) -> Option<u32> {
    let status = read(&at(proc, pid).join("status"));
    let above: u32 = status
        .lines()
        .find_map(|l| l.strip_prefix("PPid:"))?
        .trim()
        .parse()
        .ok()?;
    (above > 1 && at(proc, above).exists()).then_some(above)
}

// Whose compiler `pid` is: the nearest cargo above it (a wrapper may stand between), else its parent, else itself.
fn runner(proc: &Path, pid: u32) -> u32 {
    std::iter::successors(parent(proc, pid), |&p| parent(proc, p))
        .find(|&p| read(&at(proc, p).join("comm")).trim() == "cargo")
        .or_else(|| parent(proc, pid))
        .unwrap_or(pid)
}
