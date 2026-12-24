// PROCESS: `IDLE_SESSION_RUNS_TESTS`
// PROCESS: GUARD_FIRINGS_LOGGED.runner_exempt
//
// `idle-tests-hooks`: an idle session runs the expensive tests in the background. A Stop arms a detached timer, this binary's
// `--idle-tests timer`; a prompt disarms it, aborts a run in progress and says the last verdict once. The timer waits 60 to 120
// minutes of awake time, staggered by the session's name so that a laptop's resume does not start every session at once, and a
// wall-clock jump restarts the wait. It then takes the host-wide lock, holds back while a make runs in the clone, and runs
// `make idle-tests`, its verdict in the store's `idle-log/`. Only a Stop arms, so one idle is at most one run, and a clone unchanged
// since its last green run is recorded as skipped.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use fancy_regex::Regex;
use serde_json::{json, Value};

use l7r_base::log::civil;
use l7r_base::session::Session;
use l7r_hooks::protocol::{Answer, Event, Guard, Reply};

use l7r_base::signal::{send, Target, SIGKILL, SIGTERM};
use l7r_base::state::field;
use l7r_base::tool::{ask, flock};

// The guard.
pub const GUARD: Guard = Guard {
    name: "idle-tests-hooks",
    events: &["Stop", "UserPromptSubmit"],
    matcher: "*",
    decide,
};

// PROCESS: IDLE_SESSION_RUNS_TESTS.arming_off
// Switched off on purpose, and the machinery kept: a Stop arms nothing, so no timer starts and no unattended gate runs. `make
// idle-tests` still works by hand, and a prompt still disarms a timer that is armed. Set this to true to turn the idle runs on again;
// a fixture arms by default, so every test still covers the machinery.
pub const DEF_ARM: bool = false;

static FAILED: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r"^\s*FAIL\S*\s+(\S+)").unwrap_or_else(|e| unreachable!("{e}"))
});
static TRIPWIRE: LazyLock<Regex> = LazyLock::new(|| {
    l7r_base::regex::build(r"tripwire seed\s+(\d+): (?!ok|expected)(.+)")
        .unwrap_or_else(|e| unreachable!("{e}"))
});

// The configuration, and the test seams, which are honored only in a fixture outside this repository's own tree.
#[derive(Debug, Clone)]
pub(crate) struct Config {
    pub tick: f64,
    pub wait_min: u64,
    pub wait_span: u64,
    pub suspend_s: i64,
    pub defer_min: u64,
    pub defer_span: u64,
    pub give_up_s: i64,
    pub clock: String,
    pub run: String,
    pub home: PathBuf,
    pub sessions: PathBuf,
    // A fixture's wait and deferral, in seconds and fractions of one, so that a test need not wait whole seconds.
    pub wait_s: Option<f64>,
    pub defer_s: Option<f64>,
    pub busy: String,
    pub arm: bool,
    pub warning: Option<String>,
    // `IDLE_ROOT`, the arming's handoff to its timer.
    pub root: Option<String>,
    // How long an aborted run gets between TERM and KILL.
    pub grace: Duration,
    // What the armed timer runs as (the binary; a test's stand-in).
    pub exe: PathBuf,
}

impl Config {
    // PROCESS: IDLE_SESSION_RUNS_TESTS.seams_fixture_only
    // The configuration from `vars`, this repository being `own_root` and the working directory `pwd`.
    pub(crate) fn from_vars(vars: &[(String, String)], own_root: &Path, pwd: &str) -> Self {
        let get = |k: &str| {
            vars.iter()
                .find(|(n, v)| n == k && !v.is_empty())
                .map(|(_, v)| v.clone())
        };
        let root = get("IDLE_ROOT").unwrap_or_else(|| pwd.to_owned());
        let seams =
            get("IDLE_FIXTURE").as_deref() == Some("1") && !Path::new(&root).starts_with(own_root);
        let seam = |k: &str| get(k).filter(|_| seams);
        let num = |k: &str, d: u64| seam(k).and_then(|v| v.parse().ok()).unwrap_or(d);
        let signed = |k: &str, d: i64| seam(k).and_then(|v| v.parse().ok()).unwrap_or(d);
        let home = get("HOME").unwrap_or_else(|| "/home/agent".to_owned());
        let stray = vars
            .iter()
            .any(|(n, _)| is_seam_name(n) && n != "IDLE_ROOT");
        Self {
            tick: seam("IDLE_TICK").and_then(|v| v.parse().ok()).unwrap_or(60.0),
            wait_min: num("IDLE_WAIT_MIN", 60),
            wait_span: num("IDLE_WAIT_SPAN", 60),
            suspend_s: signed("IDLE_SUSPEND_S", 300),
            defer_min: num("IDLE_DEFER_MIN", 5),
            defer_span: num("IDLE_DEFER_SPAN", 10),
            give_up_s: signed("IDLE_GIVE_UP_S", 21_600),
            clock: seam("IDLE_CLOCK").unwrap_or_default(),
            run: seam("IDLE_RUN").unwrap_or_default(),
            home: seam("IDLE_HOME").map_or_else(|| Path::new(&home).join(".claude"), PathBuf::from),
            sessions: seam("IDLE_SESSIONS_DIR").map_or_else(|| Path::new(&home).join(".claude/sessions"), PathBuf::from),
            wait_s: seam("IDLE_WAIT_S").and_then(|v| v.parse().ok()),
            defer_s: seam("IDLE_DEFER_S").and_then(|v| v.parse().ok()),
            busy: seam("IDLE_BUSY_CMD").unwrap_or_default(),
            arm: if seams { get("IDLE_ARM").is_none_or(|v| v == "1") } else { DEF_ARM },
            warning: (!seams && stray).then(|| {
                format!(
                    "idle-tests: IDLE_* seams are honored only inside a fixture (IDLE_FIXTURE=1, outside {}) - ignored",
                    own_root.display()
                )
            }),
            root: get("IDLE_ROOT"),
            grace: Duration::from_millis(200),
            exe: std::env::current_exe().unwrap_or_default(),
        }
    }

    fn read() -> Self {
        let vars: Vec<(String, String)> = std::env::vars_os()
            .map(|(k, v)| {
                (
                    k.to_string_lossy().into_owned(),
                    v.to_string_lossy().into_owned(),
                )
            })
            .collect();
        let pwd = std::env::current_dir().unwrap_or_default();
        let own = std::env::var("L7R_GUARD_TREE").map_or_else(|_| pwd.clone(), PathBuf::from);
        Self::from_vars(&vars, &own, &pwd.to_string_lossy())
    }

    fn now(&self) -> i64 {
        if self.clock.is_empty() {
            return now_secs();
        }
        let words: Vec<&str> = self.clock.split_whitespace().collect();
        ask(Path::new("/"), words[0], &words[1..], "")
            .out
            .trim()
            .parse()
            .unwrap_or(0)
    }

    // PROCESS: IDLE_SESSION_RUNS_TESTS.wait_staggered
    fn stagger(&self, name: &str) -> u64 {
        self.wait_min + u64::from(cksum(name)) % (self.wait_span + 1)
    }

    fn deferral(&self, name: &str) -> u64 {
        self.defer_min + u64::from(cksum(name)) % (self.defer_span + 1)
    }
}

// Whether `n` is a seam's name: `IDLE_` and a capital.
fn is_seam_name(n: &str) -> bool {
    n.strip_prefix("IDLE_")
        .is_some_and(|r| r.starts_with(|c: char| c.is_ascii_uppercase()))
}

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(0))
}

// The time in UTC as `YYYYMMDDTHHMMSSZ`, which opens a record's file name.
fn utc() -> String {
    let (y, mo, d, h, mi, s) = civil(u64::try_from(now_secs()).unwrap_or(0));
    format!("{y:04}{mo:02}{d:02}T{h:02}{mi:02}{s:02}Z")
}

// POSIX `cksum` of the text: the CRC of its bytes, then of its length's, inverted. The stagger is hashed by it, so another hash would
// move every session's wait.
pub(crate) fn cksum(text: &str) -> u32 {
    let step = |crc: u32, byte: u8| {
        (0..8).fold(crc ^ (u32::from(byte) << 24), |c, _| {
            if c & 0x8000_0000 == 0 {
                c << 1
            } else {
                (c << 1) ^ 0x04C1_1DB7
            }
        })
    };
    let body = text.bytes().fold(0, step);
    let (mut crc, mut n) = (body, text.len());
    while n > 0 {
        crc = step(crc, u8::try_from(n & 0xff).unwrap_or(0));
        n >>= 8;
    }
    !crc
}

// A field of a JSON state file as text: a string bare, any other value as JSON writes it, and nothing for a missing or null one.
fn state_of(path: &Path, key: &str) -> String {
    let doc: Option<Value> = std::fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok());
    match doc.as_ref().and_then(|d| d.get(key)) {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(v) => v.to_string(),
    }
}

// PROCESS: IDLE_SESSION_RUNS_TESTS.coordinator_tree
// PROCESS: IDLE_SESSION_RUNS_TESTS.main_never
// The session's tree a directory stands in and that tree's name, read by the layout resolver. In the session-clone shape: the clone
// inside `<main>/.clones/`, a linked worktree's being its clone, so that a session in a pool tree arms, disarms and runs its
// clone's idle tests. In the develop branch layout (the registry names the coordinator's tree): the coordinator's tree, from any
// tree. The main checkout itself locates nothing in either.
fn locate(cwd: &str) -> Option<(PathBuf, String)> {
    if !Path::new(cwd).is_dir() {
        return None;
    }
    let layout = l7r_base::layout::Layout::of(Path::new(cwd))?;
    let top = match layout.shape() {
        l7r_base::layout::Shape::Layout => {
            let own = Path::new(cwd)
                .ancestors()
                .find(|d| d.join(".git").exists())?;
            if own.join(".git").is_dir() {
                return None;
            }
            layout.coordinator()
        }
        l7r_base::layout::Shape::Clone => {
            let top = layout.common().parent()?.to_path_buf();
            if !top.to_string_lossy().contains("/.clones/") {
                return None;
            }
            top
        }
    };
    let name = top.file_name()?.to_string_lossy().into_owned();
    Some((top, name))
}

// A file of the idle run's state in the clone's git common directory, never joined onto the tree: the `.git` of the develop branch
// layout's coordinator tree is a file.
fn state_file(clone: &Path, name: &str) -> PathBuf {
    l7r_base::layout::common_dir(clone)
        .unwrap_or_else(|| clone.join(".git"))
        .join(name)
}

fn warn(c: &Config) {
    c.warning.iter().for_each(|w| eprintln!("{w}"));
}

fn decide(event: &Event, _session: &Session) -> Vec<Answer> {
    judge(
        event,
        &Config::read(),
        &std::env::current_dir()
            .unwrap_or_default()
            .to_string_lossy(),
    )
}

pub(crate) fn judge(event: &Event, c: &Config, pwd: &str) -> Vec<Answer> {
    warn(c);
    if event.name == "Stop" && !c.arm {
        return Vec::new(); // switched off: before any look at the tree, since a Stop hook runs on every turn end
    }
    let cwd = Some(field(&event.input, "cwd"))
        .filter(|s| !s.is_empty())
        .unwrap_or(pwd);
    let Some((clone, session)) = locate(cwd) else {
        return Vec::new(); // main, or no git: nothing to arm
    };
    if event.name == "Stop" {
        arm(c, &clone, &session, field(&event.input, "session_id"));
        return Vec::new();
    }
    prompt(c, &clone, &session)
        .map(Answer::Print)
        .into_iter()
        .collect()
}

// A state file or a record, written whole: beside the file under this process's own name, then renamed over it, so a reader sees
// the old document or the new and never an empty or cut one. Do not write either in place: the arming rewrites its state file, to add
// the timer's pid, while the timer it has just started reads it, and a timer that reads it cut short takes the arming for gone and
// exits with no record and no word.
fn write_json(path: &Path, v: &Value) {
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    let _ = std::fs::write(&tmp, serde_json::to_string_pretty(v).unwrap_or_default())
        .and_then(|()| std::fs::rename(&tmp, path));
}

// PROCESS: IDLE_SESSION_RUNS_TESTS.stop_arms
// Arm: the state file and a detached timer; a no-op while one is armed and alive.
fn arm(c: &Config, clone: &Path, session: &str, sid: &str) {
    let sf = state_file(clone, "idle-tests.json");
    if sf.is_file() {
        let pid = state_of(&sf, "timer_pid");
        if !pid.is_empty() && Path::new(&format!("/proc/{pid}")).is_dir() {
            return;
        }
    }
    let mut state = json!({
        "session": session, "session_id": sid, "armed_at": c.now(), "wait_min": c.stagger(session), "timer_pid": null
    });
    write_json(&sf, &state);
    let Ok(log) = File::create(state_file(clone, "idle-tests.log")) else {
        return;
    };
    let root = c
        .root
        .clone()
        .unwrap_or(clone.to_string_lossy().into_owned());
    let spawned = Command::new("setsid")
        .arg("nohup")
        .arg(&c.exe)
        .args(["--idle-tests", "timer"])
        .arg(clone)
        .args([session, sid])
        .env("IDLE_ROOT", root)
        .current_dir(clone)
        .stdin(Stdio::null())
        .stdout(log.try_clone().map_or(Stdio::null(), Stdio::from))
        .stderr(log)
        .spawn();
    state["timer_pid"] = spawned.map_or(Value::Null, |child| json!(child.id()));
    write_json(&sf, &state);
}

// The idle runs' records: the run records' store under the clone's git common directory, so a record is never a change in a tree.
fn log_dir(clone: &Path) -> PathBuf {
    l7r_records::records::log_dir(clone, l7r_records::records::IDLE)
}

// The newest record of this session by its time written; of two written at once, the first by name.
fn latest_record(clone: &Path, session: &str) -> Option<PathBuf> {
    let suffix = format!("-{session}.json");
    std::fs::read_dir(log_dir(clone))
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| n.to_string_lossy().ends_with(&suffix))
        })
        .max_by_key(|p| {
            let at = std::fs::metadata(p)
                .and_then(|m| m.modified())
                .unwrap_or(UNIX_EPOCH);
            (at, std::cmp::Reverse(p.clone()))
        })
}

// PROCESS: IDLE_SESSION_RUNS_TESTS.prompt_ends_it
// PROCESS: IDLE_SESSION_RUNS_TESTS.verdict_told
// Disarm: the state gone (the timer sees that and exits), a run in progress aborted, and the last verdict said once.
fn prompt(c: &Config, clone: &Path, session: &str) -> Option<String> {
    let sf = state_file(clone, "idle-tests.json");
    if sf.is_file() {
        let pid = state_of(&sf, "timer_pid");
        let _ = std::fs::remove_file(&sf);
        let running = state_file(clone, "idle-tests.running");
        if running.is_file() {
            abort(c, clone, session, &pid, &running);
        } else if !pid.is_empty() && Path::new(&format!("/proc/{pid}")).is_dir() {
            send(Target::Process(timer_pid(&pid)), SIGTERM);
        }
    }
    let latest = latest_record(clone, session)?;
    let seen = state_file(clone, "idle-tests.seen");
    let named = latest.to_string_lossy().into_owned();
    if std::fs::read_to_string(&seen).is_ok_and(|s| s.trim_end_matches('\n') == named) {
        return None;
    }
    let _ = std::fs::write(&seen, format!("{named}\n"));
    verdict(&latest)
}

// Abort a run in progress: nothing of the session's ever waits on an idle run.
fn abort(c: &Config, clone: &Path, session: &str, pid: &str, running: &Path) {
    let [group, one] = abort_targets(pid);
    send(group, SIGTERM);
    send(one, SIGTERM);
    std::thread::sleep(c.grace);
    send(group, SIGKILL);
    let _ = std::fs::remove_file(running);
    let at = utc();
    let dir = log_dir(clone);
    let _ = std::fs::create_dir_all(&dir);
    write_json(
        &dir.join(format!("{at}-{session}.json")),
        &json!({
            "utc": at, "session": session, "commit": short_head(clone), "target": "make idle-tests", "rc": -1,
            "aborted": "on-prompt", "wall_s": 0, "suspends": 0, "deferrals": 0, "failures": [], "log": ""
        }),
    );
}

fn short_head(clone: &Path) -> String {
    let d = clone.to_string_lossy();
    ask(
        Path::new("/"),
        "git",
        &["-C", &d, "rev-parse", "--short", "HEAD"],
        "",
    )
    .out
}

// A record as the one line a prompt says of it.
fn verdict(rec: &Path) -> Option<String> {
    let d: Value = serde_json::from_str(&std::fs::read_to_string(rec).ok()?).ok()?;
    let s = |k: &str| {
        d.get(k).map_or_else(
            || "None".to_owned(),
            |v| v.as_str().map_or_else(|| v.to_string(), str::to_owned),
        )
    };
    let truthy = |k: &str| {
        d.get(k)
            .is_some_and(|v| !v.is_null() && v.as_str() != Some("") && v != &json!(0))
    };
    // a skip ran nothing, so its run script, zero counts and wall time would say nothing
    if truthy("skipped") {
        return Some(format!(
            "idle-tests: ran {} on {}: skipped - {}",
            s("utc"),
            s("commit"),
            s("skipped")
        ));
    }
    let tail = if truthy("aborted") {
        "aborted on your prompt (D9) - nothing waited on it".to_owned()
    } else if d.get("rc") == Some(&json!(0)) {
        "clean".to_owned()
    } else {
        let names: Vec<&str> = d
            .get("failures")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        let joined: String = names.join(", ").chars().take(200).collect();
        let shown = if joined.is_empty() {
            format!("see {}", d.get("log").and_then(Value::as_str).unwrap_or(""))
        } else {
            joined
        };
        format!("FAILED (rc {}): {shown}", s("rc"))
    };
    Some(format!(
        "idle-tests: ran {} in {}s on {} ({}; suspends {}, deferrals {}): {tail}",
        s("utc"),
        s("wall_s"),
        s("commit"),
        s("target"),
        s("suspends"),
        s("deferrals")
    ))
}

// PROCESS: IDLE_SESSION_RUNS_TESTS.gone_session
// A live process backs this session id (the sessions-json FILE NAME is its pid); no id known counts as live.
fn sid_is_live(sid: &str, sessions: &Path) -> bool {
    if sid.is_empty() {
        return true;
    }
    let Ok(entries) = std::fs::read_dir(sessions) else {
        return false;
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    files.sort();
    let named = files.iter().find(|p| {
        let doc: Option<Value> = std::fs::read_to_string(p)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok());
        doc.is_some_and(|d| {
            ["sessionId", "session_id"]
                .iter()
                .any(|k| d.get(k).and_then(Value::as_str) == Some(sid))
        })
    });
    named.and_then(|p| p.file_name()).is_some_and(|n| {
        let pid = n.to_string_lossy();
        Path::new("/proc")
            .join(pid.split('.').next().unwrap_or(""))
            .is_dir()
    })
}

// Whether one of these make processes (`pgrep`'s output) has its cwd inside the clone.
fn make_in(pids: &str, clone: &Path) -> bool {
    pids.split_whitespace()
        .any(|p| std::fs::read_link(format!("/proc/{p}/cwd")).is_ok_and(|c| c.starts_with(clone)))
}

// One armed wait: what it reads, and the two counts its record keeps.
struct Timer<'a> {
    c: &'a Config,
    clone: &'a Path,
    session: &'a str,
    sid: &'a str,
    sf: PathBuf,
    armed: String,
    suspends: u64,
    deferrals: u64,
}

impl Timer<'_> {
    // The arming still stands, the session still exists, the arming has not lapsed.
    fn alive(&self) -> bool {
        self.sf.is_file()
            && state_of(&self.sf, "armed_at") == self.armed
            && sid_is_live(self.sid, &self.c.sessions)
            && self.c.now() - self.armed.parse::<i64>().unwrap_or(0) < self.c.give_up_s
    }

    // PROCESS: IDLE_SESSION_RUNS_TESTS.suspend_restarts
    // Wait `need` milliseconds of awake time; a wall jump past the ticks restarts the count. False: the arming is gone.
    fn wait_ms(&mut self, need: i64) -> bool {
        let tick_ms = i64::try_from(Duration::from_secs_f64(self.c.tick).as_millis())
            .unwrap_or(1)
            .max(1);
        let (mut awake, mut last) = (0, self.c.now());
        while awake < need {
            std::thread::sleep(Duration::from_secs_f64(self.c.tick));
            if !self.alive() {
                return false;
            }
            let t = self.c.now();
            let drift = (t - last) * 1000 - tick_ms;
            last = t;
            if drift > self.c.suspend_s * 1000 {
                awake = 0;
                self.suspends += 1;
                println!(
                    "suspend detected (wall jumped {}s past the ticks): the wait restarts",
                    drift / 1000
                );
                continue;
            }
            awake += tick_ms;
        }
        true
    }

    // PROCESS: IDLE_SESSION_RUNS_TESTS.make_waited_out
    fn busy(&self) -> bool {
        if self.c.busy.is_empty() {
            return make_in(
                &ask(Path::new("/"), "pgrep", &["-x", "make"], "").out,
                self.clone,
            );
        }
        let mut words: Vec<&str> = self.c.busy.split_whitespace().collect();
        let program = words.remove(0);
        let c = self.clone.to_string_lossy();
        words.push(&c);
        ask(Path::new("/"), program, &words, "").ok()
    }

    // PROCESS: IDLE_SESSION_RUNS_TESTS.one_runner
    // The lock taken, or None when the arming went while waiting for it: one runner at a time, never beside a make in the clone.
    fn hold(&mut self, lock: &File, defer_ms: i64) -> Option<()> {
        let defer = defer_ms / 1000;
        loop {
            if !flock(lock, "-n") {
                self.deferrals += 1;
                println!("another session's idle run holds the lock: deferring {defer}s");
            } else if self.busy() {
                self.deferrals += 1;
                println!("a make is running in this clone: deferring {defer}s");
                let _ = flock(lock, "-u");
            } else {
                return Some(());
            }
            if !self.wait_ms(defer_ms) {
                return None;
            }
        }
    }

    // PROCESS: IDLE_SESSION_RUNS_TESTS.unchanged_skipped
    // A clone whose newest record is green and at this commit, no tracked file changed, is recorded as skipped: that run's result
    // still stands. True when it was.
    fn skipped(&self, at: &str, commit: &str, target: &str) -> bool {
        let Some(last) = latest_record(self.clone, self.session) else {
            return false;
        };
        let d = self.clone.to_string_lossy();
        if state_of(&last, "rc") != "0"
            || state_of(&last, "commit") != commit
            || !ask(
                Path::new("/"),
                "git",
                &["-C", &d, "status", "--porcelain", "--untracked-files=no"],
                "",
            )
            .out
            .is_empty()
        {
            return false;
        }
        let name = last
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let dir = log_dir(self.clone);
        let _ = std::fs::create_dir_all(&dir);
        write_json(
            &dir.join(format!("{at}-{}.json", self.session)),
            &json!({
                "utc": at, "session": self.session, "commit": commit, "target": target, "rc": 0,
                "skipped": format!("unchanged since the green run {name}"), "wall_s": 0, "suspends": 0, "deferrals": 0, "failures": [], "log": ""
            }),
        );
        let _ = std::fs::remove_file(&self.sf);
        println!("idle-tests: skipped - unchanged since the green run {name}");
        true
    }

    // PROCESS: IDLE_SESSION_RUNS_TESTS.once_an_idle
    fn run(&self, at: &str, commit: &str, target: &str) {
        let log = state_file(self.clone, "idle-tests.run.log");
        let running = state_file(self.clone, "idle-tests.running");
        let _ = std::fs::write(&running, format!("{}\n", std::process::id()));
        let t0 = self.c.now();
        let rc = launch(target, self.clone, &log);
        let wall = self.c.now() - t0;
        let _ = std::fs::remove_file(&running);
        let dir = log_dir(self.clone);
        let _ = std::fs::create_dir_all(&dir);
        let rec = dir.join(format!("{at}-{}.json", self.session));
        write_json(
            &rec,
            &json!({
                "utc": at, "session": self.session, "commit": commit, "target": target, "rc": rc, "wall_s": wall,
                "suspends": self.suspends, "deferrals": self.deferrals, "failures": failures(&log), "log": log.to_string_lossy()
            }),
        );
        let _ = std::fs::remove_file(&self.sf); // the arming is consumed: only a Stop arms again
        println!("idle-tests: recorded {} (rc {rc})", rec.display());
    }
}

// Run `target`, split at its spaces, in the clone, its output in `log`: its exit code, 127 when it cannot start, -1 when a signal
// ended it.
fn launch(target: &str, clone: &Path, log: &Path) -> i32 {
    let words: Vec<&str> = target.split_whitespace().collect();
    let Ok(out) = File::create(log) else {
        return 127;
    };
    let status = Command::new(words[0])
        .args(&words[1..])
        .current_dir(clone)
        .stdout(out.try_clone().map_or(Stdio::null(), Stdio::from))
        .stderr(out)
        .status();
    status.map_or(127, |s| s.code().unwrap_or(-1))
}

// The failures a run's log names.
fn failures(log: &Path) -> Vec<String> {
    let bytes = std::fs::read(log).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        if let Ok(Some(m)) = FAILED.captures(line) {
            let name = m[1].to_owned();
            if !out.contains(&name) {
                out.push(name);
            }
        }
        if let Ok(Some(m)) = TRIPWIRE.captures(line) {
            let why: String = m[2].trim().chars().take(80).collect();
            out.push(format!("seed{}: {why}", &m[1]));
        }
    }
    out
}

// A fixture's seconds in milliseconds; Rust's float-to-integer cast saturates, so a huge or negative seam stays in range.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a fixture's seconds, a cast that saturates by Rust's definition"
)]
fn seconds_ms(seconds: f64) -> i64 {
    (seconds * 1000.0).round() as i64
}

// Whole minutes in milliseconds, saturating.
fn minutes_ms(minutes: u64) -> i64 {
    i64::try_from(minutes.saturating_mul(60_000)).unwrap_or(i64::MAX)
}

// PROCESS: IDLE_SESSION_RUNS_TESTS.whole_gate
// The detached wait: the stagger, the lock, then the run and its record.
pub(crate) fn timer(c: &Config, clone: &Path, session: &str, sid: &str) {
    let sf = state_file(clone, "idle-tests.json");
    let armed = state_of(&sf, "armed_at");
    if armed.is_empty() {
        return;
    }
    let mut t = Timer {
        c,
        clone,
        session,
        sid,
        sf,
        armed,
        suspends: 0,
        deferrals: 0,
    };
    let wait = c
        .wait_s
        .map_or_else(|| minutes_ms(c.stagger(session)), seconds_ms);
    let defer = c
        .defer_s
        .map_or_else(|| minutes_ms(c.deferral(session)), seconds_ms);
    if !t.wait_ms(wait) {
        return;
    }
    let _ = std::fs::create_dir_all(&c.home);
    let Ok(lock) = File::create(c.home.join("idle-tests.lock")) else {
        return;
    };
    if t.hold(&lock, defer).is_none() || !t.alive() {
        return;
    }
    let target = if c.run.is_empty() {
        "make idle-tests"
    } else {
        c.run.as_str()
    };
    let (at, commit) = (utc(), short_head(clone));
    if !t.skipped(&at, &commit, target) {
        t.run(&at, &commit, target);
    }
}

// `--idle-tests stagger <name>` and `--idle-tests timer <clone> <session> [sid]`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let c = Config::read();
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    match arg(0) {
        "stagger" => {
            warn(&c);
            Reply {
                stdout: format!("{}\n", c.stagger(arg(1))),
                stderr: String::new(),
                code: 0,
            }
        }
        "timer" => {
            timer(&c, Path::new(arg(1)), arg(2), arg(3));
            Reply {
                stdout: String::new(),
                stderr: String::new(),
                code: 0,
            }
        }
        _ => Reply {
            stdout: String::new(),
            stderr:
                "usage: l7r-guard --idle-tests stagger <session> | timer <clone> <session> [sid]"
                    .to_owned(),
            code: 1,
        },
    }
}

#[cfg(test)]
mod tests;

// The timer's pid as its state file holds it, or 0 where it is no number; the signal guard refuses 0, 1 and a number past any pid. Do
// not hand the text to the `kill` program instead: it reads 4294967295 as -1, which is every process.
fn timer_pid(pid: &str) -> u32 {
    pid.trim().parse().unwrap_or(0)
}

// What an abort signals: the group the timer leads, which the run is in, then the timer itself - each held to a pid above 1 by
// `l7r_base::signal`.
fn abort_targets(pid: &str) -> [Target; 2] {
    let p = timer_pid(pid);
    [Target::Group(p), Target::Process(p)]
}
