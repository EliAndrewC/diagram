// The background makes of a tree, whatever their target: those of a call the harness holds, and those a foreground call detaches and
// leaves running, which no notice wakes the session for. Only `make done` records its own run, so each other is noted here at its
// launch, one file a call under the tree's git dir (`background-runs/<task or call id>.json`), and said once nothing writes its output
// any more.

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use karo_base::make::detached::detached_targets;
use karo_base::state::field;
use karo_event_log::guards::event_log_hooks::own_git_dir;

use super::{human, runs, Ctx, Said};

// The targets whose run the gate records itself (`recorded`).
const RECORDED: &[&str] = &["done", "idle-done"];

// How much of an output's end is read for make's own error line.
// PROCESS: GUESS - a knob: make's error is among an output's last lines.
const TAIL: u64 = 65_536;

// How long after a gate's last printed word its record may be stamped and still be that gate's.
// PROCESS: GUESS - a knob: seconds between the record and the gate's end, far under a gate's own length.
const RECORD_SLACK: i64 = 5;

// What a `make done` prints that finds another gate running in its tree (the tree crate's `lock.rs`): it ends there, with no record.
const REFUSED: &str = "GATE REFUSED: ";

// How long a note waits for its session, which may never ask again, before it is dropped.
// PROCESS: GUESS - a knob: past the longest break a session is taken up again after.
const KEPT_S: i64 = 7 * 24 * 3600;

fn dir(clone: &Path) -> PathBuf {
    own_git_dir(clone).join("background-runs")
}

// A call that leaves makes running after it.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Launch {
    // The harness's task, or the call itself where the harness holds none.
    pub id: String,
    pub targets: Vec<String>,
    // Whether the harness holds the call, sent to the background.
    pub held: bool,
    // Whether the command detaches a make, whose end is then not its shell's.
    pub detached: bool,
}

// The launch a session's call is: one it sent to the background, with every make target of its command, or a foreground one, with
// those its command detaches. None for any other call. A subagent's call is that agent's.
pub(super) fn launched(input: &Value) -> Option<Launch> {
    if !field(input, "agent_id").is_empty() {
        return None;
    }
    let detached = detached_targets(command(input));
    let task = input.pointer("/tool_response/backgroundTaskId");
    let task = task.and_then(Value::as_str).filter(|id| !id.is_empty());
    let id = task.unwrap_or_else(|| field(input, "tool_use_id"));
    // the id names the note's file
    if id.is_empty() || !id.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }
    let mut targets: Vec<String> = Vec::new();
    let all = task.map(|_| karo_base::make::invoked(command(input)));
    for t in all.unwrap_or_else(|| detached.clone()) {
        if !targets.contains(&t) {
            targets.push(t);
        }
    }
    (!targets.is_empty()).then(|| Launch {
        id: id.to_owned(),
        targets,
        held: task.is_some(),
        detached: !detached.is_empty(),
    })
}

fn command(input: &Value) -> &str {
    let command = input.pointer("/tool_input/command");
    command.and_then(Value::as_str).unwrap_or_default()
}

// Notes a launch: its targets, when it began, the task's output, and the files its command writes, since a make's words often go to a
// log of its own. Any call, a launch or not, that writes an earlier run's log is marked on that run's note.
pub(super) fn note(clone: &Path, input: &Value, cwd: &Path, c: &Ctx) {
    let launch = launched(input);
    // most calls launch nothing in a tree with nothing noted
    if launch.is_none() && !dir(clone).is_dir() {
        return;
    }
    let mut logs = runs::written(command(input), cwd);
    // a device keeps no words: `2>/dev/null` in two calls would pass for one writing over the other's log
    logs.retain(|l| !l.starts_with("/dev"));
    if !logs.is_empty() {
        for mut run in all(clone) {
            if run.logs.iter().any(|l| logs.contains(Path::new(l))) {
                run.overwritten = true;
                run.keep();
            }
        }
    }
    let Some(launch) = launch else {
        return;
    };
    // a detached make with no log on disk and none of its target live can be followed by nothing, so its end would be a guess
    if !launch.held && !logs.iter().any(|l| l.is_file()) && !live_make(clone, &launch.targets, c) {
        return;
    }
    let id = &launch.id;
    let output = Path::new("tasks").join(format!("{id}.output"));
    let output = c
        .procs
        .pids()
        .into_iter()
        .find_map(|p| c.procs.link(p, "fd/1").filter(|f| f.ends_with(&output)));
    // a call the harness moved to the background began before its launch was answered
    let ran = input["duration_ms"].as_i64().unwrap_or(0) / 1000;
    let shown = |p: &Path| p.to_string_lossy().into_owned();
    let _ = std::fs::create_dir_all(dir(clone));
    Noted {
        at: c.now - ran,
        file: dir(clone).join(format!("{id}.json")),
        targets: launch.targets,
        detached: launch.detached,
        output: output.as_deref().map(shown),
        logs: logs.iter().map(|l| shown(l)).collect(),
        overwritten: false,
        session: field(input, "session_id").to_owned(),
        told: false,
    }
    .keep();
}

// Whether the tree has a live make of one of `targets`.
fn live_make(clone: &Path, targets: &[String], c: &Ctx) -> bool {
    let live = c.procs.live_runs(clone);
    live.values().any(|t| targets.contains(t))
}

// One noted run.
struct Noted {
    at: i64,
    file: PathBuf,
    targets: Vec<String>,
    // Whether its command detached a make, which outlives the shell that wrote the output.
    detached: bool,
    output: Option<String>,
    logs: Vec<String>,
    // Whether a later call wrote one of its logs, whose words are then not this run's.
    overwritten: bool,
    // The session that launched it, the one told.
    session: String,
    // Whether that session was told of it by the gate's record, written before the run's last word.
    told: bool,
}

// Whether `file` is a run's note, whose directory [`all`] reads whole.
pub(super) fn is_note(file: &Path) -> bool {
    file.parent()
        .is_some_and(|d| d.ends_with("background-runs"))
}

// The runs the tree has noted.
fn all(clone: &Path) -> Vec<Noted> {
    std::fs::read_dir(dir(clone))
        .into_iter()
        .flatten()
        .filter_map(|e| noted(e.ok()?.path()))
        .collect()
}

fn noted(file: PathBuf) -> Option<Noted> {
    let row: Value = serde_json::from_str(&std::fs::read_to_string(&file).ok()?).ok()?;
    let strings = |k: &str| {
        let all = row[k].as_array().into_iter().flatten();
        all.filter_map(Value::as_str).map(str::to_owned).collect()
    };
    Some(Noted {
        at: row["at"].as_i64()?,
        file,
        targets: strings("targets"),
        detached: row["detached"] == true,
        output: row["output"].as_str().map(str::to_owned),
        logs: strings("logs"),
        overwritten: row["overwritten"] == true,
        session: field(&row, "session").to_owned(),
        told: row["told"] == true,
    })
}

impl Noted {
    // Its note's text.
    fn row(&self) -> String {
        json!({"targets": self.targets, "detached": self.detached, "at": self.at, "output": self.output, "logs": self.logs,
            "overwritten": self.overwritten, "session": self.session, "told": self.told})
        .to_string()
    }

    // Written over with a truncate: [`all`] takes every file of the directory, so a swap's second file would be read as a run of its own.
    fn keep(&self) {
        let _ = std::fs::write(&self.file, self.row());
    }

    // The files that hold its words, and when the last was written.
    fn words(&self) -> (Vec<&Path>, Option<i64>) {
        let logs = self.logs.iter().filter(|_| !self.overwritten);
        let files: Vec<&Path> = logs
            .chain(&self.output)
            .map(Path::new)
            .filter(|f| f.is_file())
            .collect();
        let end = files.iter().filter_map(|f| written_at(f)).max();
        (files, end)
    }

    // Whether a record made at one of `said` is of this very run: a recorded target, and a record stamped between its launch and its
    // last word, or till now while it goes. One gate runs in a tree at a time, so a record made after a killed gate's last word is a
    // later gate's, and a gate refused for another's running has none.
    fn recorded(&self, said: &[i64], going: bool, now: i64) -> bool {
        let (files, end) = self.words();
        let end = if going {
            now
        } else {
            end.unwrap_or(self.at) + RECORD_SLACK
        };
        self.targets.iter().all(|t| RECORDED.contains(&t.as_str()))
            && said.iter().any(|at| (self.at..=end).contains(at))
            && !files.iter().any(|f| tail(f).contains(REFUSED))
    }

    // Whether the run still goes: its output has a writer or, where its launch found no output, the tree has a live make of its target.
    // A detached make outlives its shell, so it goes while a make of its target lives in the tree or writes the output or a log of its
    // command. Both are asked, since a log written by a `tee` has no make among its writers, and a make may run in another tree. Where a
    // second make of its target goes, its end is said late, never early.
    fn live(&self, clone: &Path, c: &Ctx) -> bool {
        if self.detached {
            let logs = self.logs.iter().filter(|_| !self.overwritten);
            return live_make(clone, &self.targets, c)
                || logs
                    .chain(&self.output)
                    .any(|f| c.procs.make_writes(Path::new(f), &self.targets));
        }
        self.output.as_ref().map_or_else(
            || live_make(clone, &self.targets, c),
            |f| c.procs.output_writer(Path::new(f)).is_some(),
        )
    }

    // What is said of the run once ended. Its exit code reaches no hook, so the result is make's own error line, or that there is none.
    fn line(&self, now: i64) -> String {
        let (files, end) = self.words();
        let end = end.unwrap_or(self.at).max(self.at);
        let makes: Vec<String> = self.targets.iter().map(|t| format!("`make {t}`")).collect();
        let makes = makes.join(", ");
        let head = format!("{makes} finished {} ago", human(now - end));
        // where its words are lost, so is the moment it ended
        let lost = format!(
            "{makes}, launched {} ago, has finished, its result unknown",
            human(now - self.at)
        );
        let seconds = end - self.at;
        let names: Vec<String> = files.iter().map(|f| f.display().to_string()).collect();
        let names = names.join(" ");
        if let Some(error) = files.iter().find_map(|f| make_error(f)) {
            format!("{head} and it failed: {error} ({seconds}s) - NOT still running. Read it before you report on it: {names}")
        } else if self.overwritten {
            format!("{lost}: a later command wrote over its log. It is NOT still running.")
        } else if files.is_empty() {
            format!("{lost}: no output of it is left. It is NOT still running.")
        } else {
            format!("{head}: no make error in its output ({seconds}s). It is NOT still running. Its output: {names}")
        }
    }
}

// Each run that session `me` launched and that has ended, newest first, and the marks that tell them, a note removed. The launching
// session alone is told, so no other session of the tree can use its report up. A run whose record this session is told of, `said`
// holding when each such record was made, is not said again; one whose record went to another session of the tree is said here.
// PROCESS: FINISHED_RUN_REPORTED.told_once
// PROCESS: FINISHED_RUN_REPORTED.own_tree_run
pub(super) fn report(
    clone: &Path,
    (me, said): (Option<&str>, &[i64]),
    c: &Ctx,
) -> (Vec<Said>, Vec<Value>) {
    let mut noted = all(clone);
    let (mut lines, mut marks) = (Vec::new(), Vec::new());
    // with no process table to read, no run can be said to have ended
    if noted.is_empty() || c.procs.pids().is_empty() {
        return (lines, marks);
    }
    noted.sort_by(|a, b| (b.at, &b.file).cmp(&(a.at, &a.file)));
    for mut run in noted {
        let going = run.live(clone, c);
        let mine = me.is_none_or(|me| me == run.session);
        // told already by its record, or its session gone for good: nothing is said for it, so its note waits on no line
        if !going && (run.told || (!mine && c.now - run.at > KEPT_S)) {
            let _ = std::fs::remove_file(&run.file);
            continue;
        }
        let recorded = mine && !run.told && run.recorded(said, going, c.now);
        if going && recorded {
            run.told = true;
            marks.push(json!({"file": run.file, "text": run.row()}));
        }
        if going || !mine {
            continue;
        }
        marks.push(json!({"file": run.file}));
        if !recorded {
            let line = run.line(c.now);
            lines.push(Said {
                beside: format!("Another run, {line}"),
                line: format!("finished-run: {line}"),
            });
        }
    }
    (lines, marks)
}

fn written_at(file: &Path) -> Option<i64> {
    let at = file.metadata().ok()?.modified().ok()?;
    let since = at.duration_since(std::time::UNIX_EPOCH).ok()?;
    i64::try_from(since.as_secs()).ok()
}

// The end of `file`, or nothing where it cannot be read.
fn tail(file: &Path) -> String {
    let read = || -> std::io::Result<Vec<u8>> {
        let mut f = std::fs::File::open(file)?;
        let from = f.metadata()?.len().saturating_sub(TAIL);
        f.seek(SeekFrom::Start(from))?;
        let mut end = Vec::new();
        f.read_to_end(&mut end)?;
        Ok(end)
    };
    String::from_utf8_lossy(&read().unwrap_or_default()).into_owned()
}

// The last error a root make printed at the end of `file`.
fn make_error(file: &Path) -> Option<String> {
    tail(file)
        .lines()
        .rfind(|l| l.starts_with("make: *** ") && !l.contains("Waiting for unfinished jobs"))
        .map(|l| l.trim_end().to_owned())
}
