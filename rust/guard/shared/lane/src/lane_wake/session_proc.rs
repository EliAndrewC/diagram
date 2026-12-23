// THE CLAUDE CODE SESSION A PROCESS RUNS UNDER, read from `/proc`: the nearest `claude` above it, and whether another session
// started that one. (`pool_idle_hooks/solo.rs` until 502 T36, itself `solo.py` ported by 449 T051.)
//
// WHY THE PROCESS AND NOT THE HOOK'S OWN ENVIRONMENT (502 T36): Claude Code sets `CLAUDE_CODE_CHILD_SESSION=1` in every hook and
// shell a session starts, the coordinator's too, so the variable read there names every session a child; the `claude` process's own
// environment holds it only where another session's shell started it (observed 2026-12-22, method: `/proc/<pid>/environ` of the
// coordinator's process, which had none, and of two builders' and a page session's, which each had it).
//
// A BACKGROUND SESSION'S PROCESS IS NAMED FOR ITS VERSION (`2.1.354`, 451 T85), so a session is told by its arguments as well as its
// name; read by the name alone, the coordinator's own hook found no session above it.
// GUARD_EDIT_OK: 502 T36 - fixing guards that read the coordinator as a builder: the session's own process asked

use std::path::Path;

// PROCESS: NONE - The most processes read above one: a bound on a loop, no real chain near it.
const DEEPEST: usize = 256;

// (parent pid, command name) from `/proc/<pid>/stat`: the name is between the first ( and the LAST ), since a name may hold either.
fn stat(dir: &Path) -> Option<(u32, String)> {
    let text = String::from_utf8_lossy(&std::fs::read(dir.join("stat")).ok()?).into_owned();
    let (open, close) = (text.find('(')?, text.rfind(')')?);
    let parent = text[close + 1..]
        .split_whitespace()
        .nth(1)
        .and_then(|f| f.parse().ok())
        .unwrap_or(0);
    Some((parent, text[open + 1..close].to_owned()))
}

// Whether a process's arguments `cmdline`, a NUL after each, run `claude`: by that name, or as one of its installed versions
// (`.../claude/versions/2.1.354`). A zombie has none.
#[must_use]
pub fn runs_claude(cmdline: &[u8]) -> bool {
    let first = cmdline.split(|b| *b == 0).next().unwrap_or_default();
    let program = String::from_utf8_lossy(first);
    program.rsplit('/').next() == Some("claude") || program.contains("/claude/versions/")
}

// The `claude` process `start` runs under, read from `proc` (a `/proc`): itself, or its nearest such ancestor.
#[must_use]
pub fn session(proc: &Path, start: u32) -> Option<u32> {
    let mut pid = start;
    for _ in 0..DEEPEST {
        let dir = proc.join(pid.to_string());
        let (parent, name) = stat(&dir)?;
        if name == "claude" || runs_claude(&std::fs::read(dir.join("cmdline")).unwrap_or_default())
        {
            return Some(pid);
        }
        if parent <= 1 {
            return None;
        }
        pid = parent;
    }
    None
}

// Whether the session `start` runs under was itself started by another: `var` set and not blank in its `claude` process's own
// environment. No session above it, or an environment that cannot be read, is no child.
#[must_use]
pub fn child(proc: &Path, start: u32, var: &str) -> bool {
    let Some(pid) = session(proc, start) else {
        return false;
    };
    let env = std::fs::read(proc.join(pid.to_string()).join("environ")).unwrap_or_default();
    let want = format!("{var}=");
    env.split(|b| *b == 0)
        .filter_map(|kv| kv.strip_prefix(want.as_bytes()))
        .any(|v| !v.trim_ascii().is_empty())
}

#[cfg(test)]
mod tests;
