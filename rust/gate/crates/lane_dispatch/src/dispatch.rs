// The runner's own dispatch of a batch's tier-cycle agent. Where the clone's `lane-dispatch` knob is `runner`
// (`karo_lane::tiers::runner_dispatches`), the runner itself starts the agent for a snapshot batch's owed tier review or fix-up
// check (`owed` and `check_owed` in `lane_tier/src/snapshot/review.rs`): a headless `claude -p --agent tier-cycle` in the clone,
// on the prompt the `owed` line names. The environment marker `KARO_LANE_AGENT` (`karo_lane::lane_wake::agent`) keeps its hooks
// from reading it as the coordinator. The `owed` line is then written "moved", which wakes no one: a wake costs the coordinating
// session several model calls, each re-reading its whole context.
//
// The coordinator is woken only where the agent ends without its reply recorded ([`wake`], in the runner's sweep after every
// step, `crate::moves`). The moved line is then written again unmoved, naming the agent's output file, and the session dispatches
// the agent itself. A start that fails writes the line unmoved at once. Each dispatch and each wake is a `move` line of the
// lane's log (`dispatch`, `woke`), which `make task-time` counts with the runner's other moves.
//
// DECISION, resting on no live measurement: the knob's default is `session`, since how a session started by the runner fares
// under some of the hooks was only read from their code, and `make ledger-owed` may not find its dispatches; `make tiers
// SET=lane-dispatch=runner REASON=` turns it on. At the same knob the runner starts the fix-up's builder too ([`builder`]).

use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use karo_lane::{
    lane_wake::agent, lane_wake::agent::LOG, lane_wake::agent::MOVED, lane_wake::agent::PID,
};
use karo_lane_facts::agent::ENV;
use serde_json::{json, Map, Value};

use crate::{log, moves};

pub mod account;
pub mod alone;
pub mod builder;
pub mod capped;
pub mod disk;
pub mod effort;
pub mod finished;
pub mod git_cleanup;
pub mod model;
pub mod reap;
pub mod respawn;
pub mod run;
pub mod silent;

// The environment variable naming the program the runner starts in `claude`'s place: a test's stand-in.
pub const PROGRAM: &str = "KARO_LANE_CLAUDE";
// The environment marker of a test run: where it is set, no dispatch starts `claude` itself ([`program`]).
// `tests/hooks/hookrun.sh` sets it for every suite.
pub const TEST: &str = "KARO_TEST";
// The directory of the agents' output files, in the lane's directory.
pub const DIR: &str = "agents";
// The variable that has Claude Code write its prompt cache for 5 minutes, at 1.25 of a token's price, and not for an hour, at 2.
pub const SHORT_CACHE: &str = "FORCE_PROMPT_CACHING_5M";
// The agents whose cache is kept an hour ([`keep_cache`]): the one that waits minutes on an agent of its own, its gaps not measured. A
// builder's are few since its checks and reviews got short (`measurements/2026-12-28/builders-cache-life/` of the ident).
const HOUR_KEPT: [&str; 1] = [crate::review::CYCLE];
// The move a dispatch logs.
pub const DISPATCH: &str = "dispatch";
// The move a wake logs: the runner's agent ended with no reply recorded.
pub const WOKE: &str = "woke";

// An agent the runner started: its process and its output file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    pub pid: u32,
    pub log: PathBuf,
}

impl Sent {
    // The fields its `owed` line carries: moved, the process and the output file.
    #[must_use]
    pub fn fields(&self) -> Map<String, Value> {
        let mut m = Map::new();
        m.insert(MOVED.to_owned(), json!(true));
        m.insert(PID.to_owned(), json!(self.pid));
        m.insert(LOG.to_owned(), json!(self.log.to_string_lossy()));
        m
    }
}

// The command the runner starts for `prompt`: `program` (`claude`) headless on the `tier-cycle` agent, its permissions those
// every lane session runs under; [`send`] adds [`cache_flags`].
#[must_use]
pub fn command(program: &str, prompt: &str) -> Vec<String> {
    [
        program,
        "-p",
        prompt,
        "--agent",
        crate::review::CYCLE,
        "--permission-mode",
        "bypassPermissions",
    ]
    .map(str::to_owned)
    .to_vec()
}

// The program a dispatch starts: the one `env` names ([`PROGRAM`], a test's stand-in), else `claude`. Under a test (`tested`, any
// process but the gate's own binary, or [`TEST`] in `env`) there is none, and the dispatch is refused as a start that failed: a
// test that sets the knob to `runner` and names no program would otherwise start the real `claude` and spend tokens.
#[must_use]
pub fn program(env: &dyn Fn(&str) -> Option<String>, tested: bool) -> Option<String> {
    env(PROGRAM).or_else(|| (!tested && env(TEST).is_none()).then(|| "claude".to_owned()))
}

// Starts the agent for batch `batch` on `prompt` in the clone of `common`, where the knob is `runner`; `env`, the runner's
// environment, names the program ([`program`]). None where the knob is `session`, the program is refused or the start failed: the
// `owed` line is then written unmoved, for the session to dispatch.
#[must_use]
pub fn send(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    batch: &str,
    prompt: &str,
) -> Option<Sent> {
    if !karo_lane::tiers::runner_dispatches(common) {
        return None;
    }
    let program = program(env, crate::gate::exe().is_none())?;
    let tree = karo_text::layout::Layout::from_common(common).coordinator();
    let mut cmd = command(&program, prompt);
    cmd.extend(cache_flags(env("HOME").as_deref(), &tree, true));
    start_in(common, &tree, batch, &cmd)
}

// The flags that let headless launches share more of the prompt cache. The one point such launches share is the end of the system
// prompt; everything after it is written fresh each time. So the skills list and the claude.ai connectors are dropped, which no
// lane agent uses (`--disable-slash-commands --strict-mcp-config`), and the user CLAUDE.md under `home` is moved into the system
// prompt: excluded where it would load (`claudeMdExcludes`) and, where `append`, appended from the live file
// (`--append-system-prompt-file`). A flag's list of excludes may replace the project settings' own, so it repeats the tree's
// CLAUDE.md, which they exclude; it names the main checkout's too, so neither root file loads. Measured on a first request, this
// saves about half of a builder's input cost and a quarter of a tier-cycle's.
//
// Where `home` holds no such file only the first two flags are given, since appending a missing file would fail the launch. A
// builder's launch passes no `append`, so the user's file never reaches it, which keeps its prompt smaller; its agent's
// definition already leaves out the root CLAUDE.md.
// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.unchanging_first
#[must_use]
pub fn cache_flags(home: Option<&str>, tree: &Path, append: bool) -> Vec<String> {
    launch_flags(home, tree, append, &[])
}

// [`cache_flags`], with each agent type of `unlisted` denied: Claude Code then leaves it out of the list of agents it opens on.
fn launch_flags(home: Option<&str>, tree: &Path, append: bool, unlisted: &[String]) -> Vec<String> {
    let mut flags = ["--disable-slash-commands", "--strict-mcp-config"]
        .map(str::to_owned)
        .to_vec();
    let user = home
        .map(|h| Path::new(h).join(".claude/CLAUDE.md"))
        .filter(|f| f.is_file());
    let mut settings = Map::new();
    if let Some(user) = &user {
        let mut excludes = vec![user.clone(), tree.join("CLAUDE.md")];
        let main = karo_text::layout::Layout::of(tree).map(|l| l.main_checkout().join("CLAUDE.md"));
        excludes.extend(main.filter(|m| !excludes.contains(m)));
        let excludes: Vec<_> = excludes.iter().map(|p| p.to_string_lossy()).collect();
        settings.insert("claudeMdExcludes".to_owned(), json!(excludes));
    }
    if !unlisted.is_empty() {
        let deny: Vec<String> = unlisted.iter().map(|a| format!("Agent({a})")).collect();
        settings.insert("permissions".to_owned(), json!({ "deny": deny }));
    }
    if !settings.is_empty() {
        flags.push("--settings".to_owned());
        flags.push(Value::Object(settings).to_string());
    }
    if let Some(user) = user.filter(|_| append) {
        flags.push("--append-system-prompt-file".to_owned());
        flags.push(user.to_string_lossy().into_owned());
    }
    flags
}

// Sets on `command`, an agent's launch with `args`, how long its prompt cache is kept: 5 minutes, or an hour for one of
// [`HOUR_KEPT`], which must not inherit the shorter time from a runner that a short-kept agent started.
// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.cache_kept_as_needed
fn keep_cache(command: &mut Command, args: &[String]) {
    let hour = args
        .windows(2)
        .any(|w| w[0] == "--agent" && HOUR_KEPT.contains(&w[1].as_str()));
    if hour {
        command.env_remove(SHORT_CACHE);
    } else {
        command.env(SHORT_CACHE, "1");
    }
}

// [`send`] for an `owed` line (`moved` in `lane_tier/src/snapshot/review.rs`): where an agent started, its fields are added to
// `fields`, the line.
#[must_use]
pub fn moved(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    batch: &str,
    prompt: &str,
    fields: &mut Value,
) -> Option<Sent> {
    let sent = send(common, env, batch, prompt)?;
    if let Some(m) = fields.as_object_mut() {
        m.extend(sent.fields());
    }
    Some(sent)
}

// `cmd` started for batch `batch` in the clone of `common`, detached (its own process group, no input), the marker in its
// environment and its output to a file of [`DIR`]; reaped by a thread of its own, so its end reads as ended ([`karo_lane_facts::agent::lives`]).
#[must_use]
pub fn start(common: &Path, batch: &str, cmd: &[String]) -> Option<Sent> {
    let coordinator = karo_text::layout::Layout::from_common(common).coordinator();
    start_in(common, &coordinator, batch, cmd)
}

// [`start`] with `cmd` run in the tree `tree`.
#[must_use]
pub fn start_in(common: &Path, tree: &Path, batch: &str, cmd: &[String]) -> Option<Sent> {
    start_said(common, tree, batch, cmd).ok()
}

// [`start_in`], saying why where it failed.
//
// # Errors
//
// Why the start failed, for the lane's line, which is all that tells anyone why the batch has no builder: no program, an output
// file that cannot be made (a name past the file system's 255 bytes, where the marker names many tasks), or a program that cannot
// start.
pub fn start_said(common: &Path, tree: &Path, batch: &str, cmd: &[String]) -> Result<Sent, String> {
    start_told(common, tree, batch, cmd, &[])
}

// [`start_said`] with each variable of `vars` set in the agent's environment.
//
// # Errors
//
// [`start_said`]'s.
pub fn start_told(
    common: &Path,
    tree: &Path,
    batch: &str,
    cmd: &[String],
    vars: &[(&str, &str)],
) -> Result<Sent, String> {
    let inherit = account::Chosen::inherit();
    start_with(common, tree, batch, cmd, (None, &inherit, vars))
}

// [`start_said`] on `account` ([`account::Chosen::apply`]), with `input` written to a file beside the output ([`prompt_of`]) that
// the program reads as its stdin. A builder's prompt goes this way and never as an argument: one argument holds at most 128 KiB
// (`MAX_ARG_STRLEN`), and a brief that quotes a long refusal passes that.
//
// # Errors
//
// [`start_said`]'s, and a prompt file that cannot be written.
pub fn start_fed(
    common: &Path,
    tree: &Path,
    batch: &str,
    cmd: &[String],
    (input, account): (&str, &account::Chosen),
) -> Result<Sent, String> {
    start_with(common, tree, batch, cmd, (Some(input), account, &[]))
}

// The file beside output file `out` that a fed agent's input is written to and read from (`<out>.prompt`, [`start_fed`]).
#[must_use]
pub fn prompt_of(out: &Path) -> PathBuf {
    let mut name = out.as_os_str().to_owned();
    name.push(".prompt");
    PathBuf::from(name)
}

// [`start_told`] on `account`, its stdin the file `input` is written to, or nothing where there is none.
fn start_with(
    common: &Path,
    tree: &Path,
    batch: &str,
    cmd: &[String],
    (input, account, vars): (Option<&str>, &account::Chosen, &[(&str, &str)]),
) -> Result<Sent, String> {
    let (program, args) = cmd.split_first().ok_or("no program to start")?;
    let dir = common.join(log::DIR).join(DIR);
    let stamp = karo_gate_core::record::repo::utc_now().replace(':', "");
    let file = dir.join(format!("{batch}-{stamp}.log"));
    let unmade =
        |e: std::io::Error| format!("its output file {} could not be made: {e}", file.display());
    std::fs::create_dir_all(&dir).map_err(unmade)?;
    let out = std::fs::File::create(&file).map_err(unmade)?;
    // stderr goes beside it, never into the output file, which the reap reads as the run's end
    let err = std::fs::File::create(stderr_of(&file)).map_err(unmade)?;
    let stdin = match input {
        Some(text) => {
            let fed = prompt_of(&file);
            let unfed = |e: std::io::Error| {
                format!(
                    "its prompt file {} could not be written: {e}",
                    fed.display()
                )
            };
            std::fs::write(&fed, text).map_err(unfed)?;
            Stdio::from(std::fs::File::open(&fed).map_err(unfed)?)
        }
        None => Stdio::null(),
    };
    let path = capped::path(common, tree, std::env::var_os("PATH"))?;
    let mut command = Command::new(program);
    crate::ask::no_caller_words(&mut command);
    account.apply(&mut command);
    keep_cache(&mut command, args);
    command.envs(path.map(|p| ("PATH", p)));
    command
        .args(args)
        .current_dir(tree)
        .envs(vars.iter().copied())
        .env(ENV, batch)
        // the tree of the runner's own launcher, whose scripts are not the agent's to run: its launcher names its own
        .env_remove(karo_gate_core::build::TREE)
        .stdin(stdin)
        .stdout(out)
        .stderr(err)
        .process_group(0);
    let unstarted = |e: std::io::Error| format!("{program} could not start: {e}");
    #[cfg(test)]
    if let Some(begun) = stand::launched(&command, &file) {
        let pid = begun.map_err(unstarted)?;
        return Ok(Sent { pid, log: file });
    }
    let mut child = command.spawn().map_err(unstarted)?;
    let pid = child.id();
    std::thread::spawn(move || child.wait());
    settle(&proc(), pid, batch);
    Ok(Sent { pid, log: file })
}

// The `/proc` the agents' processes are read from: the kernel's, or in a test the described one in force on its thread (`stand`).
pub(crate) fn proc() -> PathBuf {
    #[cfg(test)]
    if let Some(described) = stand::proc() {
        return described;
    }
    PathBuf::from("/proc")
}

// The file beside output file `out` that an agent's stderr goes to (`<out>.err`). `claude -p` can write a warning to stderr
// within seconds of its start, so in one file with the output it would make the reap's `ran_out` read every agent's run as ended
// at its start.
#[must_use]
pub fn stderr_of(out: &Path) -> PathBuf {
    let mut name = out.as_os_str().to_owned();
    name.push(".err");
    PathBuf::from(name)
}

// Where a wake line sends its session for an agent that ended with nothing recorded: its output file `out` and the stderr file
// beside it. A crash's error (a bad flag, a failed login) is in the stderr file alone, the output then being empty.
#[must_use]
pub fn outputs(out: &str) -> String {
    format!(
        "its output: {out}, its stderr {}",
        stderr_of(Path::new(out)).display()
    )
}

// The longest [`start_in`] waits for its agent to read as started ([`settle`]), a GUESS knob: far past the measured gap.
const SETTLE: std::time::Duration = std::time::Duration::from_secs(2);

// Waits, at most [`SETTLE`], until the process `pid` just started for `batch` reads alive in `proc` ([`karo_lane_facts::agent::lives`]) or ended
// (gone, or a zombie). The spawn returns once the kernel has swapped in the new program's memory, before it records where that
// program's environment lies, so for a moment `environ` reads empty and a live agent would be taken for an ended one and
// restarted.
fn settle(proc: &Path, pid: u32, batch: &str) {
    let deadline = std::time::Instant::now() + SETTLE;
    let ended = || {
        let stat =
            std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).unwrap_or_default();
        let state = stat
            .rfind(')')
            .and_then(|i| stat[i + 1..].split_whitespace().next());
        state.is_none_or(|s| matches!(s, "Z" | "X"))
    };
    while !karo_lane_facts::agent::lives(proc, u64::from(pid), batch)
        && !ended()
        && std::time::Instant::now() < deadline
    {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

// The `move` line of a dispatch made: its batch, process, output file and the bundle it reads; none made, nothing written.
//
// # Errors
//
// The log that cannot be written.
pub fn logged(common: &Path, batch: &str, sent: Option<&Sent>, bundle: &str) -> Result<(), String> {
    let Some(sent) = sent else { return Ok(()) };
    let fields = json!({"move": DISPATCH, "batch": batch, "pid": sent.pid, "agent_log": sent.log.to_string_lossy(), "bundle": bundle});
    log::append(
        common,
        &karo_gate_core::record::repo::utc_now(),
        moves::MOVE,
        &fields,
    )
}

// The wake (see the module's comment): each moved `owed` line whose agent ended with no reply recorded (`agent::stranded`, which
// reads `proc`) is written again unmoved at `now`, and a `woke` move is logged. Returns the log's last line after each.
#[must_use]
pub fn wake(common: &Path, now: &str, proc: &Path) -> Vec<Value> {
    let mut made = Vec::new();
    // a stranded line is an `owed` event's, an object
    let objects = agent::stranded(common, proc)
        .into_iter()
        .filter_map(|l| l.as_object().cloned());
    for mut m in objects {
        let out = m
            .get(LOG)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        for k in ["utc", "event", MOVED, PID, LOG] {
            m.remove(k);
        }
        let said = m.get("line").and_then(Value::as_str).unwrap_or_default();
        let woke = format!(
            "lane: the runner's {} agent ended with no reply recorded ({}) - {said}",
            crate::review::CYCLE,
            outputs(&out)
        );
        m.insert("line".to_owned(), json!(woke));
        let batch = m.get("batch").cloned().unwrap_or_default();
        let fields = Value::Object(m);
        let mv = json!({"move": WOKE, "batch": batch, "agent_log": out});
        if log::append(common, now, "owed", &fields).is_ok() {
            made.extend(log::written(common, now, moves::MOVE, &mv));
        }
    }
    made
}

#[cfg(test)]
pub(crate) mod stand;
#[cfg(test)]
mod tests;
