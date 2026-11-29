//! A segment's command head and `realpath` (split out of `tree.rs` at the 1,000-line bar, 2026-11-29).

use std::path::{Component, Path, PathBuf};

/// The wrappers a segment's command can stand behind, which a reader of its head reads past: the walk's own and `timeout`, with its
/// duration (451 T79).
pub const HEAD_WRAPPERS: [&str; 11] = crate::spelled::WRAPPERS;

/// A segment from its command on, whole: its leading `VAR=value` words dropped, among the wrappers too, which are kept (451 T90:
/// T79's `L7R_FEATURE_DIRECTORY=... L7R_PAGE_SESSION=... make rust-test` lost its `make` to the segment's cut and was refused as a
/// shell write of `.` under a running gate, measured 2026-11-21). NOT CUT (462 T371): at 120 characters, as it was, the builder-pool
/// guard read no `worktree remove` behind a `git -C <path>` of 105 characters and the parked guard no `git mv` destination past the
/// cut - found when `TempDir`'s fixture paths grew by its `l7r-tmp/` subdirectory; a message cuts its own copy.
#[must_use]
pub fn command_head(segment: &str) -> String {
    let mut kept: Vec<&str> = Vec::new();
    let mut rest = segment.trim_start();
    let mut duration = false;
    while let Some(w) = rest.split_whitespace().next() {
        if duration || HEAD_WRAPPERS.contains(&crate::spelled::name_of(w)) {
            kept.push(w);
        } else if !w.contains('=') {
            break;
        }
        duration = crate::spelled::name_of(w) == "timeout";
        rest = rest[w.len()..].trim_start();
    }
    kept.push(rest);
    kept.join(" ").trim().to_owned()
}

/// `os.path.realpath`: a path that need not exist, its existing part's symlinks resolved.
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
