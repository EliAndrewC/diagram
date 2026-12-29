// A REVIEWER, NOT A COUNT, ENDS A TASK'S RESTARTS: a task can stop at a fixed count with its work built and a short list left, so
// what decides is evidence of progress. The runner's first [`super::RESUMES`] re-briefs of a run-list task are its own
// (`super::resume`). Each stop past them dispatches a fresh read-only agent, [`AGENT`] (`.claude/agents/restart-review.md`), on a
// bundle of every attempt ([`bundle`]) before any further restart, and there is no fixed maximum.
//
// Each step is a `move` line of the lane's log:
//
// - [`ASKED`]: the reviewer started on its bundle ([`review`]).
// - [`VERDICT`]: its reply read once it ended ([`read`]): `CONTINUE`, `SPLIT`, `STOP`, or `NONE` where it did not start or ended
//   with no reply in its form.
// - [`OVERRIDE`]: the session's word over a verdict, with its reason (`over.rs`, `make restart-override`).
// - [`BRIEFED`]: what a CONTINUE or an override came to ([`grants`]).
//
// A CONTINUE is briefed again in its tree, with the review's notes on its RESUME line. Anything else leaves the tree held and
// wakes the session with the reasons, so a review that fails never restarts a task. Every step is read from the log, so a runner
// started after one was killed between two of them goes on from where it stood.
//
// A reply counts as NONE where it gives two different verdicts, none of the words, or no reason. That is a decision no
// measurement backs: a restart has to rest on evidence that was stated, and a NONE costs one wake. Where the run list was set
// again while a review ran, its CONTINUE is not carried out and the session is told, as at any end (`super::resume`); an override
// is carried out under whatever list stands.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_records::features::task_view;
use serde_json::{json, Value};

use super::{resume, said, DISPATCHED, ENDED, RESUMES, WHY};
use crate::dispatch::builder::{carried, FIELD};
use crate::dispatch::{outputs, reap};
use crate::{log, moves};

// `make restart-override` and `make restart-reviews`
pub mod over;

// The reviewer's agent type.
pub const AGENT: &str = "restart-review";
// The move a review started logs. Its name, the three below and the verdicts come from the queue crate, which reads them too when
// it looks for trees held idle.
pub const ASKED: &str = karo_queue::handout::idle::REVIEW;
// The move its verdict logs, once a stop.
pub const VERDICT: &str = karo_queue::handout::idle::VERDICT;
// The move the session's override of a verdict logs.
pub const OVERRIDE: &str = karo_queue::handout::idle::OVERRIDE;
// The move a CONTINUE or an override logs once carried out, or found impossible.
pub const BRIEFED: &str = karo_queue::handout::idle::BRIEFED;
// The verdicts a reviewer gives, and `NONE`, which is written where it gave none.
pub const CONTINUE: &str = karo_queue::handout::idle::CONTINUE;
pub const SPLIT: &str = karo_queue::handout::idle::SPLIT;
pub const STOP: &str = karo_queue::handout::idle::STOP;
pub const NONE: &str = "NONE";
// The bundles' directory, in the lane's.
pub const DIR: &str = "restarts";
// GUESS knob (`LANE_RESTART_REVIEW_S`): the seconds a reviewer may run before the runner ends it and leaves the stop to the
// session. Half an hour is several times what reading a handful of reports and one diff should take.
// PROCESS: GUESS
pub const REVIEW_S: f64 = 1800.0;
// GUESS knob: the seconds a reviewer may live on after its final message before it is ended (a Stop hook's waiter can hold it).
// Its reply is all its work, so nothing is waited for but the write.
// PROCESS: GUESS
pub const QUIET_S: f64 = 10.0;

// The runner's reading of one sweep: the git common directory, its environment and the moment.
#[derive(Clone, Copy)]
pub struct At<'a> {
    pub common: &'a Path,
    pub env: &'a dyn Fn(&str) -> Option<String>,
    pub now: &'a str,
}

// Whether `l` is the lane's move `m`.
pub(in crate::dispatch) fn is(l: &Value, m: &str) -> bool {
    l["event"] == moves::MOVE && l["move"] == m
}

pub(super) fn text(l: &Value, key: &str) -> String {
    l[key].as_str().unwrap_or_default().to_owned()
}

// The feature and the ids of the run-list name `name` (`477 T16,T17 (repair r9)` -> `477`, `T16,T17`).
pub(in crate::dispatch) fn feature_ids(name: &str) -> (&str, &str) {
    let mut words = name.split_whitespace();
    (
        words.next().unwrap_or_default(),
        words.next().unwrap_or_default(),
    )
}

// Every builder of `d`'s task, oldest first: the dispatches of its name under its run list and, where the first of them resumed a
// builder of an earlier list (an override's), those of that list too. One that the session stopped is left out, since that is no
// stop of the builder's own. Under the stand-in for a list, which is never set anew, the builders before the task's last hand-in are left
// out too: a task turned back or opened again starts its count afresh.
#[must_use]
pub fn attempts<'a>(lines: &'a [Value], d: &'a Value) -> Vec<&'a Value> {
    let handed = |l: &Value| is(l, ENDED) && l["task"] == d["task"] && l["owes"] == false;
    let stands_in = d["run"] == karo_lane::pool_hold::run::STAND_IN;
    let from = lines.iter().rposition(|l| stands_in && handed(l));
    let lines = &lines[from.map_or(0, |i| i + 1)..];
    let under = |run: &Value| -> Vec<&'a Value> {
        lines
            .iter()
            .filter(|l| is(l, DISPATCHED) && l["task"] == d["task"] && l["run"] == *run)
            .collect()
    };
    let before = |first: &Value| {
        lines.iter().find(|l| {
            is(l, DISPATCHED) && l["agent_log"] == first["resumes"] && l["run"] != first["run"]
        })
    };
    let mut all = under(&d["run"]);
    while let Some(b) = all.first().and_then(|f| before(f)) {
        all.splice(0..0, under(&b["run"]));
    }
    all.retain(|a| super::stop::of(lines, a).is_none());
    all
}

// Asks the review of the stop of dispatch `d`, its task's attempts so far in `lines`: writes the bundle, starts `program` on it
// and logs one [`ASKED`] move. Where that fails it logs a [`VERDICT`] of [`NONE`] and why, which the end's waking line says.
#[must_use]
pub fn review(at: At<'_>, program: &str, (lines, d): (&[Value], &Value)) -> resume::Again {
    let tries = attempts(lines, d);
    let n = resume::attempted(lines, d);
    let mark =
        super::marker(d["task"].as_str().unwrap_or_default()).replacen("run-", "restart-", 1);
    let coordinator = karo_text::layout::Layout::from_common(at.common).coordinator();
    let started = bundle(at, lines, (&tries, n), &mark).and_then(|file| {
        let prompt = format!(
            "Read {} and reply as your instructions say.",
            file.display()
        );
        let cmd = agent_command(at, &coordinator, (program, AGENT), &prompt);
        crate::dispatch::start_said(at.common, &coordinator, &mark, &cmd).map(|sent| (file, sent))
    });
    let mut mv = json!({"move": ASKED, "task": d["task"], "run": d["run"], "of": d["agent_log"], "n": n, "tree": d[FIELD]});
    match started {
        Ok((file, sent)) => {
            mv["bundle"] = json!(file.to_string_lossy());
            mv["pid"] = json!(sent.pid);
            mv["marker"] = json!(mark);
            mv["agent_log"] = json!(sent.log.to_string_lossy());
            let _ = log::append(at.common, at.now, moves::MOVE, &mv);
            resume::Again::Reviewing(n, text(&mv, "agent_log"))
        }
        Err(why) => {
            let why = format!("the restart reviewer did not start: {why}");
            mv["move"] = json!(VERDICT);
            mv["verdict"] = json!(NONE);
            mv["why"] = json!(why);
            let _ = log::append(at.common, at.now, moves::MOVE, &mv);
            resume::Again::Unreviewed(format!("{why}; {}", hand(&mv)))
        }
    }
}

// The command that starts the defined agent `agent` headless on `prompt` in `tree`, as every lane session runs.
#[must_use]
pub fn agent_command(
    at: At<'_>,
    tree: &Path,
    (program, agent): (&str, &str),
    prompt: &str,
) -> Vec<String> {
    let mode = ["--permission-mode", "bypassPermissions"];
    let mut cmd: Vec<String> = [program, "-p", prompt, "--agent", agent]
        .into_iter()
        .chain(mode)
        .map(str::to_owned)
        .collect();
    let home = (at.env)("HOME");
    cmd.extend(crate::dispatch::cache_flags(home.as_deref(), tree, false));
    cmd
}

// The command that overrules the verdict move `v`. It names the task by its repair's id where it serves one, else by its ids.
fn hand(v: &Value) -> String {
    let name = text(v, "task");
    let (feature, ids) = feature_ids(&name);
    let task = super::repair_of(&name).unwrap_or(ids);
    format!(
        "to restart it all the same: make restart-override T={task} F={feature} REASON=\"<why>\""
    )
}

// The bundle the reviewer reads, written under the lane's [`DIR`]: the task's line, each attempt of `tries` (its times, why it
// ended, its report, or its final message where it left none), every handoff since the first, the verdicts and overrides before
// this one, and the tree's change - its files listed, its diff a file beside. `n` counts its hold's earlier builders too
// ([`resume::attempted`]), of which the lane's log holds nothing to show, so the bundle says how many it leaves out.
//
// # Errors
//
// The file that cannot be written.
fn bundle(
    at: At<'_>,
    lines: &[Value],
    (tries, n): (&[&Value], usize),
    mark: &str,
) -> Result<PathBuf, String> {
    let dir = at.common.join(log::DIR).join(DIR);
    let file = dir.join(format!("{mark}-{n}-{}.md", at.now.replace(':', "")));
    let unwritten =
        |e: std::io::Error| format!("its bundle {} could not be written: {e}", file.display());
    std::fs::create_dir_all(&dir).map_err(unwritten)?;
    let last = tries.last().copied().unwrap_or(&Value::Null);
    let (name, tree) = (text(last, "task"), PathBuf::from(text(last, FIELD)));
    let mut out = format!(
        "# Restart review: {name}, stopped {n} times\n\nIts tree: {}\n\n## The task\n\n{}\n",
        tree.display(),
        task_lines(at.common, &tree, &name)
    );
    let unlisted = n - tries.len();
    if unlisted > 0 {
        let _ = write!(
            out,
            "\n{unlisted} of its builders came before the runner took it over and are not listed below.\n"
        );
    }
    for (i, d) in tries.iter().enumerate() {
        let said = attempt(at, lines, d, i + 1 == tries.len());
        let _ = write!(out, "\n## Attempt {}\n\n{said}", i + 1);
    }
    out.push_str("\n## The handoffs since the first attempt\n\n");
    let handoffs = resume::handoffs(at, tries);
    for h in &handoffs {
        let held = std::fs::read_to_string(h).unwrap_or_default();
        let _ = write!(out, "### {}\n\n{}\n\n", h.display(), held.trim());
    }
    if handoffs.is_empty() {
        out.push_str("none\n");
    }
    let before: String = lines
        .iter()
        .filter(|l| is(l, VERDICT) || is(l, OVERRIDE))
        .filter(|l| tries.iter().any(|d| d["agent_log"] == l["of"]))
        .map(over::row)
        .collect();
    let before = if before.is_empty() { "none\n" } else { &before };
    let git = |args: &[&str]| {
        let mut c = std::process::Command::new("git");
        let o = karo_gate_core::spawn::output(c.arg("-C").arg(&tree).args(args));
        o.map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
            .unwrap_or_default()
    };
    let diff = file.with_extension("diff");
    std::fs::write(&diff, git(&["diff", "HEAD"])).map_err(unwritten)?;
    let _ = write!(
        out,
        "\n## The verdicts and overrides before this one\n\n{before}\n## The tree's change against its base\n\nThe files changed and new (`git status`):\n\n{}\nThe size of each change:\n\n{}\nThe diff whole (a new file is read in the tree): {}\n",
        git(&["status", "--porcelain", "--untracked-files=all"]),
        git(&["diff", "HEAD", "--stat"]),
        diff.display()
    );
    std::fs::write(&file, out).map_err(unwritten)?;
    Ok(file)
}

// The lines that brief the task `name`: the line that each of its ids' file in `tree` stands for, or its ticked line in the
// feature's `tasks.md`, and its repair's entry.
pub(super) fn task_lines(common: &Path, tree: &Path, name: &str) -> String {
    let (feature, ids) = feature_ids(name);
    let opening = format!("{feature}-");
    let mut texts = String::new();
    // open or closed, the standalone tasks' home among them
    let home = karo_gate_core::spec_dir::dir(tree, karo_text::names::STANDALONE);
    let specs = karo_gate_core::spec_dir::all(tree).into_iter();
    for spec in specs.chain([home]) {
        let ours = karo_gate_core::spec_dir::name(&spec).starts_with(&opening);
        if ours {
            let list = std::fs::read_to_string(spec.join("tasks.md")).unwrap_or_default();
            texts.push_str(&karo_records::features::tasks::listed_in(&list));
            texts.push('\n');
            // each task's file, as the line it stands for
            let own = task_view::of_dir(&spec);
            texts.extend(own.iter().map(task_view::line));
        }
    }
    let mut out: Vec<String> = ids
        .split(',')
        .filter_map(|i| karo_queue::builder_queue::staging_start::task_line(&texts, i))
        .collect();
    if let Some(r) = super::repair_of(name) {
        let entries = log::lines_of(&common.join(log::DIR).join("repairs.jsonl"));
        let its = entries.iter().filter(|e| e["id"] == r);
        out.extend(its.map(|e| carried(&e.to_string())));
    }
    if out.is_empty() {
        format!("{name}: its line was not found in feature {feature}'s tasks files in the tree")
    } else {
        out.join("\n")
    }
}

// The attempt of dispatch `d`, the `last` or an earlier one, as the bundle says it: its times, why the runner ended it where it did, and its report, or
// its final message where it left none. The last attempt's report is where its builder wrote it; an earlier one's is where the
// dispatch that resumed it says it was moved ([`resume::KEPT`]).
fn attempt(at: At<'_>, lines: &[Value], d: &Value, last: bool) -> String {
    let out = text(d, "agent_log");
    let of = |m: &str| {
        lines
            .iter()
            .find(|l| is(l, m) && l["agent_log"] == d["agent_log"])
    };
    let ended = of(ENDED).map_or_else(|| at.now.to_owned(), |e| text(e, "utc"));
    let by = of(reap::REAP)
        .map(|r| format!(", ended by the runner: {}", text(r, "why")))
        .unwrap_or_default();
    let resumed = || lines.iter().find(|l| l["resumes"] == d["agent_log"]);
    let path = PathBuf::from(if last {
        text(d, "report")
    } else {
        resumed().map_or_else(String::new, |r| text(r, resume::KEPT))
    });
    // a report written before this builder started is another's of the same name
    let own = reap::written(&path.to_string_lossy())
        .is_some_and(|w| super::not_before(w, super::started_at(d)));
    let said = if own {
        let report = std::fs::read_to_string(&path).unwrap_or_default();
        format!("Its report ({}):\n\n{}", path.display(), report.trim())
    } else {
        let last = std::fs::read_to_string(&out).unwrap_or_default();
        format!(
            "It left no report. Its final message (blank where it wrote none):\n\n{}",
            carried(last.trim())
        )
    };
    format!(
        "Started {}, read ended {ended}{by} ({}).\n\n{said}\n",
        text(d, "utc"),
        outputs(&out)
    )
}

// The verdict a reviewer's reply gives and the words beside it, on one line. None where it has no `VERDICT:` line, where those
// lines differ or name no verdict, or where it gives no other words.
#[must_use]
pub fn verdict_of(reply: &str) -> Option<(&'static str, String)> {
    let bare = |l: &str| {
        l.trim_matches(|c: char| c.is_whitespace() || "*`#".contains(c))
            .to_owned()
    };
    let (mut given, mut words) = (Vec::new(), Vec::new());
    for l in reply.lines().map(bare).filter(|l| !l.is_empty()) {
        match l.strip_prefix("VERDICT:") {
            Some(v) => given.push(bare(v)),
            None => words.push(l),
        }
    }
    given.dedup();
    let [one] = given.as_slice() else {
        return None;
    };
    let verdict = [CONTINUE, SPLIT, STOP].into_iter().find(|v| v == one)?;
    (!words.is_empty()).then(|| (verdict, words.join(" ")))
}

// The reviews asked that no verdict answers.
fn open(lines: &[Value]) -> Vec<&Value> {
    super::unanswered(lines, ASKED, VERDICT)
}

// Whether a reviewer still lives (`proc` is the `/proc` read): the runner does not count as idle while one does.
#[must_use]
pub fn in_flight(lines: &[Value], proc: &Path) -> bool {
    open(lines).into_iter().any(|a| super::lives(proc, a))
}

// The sweep at `at`, run before the ended builders are read: each reviewer past its bound is ended, each ended one's verdict
// read, and then each CONTINUE and override still owed carried out. The lines written are returned.
#[must_use]
pub fn sweep(at: At<'_>, proc: &Path) -> Vec<Value> {
    let mut made = read(at, proc);
    made.extend(grants(at));
    made
}

// Ends the living agent of the move `a` where its final message has stood [`QUIET_S`], or where it has run `bound` seconds, for `why`; the
// move line written.
pub(super) fn bounded(
    at: At<'_>,
    proc: &Path,
    lines: &[Value],
    a: &Value,
    (bound, why): (f64, &str),
) -> Option<Value> {
    let out = text(a, "agent_log");
    let (done, grace) = match reap::ran_out(a) {
        Some(t) => ((t, reap::RAN_OUT), QUIET_S),
        None => ((super::started_at(a), why), bound),
    };
    let reaped: Vec<&Value> = lines.iter().filter(|l| is(l, reap::REAP)).collect();
    let sweep = reap::Sweep {
        common: at.common,
        now: at.now,
        clock: karo_os::iso::parse(at.now).unwrap_or(0.0),
        proc,
        grace,
        reaped: &reaped,
    };
    let pid = a["pid"].as_u64().and_then(|p| u32::try_from(p).ok());
    sweep.end(pid?, done, &out, ("agent_log", &out))
}

// Reads the verdict of each review asked whose reviewer has ended and logs one [`VERDICT`] move. For any verdict but CONTINUE, an
// `owed` line that wakes the session is written first. A reviewer still alive past its final message, or past [`REVIEW_S`], is
// ended before its reply is read.
fn read(at: At<'_>, proc: &Path) -> Vec<Value> {
    let lines = log::read(at.common);
    let bound = (at.env)("LANE_RESTART_REVIEW_S")
        .and_then(|v| v.trim().parse::<f64>().ok())
        .unwrap_or(REVIEW_S);
    let mut made = Vec::new();
    for a in open(&lines) {
        let out = text(a, "agent_log");
        if super::lives(proc, a) {
            let past = (bound, "its review ran past its bound");
            made.extend(bounded(at, proc, &lines, a, past));
            continue;
        }
        let reply = std::fs::read_to_string(&out).unwrap_or_default();
        let (verdict, why) = verdict_of(&reply).unwrap_or_else(|| {
            let none = "the restart reviewer ended with no verdict in its form";
            (NONE, none.to_owned())
        });
        // the asked move's fields but never its `utc`: the log writer takes a given field over its own, so the line would carry
        // the time of the asking
        let mut mv = json!({"move": VERDICT, "verdict": verdict, "why": why});
        for k in ["task", "run", "of", "n", "tree", "bundle", "agent_log"] {
            mv[k] = a[k].clone();
        }
        if verdict == CONTINUE {
            let written = log::append(at.common, at.now, moves::MOVE, &mv);
            made.extend(written.ok().map(|()| mv));
            continue;
        }
        let line = format!(
            "lane: {} stopped {} times and its restart review gave {verdict} - {}; its tree {} stays held (the bundle {}; {}); {}",
            text(a, "task"),
            a["n"],
            carried(&why),
            text(a, "tree"),
            text(a, "bundle"),
            outputs(&out),
            hand(&mv)
        );
        let owed = json!({"why": WHY, "task": a["task"], "line": line});
        made.extend(said(at.common, at.now, &owed, &mv));
    }
    made
}

// The CONTINUE verdicts and the overrides of `lines` still to be carried out: no later line says what one came to, or resumes the
// builder it speaks of.
fn owed_briefs(lines: &[Value]) -> Vec<&Value> {
    let grant = |l: &Value| is(l, OVERRIDE) || (is(l, VERDICT) && l["verdict"] == CONTINUE);
    let carried_out = |x: &Value, of: &Value| {
        (is(x, BRIEFED) && x["of"] == *of) || (is(x, DISPATCHED) && x["resumes"] == *of)
    };
    lines
        .iter()
        .enumerate()
        .filter(|(_, l)| grant(l))
        .filter(|(i, l)| !lines[i + 1..].iter().any(|x| carried_out(x, &l["of"])))
        .map(|(_, l)| l)
        .collect()
}

// Carries out each CONTINUE and override owed ([`owed_briefs`]): its task is briefed again in its held tree on the review's
// words, or the session is woken and told why not. One [`BRIEFED`] move each.
fn grants(at: At<'_>) -> Vec<Value> {
    let lines = log::read(at.common);
    let Some(program) = crate::dispatch::program(at.env, cfg!(test)) else {
        return Vec::new();
    };
    let mut made = Vec::new();
    for g in owed_briefs(&lines) {
        let name = text(g, "task");
        let by = if is(g, OVERRIDE) {
            "the session's override"
        } else {
            "the restart review's CONTINUE"
        };
        let got = granted(at, &program, &lines, g);
        let mut mv = json!({"move": BRIEFED, "task": name, "of": g["of"], "by": g["move"], "started": got.is_ok()});
        let mut owed = json!({"why": WHY, "task": name});
        match got {
            Ok(n) => {
                let line = format!("lane: {name} briefed again in its tree on {by} (resume {n})");
                owed["line"] = json!(line);
                owed[karo_lane::lane_wake::INFO] = json!(true);
            }
            Err(why) => {
                let again = hand(g);
                let line = format!("lane: {name} not briefed again on {by} - {why}; {again}");
                owed["line"] = json!(line);
                mv["why"] = json!(why);
            }
        }
        made.extend(said(at.common, at.now, &owed, &mv));
    }
    made
}

// Briefs again the builder the grant `g` speaks of; the resume's number.
//
// # Errors
//
// Why none was made: the lane's log holds no dispatch of it, the run list is gone or (for a CONTINUE) was set again since, its
// tree is no longer its task's or was briefed by hand since the builder's end, or the brief itself was refused.
fn granted(at: At<'_>, program: &str, lines: &[Value], g: &Value) -> Result<usize, String> {
    let d = lines
        .iter()
        .find(|l| is(l, DISPATCHED) && l["agent_log"] == g["of"])
        .ok_or("the lane's log holds no dispatch of it")?;
    let run = karo_lane::pool_hold::run::dispatching(at.common).ok_or("no run list stands")?;
    let over = is(g, OVERRIDE);
    if !over && d["run"] != run.utc.as_str() {
        let why = if run.stands_in() {
            "no run list stands any longer"
        } else {
            "the run list was set again while it was reviewed"
        };
        return Err(why.to_owned());
    }
    let tree = text(d, FIELD);
    if !resume::holds(at.common, d) {
        return Err(format!("its tree {tree} is no longer its task's"));
    }
    let end = |l: &&Value| is(l, ENDED) && l["agent_log"] == d["agent_log"];
    let since = lines.iter().find(end).map_or(0.0, super::started_at);
    let by_hand = log::pool(at.common).iter().any(|l| {
        l["event"] == "brief" && l["tree"] == tree.as_str() && super::started_at(l) > since
    });
    if by_hand {
        return Err(format!(
            "its tree {tree} was briefed by hand since its builder ended"
        ));
    }
    let n = resume::attempted(lines, d);
    let on = if over {
        format!(
            "on the session's override of the restart review's {}: {}",
            text(g, "verdict"),
            text(g, "reason")
        )
    } else {
        "on the restart review's CONTINUE".to_owned()
    };
    let why = text(g, "why");
    let on = format!("past the runner's own {RESUMES}, {on}. THE REVIEW: {why}");
    resume::brief(at, program, d, (&run.utc, n), &on).map(|_| n)
}
