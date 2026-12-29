// A cycle's ask, laid down by `make spec-cycle` and kept as a file until the runner has said the cycle's end.

use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use serde_json::{json, Value};

use super::{text, Ask};

const USAGE: &str = "make spec-cycle: F=<feature number>, WHAT=\"<what to draft>\" and HEADING=\"<the request.md section>\" are required; TASK=T<n>, PLAN=1 (a first plan with the first spec) and LINES=\"<a first spec's Approved and Affects lines>\" where they apply\n";

// The cycles' directory: their asks, and each one's replies.
#[must_use]
pub fn home(common: &Path) -> PathBuf {
    common.join("karo-spec-cycle")
}

// The file of feature `feature`'s ask.
#[must_use]
pub fn file(common: &Path, feature: &str) -> PathBuf {
    home(common).join("asks").join(format!("{feature}.json"))
}

// The ask in `v`, a file of [`file`]'s.
#[must_use]
pub fn of(v: &Value) -> Ask {
    Ask {
        feature: text(v, "feature"),
        what: text(v, "what"),
        heading: text(v, "heading"),
        task: text(v, "task"),
        lines: text(v, "lines"),
        plan: v["plan"] == true,
    }
}

// The asks laid down under `common`, by feature.
#[must_use]
pub fn all(common: &Path) -> Vec<Value> {
    let dir = home(common).join("asks");
    let files = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let mut paths: Vec<PathBuf> = files
        .map(|f| f.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    paths.sort();
    let read = |p: PathBuf| serde_json::from_slice(&std::fs::read(p).ok()?).ok();
    paths.into_iter().filter_map(read).collect()
}

// Writes the ask `v` over its file.
//
// # Errors
//
// The file that cannot be written.
pub fn keep(common: &Path, v: &Value) -> Result<(), String> {
    let at = file(common, &text(v, "feature"));
    std::fs::create_dir_all(at.parent().unwrap_or(common))
        .and_then(|()| karo_os::file_swap::put(&at, format!("{v}\n").as_bytes()))
        .map_err(|e| format!("{}: {e}", at.display()))
}

// `make spec-cycle`: the ask `env` holds laid down at `now`. A second one of a feature whose cycle stands is refused, since two drafters
// would write one directory.
// PROCESS: ONE_AGENT_PER_JOB.one_drafter_a_feature
#[must_use]
pub fn cli(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: &str) -> Reply {
    let said = |stdout: String, stderr: String, code| Reply {
        stdout,
        stderr,
        code,
    };
    let given = |k: &str| env(k).unwrap_or_default().trim().to_owned();
    let (feature, what, heading) = (given("F"), given("WHAT"), given("HEADING"));
    let number = !feature.is_empty() && feature.bytes().all(|b| b.is_ascii_digit());
    if !number || what.is_empty() || heading.is_empty() {
        return said(String::new(), USAGE.to_owned(), 2);
    }
    let at = file(common, &feature);
    if at.exists() {
        let why = format!("BLOCKED: a spec cycle of feature {feature} already stands ({}); its end is said to you. Ask again after it.\n", at.display());
        return said(String::new(), why, 1);
    }
    let v = json!({"feature": feature, "what": what, "heading": heading, "task": given("TASK"), "lines": given("LINES"), "plan": !given("PLAN").is_empty(), "utc": now});
    match keep(common, &v) {
        Ok(()) => said(format!("spec-cycle: feature {feature}'s ask is laid down; the lane's runner starts it within the minute and says its end\n"), String::new(), 0),
        Err(why) => said(String::new(), format!("spec-cycle: {why}\n"), 1),
    }
}
