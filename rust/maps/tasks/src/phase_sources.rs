// The old code of a stage being rebuilt, held off-limits while its task runs. This is the one writer of `<git common
// dir>/phase-sources.json`, which the guard's `phase_source_hooks` reads.
//
// A phase task (a `tasks.md` block with a `phase: <stage>` line) rebuilds its stage from the stage's own derivation. The old algorithms
// were computationally inefficient, and a builder who reads them is likely to write the same ones again. So `make task-start` on such a
// task records the stage's old modules here, and the guard refuses a read of them until the task is ticked. `make phase-read FILE= WHY=`
// lets one file be read for ten minutes, the reason logged.
//
// The old code is the stage's Python, every module defining a function its counters name in the newest `make work-budget` run (both from
// the work budget's `stage_sources`), and any path or glob the task block names on an `old-code:` line, matched as Python's `Path.glob`
// matches it.
//
// The derivation is kept in the state as `derivation` for the guard's refusal to name; where it is '' the guard names none.

pub(crate) mod glob;

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use karo_text::py_text::{split, SPACE_CLASS};
use karo_text::pyjson::dumps;
use serde_json::{json, Value};

use crate::re;
use karo_project::listed::MEASURES;

use crate::{common_text, now_secs, raised, read_strict, reply, utc_text, Reply};

// In the git common directory, beside `active-task`.
const STATE: &str = "phase-sources.json";
const ALLOW_MINUTES: u64 = 10;
// The name `make phase-read` is recorded under in the usage log (`usage_log`), registered in `rust/gate/crates/checks/tool-registry.json`.
const USAGE_LOG_TOOL: &str = "phase_sources";

static PHASE: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?m)^[{SPACE_CLASS}]*phase:[{SPACE_CLASS}]*(\w+)[{SPACE_CLASS}]*$"
    ))
});
static OLD_CODE: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?m)^[{SPACE_CLASS}]*old-code:[{SPACE_CLASS}]*(.+)$"
    ))
});

static DERIVATION: LazyLock<Regex> = LazyLock::new(|| {
    re(&format!(
        r"(?m)^[{SPACE_CLASS}]*derivation:[{SPACE_CLASS}]*(\S+)[{SPACE_CLASS}]*$"
    ))
});
// A derivation the block's prose cites: a path under `specs/` with `derivation` in it, ending `.md`.
static CITED: LazyLock<Regex> = LazyLock::new(|| re(r"specs[/][\w./-]*derivation[\w./-]*\.md"));

// The derivation the phase task's refusal names: the block's `derivation:` line as written, else the first derivation its prose cites that
// is in the checkout, else ''.
fn derivation_of(root: &Path, block: &str) -> String {
    if let Some(line) = DERIVATION
        .captures(block)
        .ok()
        .flatten()
        .and_then(|c| c.get(1))
    {
        return line.as_str().to_owned();
    }
    CITED
        .find_iter(block)
        .map_while(Result::ok)
        .map(|m| m.as_str())
        .find(|p| root.join(p).is_file())
        .unwrap_or_default()
        .to_owned()
}

// The state's file, in the common directory of the repository at `root`.
//
// # Errors
//
// Git could not say the common directory: what it said, never a path relative to the working directory.
pub(crate) fn state_path(root: &Path) -> Result<PathBuf, String> {
    Ok(PathBuf::from(common_text(root)?).join(STATE))
}

// The task block's `phase:` stage ('' for none) and its `old-code:` paths or globs.
pub(crate) fn phase_of(block: &str) -> (String, Vec<String>) {
    let phase = PHASE
        .captures(block)
        .ok()
        .flatten()
        .and_then(|c| c.get(1).map(|m| m.as_str().to_owned()))
        .unwrap_or_default();
    let extra = OLD_CODE
        .captures_iter(block)
        .map_while(Result::ok)
        .filter_map(|c| c.get(1).map(|m| m.as_str().to_owned()))
        .flat_map(|line| {
            split(&line)
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .collect();
    (phase, extra)
}

// The project's listed program that names a stage's modules, a path a line; a project with none has no such stage.
const STAGES: &str = "stage-sources";

// The stage's old modules, relative to `root`, sorted.
fn sources(root: &Path, phase: &str, extra: &[String]) -> Result<Vec<String>, String> {
    // `stage_sources` leaves out the Rust source of the stage's own function, because that is the very code the task writes and it must
    // stay readable; a Rust module defining a function the stage's counters name is still listed. Its paths are relative to the root, as
    // the globs' are made below, so a file named by both is listed once.
    let asked = karo_os::listed::named(root, (MEASURES, STAGES), &[phase.to_owned()])?;
    let mut files: Vec<String> = match asked {
        Some(said) if said.ok() => said.out.lines().map(str::to_owned).collect(),
        Some(said) => return Err(said.err.trim_end().into()),
        None => Vec::new(),
    };
    for g in extra {
        for p in glob::glob(root, g)? {
            if p.is_file() {
                let rel = p
                    .strip_prefix(root)
                    .unwrap_or(&p)
                    .to_string_lossy()
                    .into_owned();
                files.push(rel);
            }
        }
    }
    files.sort();
    files.dedup();
    Ok(files)
}

// Write the state for a phase task, or clear it for any other. Returns the line `make task-start` prints, '' when none.
//
// # Errors
// The stage's sources could not be read, a glob was refused, or the state could not be written.
pub fn record(root: &Path, feature: &str, task: &str, block: &str) -> Result<String, String> {
    let path = state_path(root)?;
    let (phase, extra) = phase_of(block);
    if phase.is_empty() {
        let _ = std::fs::remove_file(&path);
        return Ok(String::new());
    }
    let files = sources(root, &phase, &extra)?;
    let derivation = derivation_of(root, block);
    let state = json!({"feature": feature, "task": task, "phase": phase, "derivation": derivation, "files": files, "allow": []});
    crate::write_file(
        &path,
        format!("{}\n", dumps(&state, Some(1), true)).as_bytes(),
    )?;
    Ok(format!(
        "phase-sources: {task} rebuilds `{phase}` from its derivation - {} file(s) of its old code are not read until it is ticked (`make phase-read FILE= WHY=` for one, ten minutes)",
        files.len()
    ))
}

// Whether the state's `files` holds `rel`, asked as Python's `in` asks it: of a list's items, a string's substrings, an object's keys.
fn holds(files: Option<&Value>, rel: &str) -> Result<bool, String> {
    match files {
        Some(Value::Array(items)) => Ok(items.iter().any(|v| v.as_str() == Some(rel))),
        Some(Value::String(s)) => Ok(s.contains(rel)),
        Some(Value::Object(o)) => Ok(o.contains_key(rel)),
        None => Err("KeyError: 'files'".to_owned()),
        Some(other) => Err(format!(
            "TypeError: argument of type '{other}' is not iterable"
        )),
    }
}

// `make phase-read`: one held file let through for ten minutes, the reason kept. The exit code, what it printed, and the raise if any.
fn allow(
    root: &Path,
    cwd: &Path,
    file: &str,
    why: &str,
    now: u64,
) -> Result<(i32, String, String), String> {
    let path = state_path(root)?;
    if !path.is_file() {
        return Ok((
            2,
            String::new(),
            "phase-read: no phase task is started - nothing is held\n".to_owned(),
        ));
    }
    if !karo_base::escape::enough(why.trim()) {
        return Ok((2, String::new(), "phase-read: WHY=\"<two words and eight characters or more>\" is required - the reason is what the log keeps\n".to_owned()));
    }
    let mut state: Value =
        serde_json::from_str(&read_strict(&path)?).map_err(|e| format!("JSONDecodeError: {e}"))?;
    let rel = if Path::new(file).is_absolute() {
        let (abs, top) = (resolved(Path::new(file)), resolved(&cwd.join(root)));
        abs.strip_prefix(&top)
            .map_err(|_| {
                format!(
                    "ValueError: {} is not in the subpath of {}",
                    abs.display(),
                    top.display()
                )
            })?
            .to_string_lossy()
            .into_owned()
    } else {
        file.to_owned()
    };
    if !holds(state.get("files"), &rel)? {
        let phase = state.get("phase").ok_or("KeyError: 'phase'")?;
        let phase = karo_text::pyjson::py_str(phase);
        return Ok((
            2,
            String::new(),
            format!("phase-read: {rel} is not one of {phase}'s held files - read it as usual\n"),
        ));
    }
    let until = now + ALLOW_MINUTES * 60;
    let until_text = utc_text(until);
    let Some(Value::Array(allowed)) = state.get_mut("allow") else {
        return Err("KeyError or AttributeError: the state's 'allow'".to_owned());
    };
    allowed.push(json!({"file": rel, "until": until_text, "why": why}));
    crate::write_file(
        &path,
        format!("{}\n", dumps(&state, Some(1), true)).as_bytes(),
    )?;
    Ok((
        0,
        format!(
            "phase-read: {rel} may be read until {} UTC - {why}\n",
            &until_text[11..16]
        ),
        String::new(),
    ))
}

// `path` made absolute, its symlinks followed as far as the path exists and the rest kept as written. `canonicalize` alone would fail on a
// path that does not exist.
fn resolved(path: &Path) -> PathBuf {
    let mut done = PathBuf::from("/");
    let mut real = true;
    for c in path.components() {
        match c {
            std::path::Component::RootDir
            | std::path::Component::Prefix(_)
            | std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                done.pop();
            }
            std::path::Component::Normal(n) => {
                done.push(n);
                if real {
                    match done.canonicalize() {
                        Ok(r) => done = r,
                        Err(_) => real = false,
                    }
                }
            }
        }
    }
    done
}

// `karo-gate phase-read allow <file> <why>` from `cwd`. The run is recorded in its repository, `passed`, or `refused` on any other exit; one
// that raised an error is not recorded.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    let done = if args.len() == 3 && args[0] == "allow" {
        crate::toplevel_or_dot(cwd)
            .and_then(|root| allow(&root, cwd, &args[1], &args[2], now_secs()))
    } else {
        Ok((
            2,
            String::new(),
            // the usage text keeps the name of the script this command replaced; tests hold it word for word
            "usage: phase_sources.py allow <file> <why>\n".to_owned(),
        ))
    };
    match done {
        Ok((code, out, err)) => {
            karo_base::usage::record(cwd, USAGE_LOG_TOOL, "check", karo_base::usage::exited(code));
            reply(out, err, code)
        }
        Err(why) => raised("phase-read", String::new(), "", &why),
    }
}

#[cfg(test)]
mod tests;
