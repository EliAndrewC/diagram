// What else is busy on the host. The other containers contend with this one for its CPU, disk and memory and cannot be seen from
// inside it, so a sample holds these readings beside its own:
//
// - Pressure, host and own ([`psi`]): `/proc/pressure/{io,cpu,memory}` is the whole host's, every container on it; the cgroup's
//   `io.pressure`, `cpu.pressure` and `memory.pressure` are this container's alone. Each is `[avg10, avg60, avg300]` of its `some`
//   or `full` line, under `host` and `own`. The host's well above our own is another container's load.
// - Every other container's load ([`add`]), by one call of `host-diag`, a read-only door to the host (an `ssh` over a socket). It
//   reads each `libpod-*.scope` under `/sys/fs/cgroup/user.slice`, a `conmon` scope left out. This container is the scope whose
//   `memory.current` is within [`OWN_WITHIN`] of the cgroup's own, read just after the call; every other is an `others` entry: the
//   first 12 characters of its scope's id, `mem`, `proc`, `io_full` and `cpu_some` (`[avg10, avg60, avg300]`), `cpu_us`, `rbytes`
//   and `wbytes` summed over its devices, and `cpu_cores`, the cores it used since the sampler's last reading of the same scope.
// - The shared memory cap: every Claude container sits in one slice, whose `memory.max` is the cap the host's own watchers warn and
//   kill at. What counts against it there is process memory, `anon` + `kernel` of `memory.stat`, never `memory.current`, which also
//   holds the file cache that the kernel frees on demand and can be several times as much. So each `others` entry carries that sum
//   as `proc` beside `mem`, and the row a `shared`: the slice's `max` and `used` (the same sum, the conmon scopes' included), read
//   whether or not this container's scope is matched.
//
// An unknown reading never holds a sample up. With no `host-diag`, a call that fails, says nothing or runs past [`TIMEOUT_MS`] (its
// process group killed), and a reading where no scope or more than one matches this container, the row holds `others_unknown` with
// why, and no `others`; the adjuster (`adjust.rs`) then sees no other container.
//
// `host-diag` is the only program started to take a sample, because there is no other way to see the host's cgroups; what it costs
// is in `docs/process/audits/host-contention.md`.

use std::collections::BTreeMap;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Map, Value};

// The `host-diag` client unless `L7R_HOST_DIAG` names another (empty: none).
pub const HOST_DIAG: &str = "/host-scripts/claude-diagnostics/client/host-diag";
// The milliseconds a call may take before it is killed and the reading is unknown. GUESS: about ten times the 0.56 s a call was
// measured to take, and half the sampler's ten-second interval, so a stuck call never costs a sample.
pub const TIMEOUT_MS: u64 = 5000;
// How near a scope's `memory.current` must be to this container's to be this container. GUESS: the two figures are read about 0.2 s
// apart, and this container's was measured to move less than 1% in a second.
pub const OWN_WITHIN: f64 = 0.02;

// The command the host runs: each scope a `scope <id>` line, then its figures, every figure's line prefixed; then each slice the
// scopes sit in, its `slice max`, `slice anon` and `slice kernel` lines.
pub const SCRIPT: &str = r#"L=$(find /sys/fs/cgroup/user.slice -maxdepth 7 -name 'libpod-*.scope' ! -name '*conmon*' 2>/dev/null); for d in $L; do b=${d##*/libpod-}; echo "scope ${b%.scope}"; echo "mem $(cat $d/memory.current 2>/dev/null)"; grep -E '^(anon|kernel) ' $d/memory.stat 2>/dev/null | sed 's/^/stat /'; sed 's/^/io /' $d/io.pressure 2>/dev/null; sed 's/^/cpu /' $d/cpu.pressure 2>/dev/null; grep '^usage_usec' $d/cpu.stat 2>/dev/null; sed 's/^/iostat /' $d/io.stat 2>/dev/null; done; for p in $(for d in $L; do echo ${d%/*}; done | sort -u); do echo "slice max $(cat $p/memory.max 2>/dev/null)"; grep -E '^(anon|kernel) ' $p/memory.stat 2>/dev/null | sed 's/^/slice /'; done"#;

// A pressure file's `[avg10, avg60, avg300]` on its `kind` (`some`, `full`) line.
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

// The pressure averages of one place: `io_full`, `cpu_some`, `mem_full`, each left out where its file does not give it. `file` is
// the path of a resource's pressure file there.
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

// Pressure as `(host, own)`, each an object of [`place`]'s.
#[must_use]
pub fn psi(proc: &Path, cgroup: &Path) -> (Value, Value) {
    let host = place(&|r| proc.join("pressure").join(r));
    let own = place(&|r| cgroup.join(format!("{r}.pressure")));
    (host, own)
}

// One scope of the host's reading.
#[derive(Debug, Clone, PartialEq)]
pub struct Scope {
    pub id: String,
    pub mem: Option<u64>,
    pub io_full: Option<[f64; 3]>,
    pub cpu_some: Option<[f64; 3]>,
    pub cpu_us: Option<u64>,
    pub rbytes: u64,
    pub wbytes: u64,
    // `memory.stat`'s `anon` and `kernel`.
    pub anon: Option<u64>,
    pub kernel: Option<u64>,
}

impl Scope {
    // Its process memory, as the shared cap counts it: `anon` + `kernel`; none where either is unread.
    #[must_use]
    pub fn proc(&self) -> Option<u64> {
        Some(self.anon? + self.kernel?)
    }
}

// The containers' slice as [`SCRIPT`]'s output gives it: `(max, used)`, its `memory.max` and its anon + kernel; none where it
// has no cap (`max`), a figure is unread, or the scopes sit in more than one slice (which one caps them is not known).
#[must_use]
pub fn shared(text: &str) -> Option<(u64, u64)> {
    let lines: Vec<&str> = text
        .lines()
        .filter_map(|l| l.strip_prefix("slice "))
        .collect();
    let get = |key: &str| -> Option<u64> {
        let mut found = lines
            .iter()
            .filter_map(|l| l.strip_prefix(key)?.strip_prefix(' '));
        let one = found.next()?;
        found.next().is_none().then(|| one.trim().parse().ok())?
    };
    Some((get("max")?, get("anon")? + get("kernel")?))
}

// [`SCRIPT`]'s output as its scopes, in order.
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
                anon: None,
                kernel: None,
            });
            continue;
        }
        let Some(s) = out.last_mut() else { continue };
        match tag {
            "mem" => s.mem = rest.trim().parse().ok(),
            "io" => s.io_full = s.io_full.or_else(|| avgs(rest, "full")),
            "cpu" => s.cpu_some = s.cpu_some.or_else(|| avgs(rest, "some")),
            "usage_usec" => s.cpu_us = rest.trim().parse().ok(),
            "stat" => match rest.split_once(' ') {
                Some(("anon", n)) => s.anon = n.trim().parse().ok(),
                Some(("kernel", n)) => s.kernel = n.trim().parse().ok(),
                _ => {}
            },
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

// The pauses of a wait that looks again and again: 1 ms, then twice the last, up to `most_ms`, so a wait that is short ends soon
// after its event and a long one costs few looks.
pub fn looks(most_ms: u64) -> impl FnMut() -> Duration {
    let mut next = 1;
    move || {
        let pause = Duration::from_millis(next);
        next = (next * 2).min(most_ms);
        pause
    }
}

// `argv` run with its standard output read, killed with its process group past `timeout`: the output, or why there is none.
//
// # Errors
// The spawn's error, the timeout, a non-zero exit or an empty output, as a line.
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
    let mut looks = looks(20);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(looks()),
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

// The process group `pgid` sent `KILL`, so that the call's `ssh` and its proxy both end, through `l7r_base::signal`, which never
// signals group 0 or 1.
fn kill_group(pgid: u32) {
    use l7r_base::signal::{send, Target, SIGKILL};
    send(Target::Group(pgid), SIGKILL);
}

// The last reading's CPU of each scope: when (seconds), and its `usage_usec`.
pub type Last = BTreeMap<String, (u64, u64)>;

// The others, written into `row` as `others` or `others_unknown`. `own_mem` is this container's `memory.current` read after the
// call; `last` the previous reading's CPU, updated here for the next.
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
        Ok(text) => {
            if let Some((max, used)) = shared(&text) {
                fields.insert("shared".to_owned(), json!({"max": max, "used": used}));
            }
            parse(&text)
        }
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
        let mut o = json!({"id": short(&s.id), "mem": s.mem, "proc": s.proc(), "io_full": s.io_full, "cpu_some": s.cpu_some, "cpu_us": s.cpu_us,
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
