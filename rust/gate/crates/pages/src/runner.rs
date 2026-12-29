// The detached runner behind `scripts/pages/page-session.sh`: each brief in a fresh headless session, in order.
//
// ```text
// l7r-gate page-session <root> <name> <projects dir> [claude args ...] -- <brief | then:<script> | resume:<sid>:<brief>> ...
// ```
//
// Prints every known session's id, transcript and log directory at once, then starts ONE detached process (this binary again,
// `page-session --work ...`, in a session of its own) that works the queue in order: a brief runs as a fresh session; a `then:<script>`
// runs the script when it is reached and queues the briefs it prints, one path a line - which is how a page's check sessions are planned
// from the handoff its write session leaves. Every session started is appended to `page-sessions/index.txt` in the git common directory
// as `<session id> <brief>`, so a reader of the sessions can find the ones planned late. The stall watchdog
// (`rust/guard/run_state/src/guards/stall_watchdog_hooks/pass.rs`) knows a running queue by the detached process's command line.
//
// THE FLOOR. Every turn of a session carries what it was launched with, so a page session is launched with only the tools research uses,
// no MCP servers, no skill listing, and neither root CLAUDE.md: the main checkout's, which sits above every tree and otherwise loads
// beside the tree's own, and the tree's, most of which (the feature workflow, the gate, the guard table) a research session never uses.
// The rules it does act on, `any-session.md` (every session's) and then `page-session-rules.md` (its own), both in
// `docs/instructions/`, are appended after the standing authorizations in one
// `--append-system-prompt`. The user's CLAUDE.md goes before both, moved there from the first message: sessions share the prompt cache to
// the end of the system prompt and no further, so in the message each session wrote it fresh.
//
// THE WRITE CAP ([`crate::brief_load`] says why). Every new brief is counted before its session starts - the ones listed at launch before
// anything detaches (a refusal exits 2), the ones a `then:` step prints when it runs (a refusal writes `STOPPED <brief>: <reason>` and
// ends the queue, never a silent skip). `WRITE_CAP_OK='<reason>'` lets a brief through, logged. A write session (a brief declaring no
// exempt kind, or `assertions`) is told `L7R_KEY_CAP`, which `make reserve` enforces; every session is told its id (`L7R_PAGE_SESSION`)
// and where to leave a continuation (`L7R_CONTINUE`), and a brief left there is queued next - before the group's `then:` checks step, so
// the checks see both sessions' handoff.
//
// THE WAITER ([`Admitted::blocks`]). A brief listed at launch says which task waits on its result, or none, on its `Blocks:` line, and one
// that does not is refused, unless the start says it for them (`make page-session BLOCKS=`, for a brief written for no one task): `make task-time` books a session by that line, and with none it read 0.0 blocking minutes whatever had waited
// (S1602). A continuation and a brief that a `then:` step prints belong to the work of the session before them, so without a line of their
// own they take that session's waiter.

pub mod retry;
pub mod watch;
pub mod work;

use std::fmt::Write as _;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::{
    basename, brief_load, escape_log, py_join, py_path, raised, read_lossy, realpath, reply, text,
    trees,
};
use l7r_event_log::waiter::{waiter, SAY_WAITER};
use l7r_gate_core::{page_queue, Reply};

const PROMPT: &str = "You are a fresh session started to do the work ONE brief describes. Read {brief} first, and do what it says, end to end and unattended. Commit in this tree as you finish each part; never run the stop-work push. When the brief's work is done, or it tells you to stop, write the one-paragraph summary it asks for and stop.";
const TOOLS: &str = "Bash,Read,Edit,Write,Grep,Glob,Agent,WebFetch,WebSearch";
// New registry keys a write session may reserve (`l7r-gate record reserve` enforces it).
pub const KEY_CAP: u32 = 10;
const PROMPT_FILES: [&str; 3] = [
    "append-system-prompt.md",
    "any-session.md",
    "page-session-rules.md",
];
// Where the tree holds them, the first that has the file: a pages tree that holds unfiled work is not brought to the tip, so one of before
// 2026-12-26 has them at the second, and read at the first alone its session would start without them and nothing would say so.
const PROMPT_DIRS: [&str; 2] = ["docs/instructions", "scripts/container"];
// The wait the launch prints, with its escape as an invocation, without which the no-poll guard refuses it. `{run_log}` is the run log's
// path; `tests/hooks/test-no-poll-hooks.sh` reads this line from here and fills it.
// PROCESS: `NO_POLLING.busy_waits`
// PROCESS: `NO_POLLING.slow_waits`
pub const WAIT: &str = "    POLL_OK='a detached page-session queue the harness cannot track'; until grep -q '^ALL DONE' {run_log}; do sleep 60; done; tail -20 {run_log}";

// The waiter that a start gives for its briefs that name none (`make page-session BLOCKS=`). Each session is told its own by it, for the
// `research-pass` prompts it writes.
pub const BLOCKS: &str = "L7R_PAGE_BLOCKS";
// The file of a session's log directory that keeps its waiter, as a brief's line says it: a session resumed on a brief that names none has
// it from there.
const KEPT: &str = "blocks.txt";

// The waiter `said`, as [`BLOCKS`] gives it; none where it is in no form that can be booked.
#[must_use]
pub fn given(said: &str) -> Option<String> {
    waiter(&format!("Blocks: {said}"))
}

// The waiter `blocks` kept in the session's log directory `log`; an unknown one is not written.
fn kept(log: &str, blocks: &str) -> Result<(), Stop> {
    if blocks.is_empty() {
        return Ok(());
    }
    let file = py_join(log, KEPT);
    std::fs::write(&file, format!("Blocks: {blocks}\n"))
        .map_err(|e| Stop::Raised(format!("{file}: {e}")))
}

// Why the runner stopped: a brief that is not admitted (exit 2 at launch, `STOPPED` in a queue), or an error that ends the launch
// or the queue.
#[derive(Debug, PartialEq, Eq)]
pub enum Stop {
    Refused(String),
    Raised(String),
}

// What a launch and its queue read of the process, handed in so a test runs in a scratch tree.
pub struct Ctx<'a> {
    pub root: String,
    pub name: String,
    pub extra: Vec<String>,
    // The working directory a relative brief is read from.
    pub cwd: String,
    // The escape's reading of the process (its `WRITE_CAP_OK`, the guard log).
    pub escape: &'a escape_log::Env<'a>,
}

// A new random (version 4) UUID.
#[must_use]
pub fn uuid4() -> String {
    let mut b = [0u8; 16];
    let _ = std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b));
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let hex = b.iter().fold(String::new(), |mut s, x| {
        let _ = write!(s, "{x:02x}");
        s
    });
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

// `name` in the git common directory of the tree at `root` (`/diagram/.git/<name>`), not under `<root>/.git`, which is a FILE in a linked
// worktree. The event log's booking (`l7r_event_log::agents::page_session_listed`) reads the sessions' index there, and the check passes'
// log is kept there.
//
// # Errors
//
// No repository stands above `root`.
pub fn git_dir(root: &str, name: &str) -> Result<String, String> {
    l7r_text::layout::common_dir(Path::new(root))
        .map(|common| py_join(&text(&common), name))
        .ok_or_else(|| format!("{root}: no git directory above it"))
}

// The launch flags that lower a page session's fixed floor, and the reason for each in the module's words above; `home` holds the user's
// CLAUDE.md, which is excluded only where its text is appended.
// PROCESS: AGENT_SHARED_PROMPT_IN_FILE.unchanging_first
#[must_use]
pub fn floor_flags(root: &str, home: Option<&str>) -> Vec<String> {
    let mut flags: Vec<String> = [
        "--disable-slash-commands",
        "--strict-mcp-config",
        "--tools",
        TOOLS,
    ]
    .map(str::to_owned)
    .to_vec();
    let root = root.trim_end_matches('/');
    let mut excludes = vec![format!("{root}/CLAUDE.md")];
    // the main checkout's, where the tree is not it: `/diagram` above a `.worktrees/` tree
    if let Some(main) = l7r_text::layout::Layout::of(Path::new(root)).map(|l| l.main_checkout()) {
        if main != Path::new(root) {
            excludes.insert(0, format!("{}/CLAUDE.md", text(&main)));
        }
    }
    let read = |path: &str| l7r_text::py_text::strip(&read_lossy(Path::new(path))).to_owned();
    let user = home
        .filter(|h| !h.is_empty())
        .map(|h| py_join(h, ".claude/CLAUDE.md"))
        .map(|path| (read(&path), path))
        .filter(|(words, _)| !words.is_empty());
    excludes.extend(user.iter().map(|(_, path)| path.clone()));
    flags.push("--settings".to_owned());
    flags.push(l7r_text::pyjson::dumps(
        &json!({"claudeMdExcludes": excludes}),
        None,
        true,
    ));
    let own = PROMPT_FILES.iter().filter_map(|f| {
        PROMPT_DIRS
            .iter()
            .map(|dir| read(&py_join(root, &format!("{dir}/{f}"))))
            .find(|t| !t.is_empty())
    });
    let appended: Vec<String> = user
        .map(|(words, _)| words)
        .into_iter()
        .chain(own)
        .collect();
    if !appended.is_empty() {
        flags.push("--append-system-prompt".to_owned());
        flags.push(appended.join("\n\n"));
    }
    flags
}

// What a brief's admission read of it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Admitted {
    // Whether it is a WRITE session's (it declares no exempt kind).
    pub write: bool,
    // The task that waits on its result, or `none`; empty only where a session started before the rule goes on.
    pub blocks: String,
}

// `brief` admitted to the queue, `before` the waiter it takes where it names none: the start's for a brief listed at launch, else that of the
// session it goes on from.
//
// # Errors
//
// [`Stop::Refused`] when the cap refuses it and no `WRITE_CAP_OK` with a reason lets it through, or when neither it nor `before`
// says which task waits on it; [`Stop::Raised`] where the count raised.
pub fn admit(ctx: &Ctx, brief: &str, before: Option<&str>) -> Result<Admitted, Stop> {
    if !Path::new(brief).is_file() {
        return Err(Stop::Refused(format!("{brief}: no such brief")));
    }
    let text = read_lossy(Path::new(brief));
    let record = py_path(&ctx.root).join("research");
    let why = brief_load::refusal(&py_path(brief), &text, &record).map_err(Stop::Raised)?;
    if !why.is_empty() {
        let context = json!({"brief": brief, "why": why.chars().take(300).collect::<String>()});
        // ESCAPE RECORDED HERE: WRITE_CAP_OK
        match escape_log::escape(
            "WRITE_CAP_OK",
            "page-session",
            "write-cap",
            Some(&context),
            ctx.escape,
        ) {
            Err(e) => return Err(Stop::Refused(format!("{}: {e}", basename(brief)))),
            Ok(false) => return Err(Stop::Refused(format!("{}: {why}", basename(brief)))),
            Ok(true) => {}
        }
    }
    let blocks = waiter(&text)
        .or_else(|| before.map(str::to_owned))
        .ok_or_else(|| {
            Stop::Refused(format!(
                "{}: it does not say which task waits on its result. {SAY_WAITER}. A brief written for no one task: BLOCKS=\"<the same>\" on make page-session.",
                basename(brief)
            ))
        })?;
    Ok(Admitted {
        write: brief_load::declared(&text).is_empty(),
        blocks,
    })
}

// The session's command: a fresh `claude -p` on the brief, named, with its id, the floor's flags and the caller's own.
#[must_use]
pub fn command(ctx: &Ctx, brief: &str, sid: &str) -> Vec<String> {
    let prompt = PROMPT.replace("{brief}", &realpath(brief, &ctx.cwd));
    let mut cmd: Vec<String> = [
        "claude",
        "-p",
        &prompt,
        "-n",
        &ctx.name,
        "--session-id",
        sid,
    ]
    .map(str::to_owned)
    .to_vec();
    cmd.extend(["--permission-mode", "bypassPermissions"].map(str::to_owned));
    cmd.extend(floor_flags(&ctx.root, (ctx.escape.var)("HOME").as_deref()));
    cmd.extend(ctx.extra.iter().cloned());
    cmd.extend(["--output-format", "json"].map(str::to_owned));
    cmd
}

// A fresh session for `brief`: its id, its log directory (made), its command.
//
// # Errors
//
// No repository stands above the root, or the log directory cannot be made.
pub fn new_item(ctx: &Ctx, brief: &str, of: &Admitted) -> Result<Value, Stop> {
    let sid = uuid4();
    let log = py_join(
        &git_dir(&ctx.root, "page-sessions").map_err(Stop::Raised)?,
        &sid,
    );
    std::fs::create_dir_all(&log).map_err(|e| Stop::Raised(format!("{log}: {e}")))?;
    kept(&log, &of.blocks)?;
    Ok(
        json!({"sid": sid, "log": log, "brief": brief, "cmd": command(ctx, brief, &sid), "write": of.write, "blocks": of.blocks}),
    )
}

// The feature's directory from the root (`specs/open/features/NNN-slug` or `specs/open/features/NNN-slug`) for a brief under it, else "".
#[must_use]
pub fn brief_feature(brief: &str, cwd: &str) -> String {
    use l7r_gate_core::spec_dir::{read_in, PathRead};
    use l7r_records::features::lookup::Unit;
    let real = realpath(brief, cwd);
    match read_in(&real) {
        Some(PathRead {
            unit: Unit::Feature(_),
            home,
            file,
            ..
        }) if !file.is_empty() => home.to_owned(),
        _ => String::new(),
    }
}

// The queue: `{"sid", "log", "brief", "cmd", "write", "blocks"}` per brief (its log directory made), `{"then": script}` per late step, and what
// the launch prints of each. Every new brief is admitted first, so a refusal leaves nothing made. A `resume:` is a session already
// started, so it is not counted again.
//
// # Errors
//
// A refusal, or what the count, a directory or a write raised; what had been printed before it stands in `out`.
pub fn plan(
    ctx: &Ctx,
    projects: &str,
    items: &[String],
    out: &mut String,
) -> Result<Vec<Value>, Stop> {
    let said = (ctx.escape.var)(BLOCKS).and_then(|b| given(&b));
    let mut admitted: Vec<(&str, Admitted)> = Vec::new();
    for item in items
        .iter()
        .filter(|i| !i.starts_with("then:") && !i.starts_with("resume:"))
    {
        let of = admit(ctx, item, said.as_deref())?;
        admitted.retain(|(b, _)| b != item);
        admitted.push((item, of));
    }
    let mut queue = Vec::new();
    for item in items {
        if let Some(rest) = item.strip_prefix("resume:") {
            // `resume:<sid>:<brief>` - a session whose runner died under it, mid-way, its work uncommitted. The same session is resumed
            // with its own context, never started over.
            let (sid, brief) = rest.split_once(':').ok_or_else(|| {
                Stop::Raised(
                    "ValueError: not enough values to unpack (expected 2, got 1)".to_owned(),
                )
            })?;
            let log = py_join(
                &git_dir(&ctx.root, "page-sessions").map_err(Stop::Raised)?,
                sid,
            );
            std::fs::create_dir_all(&log).map_err(|e| Stop::Raised(format!("{log}: {e}")))?;
            let text = read_lossy(Path::new(brief));
            let write = brief_load::declared(&text).is_empty();
            // the waiter its start kept, where the brief names none; one started before the rule has neither and is not refused, since its
            // work stands uncommitted
            let blocks = waiter(&text)
                .or_else(|| waiter(&read_lossy(Path::new(&py_join(&log, KEPT)))))
                .or_else(|| said.clone())
                .unwrap_or_default();
            kept(&log, &blocks)?;
            // PROCESS: HEADLESS_SESSION_RESUMED.reports_handed
            let returned = watch::returned_file(&log, &watch::undelivered(projects, sid))
                .map_err(Stop::Raised)?;
            let cmd = retry::resume_command(&command(ctx, brief, sid), sid, returned.as_deref());
            queue.push(json!({"sid": sid, "log": log, "brief": brief, "cmd": cmd, "write": write, "blocks": blocks}));
            let _ = writeln!(out, "page-session: resume {sid} ({})", basename(brief));
            continue;
        }
        if let Some(script) = item.strip_prefix("then:") {
            queue.push(json!({"then": realpath(script, &ctx.cwd)}));
            let _ = writeln!(
                out,
                "page-session: then {} - the sessions it plans are listed in .git/page-sessions/index.txt",
                basename(script)
            );
            continue;
        }
        let of = admitted
            .iter()
            .find(|(b, _)| b == item)
            .map(|(_, of)| of.clone())
            .unwrap_or_default();
        let made = new_item(ctx, item, &of)?;
        let (sid, log) = (
            made["sid"].as_str().unwrap_or(""),
            made["log"].as_str().unwrap_or(""),
        );
        let _ = writeln!(
            out,
            "page-session: {}\n  session:    {sid}\n  transcript: {projects}/{sid}.jsonl\n  log:        {log}",
            basename(item)
        );
        queue.push(made);
    }
    Ok(queue)
}

// Every descriptor past the standard three marked close-on-exec, so the detached queue holds none of the caller's: a caller reading the
// launch through a pipe would otherwise wait for the QUEUE to end, and hold its `make` for as long.
fn close_inherited() {
    extern "C" {
        fn fcntl(fd: i32, cmd: i32, arg: i32) -> i32;
    }
    let fds: Vec<i32> = std::fs::read_dir("/proc/self/fd")
        .map(|d| {
            d.filter_map(Result::ok)
                .filter_map(|e| e.file_name().to_str()?.parse().ok())
                .collect()
        })
        .unwrap_or_default();
    for fd in fds.into_iter().filter(|fd| *fd > 2) {
        // SAFETY: F_SETFD (2) sets only the descriptor's close-on-exec flag (FD_CLOEXEC, 1); a descriptor gone already is an EBADF
        unsafe {
            fcntl(fd, 2, 1);
        }
    }
}

// The queue's process started detached: `exe page-session --work <root> <name> <extra> <queue> <run log>` in a session of its own
// (`launcher` is `setsid`), its standard streams `/dev/null`, holding no descriptor of the caller's.
//
// The pid returned is the queue's own: `setsid`, started here as no process group's leader, becomes the queue without a fork.
//
// # Errors
//
// What the spawn raised.
pub fn detach(launcher: &str, exe: &Path, root: &str, args: &[String]) -> Result<u32, String> {
    close_inherited();
    std::process::Command::new(launcher)
        .arg(exe)
        .args(["page-session", "--work"])
        .args(args)
        .current_dir(root)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|child| child.id())
        .map_err(|e| format!("{launcher}: {e}"))
}

// The launch: the queue planned (its refusal exit 2, nothing started), the run log made, the queue detached, and the wait printed.
fn launch(args: &[String], exe: &Path, escape: &escape_log::Env, launcher: &str) -> Reply {
    let mut out = String::new();
    let (Some(root), Some(name), Some(projects)) = (args.first(), args.get(1), args.get(2)) else {
        return raised(
            "page-session",
            out,
            "ValueError: not enough values to unpack (expected at least 3)",
        );
    };
    let rest = &args[3..];
    let Some(cut) = rest.iter().position(|a| a == "--") else {
        return raised("page-session", out, "ValueError: '--' is not in list");
    };
    let ctx = Ctx {
        root: root.clone(),
        name: name.clone(),
        extra: rest[..cut].to_vec(),
        cwd: crate::cwd(),
        escape,
    };
    let queue = match plan(&ctx, projects, &rest[cut + 1..], &mut out) {
        Ok(q) => q,
        Err(Stop::Refused(why)) => {
            return reply(
                out,
                format!("page-session: REFUSED, nothing started - {why}\n"),
                2,
            )
        }
        Err(Stop::Raised(why)) => return raised("page-session", out, &why),
    };
    let hex: String = uuid4().chars().filter(|c| *c != '-').take(8).collect();
    let run_log = match git_dir(root, "page-sessions") {
        Ok(dir) => py_join(&dir, &format!("run-{hex}.log")),
        Err(why) => return raised("page-session", out, &format!("run-{hex}.log: {why}")),
    };
    // it exists before the wait starts, so the wait never races its creation
    if let Err(e) = std::fs::File::create(&run_log) {
        return raised("page-session", out, &format!("{run_log}: {e}"));
    }
    let dumps = |v: &Value| l7r_text::pyjson::dumps(v, None, true);
    let work = [
        root.clone(),
        name.clone(),
        dumps(&json!(ctx.extra)),
        dumps(&Value::Array(queue)),
        run_log.clone(),
    ];
    let pid = match detach(launcher, exe, root, &work) {
        Ok(pid) => pid,
        Err(why) => return raised("page-session", out, &why),
    };
    // PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.running_queue_held
    // THE TREE IS THE QUEUE'S BEFORE THIS RETURNS: marked here with the queue's pid, so the next start, let in as this one's lock goes,
    // never reads the tree as free. The queue marks it again as it starts and leaves an equal mark as it stands. A failure here is
    // ignored, since the queue's own marking would fail too and end it.
    let _ = page_queue::mark(Path::new(root.trim_end_matches('/')), pid, &run_log);
    out += "page-session: started - each result.json is written when its session ends, and the next session begins\n";
    let _ = writeln!(
        out,
        "page-session: to be told when the whole queue has ended, run this BACKGROUNDED (run_in_background):\n{}",
        WAIT.replace("{run_log}", &run_log)
    );
    reply(out, String::new(), 0)
}

// `l7r-gate page-session ...`: the launch, or with `--work` the detached queue itself (`exe` is this binary, which the launch starts
// again).
#[must_use]
pub fn cli(
    args: &[String],
    exe: &Path,
    escape: &escape_log::Env,
    environ: Vec<(String, String)>,
) -> Reply {
    let home = std::env::var("HOME").unwrap_or_default();
    let cwd = crate::cwd();
    let world = trees::World {
        cwd: Path::new(&cwd),
        proc: Path::new("/proc"),
        home: Path::new(&home),
    };
    match args.first().map(String::as_str) {
        Some("--work") => {}
        // the tree a queue is given, and the trees with no queue
        Some("--take") => return trees::take_cli(&world, &args[1..]),
        Some("--idle") => return trees::idle_cli(&world),
        Some("--stop") => {
            return crate::stop::cli(&world, &args[1..], &crate::stop::Act::standing())
        }
        _ => return launch(args, exe, escape, "setsid"),
    }
    let [_, root, name, extra, queue, run_log] = args else {
        return raised(
            "page-session",
            String::new(),
            "ValueError: --work takes <root> <name> <extra> <queue> <run log>",
        );
    };
    let parsed = serde_json::from_str::<Vec<String>>(extra)
        .and_then(|e| Ok((e, serde_json::from_str::<Vec<Value>>(queue)?)))
        .map_err(|e| format!("json.decoder.JSONDecodeError: {e}"));
    let (extra, queue) = match parsed {
        Ok(got) => got,
        Err(why) => return raised("page-session", String::new(), &why),
    };
    let ctx = Ctx {
        root: root.clone(),
        name: name.clone(),
        extra,
        cwd: crate::cwd(),
        escape,
    };
    let run = work::Run {
        ctx: &ctx,
        environ,
        home,
        proc: PathBuf::from("/proc"),
        times: watch::Times::standing(),
        gate: work::end_gate(exe, root),
        session: &work::to_its_end,
    };
    match work::work(&run, queue, run_log) {
        Ok(()) => reply(String::new(), String::new(), 0),
        Err(why) => raised("page-session", String::new(), &why),
    }
}

#[cfg(test)]
mod tests;
