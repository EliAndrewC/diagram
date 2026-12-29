// The readings behind what a prompt and a Stop say of what is owed that take git runs or the session's whole transcript, made beside
// the session and kept, so that neither waits for one.
//
// They are which open items' conditions hold, which due items a running agent has in hand, and which owed arbiter triggers are the
// session's to rule. On 2026-12-25 they were 29 git runs and 0.6 to 0.9 s of a quiet minute, and 1.75 s on the median of a busy day,
// 12 s at the worst, most of what the GM waited at a prompt.
//
// A Stop that read the conditions itself would read the pool's log and the lane's whole for them, each Stop being a process of its own:
// 69 MB on 2026-12-26, 1.7 s of the wait at a turn's end.
//
// - Each prompt and each Stop of the session starts one reading, detached ([`start`]), so a prompt finds those of the last turn's end,
//   and a Stop those of its turn's start.
// - What a prompt reads itself is the owed list and the owed triggers, a small file each, and the clock: an item done or a trigger ruled
//   since the reading is not named, and an item whose date has come is.
// - A condition come true or a trigger owed since the reading is named one prompt or Stop later, and the watchdog, which reads each
//   condition itself, wakes an idle session on it. An item due by its date holds the Stop whatever is kept here.
// - Where the readings asked for have not come in [`LOST_S`], their maker is broken, and the prompt or the Stop makes them itself.
//
// PROCESS: STOP_HOOKS_TIME_BUDGET.prompt_reads_after
// PROCESS: STOP_HOOKS_TIME_BUDGET.stop_reads_kept

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::{json, Value};

use karo_base::state::field;
use karo_lane::owed_due::{due, AtWork};
use karo_lane::wait_for::row_holds;
use karo_os::os_lock::{asked, LOCK_EX, LOCK_NB};

use super::{dir, now, open_rows, running};

// The readings' file, in the clone's common git directory. Beside it, `.lock` is held by the one reading being made, and `.asked`
// holds the second of the first asking that nothing has answered.
const FILE: &str = "karo-prompt-reads.json";
// GUESS: how long a reading may be out before it is taken as lost, in seconds; the longest seen took 12.
// PROCESS: STOP_HOOKS_TIME_BUDGET.prompt_reads_after
pub(crate) const LOST_S: u64 = 600;
// A test's seam: `now` makes the readings in the prompt or the Stop and starts none.
pub(crate) const HOW: &str = "KARO_PROMPT_READS";

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Reads {
    // The open items whose condition holds, by id.
    pub held: Vec<usize>,
    // The due or held items that a running agent of the session has in hand, by id.
    pub taken: Vec<usize>,
    // The owed triggers that are the session's to rule.
    pub rule: Vec<String>,
}

impl Reads {
    // The readings made now, for the session at `transcript`, which is read only where an item would be named.
    pub(crate) fn made(clone: &Path, transcript: &str) -> Self {
        let (at, common) = (now(), dir(clone));
        let mut held = Vec::new();
        let mut taken = Vec::new();
        for (id, row) in open_rows(clone) {
            if due(&row, at) {
                taken.push((id, row));
            } else if row_holds(&common, &row).is_some() {
                held.push(id);
                taken.push((id, row));
            }
        }
        if !taken.is_empty() {
            let work = AtWork::of(&common, running(transcript));
            taken.retain(|(id, row)| work.takes(*id, field(row, "note")));
        }
        let rule = karo_check_rounds::checks::arbiter::to_rule(clone, &karo_text::env::opt);
        Self {
            held,
            taken: taken.into_iter().map(|(id, _)| id).collect(),
            rule: rule.into_iter().map(|(t, _)| t).collect(),
        }
    }

    // The readings kept; none where there are none yet. What another session's agents have in hand is not this one's.
    fn kept(clone: &Path, transcript: &str) -> Self {
        let text = std::fs::read_to_string(file(clone, "")).unwrap_or_default();
        let v: Value = serde_json::from_str(&text).unwrap_or_default();
        let ids = |key: &str| -> Vec<usize> {
            serde_json::from_value(v[key].clone()).unwrap_or_default()
        };
        let ours = field(&v, "transcript") == transcript;
        Self {
            held: ids("held"),
            taken: if ours { ids("taken") } else { Vec::new() },
            rule: serde_json::from_value(v["rule"].clone()).unwrap_or_default(),
        }
    }

    fn keep(&self, clone: &Path, transcript: &str) {
        let v = json!({"at": now(), "transcript": transcript, "held": self.held, "taken": self.taken, "rule": self.rule});
        if karo_os::file_swap::put(&file(clone, ""), v.to_string().as_bytes()).is_ok() {
            let _ = std::fs::remove_file(file(clone, ".asked"));
        }
    }
}

fn file(clone: &Path, more: &str) -> PathBuf {
    dir(clone).join(format!("{FILE}{more}"))
}

// Whether a reading asked for [`LOST_S`] ago or more has not come.
fn lost(clone: &Path) -> bool {
    let text = std::fs::read_to_string(file(clone, ".asked")).unwrap_or_default();
    text.trim().parse().is_ok_and(|t: u64| now() >= t + LOST_S)
}

// The readings a prompt's lines and a Stop go by: those kept, or made here where their maker is broken or a test asks it.
pub(crate) fn latest(clone: &Path, transcript: &str) -> Reads {
    if !lost(clone) && karo_text::env::opt(HOW).as_deref() != Some("now") {
        return Reads::kept(clone, transcript);
    }
    let reads = Reads::made(clone, transcript);
    reads.keep(clone, transcript);
    reads
}

// Starts a reading beside the session, which ends by itself; none where a test makes them in the prompt.
pub(crate) fn start(clone: &Path, transcript: &str) {
    if karo_text::env::opt(HOW).as_deref() == Some("now") {
        return;
    }
    // a test's own binary is no guard, so a test starts a program that does nothing
    let own = std::env::current_exe().unwrap_or_default();
    let exe = if cfg!(test) { Path::new("true") } else { &own };
    start_by(clone, transcript, exe);
}

// [`start`] by the guard's program `exe`.
fn start_by(clone: &Path, transcript: &str, exe: &Path) {
    let mark = file(clone, ".asked");
    if !mark.exists() {
        let _ = std::fs::write(&mark, now().to_string());
    }
    let _ = Command::new("setsid")
        .arg("-f")
        .arg(exe)
        .args(["--escalation", "prompt-reads"])
        .arg(clone)
        .arg(transcript)
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

// `karo-guard --escalation prompt-reads <clone> <transcript>`: the detached reading, made and kept. Where another is being made this one
// is left to it, so a busy machine never has two.
pub(crate) fn make(clone: &Path, transcript: &str) {
    let lock = std::fs::File::create(file(clone, ".lock"));
    let ours = |f: &std::fs::File| asked(f, LOCK_EX | LOCK_NB).unwrap_or(false);
    // held until the readings are kept
    if let Some(held) = lock.ok().filter(ours) {
        Reads::made(clone, transcript).keep(clone, transcript);
        // let go by name: a child another thread forks holds a copy of the handle past the close
        karo_os::tool::flock_released(&held);
    }
}

#[cfg(test)]
mod tests;
