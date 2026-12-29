// The detached loop: each session in turn; a `then` step's printed briefs join the queue where it stood.
//
// THE RUN LOG: one file, held OPEN for the whole queue, with a line as each session starts and ends and `ALL DONE` last. A caller waits
// on it with the ordinary backgrounded file-watch, and the liveness check the no-poll guard adds finds the runner holding it - so the
// wait ends when the runner does, finished or killed. A file edited but never held open would be declared dead while the sessions ran on.
// Each line is one write, so a reader never meets half of one.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

use l7r_event_log::guards::event_log_hooks::{append_row_with, phase_row};
use l7r_gate_core::program::is_gate;
use l7r_lane::pool_hold::category;
use l7r_maps_shared::page_queue::stop_asked;
use serde_json::Value;

use super::retry::{failed, far_reset, first_line, resume_command, wait_for, RESET_BOUND, RETRIES};
use super::watch::{now, projects_dir, returned_file, undelivered, Times, Watch, STALL_RESUMES};
use super::{admit, brief_feature, git_dir, given, new_item, Ctx, Stop, BLOCKS, KEY_CAP};
use crate::{basename, brief_load, dirname, py_join, read_lossy, relpath};

// What the loop reads of its process beside the launch's own.
pub struct Run<'a> {
    pub ctx: &'a Ctx<'a>,
    // The process's environment, which every session's is made from.
    pub environ: Vec<(String, String)>,
    // `$HOME`, under which the transcripts are found.
    pub home: String,
    // `/proc`, where a stalled session's processes are found.
    pub proc: PathBuf,
    pub times: Times,
    // What the queue's end runs for `record record-owed` and `land --file-own` ([`end_gate`]). A stand-in in a test.
    pub gate: PathBuf,
    // Runs one session's process to its end ([`to_its_end`]). A stand-in in a test.
    pub session: &'a Session<'a>,
}

// One session's process, run to its end: its exit.
pub type Session<'a> = dyn Fn(&mut Command) -> std::io::Result<ExitStatus> + 'a;

// The queue's own [`Session`].
//
// # Errors
//
// The start's or the wait's.
pub fn to_its_end(cmd: &mut Command) -> std::io::Result<ExitStatus> {
    cmd.status()
}

// The session dispatching this queue into its own tree: `own` (the caller's `CLAUDE_CODE_SESSION_ID`) where it claims `root`, else the
// session whose claim on `root` was written last.
//
// WHY: the clone guard refuses an edit in a tree a LIVE other session claims, and the dispatcher is live, waiting on the queue: where it
// has claimed the queue's tree, its claim would refuse the queue's own sessions. Its id goes to each session as `L7R_DISPATCHER`, whose
// claim the guard passes over. The caller comes first because every queued session claims the tree too: after one queue the newest claim
// is a FINISHED page session's, and naming that one would leave the live dispatcher's claim to refuse the next queue.
#[must_use]
pub fn dispatcher(root: &str, own: &str) -> String {
    let root = root.trim_end_matches('/');
    // the session claim map is the main checkout's, where the guard's `Session::clone_dir` reads it
    let Some(layout) = l7r_text::layout::Layout::of(Path::new(root)) else {
        return String::new();
    };
    let claims: Vec<(String, f64)> = l7r_text::session_claims::files(&layout.main_checkout())
        .into_iter()
        .filter_map(|p| Some((p.file_name()?.to_string_lossy().into_owned(), p)))
        // a hidden name is taken too
        .filter(|(_, p)| p.is_file() && l7r_text::py_text::strip(&read_lossy(p)) == root)
        .map(|(n, p)| {
            let at = std::fs::metadata(&p)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(std::time::SystemTime::UNIX_EPOCH).ok())
                .map_or(0.0, |d| d.as_secs_f64());
            (n, at)
        })
        .collect();
    if !own.is_empty() && claims.iter().any(|(n, _)| n == own) {
        return own.to_owned();
    }
    // the newest claim; of several equally new, the first the directory lists
    claims
        .into_iter()
        .reduce(|best, c| if c.1 > best.1 { c } else { best })
        .map_or_else(String::new, |(n, _)| n)
}

// The environment a queued session runs in: the dispatcher's, with its id added and its TMUX variables removed.
//
// WHY: a queued session is headless and has no tab, but `TMUX` and `TMUX_PANE` inherited from the session that started the queue would
// place it in THAT session's tmux pane, and whatever titles a pane by its session would rename the other session's tab.
#[must_use]
pub fn headless_env(parent: &[(String, String)], dispatcher_id: &str) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = parent
        .iter()
        .filter(|(k, _)| k != "TMUX" && k != "TMUX_PANE")
        .cloned()
        .collect();
    out.insert("L7R_DISPATCHER".to_owned(), dispatcher_id.to_owned());
    out
}

fn field<'v>(item: &'v Value, key: &str) -> &'v str {
    item.get(key).and_then(Value::as_str).unwrap_or("")
}

// The queue's environment for one session: its id, its continuation path, its waiter, and the key cap if it writes.
#[must_use]
pub fn session_env(
    env: &BTreeMap<String, String>,
    item: &Value,
    cwd: &str,
) -> BTreeMap<String, String> {
    let mut out = env.clone();
    out.remove("L7R_KEY_CAP");
    out.insert("L7R_PAGE_SESSION".to_owned(), field(item, "sid").to_owned());
    out.insert(
        "L7R_CONTINUE".to_owned(),
        py_join(field(item, "log"), "continue.md"),
    );
    out.insert(BLOCKS.to_owned(), field(item, "blocks").to_owned());
    // an `assertions` brief writes too - only its QUESTION count is exempt, never its registry keys
    let brief = field(item, "brief");
    let write = super::retry::truthy(item.get("write"));
    if write
        || (!brief.is_empty()
            && brief_load::declared(&read_lossy(Path::new(brief))) == "assertions")
    {
        out.insert("L7R_KEY_CAP".to_owned(), KEY_CAP.to_string());
    }
    let fd = brief_feature(brief, cwd);
    if !fd.is_empty() {
        // its checks and rulings are its brief's feature's (the arbiter's feature directory)
        out.insert("L7R_FEATURE_DIRECTORY".to_owned(), fd);
    }
    out
}

// Each check pass of the session that ended gets its review-ledger row, filled from the agent's own reply, its acted-on cell naming the
// brief's directory (where the session records its checks). A headless session writes none itself, and the push refuses until each pass
// has one. The write is the `reviews` crate's `ledger-owed`, asked in process, and what it answers is not read; a root with no gate of
// its own (the runner's own tests) writes none.
pub fn ledger_rows(run: &Run, item: &Value) {
    let root = &run.ctx.root;
    if !Path::new(&py_join(
        &py_join(&py_join(root, "scripts"), "gates"),
        "l7r-gate.sh",
    ))
    .is_file()
    {
        return;
    }
    // no repository above the root: no log for the passes, so no row
    let Ok(log) = git_dir(root, "check-passes.jsonl") else {
        return;
    };
    let brief = field(item, "brief");
    let where_ = if brief.starts_with('/') {
        relpath(dirname(brief), root, &run.ctx.cwd)
    } else {
        dirname(brief).to_owned()
    };
    let what = if where_.is_empty() {
        "the brief"
    } else {
        &where_
    };
    let args = [
        "--ledger".to_owned(),
        py_join(root, l7r_records::ledger::folder::DIR),
        "--log".to_owned(),
        log,
        "--write".to_owned(),
        format!("{what}'s checks file"),
        "--session".to_owned(),
        field(item, "sid").to_owned(),
    ];
    let get = |k: &str| {
        run.environ
            .iter()
            .find(|(n, _)| n == k)
            .map(|(_, v)| v.clone())
    };
    let env = l7r_gate_review_ledger::reviews::ledger_passes::Env {
        cwd: PathBuf::from(root),
        tree: PathBuf::from(root),
        home: run.home.clone(),
        cache_off: get("L7R_CACHE_OFF").is_some_and(|v| !v.is_empty() && v != "0"),
        claims_sheet: get("L7R_CLAIMS_SHEET"),
        // no batch, feature or tasks of the landing lane: a page session is not run by it
        lane: l7r_gate_review_ledger::reviews::ledger_passes::Lane::default(),
    };
    let _ = l7r_gate_review_ledger::reviews::ledger_passes::cli(&args, &env);
}

// A line written to the run log.
fn say(log: &mut File, line: &str) -> Result<(), String> {
    log.write_all(format!("{line}\n").as_bytes())
        .map_err(|e| format!("the run log: {e}"))
}

// The exit code, or minus the signal that ended the process.
fn code_of(status: ExitStatus) -> i32 {
    use std::os::unix::process::ExitStatusExt as _;
    status
        .code()
        .unwrap_or_else(|| -status.signal().unwrap_or(0))
}

// A `then` step run in the root: the briefs it printed, one a line.
fn then_briefs(script: &str, root: &str) -> Result<Vec<String>, String> {
    let got = Command::new(script)
        .current_dir(root)
        .stdin(Stdio::inherit())
        .output()
        .map_err(|e| format!("{script}: {e}"))?;
    let text = String::from_utf8(got.stdout).map_err(|e| format!("UnicodeDecodeError: {e}"))?;
    Ok(l7r_records::features::splitlines(&text)
        .iter()
        .map(|l| l7r_text::py_text::strip(l))
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect())
}

// How often a wait looks for a stop, in seconds.
// PROCESS: GUESS - short beside the minute `make page-session STOP=` waits
const STOP_LOOK_S: f64 = 2.0;

// `seconds` waited out, a look for a stop every `look` seconds: none, or why the queue was asked to stop meanwhile.
fn napped(seconds: f64, look: f64, asked: &dyn Fn() -> Option<String>) -> Option<String> {
    let until = std::time::Instant::now() + std::time::Duration::from_secs_f64(seconds);
    loop {
        let left = until.saturating_duration_since(std::time::Instant::now());
        let why = asked();
        if why.is_some() || left.is_zero() {
            return why;
        }
        std::thread::sleep(left.min(std::time::Duration::from_secs_f64(look)));
    }
}

// One session run to its end: its attempts, each beside a watch, resumed after a stall at once and after a failure past its wait; with
// the queue's stop where a failure names a reset past [`RESET_BOUND`], which is never resumed.
fn run_session(
    run: &Run,
    item: &Value,
    env: &BTreeMap<String, String>,
    runlog: &mut File,
    asked: &dyn Fn() -> Option<String>,
) -> Result<(i32, Option<String>), String> {
    let ctx = run.ctx;
    let (sid, log) = (field(item, "sid"), field(item, "log"));
    let first: Vec<String> = item
        .get("cmd")
        .and_then(Value::as_array)
        .map(|c| {
            c.iter()
                .map(|a| a.as_str().unwrap_or("").to_owned())
                .collect()
        })
        .unwrap_or_default();
    let projects = projects_dir(&ctx.root, &run.home);
    let mut cmd = first.clone();
    let (mut attempt, mut stalls) = (0u32, 0u32);
    let mut rc;
    loop {
        let watch = Watch::start(
            projects.clone(),
            sid.to_owned(),
            run.times,
            run.proc.clone(),
        );
        let (result, stderr) = (py_join(log, "result.json"), py_join(log, "stderr.txt"));
        let opened = File::create(&result).and_then(|o| Ok((o, File::create(&stderr)?)));
        let status = opened
            .and_then(|(out, err)| {
                let mut session = Command::new(&cmd[0]);
                session
                    .args(&cmd[1..])
                    .current_dir(&ctx.root)
                    .env_clear()
                    .envs(session_env(env, item, &ctx.cwd))
                    .stdin(Stdio::null())
                    .stdout(out)
                    .stderr(err);
                (run.session)(&mut session)
            })
            .map_err(|e| format!("{}: {e}", cmd[0]));
        let (stalled, idle) = watch.stop();
        rc = code_of(status?);
        // PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.stopped_by_command
        // the stop ended this session, or it ended by itself meanwhile: neither is resumed
        if let Some(why) = asked() {
            return Ok((rc, Some(why)));
        }
        let text = read_lossy(Path::new(&result)) + &read_lossy(Path::new(&stderr));
        if stalled {
            // PROCESS: HEADLESS_SESSION_RESUMED.stall_resumed
            // PROCESS: HEADLESS_SESSION_RESUMED.resumes_capped
            // PROCESS: HEADLESS_SESSION_RESUMED.reports_handed
            // A STALL IS RESUMED AT ONCE: it is not the usage limit, so no backoff is owed
            if stalls == STALL_RESUMES {
                say(runlog, &format!("stalled {sid} - idle {} min, resumed {STALL_RESUMES} times already; moving on", idle / 60))?;
                break;
            }
            stalls += 1;
            say(
                runlog,
                &format!(
                    "stalled {sid} - idle {} min, resuming it ({stalls} of {STALL_RESUMES})",
                    idle / 60
                ),
            )?;
            let returned = returned_file(log, &undelivered(&projects, sid))?;
            cmd = resume_command(&first, sid, returned.as_deref());
            continue;
        }
        // PROCESS: HEADLESS_SESSION_RESUMED.failure_resumed
        if !failed(rc, &text) || attempt == RETRIES {
            break;
        }
        // PROCESS: HEADLESS_SESSION_RESUMED.far_reset_stops
        if let Some((away, words)) = far_reset(&text, now()) {
            let why = format!(
                "the usage limit {words}, about {} h away, past the {} h bound",
                away / 3600,
                RESET_BOUND / 3600.0
            );
            say(
                runlog,
                &format!("failed {sid} rc={rc} - {why}: not resuming it"),
            )?;
            return Ok((rc, Some(why)));
        }
        // PROCESS: HEADLESS_SESSION_RESUMED.failure_resumed
        let wait = wait_for(&text, attempt, now());
        #[allow(clippy::cast_possible_truncation, reason = "a quarter hour's seconds")]
        let every = run.times.retry_every as i64;
        let nap = wait.min(every);
        say(
            runlog,
            &format!(
                "failed {sid} rc={rc} - waiting {} min (reset in {}), then resuming it ({})",
                nap / 60,
                wait / 60,
                first_line(&text)
            ),
        )?;
        #[allow(clippy::cast_precision_loss, reason = "a few hours' seconds")]
        let nap = (wait as f64).min(run.times.retry_every);
        if let Some(why) = napped(nap, run.times.check.min(STOP_LOOK_S), asked) {
            return Ok((rc, Some(why)));
        }
        attempt += 1;
        // PROCESS: HEADLESS_SESSION_RESUMED.reports_handed
        let returned = returned_file(log, &undelivered(&projects, sid))?;
        cmd = resume_command(&first, sid, returned.as_deref());
    }
    Ok((rc, None))
}

// A page session's `Phase` line in the event log, which the task time breakdown (`make task-time`) reads: each session run to its end -
// its retries and resumes inside it - is one line through the one writer (`phase_row`), `src: page-session`, `step` its kind (`write` for
// a brief declaring no exempt kind, else `check`, an `assertions` brief among them), `name` its session id. It is filed by the runner's
// own environment (`run.environ`, never the process's). Its make target is the outermost make above the runner, and the runner, started
// detached, has none, so a reader books the line by its task.
fn phase_line(run: &Run, item: &Value, began: std::time::SystemTime, rc: i32) {
    let step = if super::retry::truthy(item.get("write")) {
        "write"
    } else {
        "check"
    };
    let make = l7r_base::make::outermost_goal(&run.proc, std::process::id()).unwrap_or_default();
    let root = Path::new(&run.ctx.root);
    let mut row = phase_row(
        "page-session",
        step,
        (began, std::time::SystemTime::now()),
        rc,
        &make,
        root,
    );
    row.insert("name".into(), Value::from(field(item, "sid")));
    // the task that waits on this session's work, or `none`; a session resumed on a brief that names neither has no field
    let blocks = Some(field(item, "blocks")).filter(|b| !b.is_empty());
    row.extend(blocks.map(|b| ("blocks".to_owned(), Value::from(b))));
    let env = |k: &str| {
        run.environ
            .iter()
            .find(|(n, _)| n == k)
            .map(|(_, v)| v.clone())
    };
    let _ = append_row_with(root, None, row, &env);
}

// The sessions of the `briefs` a `then` step printed after a session whose waiter was `before`: each admitted before any is made.
fn late_of(ctx: &Ctx, briefs: &[String], before: Option<&str>) -> Result<Vec<Value>, Stop> {
    let admitted: Result<Vec<_>, Stop> = briefs
        .iter()
        .map(|b| admit(ctx, b, before).map(|of| (b, of)))
        .collect();
    admitted?
        .into_iter()
        .map(|(b, of)| new_item(ctx, b, &of))
        .collect()
}

// Why no further session of a queue begun at `began_at` starts: research was put off since. A queue begun under the deferral was let
// through it (`RESEARCH_OK`) and runs whole.
// PROCESS: RESEARCH_WAITS_ON_SWITCH.work_ends_at_its_page
fn put_off(common: &Path, began_at: f64) -> Option<String> {
    let all = category::standing(common);
    let c = all.iter().find(|c| c.name == category::RESEARCH)?;
    (l7r_os::iso::parse(&c.utc)? > began_at).then(|| {
        format!(
            "research put off since {} ({}): the page at hand is ended, the rest wait for make research-open",
            c.utc, c.reason
        )
    })
}

// The detached loop over `queue`, its lines in `run_log`, `ALL DONE` last.
//
// # Errors
//
// What ended the queue early (a step that cannot run, a session command that cannot start, a directory or log that cannot be written): no
// `ALL DONE` is written after one.
pub fn work(run: &Run, queue: Vec<Value>, run_log: &str) -> Result<(), String> {
    let ctx = run.ctx;
    let mut queue: std::collections::VecDeque<Value> = queue.into();
    let index = py_join(&git_dir(&ctx.root, "page-sessions")?, "index.txt");
    let open = |p: &str| {
        std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(p)
            .map_err(|e| format!("{p}: {e}"))
    };
    let mut log = open(run_log)?;
    // the queue's start, from which its own arbiter rulings are read at its end
    let began_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    // and the commit it starts on, from which the sources it cited are read
    let began_on = head(run);
    // PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.running_queue_held
    // THE QUEUE MARKED RUNNING: held to its end, finished or raised, so a hand filing of the tree is refused meanwhile
    let _held = l7r_maps_shared::page_queue::hold(
        Path::new(ctx.root.trim_end_matches('/')),
        std::process::id(),
        run_log,
    )?;
    let own = run
        .environ
        .iter()
        .find(|(k, _)| k == "CLAUDE_CODE_SESSION_ID")
        .map_or("", |(_, v)| v.as_str());
    let env = headless_env(&run.environ, &dispatcher(&ctx.root, own));
    let stopped =
        |runlog: &mut File, e: Stop, queue: &mut std::collections::VecDeque<Value>| match e {
            Stop::Refused(why) => {
                queue.clear();
                say(runlog, &format!("STOPPED {why}"))
            }
            Stop::Raised(why) => Err(why),
        };
    let common = PathBuf::from(git_dir(&ctx.root, "")?);
    // a queue of work on the record itself searches for nothing (`make page-session WORK=documentation`)
    let documents = run
        .environ
        .iter()
        .any(|(k, v)| k == "L7R_PAGE_WORK" && v == "documentation");
    // whether the next session goes on with the page the last one left
    let mut mid_page = false;
    // the waiter of the last session, which a `then` step's briefs take where they name none; before the first, the start's own
    let mut before = run
        .environ
        .iter()
        .find(|(k, _)| k == BLOCKS)
        .and_then(|(_, b)| given(b));
    let asked = || stop_asked(Path::new(ctx.root.trim_end_matches('/')), run_log);
    while let Some(item) = queue.pop_front() {
        let off = || put_off(&common, began_at).filter(|_| !mid_page && !documents);
        if let Some(why) = asked().or_else(off) {
            stopped(&mut log, Stop::Refused(why), &mut queue)?;
            continue;
        }
        mid_page = false;
        if let Some(then) = item.get("then").and_then(Value::as_str) {
            let late = late_of(ctx, &then_briefs(then, &ctx.root)?, before.as_deref());
            match late {
                Ok(late) => {
                    let n = late.len();
                    for (i, made) in late.into_iter().enumerate() {
                        queue.insert(i, made);
                    }
                    say(
                        &mut log,
                        &format!("planned {n} session(s) from {}", basename(then)),
                    )?;
                }
                Err(e) => stopped(&mut log, e, &mut queue)?,
            }
            continue;
        }
        let (sid, brief) = (field(&item, "sid"), field(&item, "brief"));
        before = Some(field(&item, "blocks").to_owned());
        open(&index)?
            .write_all(format!("{sid} {brief}\n").as_bytes())
            .map_err(|e| format!("{index}: {e}"))?;
        say(&mut log, &format!("started {sid} {}", basename(brief)))?;
        let began = l7r_event_log::guards::event_log_hooks::began();
        let (rc, stop) = run_session(run, &item, &env, &mut log, &asked)?;
        phase_line(run, &item, began, rc);
        say(&mut log, &format!("ended {sid} rc={rc}"))?;
        ledger_rows(run, &item);
        if let Some(why) = stop {
            // PROCESS: HEADLESS_SESSION_RESUMED.far_reset_stops
            // every brief after it would fail the same way at once: the queue stops, its caller told the reset
            stopped(&mut log, Stop::Refused(why), &mut queue)?;
            continue;
        }
        let cont = py_join(field(&item, "log"), "continue.md");
        if Path::new(&cont).is_file() {
            let next = admit(ctx, &cont, before.as_deref()).and_then(|mut of| {
                of.write |= super::retry::truthy(item.get("write"));
                new_item(ctx, &cont, &of)
            });
            match next {
                Ok(next) => {
                    let line = format!("continued {sid} -> {}", field(&next, "sid"));
                    queue.push_front(next);
                    mid_page = true;
                    say(&mut log, &line)?;
                }
                Err(e) => stopped(&mut log, e, &mut queue)?,
            }
        }
    }
    ruled(run, &mut log, began_at)?;
    rows_committed(run);
    let no_copy = unheld(run, &mut log, &began_on)?;
    let not_filed = filed(run, &mut log)?;
    let owed: Vec<String> = [no_copy, not_filed].into_iter().flatten().collect();
    say(
        &mut log,
        &if owed.is_empty() {
            "ALL DONE".to_owned()
        } else {
            format!("ALL DONE - {}", owed.join("; "))
        },
    )
}

// The commit the tree stands on; empty where it is no repository.
fn head(run: &Run) -> String {
    let mut cmd = Command::new("git");
    cmd.args(["-C", run.ctx.root.as_str(), "rev-parse", "HEAD"])
        .env_clear()
        .envs(run.environ.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::null());
    cmd.output()
        .ok()
        .filter(|o| o.status.success())
        .map_or_else(String::new, |o| {
            String::from_utf8_lossy(&o.stdout).trim().to_owned()
        })
}

// THE SOURCES THE QUEUE CITED AND HOLDS NO COPY OF: the gate's `record archive unheld --since <the queue's first commit>`, asked before the
// filing moves the tree. Where there is one, its words go on one `unheld rc=<code>` line, and the log's last line repeats their start. The pages
// are filed all the same. WHY: two cited PDFs stood in a session's downloads alone, which are removed after some days, while the archive
// held their site's error page and the queue said `ALL DONE` (2026-12-24).
// PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.outcome_in_last_line
fn unheld(run: &Run, log: &mut File, began_on: &str) -> Result<Option<String>, String> {
    if began_on.is_empty() {
        return Ok(None);
    }
    let args = ["record", "archive", "unheld", "--since", began_on];
    let (line, went) = gate_line(run, &args, "unheld", false);
    if went {
        return Ok(None);
    }
    say(log, &line)?;
    Ok(Some(format!("NOT ARCHIVED: {}", opening(&line))))
}

// The start of a line that the log's last line repeats.
fn opening(line: &str) -> String {
    line.chars().take(WHY_CHARS).collect()
}

// PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.current_build_at_end
// The gate the end of a queue in the tree `root` runs, its runner being `exe`: the tree's launcher, which finds the tools' build that
// stands then ([`gate_line`]), or `exe` itself where it is no gate (a test's stand-in). WHY never the gate's own binary: a queue runs
// for hours, and by its end the kept build it started on is old, or removed, and its commits then stay unfiled.
#[must_use]
pub fn end_gate(exe: &Path, root: &str) -> PathBuf {
    if is_gate(exe) {
        return l7r_os::kept_build::launcher(Path::new(root));
    }
    exe.to_path_buf()
}

// THE UNITS THE QUEUE'S ARBITER RULINGS CLOSED, ANSWERED AT ITS END: the gate's `record record-owed --ruled-since <its start>`, run in
// the tree before the filing. Each unit closed by an ACCEPT that the round arbiter gave during the queue is answered as `make
// record-checked REASON=` answers one, and one it cannot answer is named and left owed
// (`rust/gate/crates/owed/src/record/owed/ruled.rs`). Its words go on one `ruled rc=<code>` line. WHY: left unanswered, those units make
// the lane's RECORD GATE refuse the next batch until each is recorded by hand.
// PROCESS: RECORD_CHECKS_OWED_BY_WORDS.accepted_round_answers
fn ruled(run: &Run, log: &mut File, began_at: f64) -> Result<(), String> {
    let since = format!("{began_at:.3}");
    let args = [
        "record",
        "record-owed",
        "--root",
        run.ctx.root.as_str(),
        "--ruled-since",
        &since,
    ];
    say(log, &gate_line(run, &args, "ruled", false).0)
}

// The rows [`ledger_rows`] wrote after the last session's own commit, committed for the filing to take. WHY: a tree with a changed file counts
// as unfiled (`trees::filed`), so the runner started a further session in each tree a session had just finished and filed (2026-12-24).
// A tree with no such rows, or a commit refused, is left as it stands and says nothing.
fn rows_committed(run: &Run) {
    const ROWS: &str = l7r_records::ledger::folder::DIR;
    const SAID: &str = "page-session: the queue's check passes on the review ledger";
    let git = |args: &[&str]| {
        let mut cmd = Command::new("git");
        cmd.arg("-C").arg(&run.ctx.root).args(args);
        cmd.env_clear()
            .envs(run.environ.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::null());
        cmd.output().is_ok_and(|o| o.status.success())
    };
    let _ = git(&["add", "--", ROWS]) && git(&["commit", "-q", "-m", SAID, "--", ROWS]);
}

// PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.queue_files_at_end
// PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.outcome_in_last_line
// THE QUEUE'S END FILES ITS TREE: once its last session has ended, the gate's `land --file-own` is run in the tree - its commits filed
// onto `staging`, the tree synced to `staging`'s tip for the next queue - and its words, both streams, said on one `filed rc=<code>` line
// before the log's last; a gate that cannot start is said too, and the queue ends either way. Where the filing did not go through, that and
// why are returned, for the log's last line and a reader of that line alone. WHY: a queue's commits would otherwise sit in
// the pages tree alone, since `make file-staged` refuses that tree. The end, not a hand filing: no session runs in the tree then, and a
// filing moves its checkout.
fn filed(run: &Run, log: &mut File) -> Result<Option<String>, String> {
    let (line, went) = gate_line(run, &["land", "--file-own"], "filed", true);
    say(log, &line)?;
    if went {
        return Ok(None);
    }
    Ok(Some(format!("NOT FILED: {}", opening(&line))))
}

// The most characters of the `unheld` or the `filed` line that the log's last line repeats: its code and a refusal's first clause. The number is a guess.
// PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.outcome_in_last_line
const WHY_CHARS: usize = 200;

// The gate run with `args` in the tree and its words, both streams, on one `<label> rc=<code>` line, and whether it ended 0. It is
// asked for the tools' build that stands now (`L7R_GATE_TOOLS`), never the one the runner's own start named (`L7R_GATE_FRESH`). `end` carries `L7R_PAGE_QUEUE_END`,
// the runner's pid, so that `land --file-own`, which refuses a hand filing while the queue's mark stands, lets the queue's own through.
fn gate_line(run: &Run, args: &[&str], label: &str, end: bool) -> (String, bool) {
    let mut cmd = Command::new(&run.gate);
    cmd.args(args)
        .current_dir(&run.ctx.root)
        .env_clear()
        .envs(run.environ.iter().map(|(k, v)| (k, v)))
        .env_remove("L7R_GATE_FRESH")
        .env("L7R_GATE_TOOLS", "1")
        .stdin(Stdio::null());
    l7r_os::kept_build::serve(&mut cmd, Path::new(&run.ctx.root));
    if end {
        // the queue's own filing, let through its mark
        cmd.env(
            l7r_maps_shared::page_queue::END_VAR,
            std::process::id().to_string(),
        );
    }
    match cmd.output() {
        Ok(o) => {
            let words = [o.stdout, o.stderr]
                .iter()
                .flat_map(|s| {
                    String::from_utf8_lossy(s)
                        .lines()
                        .map(str::trim)
                        .filter(|l| !l.is_empty())
                        .map(str::to_owned)
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
                .join(" | ");
            let rc = code_of(o.status);
            let line = if words.is_empty() {
                format!("{label} rc={rc}")
            } else {
                format!("{label} rc={rc}: {words}")
            };
            (line, rc == 0)
        }
        Err(e) => (
            format!("{label}: not run - {}: {e}", run.gate.display()),
            false,
        ),
    }
}

#[cfg(test)]
mod tests;
