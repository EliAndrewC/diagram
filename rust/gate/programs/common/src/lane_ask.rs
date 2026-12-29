// A LANE STEP ASKED THROUGH THE LAUNCHER: the task and land programs are built without the lane's crates, which are most of the gate's
// lines, so that an edit of the lane does not rebuild them. Where a verb owes the lane a step (`LaneSteps` in each crate's
// `lane_door.rs`) the program runs `karo-gate lane-step <step> <reply file>` through the tree's launcher, the step's input as one JSON
// object on its stdin and its reply written as one to the file; its stdout and stderr are the caller's, so what the lane says while it
// works is seen as it is said. The lane's program (`rust/gate/programs/lane/src/lane_steps.rs`) answers each step.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use karo_gate_core::Reply;
use serde_json::{json, Value};

// The launcher the step runs through, the one that serves (`karo_os::kept_build`) the tree the program was started from (`KARO_GATE_TREE`, which the launcher sets on every
// exec), else the repository here.
#[must_use]
pub fn launcher() -> PathBuf {
    let tree = std::env::var_os("KARO_GATE_TREE").map_or_else(karo_gate_tree::top, PathBuf::from);
    karo_os::kept_build::launcher(&tree)
}

// The lane's step `step` asked with `input` from `cwd` through `launcher` (the tree's: [`launcher`]): the step's reply.
//
// # Errors
//
// The line that says the step could not be asked, or answered no reply.
pub fn ask(launcher: &Path, step: &str, input: &Value, cwd: &Path) -> Result<Reply, String> {
    let dir = karo_os::tempdir::TempDir::new("gate-lane-step");
    let file = dir.join("reply.json");
    let mut cmd = Command::new("bash");
    cmd.arg(launcher)
        .args(["lane-step", step])
        .arg(&file)
        .current_dir(cwd)
        .stdin(Stdio::piped());
    let text = input.to_string();
    // a test answers the step here in place of a started launcher
    let status = match karo_os::spawn::answered(&cmd, &text) {
        Some(told) => Ok(told.status),
        None => karo_os::spawn::spawn(&mut cmd).and_then(|mut child| {
            if let Some(mut stdin) = child.stdin.take() {
                // a step that ends before reading its input is answered by its reply all the same
                let _ = stdin.write_all(text.as_bytes());
            }
            child.wait()
        }),
    };
    match status {
        Ok(status) => std::fs::read(&file)
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .and_then(|v| reply_of(&v))
            .ok_or_else(|| {
                said(&format!(
                    "the lane step {step} answered no reply (exit {})",
                    status.code().unwrap_or(-1)
                ))
            }),
        Err(e) => Err(said(&format!(
            "the lane step {step} could not be asked through {}: {e}",
            launcher.display()
        ))),
    }
}

// The line saying why a step went unanswered.
fn said(why: &str) -> String {
    format!("karo-gate: {why} (499 T38)\n")
}

// A step that went unanswered (`why`, [`ask`]'s error) as the verb's refusal.
#[must_use]
pub fn refused(why: String) -> Reply {
    Reply {
        stdout: String::new(),
        stderr: why,
        code: 1,
    }
}

// `reply` as the JSON a step's input or answer carries it.
#[must_use]
pub fn reply_json(reply: &Reply) -> Value {
    json!({"stdout": reply.stdout, "stderr": reply.stderr, "code": reply.code})
}

// The reply `v` carries ([`reply_json`]'s form); `None` where it is not one.
#[must_use]
pub fn reply_of(v: &Value) -> Option<Reply> {
    Some(Reply {
        stdout: v.get("stdout")?.as_str()?.to_owned(),
        stderr: v.get("stderr")?.as_str()?.to_owned(),
        code: i32::try_from(v.get("code")?.as_i64()?).ok()?,
    })
}

// The words `v[key]` carries, each a string; empty where there are none.
#[must_use]
pub fn words(v: &Value, key: &str) -> Vec<String> {
    v.get(key)
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|w| w.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests;
