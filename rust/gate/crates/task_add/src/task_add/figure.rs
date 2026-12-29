// WHICH FIGURE A SPEED-UP IS TO LOWER, asked as it is filed (`FIGURE=`, the field `figure` of its file): a name of the settings that the look at
// finished tasks holds each task to, or `none: <why>` where no figure counts what it speeds up. Once the task is closed the look says where that
// figure has not fallen (the `pace` crate's `mends.rs`).
//
// Asked of a task whose types name Speed-up. Any other may name one, and is held to the same. The SECTION= file's own header may give the field in
// place of `FIGURE=`. Not asked: a program's filing, which has nobody to ask, and a tree that has no such settings.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::path::Path;

use karo_base::escape::enough;
use karo_gate_plan::plan::questions::SPEED;
use karo_lane_facts::figure::{FIELD, LIMITS};
use serde_json::Value;

use super::{one_line, speed_up};
use crate::tick::Env;

// The names of the figures in `root`'s settings, none where it has no such file.
fn names(root: &Path) -> Result<Vec<String>, String> {
    let Ok(text) = std::fs::read_to_string(root.join(LIMITS)) else {
        return Ok(Vec::new());
    };
    let rows: Vec<Value> = serde_json::from_str(&text).map_err(|e| format!("{LIMITS}: {e}"))?;
    let name = |r: &Value| r["name"].as_str().map(str::to_owned);
    Ok(rows.iter().filter_map(name).collect())
}

// Is `value` a no with its reason? No square bracket: a reader of lines sees the field as the tag `[figure: ...]`.
fn said_none(value: &str) -> bool {
    let why = value.strip_prefix("none").map(str::trim_start);
    let why = why.and_then(|w| w.strip_prefix(':'));
    why.is_some_and(|w| enough(w.trim())) && !value.contains(['[', ']'])
}

// The field that the filing of a task of `types` writes, "" for none; `drafted` is the one in the SECTION= file's header, and `need` is whether
// `make task-add` itself files.
//
// # Errors
// Why it is refused: a speed-up that names no figure, a name that is none of the settings', or both `FIGURE=` and the header's.
pub(super) fn asked(
    root: &Path,
    types: &str,
    drafted: Option<&str>,
    (env, need): (Env, bool),
) -> Result<String, String> {
    let given = one_line(env("TASK_FIGURE").unwrap_or_default().trim()).into_owned();
    if !given.is_empty() && drafted.is_some() {
        return Err(format!(
            "FIGURE= given, and the SECTION= file's header has its own `{FIELD}`: give one"
        ));
    }
    let names = names(root)?;
    let form = || {
        format!(
            "FIGURE= is one of {}, or none:\"<why no figure counts it>\" ({LIMITS})",
            names.join(", ")
        )
    };
    let value = drafted.unwrap_or(&given);
    if !value.is_empty() {
        if said_none(value) || names.iter().any(|n| n == value) {
            return Ok(given);
        }
        return Err(format!("`{value}` is no figure of the look: {}", form()));
    }
    let mut each = types.split(',');
    let speeds = each.any(|t| t.trim().eq_ignore_ascii_case(SPEED));
    if !speeds || !need || names.is_empty() || speed_up::by_program(env) {
        return Ok(String::new());
    }
    Err(format!(
        "a speed-up names the figure it is to lower, so that one that lowered nothing is seen: {}",
        form()
    ))
}
