// One side of one case run: a fresh world built by the setup commands, the steps run in it, and what changed in it.
//
// Each case and side gets a fresh world because a kept result is compared on a later day with the other side's new run, so each must
// start from the same world whichever cases ran before it. The setup builds it into an empty directory, which is removed once the side's
// outputs are read. The one exception is a whole world's checkout: a worker makes it once a run and resets it between cases to what a
// fresh one is ([`crate::reuse`]).

use std::collections::BTreeMap;
use std::io::Read;
use std::os::unix::fs::PermissionsExt as _;
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Map, Value};

use crate::cases::{fill, Case, Cases, From, Side, Worlds};
use crate::reuse::Held;

// One step's raw outputs.
pub struct StepOut {
    pub exit: i32,
    pub stdout: String,
    pub stderr: String,
}

// One side's raw run: the compared steps, what changed under the world (a deleted file `None`), the named extras among them, the time
// the steps took.
pub struct Raw {
    pub steps: Vec<StepOut>,
    pub delta: BTreeMap<String, Option<Vec<u8>>>,
    pub took_s: f64,
    pub world: PathBuf,
}

// Everything a side's commands are filled from: the file's `vars`, the side's, `{WORLD}`, `{SIDE}` and `{ROOT}`.
#[must_use]
pub fn vars(cases: &Cases, side: &Side, which: &str, world: &Path) -> BTreeMap<String, String> {
    let mut v = cases.vars.clone();
    v.extend(side.vars.clone());
    v.insert("WORLD".to_owned(), world.display().to_string());
    v.insert("SIDE".to_owned(), which.to_owned());
    v.insert("ROOT".to_owned(), cases.root.display().to_string());
    v
}

const MAKE_VARS: [&str; 4] = ["MAKEFLAGS", "MAKELEVEL", "MFLAGS", "MAKEOVERRIDES"];

// The environment: the runner's own, less make's variables and the dropped prefixes, then the world's, the side's and the case's (null unsets).
fn env(
    cases: &Cases,
    side: &Side,
    case: Option<&Case>,
    vars: &BTreeMap<String, String>,
) -> Vec<(String, String)> {
    // make's own variables never reach a side: with them, a step's `make` under `make diff-run` takes itself for a sub-make (`make[1]:
    // ***` in its stderr, the jobserver's descriptors in MAKEFLAGS), which the same run straight from the shell does not
    let mut out: BTreeMap<String, String> = std::env::vars()
        .filter(|(k, _)| {
            !MAKE_VARS.contains(&k.as_str())
                && !cases.env_drop.iter().any(|p| k.starts_with(p.as_str()))
        })
        .collect();
    let none = Map::new();
    for layer in [&cases.env, &side.env, case.map_or(&none, |c| &c.env)] {
        for (k, v) in layer {
            match v {
                Value::String(s) => {
                    out.insert(k.clone(), fill(s, vars));
                }
                _ => {
                    out.remove(k);
                }
            }
        }
    }
    for k in ["WORLD", "SIDE"] {
        out.insert(
            format!("DIFF_RUN_{k}"),
            vars.get(k).cloned().unwrap_or_default(),
        );
    }
    out.into_iter().collect()
}

fn kill_group(pid: u32) {
    // the whole process group: a step's own children (a loopback server, a browser) die with it, so none outlives its world. A system
    // call and not the `kill` program, whose start after every command would be much of a side's time; sent through `l7r_base::signal`,
    // which refuses group 0 and 1, since a signal to either reaches far more than the step
    l7r_base::signal::send(
        l7r_base::signal::Target::Group(pid),
        l7r_base::signal::SIGKILL,
    );
}

fn reader(pipe: Option<impl Read + Send + 'static>) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut p) = pipe {
            let _ = p.read_to_end(&mut buf);
        }
        buf
    })
}

// The cases file's second: `timeout_s` counts in it. The test build's is 50 ms, so that the test of a side that outruns its timeout does
// not wait whole seconds. It is no shorter because a test's `sh -c` setup can itself take more than 20 ms while the crate's other tests
// run.
#[cfg(not(test))]
const SECOND: Duration = Duration::from_secs(1);
#[cfg(test)]
pub(crate) const SECOND: Duration = Duration::from_millis(50);

// A timeout of `n` of the cases file's seconds.
fn seconds(n: u64) -> Duration {
    SECOND.saturating_mul(u32::try_from(n).unwrap_or(u32::MAX))
}

// `program` as the child's `PATH` finds it, where every directory of that `PATH` is absolute and the name has no `/`; else the name as it
// stands, which the child's own `execvp` then looks up.
//
// Why it is looked up here: the standard library starts a child by `posix_spawn` only where it need not search a `PATH` of the child's
// own, and otherwise forks this process, which is slow for a large one with many threads: finding the name here took about a fifth off a
// side of a dozen small commands. A name found here is the file `execvp` would have run, since the directories are searched in the same
// order; one found nowhere is left to `execvp`, which fails to start it.
fn on_path(program: &str, env: &[(String, String)]) -> PathBuf {
    let path = env
        .iter()
        .find(|(k, _)| k == "PATH")
        .map_or("", |(_, v)| v.as_str());
    let dirs: Vec<&str> = path.split(':').collect();
    if program.contains('/') || dirs.iter().any(|d| !d.starts_with('/')) {
        return PathBuf::from(program);
    }
    dirs.iter()
        .map(|d| Path::new(d).join(program))
        .find(|p| {
            p.metadata()
                .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        })
        .unwrap_or_else(|| PathBuf::from(program))
}

// One command run to its end or its timeout.
//
// # Errors
//
// A command that cannot start, or one that outran `timeout`.
pub fn command(
    argv: &[String],
    cwd: &Path,
    env: &[(String, String)],
    timeout: Duration,
) -> Result<StepOut, String> {
    #[cfg(test)]
    if let Some(out) = crate::tests::stand_in::given(argv, cwd, env) {
        return Ok(out);
    }
    started(argv, cwd, env, timeout)
}

// [`command`] as a child process: a test build answers its fixtures' own programs before this.
pub(crate) fn started(
    argv: &[String],
    cwd: &Path,
    env: &[(String, String)],
    timeout: Duration,
) -> Result<StepOut, String> {
    let mut child = Command::new(on_path(&argv[0], env))
        .args(&argv[1..])
        .current_dir(cwd)
        .env_clear()
        .envs(env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0)
        .spawn()
        .map_err(|e| format!("{}: cannot start: {e}", argv.join(" ")))?;
    let (out, err) = (reader(child.stdout.take()), reader(child.stderr.take()));
    // the end is waited on, not polled: a thread waits on the child and the timeout is the channel's, since a pause between polls would
    // add up over a side's many short commands. A wait that fails ends the command as a timeout does
    let pid = child.id();
    let (tx, rx) = std::sync::mpsc::channel();
    let waiter = std::thread::spawn(move || {
        let _ = tx.send(child.wait());
    });
    let Ok(Ok(status)) = rx.recv_timeout(timeout) else {
        kill_group(pid);
        let _ = waiter.join();
        return Err(format!(
            "{}: timed out after {} s",
            argv.join(" "),
            timeout.as_millis() / SECOND.as_millis()
        ));
    };
    kill_group(pid);
    let text = |h: std::thread::JoinHandle<Vec<u8>>| {
        String::from_utf8_lossy(&h.join().unwrap_or_default()).into_owned()
    };
    // a signal's death reads as the shell reads it, 128 + the signal
    let exit = status.code().unwrap_or_else(|| {
        128 + std::os::unix::process::ExitStatusExt::signal(&status).unwrap_or(0)
    });
    Ok(StepOut {
        exit,
        stdout: text(out),
        stderr: text(err),
    })
}

fn walk(dir: &Path, rel: &str, ignore: &[String], out: &mut BTreeMap<String, Vec<u8>>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if ignore.contains(&name) {
            continue;
        }
        let path = e.path();
        let here = if rel.is_empty() {
            name
        } else {
            format!("{rel}/{name}")
        };
        match e.file_type() {
            Ok(t) if t.is_symlink() => {
                let to = std::fs::read_link(&path).unwrap_or_default();
                out.insert(here, format!("<link -> {}>", to.display()).into_bytes());
            }
            Ok(t) if t.is_dir() => walk(&path, &here, ignore, out),
            _ => {
                out.insert(here, std::fs::read(&path).unwrap_or_default());
            }
        }
    }
}

// Every file under the compared paths of the world, by its world-relative name, and each named extra.
fn snapshot(
    cases: &Cases,
    files: &[String],
    world: &Path,
    vars: &BTreeMap<String, String>,
    cwd: &Path,
    env: &[(String, String)],
) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    for f in files {
        let rel = fill(f, vars);
        let rel = rel.trim_end_matches('/');
        let path = if rel == "." {
            world.to_path_buf()
        } else {
            world.join(rel)
        };
        if path.is_file() {
            out.insert(rel.to_owned(), std::fs::read(&path).unwrap_or_default());
        } else {
            walk(
                &path,
                if rel == "." { "" } else { rel },
                &cases.ignore,
                &mut out,
            );
        }
    }
    for x in &cases.extras {
        let got = match &x.from {
            From::Path(p) => std::fs::read(fill(p, vars)).ok(),
            From::Cmd(argv) => {
                let argv: Vec<String> = argv.iter().map(|a| fill(a, vars)).collect();
                command(&argv, cwd, env, seconds(cases.timeout_s))
                    .ok()
                    .map(|o| o.stdout.into_bytes())
            }
        };
        if let Some(bytes) = got {
            out.insert(format!("<{}>", x.name), bytes);
        }
    }
    out
}

// The side's build commands, run once a run before its first case, from the root: they make its binaries current, since the new
// side's key reads its sources and its result comes from a binary.
//
// # Errors
//
// A build that fails or cannot start.
pub fn build(cases: &Cases, side: &Side, which: &str) -> Result<(), String> {
    let vars = vars(cases, side, which, &cases.root);
    let env = env(cases, side, None, &vars);
    for argv in &side.build {
        let argv: Vec<String> = argv.iter().map(|a| fill(a, &vars)).collect();
        let out = command(&argv, &cases.root, &env, seconds(cases.timeout_s))?;
        if out.exit != 0 {
            return Err(format!(
                "{which} side's build `{}` exited {}:\n{}",
                argv.join(" "),
                out.exit,
                tail(&out.stderr)
            ));
        }
    }
    Ok(())
}

fn tail(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(20)..].join("\n")
}

// One side of `case`, run in a fresh `world`, which is removed after. With `held`, and a checkout to be made whole, it runs instead in
// the worker's own world reset to what a fresh one is ([`crate::reuse`]), kept for its next case while `held` holds it.
//
// # Errors
//
// A setup command that fails, a step that cannot start or outruns the timeout: no result, so nothing is kept.
pub fn side(
    cases: &Cases,
    case: &Case,
    side: &Side,
    (which, worlds): (&str, Worlds),
    world: &Path,
    held: Option<&mut Option<Held>>,
) -> Result<Raw, String> {
    if let Some(slot) = held.filter(|_| worlds == Worlds::Whole && cases.checkout.is_some()) {
        let got = in_world(cases, case, side, (which, worlds), world, Some(&mut *slot));
        if slot.is_none() {
            let _ = std::fs::remove_dir_all(world);
        }
        return got;
    }
    let _ = std::fs::remove_dir_all(world);
    let got = std::fs::create_dir_all(world)
        .map_err(|e| format!("{}: {e}", world.display()))
        .and_then(|()| in_world(cases, case, side, (which, worlds), world, None));
    let _ = std::fs::remove_dir_all(world);
    got
}

fn in_world(
    cases: &Cases,
    case: &Case,
    side: &Side,
    (which, worlds): (&str, Worlds),
    world: &Path,
    held: Option<&mut Option<Held>>,
) -> Result<Raw, String> {
    let vars = vars(cases, side, which, world);
    let env = env(cases, side, Some(case), &vars);
    let timeout = seconds(cases.timeout_s);
    // the runner's checkout first, so that the setup's files are laid over it
    if let Some(co) = &cases.checkout {
        match held {
            Some(slot) => {
                crate::reuse::ready(co, (&cases.root, world), &vars, (&env, timeout), slot)?;
            }
            None => {
                crate::checkout::make(co, (&cases.root, world), &vars, (&env, timeout, worlds))?;
            }
        }
    }
    for argv in &cases.setup {
        let argv: Vec<String> = argv.iter().map(|a| fill(a, &vars)).collect();
        let out = command(&argv, &cases.root, &env, timeout)?;
        if out.exit != 0 {
            return Err(format!(
                "setup `{}` exited {}:\n{}",
                argv.join(" "),
                out.exit,
                tail(&out.stderr)
            ));
        }
    }
    let cwd = PathBuf::from(fill(&cases.cwd, &vars));
    let files = case.files.as_ref().unwrap_or(&cases.files);
    let before = snapshot(cases, files, world, &vars, &cwd, &env);
    let wrap: Vec<String> = cases.wrap.iter().map(|a| fill(a, &vars)).collect();
    let (mut steps, mut took) = (Vec::new(), 0.0);
    for step in &case.steps {
        let mut argv = wrap.clone();
        for a in &step.argv {
            if a == "{CMD}" {
                argv.extend(side.cmd.iter().map(|c| fill(c, &vars)));
            } else {
                argv.push(fill(a, &vars));
            }
        }
        let start = Instant::now();
        let out = command(&argv, &cwd, &env, timeout)?;
        took += start.elapsed().as_secs_f64();
        if step.compare {
            steps.push(out);
        }
    }
    let after = snapshot(cases, files, world, &vars, &cwd, &env);
    let mut delta: BTreeMap<String, Option<Vec<u8>>> = after
        .iter()
        .filter(|(k, v)| before.get(*k) != Some(v))
        .map(|(k, v)| (k.clone(), Some(v.clone())))
        .collect();
    delta.extend(
        before
            .keys()
            .filter(|k| !after.contains_key(*k))
            .map(|k| (k.clone(), None)),
    );
    Ok(Raw {
        steps,
        delta,
        took_s: took,
        world: world.to_path_buf(),
    })
}
