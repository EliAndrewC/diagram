// THE RUNNER'S OWN DISPATCH OF A BATCH'S TIER-CYCLE AGENT (feature 468 T78, T77's gap): where the clone's `lane-dispatch` knob is
// `runner` (`l7r_lane::tiers::runner_dispatches`), the snapshot batch's owed tier review or fix-up check (the runner's
// `lane_tier/src/snapshot/review.rs`, `owed` and `check_owed`) is dispatched by the runner itself - a headless `claude -p --agent tier-cycle` on
// the prompt the `owed` line names, started in the clone with the environment marker `L7R_LANE_AGENT` (`l7r_lane::lane_wake::
// agent`), so its hooks do not read it as the coordinator - and its `owed` line is written MOVED: no wake. WHY: each such wake cost
// the coordinating session 8 to 10 model calls, each re-reading 400k to 600k tokens (2026-12-02, the reviewer notes' fiftieth
// entry, `specs/449-rust-codebase/port-talk-gm-goal.md`).
//
// The coordinator is woken ONLY WHERE THE AGENT ENDS WITHOUT ITS REPLY RECORDED ([`wake`], in the runner's sweep after every step,
// `crate::moves`): the moved line written again unmoved, its first words naming the agent's output file - the session dispatches
// as before the knob. A start that fails writes the line unmoved at once. Each dispatch and each wake is a `move` line of the
// lane's log (`dispatch`, `woke`), which `make task-time` counts with the runner's other moves.
//
// THE KNOB'S DEFAULT IS `session`, the rule before it (a decision, labeled): a runner-started session is a new kind of session no
// live run has measured - its hooks beyond the six taught to pass it (clone-sync's prompt and pool-idle's Stop here; the coordinator's
// rules, the calls-per-wake count, the GM's filter and the idle check by 468 T81, read from the code, not run), and whether `make
// ledger-owed` finds its dispatches in its own transcript - so the session switches it on with `make tiers SET=lane-dispatch=runner
// REASON=` for a measured trial. The fix-up's own builder, started by the runner at the same knob, is [`builder`] (468 T87).

use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use l7r_lane::lane_wake::agent::{self, ENV, LOG, MOVED, PID};
use serde_json::{json, Map, Value};

use crate::{log, moves};

// 499 T26: the account a builder runs on, the login or an API key with its budget
pub mod account;
pub mod alone;
pub mod builder;
// 494 T90: a builder's final message read as its end
pub mod finished;
pub mod reap;
// 494 T91: the coordinating session restarted onto a Claude Code update at a quiet moment
pub mod respawn;
pub mod run;
pub mod silent;

// The environment variable naming the program the runner starts in `claude`'s place: a test's stand-in.
pub const PROGRAM: &str = "L7R_LANE_CLAUDE";
// The environment marker of a test run (468 T158): set, no dispatch starts `claude` itself ([`program`]); `tests/hooks/hookrun.sh`
// sets it for every suite.
pub const TEST: &str = "L7R_TEST";
// The directory of the agents' output files, in the lane's directory.
pub const DIR: &str = "agents";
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

// The command the runner starts for `prompt`: `program` (`claude`) headless on the `tier-cycle` agent, its permissions those every
// lane session runs under (the pages runner's); [`send`] adds [`cache_flags`].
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

// THE PROGRAM A DISPATCH STARTS (468 T158): the one `env` names ([`PROGRAM`], a test's stand-in), else `claude` - none under a test
// (`tested`, any process but the gate's own binary, or [`TEST`] in `env`), where the dispatch is then refused as a start that failed. WHY: on
// 2026-12-05 468 T157's kept-carry test set the knob to `runner` with no program named, and two of its runs started the real
// `claude` for a tier-cycle review in a scratch repository (`/diagram/.git/l7r-reports/468-T157.md`), spending tokens from a test.
#[must_use]
pub fn program(env: &dyn Fn(&str) -> Option<String>, tested: bool) -> Option<String> {
    env(PROGRAM).or_else(|| (!tested && env(TEST).is_none()).then(|| "claude".to_owned()))
}

// THE DISPATCH, where the knob is `runner`: the agent for batch `batch` started on `prompt` in the clone of `common` (`env`, the
// runner's environment, names the program, [`program`]); none where the knob is `session`, the program is refused or the start
// failed - the `owed` line is then written unmoved, the session's to dispatch.
#[must_use]
pub fn send(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    batch: &str,
    prompt: &str,
) -> Option<Sent> {
    if !l7r_lane::tiers::runner_dispatches(common) {
        return None;
    }
    let program = program(env, crate::gate::exe().is_none())?;
    let tree = l7r_base::layout::Layout::from_common(common).coordinator();
    let mut cmd = command(&program, prompt);
    cmd.extend(cache_flags(env("HOME").as_deref(), &tree, true));
    start_in(common, &tree, batch, &cmd)
}

// THE PROMPT CACHE'S FLAGS (470 T109, from 470 T105's record `docs/records/measurements/2026-12-04/470-t105-prompt-cache-order/`): a
// headless launch's one shared cache point is the end of its system prompt, so everything after it is written fresh each launch.
// The skills list and the claude.ai connectors are dropped (`--disable-slash-commands --strict-mcp-config`: no lane agent uses a
// skill or a connector), and the user CLAUDE.md under `home` is moved INTO the system prompt - excluded where it loads
// (`claudeMdExcludes`, beside the tree's own and the main checkout's, which the project settings already exclude, so a flag
// layer that replaces theirs loads nothing new) and, where `append`, appended from the live file (`--append-system-prompt-file`).
// Measured: a builder's first request 39,095 weighted base-input tokens to 18,336 (-53%), a tier-cycle's 22,122 to 16,960 (-23%).
// Where `home` holds no such file the move is skipped, the trim kept: the append of a missing file would fail the launch. The
// builder's launch passes no `append` (470 T115, the tier review's f227 of lane-169): its defined agent makes the move moot (470
// T109's own line), so the user file is only excluded and its 5,638 bytes (T112's probe, -2,250 first-call tokens) stop reaching
// it; the tier-cycle's launch keeps the append.
#[must_use]
pub fn cache_flags(home: Option<&str>, tree: &Path, append: bool) -> Vec<String> {
    let mut flags = ["--disable-slash-commands", "--strict-mcp-config"]
        .map(str::to_owned)
        .to_vec();
    let Some(user) = home
        .map(|h| Path::new(h).join(".claude/CLAUDE.md"))
        .filter(|f| f.is_file())
    else {
        return flags;
    };
    let mut excludes = vec![user.clone(), tree.join("CLAUDE.md")];
    let main = l7r_base::layout::Layout::of(tree).map(|l| l.main_checkout().join("CLAUDE.md"));
    excludes.extend(main.filter(|m| !excludes.contains(m)));
    let excludes: Vec<String> = excludes
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    flags.push("--settings".to_owned());
    flags.push(json!({ "claudeMdExcludes": excludes }).to_string());
    if append {
        flags.push("--append-system-prompt-file".to_owned());
        flags.push(user.to_string_lossy().into_owned());
    }
    flags
}

// THE OWED LINE'S DISPATCH (the runner's `lane_tier/src/snapshot/review.rs`, `moved`): [`send`], and the agent's fields added to `fields`, the
// `owed` line, where one started.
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
// environment and its output to a file of [`DIR`]; reaped by a thread of its own, so its end reads as ended ([`agent::lives`]).
#[must_use]
pub fn start(common: &Path, batch: &str, cmd: &[String]) -> Option<Sent> {
    let coordinator = l7r_base::layout::Layout::from_common(common).coordinator();
    start_in(common, &coordinator, batch, cmd)
}

// [`start`] with `cmd` run in the tree `tree` (468 T87: a fix-up builder in its pool tree).
#[must_use]
pub fn start_in(common: &Path, tree: &Path, batch: &str, cmd: &[String]) -> Option<Sent> {
    start_said(common, tree, batch, cmd).ok()
}

// [`start_in`], saying why where it failed.
//
// # Errors
//
// WHY A START FAILED, for the lane's line (477 T513): no program, an output file that cannot be made (a name past the file
// system's 255 bytes - r512's marker named 43 tasks), a program that cannot start. Read as none, the line said only that the
// builder did not start, and lane-468 sat 40 minutes awaiting its fix-up with no line saying why.
pub fn start_said(common: &Path, tree: &Path, batch: &str, cmd: &[String]) -> Result<Sent, String> {
    start_with(
        common,
        tree,
        batch,
        cmd,
        (None, &account::Chosen::inherit()),
    )
}

// [`start_said`] with `input` written to the file beside the output ([`prompt_of`]) and that file the program's input, its
// environment given `account`'s ([`account::Chosen::apply`], 499 T26) (477 T586:
// a builder's prompt, `claude -p` reading it from stdin, never an argument). WHY: one argument holds at most 128 KiB
// (`MAX_ARG_STRLEN`), and r554's brief, carrying check-2820's 857 KB refusal, failed `claude could not start: Argument list too
// long (os error 7)`, holding b2 with no builder.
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
    start_with(common, tree, batch, cmd, (Some(input), account))
}

// The file beside output file `out` that a fed agent's input is written to and read from (`<out>.prompt`, [`start_fed`]).
#[must_use]
pub fn prompt_of(out: &Path) -> PathBuf {
    let mut name = out.as_os_str().to_owned();
    name.push(".prompt");
    PathBuf::from(name)
}

// [`start_said`], its input `input`'s file where one is given, else none, on `account`.
fn start_with(
    common: &Path,
    tree: &Path,
    batch: &str,
    cmd: &[String],
    (input, account): (Option<&str>, &account::Chosen),
) -> Result<Sent, String> {
    let (program, args) = cmd.split_first().ok_or("no program to start")?;
    let dir = common.join(log::DIR).join(DIR);
    let stamp = l7r_gate_core::record::repo::utc_now().replace(':', "");
    let file = dir.join(format!("{batch}-{stamp}.log"));
    let unmade =
        |e: std::io::Error| format!("its output file {} could not be made: {e}", file.display());
    std::fs::create_dir_all(&dir).map_err(unmade)?;
    let out = std::fs::File::create(&file).map_err(unmade)?;
    // 477 T12 (f310): stderr beside, never in the output file the reap reads as the run's end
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
    let mut command = Command::new(program);
    account.apply(&mut command);
    let mut child = command
        .args(args)
        .current_dir(tree)
        .env(ENV, batch)
        .stdin(stdin)
        .stdout(out)
        .stderr(err)
        .process_group(0)
        .spawn()
        .map_err(|e| format!("{program} could not start: {e}"))?;
    let pid = child.id();
    std::thread::spawn(move || child.wait());
    settle(Path::new("/proc"), pid, batch);
    Ok(Sent { pid, log: file })
}

// The file beside output file `out` that an agent's stderr goes to (`<out>.err`, 477 T12, f310). WHY: `claude -p` writes a
// 164-byte stderr line within seconds of its start (`Plugin "frontend-design" is enabled in project settings but isn't installed
// ...`, the opening of 235 of the 236 files in `l7r-lane/agents/` on 2026-12-06), so in the one file the reap's `ran_out` read
// every agent's run as ended at its start.
#[must_use]
pub fn stderr_of(out: &Path) -> PathBuf {
    let mut name = out.as_os_str().to_owned();
    name.push(".err");
    PathBuf::from(name)
}

// Where a wake line sends its session for an agent that ended with nothing recorded: its output file `out` and the stderr file
// beside it (`its output: <out>, its stderr <out>.err`, 477 T16). WHY: since f310 a crash's error (a bad flag, an auth or startup
// error) is in the stderr file alone, so a line naming only the output sent the session to an empty file.
#[must_use]
pub fn outputs(out: &str) -> String {
    format!(
        "its output: {out}, its stderr {}",
        stderr_of(Path::new(out)).display()
    )
}

// The longest [`start_in`] waits for its agent to read as started ([`settle`]), a GUESS knob: far past the measured gap.
const SETTLE: std::time::Duration = std::time::Duration::from_secs(2);

// Waits, at most [`SETTLE`], until the process `pid` just started for `batch` reads alive in `proc` ([`agent::lives`]) or ended
// (gone, or a zombie). WHY (477 T02): the spawn returns once the kernel has swapped in the new program's memory, before it sets
// where that program's environment lies, so for a moment its `environ` reads empty and a live agent reads as ended - 203 of 400
// agents read so at once on the old code, and lane-240's gate went red on a fix-up builder at work restarted as ended.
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
    while !agent::lives(proc, u64::from(pid), batch)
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
        &l7r_gate_core::record::repo::utc_now(),
        moves::MOVE,
        &fields,
    )
}

// THE WAKE (the module's doc): each moved `owed` line whose agent ended with no reply recorded (`agent::stranded`, `proc` the
// `/proc` read) written again unmoved at `now`, and a `woke` move logged; the move lines written.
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
        let written = log::append(common, now, "owed", &fields)
            .and_then(|()| log::append(common, now, moves::MOVE, &mv));
        if written.is_ok() {
            made.extend(log::read(common).last().cloned());
        }
    }
    made
}

#[cfg(test)]
mod tests;
