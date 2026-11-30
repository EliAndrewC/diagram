//! WHAT ELSE IS BUSY ON THE HOST (feature 461 T230; the GM 2026-11-30: "do we have monitoring in place to be aware when other
//! Claude Code sessions are busy on the box doing things which contend for resources ... Is that something that you're able to see
//! or observe even indirectly from within your container?"). Two readings beside the sample's own:
//!
//! - PRESSURE, HOST AND OWN ([`psi`]): `/proc/pressure/{io,cpu,memory}` is the host's whole (every container on it), the cgroup's
//!   `io.pressure`, `cpu.pressure` and `memory.pressure` this container's alone; each as `[avg10, avg60, avg300]` of its `some` or
//!   `full` line, under `host` and `own`. Host well above own is another container's load (measured 2026-11-30 about 05:30Z: io full
//!   avg300 host 9.6 against own 8.5, cpu some avg60 11.3 against 10.4).
//! - EVERY OTHER CONTAINER'S LOAD ([`read`]): one call of `host-diag` (`/host-scripts/claude-diagnostics/client/host-diag`, the GM's
//!   read-only door to the host, an `ssh` over a socket), which reads each `libpod-*.scope` under `/sys/fs/cgroup/user.slice`
//!   (a `conmon` scope left out) - its `memory.current`, `io.pressure`, `cpu.pressure`, `cpu.stat`'s `usage_usec` and `io.stat` - in
//!   about 0.2 s (measured 2026-11-30 about 06:35Z; 0.56 s wall and 0.14 s of CPU here the same day). THIS CONTAINER is the scope
//!   whose `memory.current` is within [`OWN_WITHIN`] of the cgroup's own, read just after the call; every other is an `others` entry:
//!   its scope id's first 12, `mem`, `io_full` and `cpu_some` (`[avg10, avg60, avg300]`), `cpu_us` and - from the sampler's last
//!   reading of the same scope - `cpu_cores`, the cores it used between the two; `rbytes` and `wbytes` summed over its devices.
//!
//! UNKNOWN, NEVER A HANG: no `host-diag`, a call that fails, says nothing or runs past [`TIMEOUT_MS`] (its process group killed),
//! and a reading where no scope or two match this container, is `others_unknown` with why, and no `others`. A sample still lands on
//! time; the adjuster (`adjust.rs`) reads an unknown as no other container seen.
//!
//! THE ONE PROGRAM A SAMPLE STARTS: before 461 T230 a sample started none (the module's note, `sampler.rs`); the host's cgroups are
//! not visible from inside the container, so this is the one door, its cost the audit entry's (`dev/audits/host-contention.md`).

use std::collections::BTreeMap;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};

/// The `host-diag` client unless `L7R_HOST_DIAG` names another (empty: none).
pub const HOST_DIAG: &str = "/host-scripts/claude-diagnostics/client/host-diag";
/// The milliseconds a call may take before it is killed and the reading is unknown. GUESS: about ten times the 0.56 s measured
/// 2026-11-30, and half the sampler's ten-second interval, so a stuck call never costs a sample.
pub const TIMEOUT_MS: u64 = 5000;
/// How near a scope's `memory.current` must be to this container's to be this container (the GM's task line, 461 T230: "within
/// 2%"). GUESS: the two figures are read about 0.2 s apart, and this container's moved under 1% a second in the 2026-11-30 reading.
pub const OWN_WITHIN: f64 = 0.02;

/// The command the host runs: each scope a `scope <id>` line, then its figures, every figure's line prefixed.
pub const SCRIPT: &str = r#"for d in $(find /sys/fs/cgroup/user.slice -maxdepth 7 -name 'libpod-*.scope' ! -name '*conmon*' 2>/dev/null); do b=${d##*/libpod-}; echo "scope ${b%.scope}"; echo "mem $(cat $d/memory.current 2>/dev/null)"; sed 's/^/io /' $d/io.pressure 2>/dev/null; sed 's/^/cpu /' $d/cpu.pressure 2>/dev/null; grep '^usage_usec' $d/cpu.stat 2>/dev/null; sed 's/^/iostat /' $d/io.stat 2>/dev/null; done"#;

/// A pressure file's `[avg10, avg60, avg300]` on its `kind` (`some`, `full`) line.
#[must_use]
pub fn avgs(text: &str, kind: &str) -> Option<[f64; 3]> {
    let line = text
        .lines()
        .find(|l| l.split_whitespace().next() == Some(kind))?;
    let get = |key: &str| {
        line.split_whitespace()
            .find_map(|w| w.strip_prefix(key)?.parse::<f64>().ok())
    };
    Some([get("avg10=")?, get("avg60=")?, get("avg300=")?])
}

/// The pressure averages of one place: `io_full`, `cpu_some`, `mem_full`, each left out where its file does not give it. `file` is
/// the path of a resource's pressure file there.
fn place(file: &dyn Fn(&str) -> PathBuf) -> Value {
    let read = |r: &str| std::fs::read_to_string(file(r)).unwrap_or_default();
    let mut out = Map::new();
    for (key, res, kind) in [
        ("io_full", "io", "full"),
        ("cpu_some", "cpu", "some"),
        ("mem_full", "memory", "full"),
    ] {
        if let Some(a) = avgs(&read(res), kind) {
            out.insert(key.to_owned(), json!(a));
        }
    }
    Value::Object(out)
}

/// PRESSURE, HOST AND OWN (the module's note): `(host, own)`, each an object of [`place`]'s.
#[must_use]
pub fn psi(proc: &Path, cgroup: &Path) -> (Value, Value) {
    let host = place(&|r| proc.join("pressure").join(r));
    let own = place(&|r| cgroup.join(format!("{r}.pressure")));
    (host, own)
}

/// One scope of the host's reading.
#[derive(Debug, Clone, PartialEq)]
pub struct Scope {
    pub id: String,
    pub mem: Option<u64>,
    pub io_full: Option<[f64; 3]>,
    pub cpu_some: Option<[f64; 3]>,
    pub cpu_us: Option<u64>,
    pub rbytes: u64,
    pub wbytes: u64,
}

/// [`SCRIPT`]'s output as its scopes, in order.
#[must_use]
pub fn parse(text: &str) -> Vec<Scope> {
    let mut out: Vec<Scope> = Vec::new();
    for line in text.lines() {
        let Some((tag, rest)) = line.split_once(' ') else {
            continue;
        };
        if tag == "scope" {
            out.push(Scope {
                id: rest.trim().to_owned(),
                mem: None,
                io_full: None,
                cpu_some: None,
                cpu_us: None,
                rbytes: 0,
                wbytes: 0,
            });
            continue;
        }
        let Some(s) = out.last_mut() else { continue };
        match tag {
            "mem" => s.mem = rest.trim().parse().ok(),
            "io" => s.io_full = s.io_full.or_else(|| avgs(rest, "full")),
            "cpu" => s.cpu_some = s.cpu_some.or_else(|| avgs(rest, "some")),
            "usage_usec" => s.cpu_us = rest.trim().parse().ok(),
            "iostat" => {
                for w in rest.split_whitespace() {
                    let n = |k: &str| w.strip_prefix(k).and_then(|v| v.parse::<u64>().ok());
                    s.rbytes += n("rbytes=").unwrap_or(0);
                    s.wbytes += n("wbytes=").unwrap_or(0);
                }
            }
            _ => {}
        }
    }
    out
}

/// `argv` run with its standard output read, killed with its process group past `timeout`: the output, or why there is none.
///
/// # Errors
/// The spawn's error, the timeout, a non-zero exit or an empty output, as a line.
pub fn call(argv: &[String], timeout: Duration) -> Result<String, String> {
    use std::os::unix::process::CommandExt as _;
    let (program, words) = argv.split_first().ok_or("no program")?;
    let mut child = Command::new(program)
        .args(words)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    let mut pipe = child.stdout.take().ok_or("no output pipe")?;
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        let _ = pipe.read_to_string(&mut text);
        text
    });
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(20)),
            _ => break None,
        }
    };
    let Some(status) = status else {
        kill_group(child.id());
        let _ = child.wait();
        let _ = reader.join();
        return Err(format!("timed out after {} ms", timeout.as_millis()));
    };
    let text = reader.join().unwrap_or_default();
    if !status.success() {
        return Err(format!("exited {}", status.code().unwrap_or(-1)));
    }
    if text.trim().is_empty() {
        return Err("said nothing".to_owned());
    }
    Ok(text)
}

/// The process group `pgid` sent `KILL`: the call's `ssh` and its proxy alike.
fn kill_group(pgid: u32) {
    extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }
    if let Ok(pid) = i32::try_from(pgid) {
        // SAFETY: kill(2) on the negated group id the call's child leads (process_group(0)); SIGKILL is 9
        unsafe {
            kill(-pid, 9);
        }
    }
}

/// The last reading's CPU of each scope: when (seconds), and its `usage_usec`.
pub type Last = BTreeMap<String, (u64, u64)>;

/// THE OTHERS, written into `row` (the module's note): `others` or `others_unknown`. `own_mem` is this container's
/// `memory.current` read after the call; `last` the previous reading's CPU, updated here for the next.
pub fn add(
    row: &mut Value,
    got: Result<String, String>,
    own_mem: Option<u64>,
    at: u64,
    last: &mut Last,
) {
    let Some(fields) = row.as_object_mut() else {
        return;
    };
    let scopes = match got {
        Ok(text) => parse(&text),
        Err(why) => {
            fields.insert(
                "others_unknown".to_owned(),
                Value::from(format!("host-diag: {why}")),
            );
            return;
        }
    };
    #[expect(clippy::cast_precision_loss, reason = "bytes as a fraction")]
    let near = |s: &Scope| match (s.mem, own_mem) {
        (Some(m), Some(o)) if o > 0 => (m as f64 - o as f64).abs() / o as f64 <= OWN_WITHIN,
        _ => false,
    };
    let own: Vec<&Scope> = scopes.iter().filter(|s| near(s)).collect();
    if own.len() != 1 {
        let why = format!(
            "{} of {} scopes are within {:.0}% of this container's memory.current ({}) - which is this container is not known",
            own.len(),
            scopes.len(),
            OWN_WITHIN * 100.0,
            own_mem.map_or_else(|| "unread".to_owned(), |m| m.to_string())
        );
        fields.insert("others_unknown".to_owned(), Value::from(why));
        return;
    }
    let me = own[0].id.clone();
    let short = |id: &str| id.chars().take(12).collect::<String>();
    fields.insert("own_scope".to_owned(), Value::from(short(&me)));
    let mut others = Vec::new();
    for s in scopes.iter().filter(|s| s.id != me) {
        let mut o = json!({"id": short(&s.id), "mem": s.mem, "io_full": s.io_full, "cpu_some": s.cpu_some, "cpu_us": s.cpu_us,
            "rbytes": s.rbytes, "wbytes": s.wbytes});
        if let (Some(us), Some((t0, us0))) = (s.cpu_us, last.get(&s.id)) {
            if at > *t0 && us >= *us0 {
                #[expect(clippy::cast_precision_loss, reason = "microseconds as cores")]
                let cores = (us - us0) as f64 / ((at - t0) as f64 * 1e6);
                o["cpu_cores"] = Value::from((cores * 1000.0).round() / 1000.0);
            }
        }
        if let Some(map) = o.as_object_mut() {
            map.retain(|_, v| !v.is_null());
        }
        others.push(o);
    }
    last.clear();
    for s in &scopes {
        if let Some(us) = s.cpu_us {
            last.insert(s.id.clone(), (at, us));
        }
    }
    fields.insert("others".to_owned(), Value::from(others));
}

#[cfg(test)]
mod tests;
