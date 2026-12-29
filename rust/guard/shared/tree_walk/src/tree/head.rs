// A segment's command head, and `realpath`.

use std::path::{Component, Path, PathBuf};

// The wrappers a segment's command can stand behind, which a reader of its head reads past: the walk's own list.
pub const HEAD_WRAPPERS: &[&str] = karo_text::spelled::WRAPPERS;

// A segment from its command on: its leading `VAR=value` words dropped, among the wrappers too, which are kept. It is not cut to a
// length, as the segment a message shows is: guards read a `git -C <long path> worktree remove`, a `make` behind long variables and
// a `git mv`'s destination from it, and a cut would hide them. A message cuts its own copy.
#[must_use]
pub fn command_head(segment: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    let mut rest = segment.trim_start();
    let mut duration = false;
    while let Some(w) = rest.split_whitespace().next() {
        if duration || HEAD_WRAPPERS.contains(&karo_text::spelled::name_of(w)) {
            kept.push(w);
        } else if !w.contains('=') {
            break;
        }
        duration = karo_text::spelled::name_of(w) == "timeout";
        rest = rest[w.len()..].trim_start();
    }
    kept.push(rest);
    kept.join(" ").trim().to_owned()
}

// The working tree a path belongs to: its nearest enclosing `.git`, so a clone nested under the main checkout is its own.
// PROCESS: `LIVE_RUN_NOT_ABANDONED.runs_by_tree`
#[must_use]
pub fn owner(path: &Path) -> Option<PathBuf> {
    let real = realpath(path);
    real.ancestors()
        .find(|d| d.join(".git").exists())
        .map(Path::to_path_buf)
}

// A path that need not exist, with the symlinks of the part that does exist resolved (Python's `os.path.realpath`).
#[must_use]
pub fn realpath(p: &Path) -> PathBuf {
    let mut clean = PathBuf::new();
    for c in p.components() {
        match c {
            Component::ParentDir => {
                clean.pop();
            }
            Component::CurDir => {}
            other => clean.push(other.as_os_str()),
        }
    }
    let mut rest = Vec::new();
    let mut at = clean.as_path();
    loop {
        if let Ok(real) = std::fs::canonicalize(at) {
            return rest
                .iter()
                .rev()
                .fold(real, |acc: PathBuf, n: &&std::ffi::OsStr| acc.join(n));
        }
        let (Some(up), Some(name)) = (at.parent(), at.file_name()) else {
            return clean.clone();
        };
        rest.push(name);
        at = up;
    }
}
