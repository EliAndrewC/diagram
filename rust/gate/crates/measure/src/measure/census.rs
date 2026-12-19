// `l7r-gate measure census` (`make census SECONDS=`; 461 T210, the GM 2026-11-29: "measurement / review tasks should default to
// producing reusable metrics-gathering scripts, even if those scripts are rarely used"): A LIVE CENSUS OF EVERY COMPILER PROCESS,
// 461 T162's `t162-census.py` (`docs/records/measurements/2026-11-29/461-t162-builds/`) made a tool, its report `t162-census-report.py` with it.
//
// Each LOOK (every `--every` seconds, 2 by default) is one JSON line: the cgroup's anonymous memory, and for each `rustc` or
// `clippy-driver` process its tree and profile (read from its `--out-dir` under `l7r-cargo-target/`), its crate, whether it runs under
// a build slot (its environment carries `L7R_BUILD_SLOT_HELD`, which the slot's holder and the pre-warm set on the cargo they start),
// its RSS and its ORIGIN - the first ancestor that names it ([`origin`]) - and the RSS of every `l7r-* lane` process and of any other
// `l7r-*` process over 200 MB. It reads `/proc` and the cgroup's `memory.stat` only and writes nothing but its output file.
//
// WHY A COMMAND THAT ENDS AT ITS WINDOW. The sampler (`make sampler`) runs detached for hours and names one largest process a
// sample; a census is a question's measurement, minutes long, at a look every 2 s, so it is a command run with `run_in_background`
// that blocks for `SECONDS` and prints its tables at the end - the end is what wakes its caller. A census past [`MAX_S`] is refused.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::record::args::{parse_with, Spec};
use serde_json::{json, Value};

use super::reply;
use super::task_time::iso_of;
use crate::Reply;

// The longest census, in seconds. GUESS, a knob: four hours, past any question's window so far (461 T162 asked 45 minutes); a longer
// watch is the sampler's job.
pub const MAX_S: f64 = 4.0 * 3600.0;
// The seconds between looks unless `--every` says otherwise: 461 T162's interval.
pub const EVERY_S: f64 = 2.0;
// The RSS, in KiB, past which an `l7r-*` process that is no lane's is written (461 T162's 200 MB).
pub const BIG_KB: u64 = 200_000;
// The folder of the git common directory a census writes to unless `--out` names a file.
pub const DIR: &str = "l7r-census";

const USAGE: &str = "usage: l7r-gate measure census --common <git common dir> (--seconds <n> [--every 2] [--out <file>] | --report <file>)\n";

// Where a look reads the machine.
pub struct Env {
    // `/proc`.
    pub proc: PathBuf,
    // The cgroup's `memory.stat`.
    pub memory_stat: PathBuf,
}

impl Env {
    // The machine's own.
    #[must_use]
    pub fn live() -> Self {
        Self {
            proc: PathBuf::from("/proc"),
            memory_stat: PathBuf::from("/sys/fs/cgroup/memory.stat"),
        }
    }

    fn read(&self, pid: u32, file: &str) -> Vec<u8> {
        std::fs::read(self.proc.join(pid.to_string()).join(file)).unwrap_or_default()
    }

    // A process's `comm` and parent, from its `stat`.
    fn stat(&self, pid: u32) -> Option<(String, u32)> {
        let s = String::from_utf8_lossy(&self.read(pid, "stat")).into_owned();
        let (open, close) = (s.find('(')?, s.rfind(')')?);
        let comm = s.get(open + 1..close)?.to_owned();
        let parent = s
            .get(close + 1..)?
            .split_whitespace()
            .nth(1)?
            .parse()
            .ok()?;
        Some((comm, parent))
    }

    // A process's arguments.
    fn args(&self, pid: u32) -> Vec<String> {
        self.read(pid, "cmdline")
            .split(|b| *b == 0)
            .filter(|a| !a.is_empty())
            .map(|a| String::from_utf8_lossy(a).into_owned())
            .collect()
    }

    // A process's resident set, in KiB.
    fn rss_kb(&self, pid: u32) -> u64 {
        String::from_utf8_lossy(&self.read(pid, "status"))
            .lines()
            .find_map(|l| l.strip_prefix("VmRSS:"))
            .and_then(|v| v.split_whitespace().next()?.parse().ok())
            .unwrap_or(0)
    }

    // Whether a process runs under a build slot.
    fn slotted(&self, pid: u32) -> bool {
        let env = self.read(pid, "environ");
        env.split(|b| *b == 0)
            .any(|kv| kv.starts_with(b"L7R_BUILD_SLOT_HELD="))
    }

    // Every process's pid.
    fn pids(&self) -> Vec<u32> {
        let mut out: Vec<u32> = std::fs::read_dir(&self.proc)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().to_str()?.parse().ok())
            .collect();
        out.sort_unstable();
        out
    }
}

// The ancestors of `pid`, itself first, at most `n`: each pid with its `comm` and arguments.
fn chain(env: &Env, pid: u32, n: usize) -> Vec<(u32, String, Vec<String>)> {
    let (mut out, mut p) = (Vec::new(), pid);
    while p > 1 && out.len() < n {
        let Some((comm, parent)) = env.stat(p) else {
            break;
        };
        out.push((p, comm, env.args(p)));
        p = parent;
    }
    out
}

// WHO STARTED a compiler process: the first ancestor that names it - the pre-warm (`l7r-rust prewarm`), a checks run (`l7r-rust
// <verb>`, `checks:<verb>`), a guard rebuild (a command line naming `l7r-guard.sh`), a tool-profile `cargo` and the wrapper above it
// (`l7r-guard.sh` a guard rebuild, `l7r-gate.sh` a tool rebuild), the landing lane or the correctness tier (`l7r-gate lane`), another
// gate verb (`gate:<verb>`), `rust-analyzer`, else `other`. 461 T162's script also asked whether a line naming `l7r-gate.sh` held
// `--profile tool` in the COMPILER's own arguments, which a rustc's never do, so that arm is not ported: the cargo arm reads it.
#[must_use]
pub fn origin(env: &Env, pid: u32) -> String {
    let up = chain(env, pid, 40);
    for (i, (_, comm, args)) in up.iter().enumerate() {
        let line = args.join(" ");
        let verb = args.get(1).map(String::as_str);
        match (comm.as_str(), verb) {
            ("l7r-rust", Some("prewarm")) => return "prewarm".to_owned(),
            ("l7r-rust", Some(v)) => return format!("checks:{v}"),
            _ if line.contains("l7r-guard.sh") => return "guard-rebuild".to_owned(),
            ("cargo", _)
                if args.iter().any(|a| a == "--profile") && args.iter().any(|a| a == "tool") =>
            {
                let wrapper = up.iter().skip(i + 1).find_map(|(_, _, a)| {
                    let l = a.join(" ");
                    if l.contains("l7r-guard.sh") {
                        Some("guard-rebuild")
                    } else {
                        l.contains("l7r-gate.sh").then_some("tool-rebuild")
                    }
                });
                return wrapper.unwrap_or("tool-rebuild:unknown-wrapper").to_owned();
            }
            ("l7r-gate", Some("lane")) => {
                let which = if args.iter().any(|a| a == "--tier") {
                    "tier"
                } else {
                    "land"
                };
                return format!("lane:{which}");
            }
            ("l7r-gate", Some(v)) => return format!("gate:{v}"),
            ("rust-analyzer", _) => return "rust-analyzer".to_owned(),
            _ => {}
        }
    }
    "other".to_owned()
}

// A compiler's tree and profile from its `--out-dir`: the directory after `l7r-cargo-target/` and the path between it and the last
// part; `?` and the directory where it is not under `l7r-cargo-target/`, `?` and `?` with no `--out-dir`.
#[must_use]
pub fn tree_profile(args: &[String]) -> (String, String) {
    let Some(dir) = args
        .iter()
        .position(|a| a == "--out-dir")
        .and_then(|i| args.get(i + 1))
    else {
        return ("?".to_owned(), "?".to_owned());
    };
    let parts: Vec<&str> = dir.split('/').collect();
    match parts.iter().position(|p| *p == "l7r-cargo-target") {
        Some(k) => {
            let rest = &parts[k + 1..];
            let tree = rest.first().copied().unwrap_or("?").to_owned();
            let prof = rest
                .get(1..rest.len().saturating_sub(1))
                .unwrap_or(&[])
                .join("/");
            (tree, prof)
        }
        None => ("?".to_owned(), dir.clone()),
    }
}

// One look at the machine at `t` (UTC seconds), taken `every` seconds apart.
#[must_use]
pub fn look(env: &Env, t: f64, every: f64) -> Value {
    let anon: u64 = std::fs::read_to_string(&env.memory_stat)
        .unwrap_or_default()
        .lines()
        .find_map(|l| l.strip_prefix("anon "))
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(0);
    let (mut procs, mut lanes) = (Vec::new(), Vec::new());
    for pid in env.pids() {
        let Some((comm, _)) = env.stat(pid) else {
            continue;
        };
        if comm == "rustc" || comm == "clippy-driver" {
            let args = env.args(pid);
            let (tree, prof) = tree_profile(&args);
            let crate_name = args
                .iter()
                .position(|a| a == "--crate-name")
                .and_then(|i| args.get(i + 1))
                .map_or("?", String::as_str);
            // the ancestors above it, each named, a gate's or checks' verb with it
            let above: Vec<String> = chain(env, pid, 12)
                .into_iter()
                .skip(1)
                .map(|(_, c, a)| match a.get(1) {
                    Some(v) if c == "l7r-rust" || c == "l7r-gate" => format!("{c}:{v}"),
                    _ => c,
                })
                .collect();
            procs.push(json!({"comm": comm, "tree": tree, "prof": prof, "crate": crate_name, "slot": env.slotted(pid),
                "origin": origin(env, pid), "rss_kb": env.rss_kb(pid), "chain": above}));
        } else if comm.starts_with("l7r-") {
            let (args, rss) = (env.args(pid), env.rss_kb(pid));
            if args.get(1).is_some_and(|a| a == "lane") || rss > BIG_KB {
                let said: String = args
                    .get(1..)
                    .unwrap_or(&[])
                    .join(" ")
                    .chars()
                    .take(80)
                    .collect();
                lanes.push(json!({"pid": pid, "comm": comm, "args": said, "rss_kb": rss}));
            }
        }
    }
    json!({"t": iso_of(t), "every": every, "anon": anon, "procs": procs, "lanes": lanes})
}

// The census itself: a look every `every` seconds from `clock()` until `secs` have passed (at least one look), each appended to
// `out` as it is taken, `pause` waiting out the rest of each interval.
//
// # Errors
//
// The output file cannot be written.
pub fn sample(
    env: &Env,
    (secs, every): (f64, f64),
    out: &Path,
    (clock, pause): (&mut dyn FnMut() -> f64, &mut dyn FnMut(f64)),
) -> std::io::Result<usize> {
    // a path with no parent (`/`, or empty) is its own: creating it is a no-op and the open below says why it fails
    std::fs::create_dir_all(out.parent().unwrap_or(out))?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(out)?;
    let until = clock() + secs;
    let mut n = 0;
    loop {
        let t0 = clock();
        writeln!(f, "{}", look(env, t0, every))?;
        n += 1;
        let left = until - clock();
        if left <= 0.0 {
            return Ok(n);
        }
        pause((every - (clock() - t0)).max(0.0).min(left));
    }
}

pub mod report;

// `l7r-gate measure census` over `env`, the clock and the pause handed in.
#[must_use]
pub fn run(
    args: &[String],
    env: &Env,
    (clock, pause): (&mut dyn FnMut() -> f64, &mut dyn FnMut(f64)),
) -> Reply {
    let flags = [
        Spec::value("--common"),
        Spec::value("--seconds"),
        Spec::value("--every"),
        Spec::value("--out"),
        Spec::value("--report"),
    ];
    let p = match parse_with(args, &flags, 0) {
        Ok(p) => p,
        Err(why) => return reply(String::new(), format!("{USAGE}{why}\n"), 2),
    };
    let earlier = p.text("--report", "");
    if !earlier.is_empty() {
        return match std::fs::read_to_string(earlier) {
            Ok(text) => reply(report::render(&text), String::new(), 0),
            Err(why) => reply(
                String::new(),
                format!("census: REPORT={earlier}: {why}\n"),
                1,
            ),
        };
    }
    let number = |k: &str, d: &str| {
        p.text(k, d)
            .parse::<f64>()
            .ok()
            .filter(|x| x.is_finite() && *x >= 0.0)
    };
    let (Some(secs), Some(every)) = (number("--seconds", ""), number("--every", "2")) else {
        return reply(
            String::new(),
            format!("{USAGE}census: SECONDS=<n> (and EVERY=, if given) is a number of seconds, e.g. make census SECONDS=600\n"),
            2,
        );
    };
    if secs > MAX_S || every <= 0.0 {
        return reply(
            String::new(),
            format!("census: SECONDS={secs} EVERY={every}: a census runs at most {MAX_S} s (a GUESS knob; a longer watch is make sampler's) at a look every more than 0 s\n"),
            2,
        );
    }
    let out = match p.text("--out", "") {
        "" => {
            let common = p.text("--common", "");
            if common.is_empty() {
                return reply(
                    String::new(),
                    format!("{USAGE}census: --common or --out is needed\n"),
                    2,
                );
            }
            let at = iso_of(clock()).replace(':', "");
            Path::new(common)
                .join(DIR)
                .join(format!("census-{at}.jsonl"))
        }
        o => PathBuf::from(o),
    };
    match sample(env, (secs, every), &out, (clock, pause)) {
        Ok(n) => {
            let text = std::fs::read_to_string(&out).unwrap_or_default();
            reply(
                format!(
                    "census: {n} looks written to {}\n\n{}",
                    out.display(),
                    report::render(&text)
                ),
                String::new(),
                0,
            )
        }
        Err(why) => reply(
            String::new(),
            format!("census: {}: {why}\n", out.display()),
            1,
        ),
    }
}

// The live command's pause between looks: `s` seconds of the wall clock.
fn nap(s: f64) {
    std::thread::sleep(std::time::Duration::from_secs_f64(s));
}

// `l7r-gate measure census ...` on the machine, by the wall clock.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let mut clock = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |d| d.as_secs_f64())
    };
    run(args, &Env::live(), (&mut clock, &mut nap))
}

#[cfg(test)]
mod tests;
