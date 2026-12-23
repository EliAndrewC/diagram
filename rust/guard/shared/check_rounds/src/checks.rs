// The state of the record checks in flight and the round arbiter's owed triggers (feature 449 T86, from `scripts/hooks/lib/hm_checks.py`, `hm_arbiter.py`, `hm_planhold.py`, `hm_fixloop.py` and
// `hm_budget_rounds.py`): the one implementation that writes `<git common dir>/checks-open.json`, what stands beside it (`store`) and `arbiter-owed.json`. The guards (`check_bundle_hooks`, `checks_hooks`, `record_edit_hooks`,
// `event_log_hooks`, `pair_hooks`, `review_round_hooks`, `workflow_hooks`) call it directly, `l7r-gate arbiter` and `l7r-gate checks` from the shell, and the Python callers through `scripts/checks_door.py`.

pub mod arbiter;
pub mod budget;
pub mod fixloop;
pub mod handle;
pub mod pages;
pub mod passes;
pub mod planhold;
pub mod reply;
pub mod rounds;
pub mod scan;
pub mod store;

use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Map, Value};

use l7r_base::pyjson;
use l7r_base::tool::{ask, flock};

// The state file's name beside the clone's git directory.
pub const STATE: &str = "checks-open.json";
// The owed triggers' file.
pub const OWED: &str = "arbiter-owed.json";
// Every trigger ruled, with the feature its ruling was filed in, whatever tree recorded it (477 T321): appended under the owed lock
// as its owed row is popped, so a tree that lacks the ruling (a plan review's stays in the tree that asked, 468 T59) never writes
// the trigger owed again.
pub const RULED: &str = "arbiter-ruled.jsonl";

// Two temporaries one process writes never share a name.
static SERIAL: AtomicU64 = AtomicU64::new(0);

// `path` with its symlinks resolved where it exists, else made absolute (`pathlib.Path.resolve`, which is not strict).
#[must_use]
pub fn resolved(path: &Path) -> PathBuf {
    std::fs::canonicalize(path)
        .unwrap_or_else(|_| std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf()))
}

// `<git common dir>/checks-open.json` of the clone holding `cwd`, found without running git (a hook on every call): the layout
// resolver's common directory (463 T009) of the nearest tree above it, past a `.git` file that names no `gitdir:` (the resolver's
// None there; this walk goes on to the tree above, as it always has).
#[must_use]
pub fn state_path(cwd: &str) -> Option<PathBuf> {
    let start = if cwd.is_empty() { "." } else { cwd };
    let mut at = resolved(Path::new(start));
    loop {
        let tree = at.ancestors().find(|d| d.join(".git").exists())?;
        if let Some(common) = l7r_base::layout::common_dir(tree) {
            return Some(common.join(STATE));
        }
        at = tree.parent()?.to_path_buf();
    }
}

// `hm_arbiter.common_dir`: the clone's common git directory, read off `root/.git` alone (463 T009: a `.git` file through the
// layout resolver; a directory, or a missing `.git`, is itself the answer, and so is a `.git` file naming nothing).
#[must_use]
pub fn common_dir(root: &Path) -> PathBuf {
    let g = root.join(".git");
    if g.is_file() {
        return l7r_base::layout::common_dir(root).unwrap_or(g);
    }
    g
}

// The clone's root: the nearest ancestor of `cwd` (or the working directory) that holds a `.git` (`hm_checks._root`).
#[must_use]
pub fn clone_root(cwd: &str) -> Option<PathBuf> {
    let start = if cwd.is_empty() { "." } else { cwd };
    let p = resolved(Path::new(start));
    p.ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}

// A JSON file, `{}` where it is missing or unreadable (`hm_checks.load`, `hm_arbiter._load`).
#[must_use]
pub fn load(path: &Path) -> Value {
    #[cfg(test)]
    if path.ends_with(STATE) {
        PARSES.with(|n| n.set(n.get() + 1));
    }
    parsed(&std::fs::read_to_string(path).unwrap_or_default())
}

// `text` parsed whole, `{}` where it is not JSON (an unreadable file reads as "", so as `{}`).
pub(crate) fn parsed(text: &str) -> Value {
    serde_json::from_str::<Value>(text).unwrap_or_else(|_| empty())
}

#[cfg(test)]
thread_local! {
    // The whole parses of a state file, and of no other, on this thread, which a test counts (451 T490).
    pub(crate) static PARSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// An empty object.
pub(crate) fn empty() -> Value {
    Value::Object(Map::new())
}

// The file a state's lock is taken on: `<stem>.lock` (`Path.with_suffix(".lock")`).
fn stem_lock(path: &Path) -> PathBuf {
    path.with_extension("lock")
}

// A held exclusive lock; released when dropped (the file closed).
#[derive(Debug)]
pub struct Held(#[expect(dead_code, reason = "held so its descriptor keeps the lock")] File);

impl Held {
    fn on(lock_file: &Path) -> Option<Self> {
        if let Some(parent) = lock_file.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let file = File::create(lock_file).ok()?;
        flock(&file, "-x").then_some(Self(file))
    }
}

// `hm_checks.locked`: the state file's read-modify-write held by one process at a time.
#[must_use]
pub fn locked(path: &Path) -> Option<Held> {
    Held::on(&stem_lock(path))
}

// The lock beside the owed file, `arbiter-owed.json.lock` (`hm_arbiter.trip`'s).
#[must_use]
pub fn owed_locked(owed: &Path) -> Option<Held> {
    Held::on(&owed.with_file_name(format!("{OWED}.lock")))
}

fn unique_tmp(path: &Path) -> PathBuf {
    path.with_extension(format!(
        "{}.{}.tmp",
        std::process::id(),
        SERIAL.fetch_add(1, Ordering::Relaxed)
    ))
}

// `state` written as `json.dumps(state, indent=1, sort_keys=True)` writes it, by atomic rename: the shape of `checks-open.json` and `arbiter-owed.json`.
//
// # Errors
//
// The directory or the file cannot be written.
pub fn save(path: &Path, state: &Value) -> std::io::Result<()> {
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new("/")))?;
    let tmp = unique_tmp(path);
    std::fs::write(&tmp, pyjson::dumps(&pyjson::sorted(state), Some(1), true))?;
    std::fs::rename(&tmp, path)
}

// The owed triggers' file changed under its lock: `change` gets its contents and answers whether to write them back.
//
// # Errors
//
// The lock cannot be taken, or the file cannot be written.
pub fn with_owed(common: &Path, change: &mut dyn FnMut(&mut Value) -> bool) -> Result<(), String> {
    let path = common.join(OWED);
    let held = owed_locked(&path).ok_or_else(|| format!("{OWED}: the lock could not be taken"))?;
    let mut state = load(&path);
    if change(&mut state) {
        save(&path, &state).map_err(|e| format!("{OWED}: {e}"))?;
    }
    drop(held);
    Ok(())
}

// The object field `key` of `value`, as text, or "".
#[must_use]
pub fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

// `state.setdefault(key, {})`, the state coerced to an object if it was none.
pub(crate) fn map_mut<'a>(state: &'a mut Value, key: &str) -> &'a mut Map<String, Value> {
    if !state.is_object() {
        *state = empty();
    }
    let slot = state
        .as_object_mut()
        .unwrap_or_else(|| unreachable!("state is an object"))
        .entry(key.to_owned())
        .or_insert_with(empty);
    if !slot.is_object() {
        *slot = empty();
    }
    slot.as_object_mut()
        .unwrap_or_else(|| unreachable!("slot is an object"))
}

// `state.setdefault(key, [])`.
pub(crate) fn array_mut<'a>(state: &'a mut Map<String, Value>, key: &str) -> &'a mut Vec<Value> {
    let slot = state
        .entry(key.to_owned())
        .or_insert_with(|| Value::Array(Vec::new()));
    if !slot.is_array() {
        *slot = Value::Array(Vec::new());
    }
    slot.as_array_mut()
        .unwrap_or_else(|| unreachable!("slot is an array"))
}

// A git command's trimmed stdout where it succeeded, else "" (`hm_checks`' many `git(...)` asks).
#[must_use]
pub fn git_stdout(root: &Path, args: &[&str]) -> String {
    let at = root.to_string_lossy();
    let mut full = vec!["-C", at.as_ref()];
    full.extend_from_slice(args);
    let said = ask(Path::new("/"), "git", &full, "");
    if said.ok() {
        said.out.trim().to_owned()
    } else {
        String::new()
    }
}

// `path` without its directory and its stem-joined name, as `Path.name`.
pub(crate) fn name_of(path: &Path) -> String {
    path.file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests;
