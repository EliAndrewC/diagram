// The state of the record checks in flight and the round arbiter's triggers: the one implementation that writes `checks-open.json` in the
// git common directory, the files beside it that hold the rest of that state (`store`), `arbiter-owed.json` and `arbiter-ruled.jsonl`. The
// guards call it directly; `l7r-gate arbiter` and `l7r-gate checks` serve it to the shell.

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

use serde_json::{Map, Value};

use l7r_os::tool::{ask, flock};

// The state file's name in the git common directory.
pub const STATE: &str = "checks-open.json";
// The file of the triggers owed a ruling.
pub const OWED: &str = "arbiter-owed.json";
// Every trigger ruled, with the feature its ruling was filed in, whatever tree recorded it. A line is appended under the owed lock as the
// trigger's owed row is popped, so that a tree that lacks the ruling (a plan review's is recorded in the builder's tree that holds its
// task) never writes the trigger owed again.
pub const RULED: &str = "arbiter-ruled.jsonl";

// `path` with its symlinks resolved where it exists, else made absolute.
#[must_use]
pub fn resolved(path: &Path) -> PathBuf {
    std::fs::canonicalize(path)
        .unwrap_or_else(|_| std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf()))
}

// `checks-open.json` in the git common directory of the clone holding `cwd`, found without running git because a hook asks for it on every
// call: the common directory of the nearest tree above `cwd`, the search going on upward past a `.git` file that names no `gitdir:`.
#[must_use]
pub fn state_path(cwd: &str) -> Option<PathBuf> {
    let start = if cwd.is_empty() { "." } else { cwd };
    let mut at = resolved(Path::new(start));
    loop {
        let tree = at.ancestors().find(|d| d.join(".git").exists())?;
        if let Some(common) = l7r_text::layout::common_dir(tree) {
            return Some(common.join(STATE));
        }
        at = tree.parent()?.to_path_buf();
    }
}

// The clone's git common directory, read off `root/.git` alone. A `.git` that is a directory, is missing or is a file naming nothing is
// itself the answer.
#[must_use]
pub fn common_dir(root: &Path) -> PathBuf {
    let g = root.join(".git");
    if g.is_file() {
        return l7r_text::layout::common_dir(root).unwrap_or(g);
    }
    g
}

// The root of the tree holding `cwd` (or the working directory): the nearest ancestor that holds a `.git`.
#[must_use]
pub fn clone_root(cwd: &str) -> Option<PathBuf> {
    let start = if cwd.is_empty() { "." } else { cwd };
    let p = resolved(Path::new(start));
    p.ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}

// A JSON file's value, `{}` where the file is missing, unreadable or not JSON.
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
    // The whole parses of a state file, and of no other, on this thread, which a test counts.
    pub(crate) static PARSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// An empty object.
pub(crate) fn empty() -> Value {
    Value::Object(Map::new())
}

// The file a state's lock is taken on: `<stem>.lock` beside it.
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

// The state file held by one process at a time, from its read to its write.
#[must_use]
pub fn locked(path: &Path) -> Option<Held> {
    Held::on(&stem_lock(path))
}

// The lock beside the owed file, `arbiter-owed.json.lock`.
#[must_use]
pub fn owed_locked(owed: &Path) -> Option<Held> {
    Held::on(&owed.with_file_name(format!("{OWED}.lock")))
}

// `state` written in one step (`l7r_os::file_swap`), so that a reader that takes no lock never sees half a file, and so that the lock it is
// written under is not held while the disk is written. Neither sorted nor indented: the check state is 10 MB, and only programs read it.
// A machine that stops soon after can leave the file empty, so a file that nothing makes again is not written by this ([`with_owed`]).
//
// # Errors
//
// The directory or the file cannot be written.
pub fn save(path: &Path, state: &Value) -> std::io::Result<()> {
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new("/")))?;
    l7r_os::file_swap::put(path, state.to_string().as_bytes())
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
        // by a rename, which waits for the disk: a question asked of the arbiter stands in this file alone, and it is small
        let new = path.with_extension(format!("{}.tmp", std::process::id()));
        std::fs::write(&new, state.to_string())
            .and_then(|()| std::fs::rename(&new, &path))
            .map_err(|e| format!("{OWED}: {e}"))?;
    }
    drop(held);
    Ok(())
}

// The object field `key` of `value`, as text, or "".
#[must_use]
pub fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

// The object at `key`, made where it is missing; `state` or the value at `key` is replaced by an empty object where it is not one.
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

// The array at `key`, made where it is missing or is no array.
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

// A git command's trimmed stdout where it succeeded, else "".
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

// The last component of `path`, or "" where it has none.
pub(crate) fn name_of(path: &Path) -> String {
    path.file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests;
