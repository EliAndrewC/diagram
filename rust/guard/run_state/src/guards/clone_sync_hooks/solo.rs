// The Claude Code session a process runs under, read from `/proc` (ported from `solo.py`, feature 449 T051): the nearest `claude`
// above it. The Stop's reading of launched tasks asks it (`pool_idle_hooks/launched.rs`, 477 T300). The question this module was
// made for - is this the only session, so that the prompt need not sync (feature 444 T36) - went with the prompt's sync (494 T93).

use std::collections::HashMap;
use std::path::Path;

const NAME: &str = "claude";

pub type Procs = HashMap<u32, (u32, String)>;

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

// `start` and its ancestors only: the few reads that name the session.
#[must_use]
pub fn chain(start: u32, proc: &Path) -> Procs {
    let (mut out, mut pid) = (Procs::new(), start);
    while pid > 1 && !out.contains_key(&pid) {
        let Some(found) = stat(&proc.join(pid.to_string())) else {
            break;
        };
        let next = found.0;
        out.insert(pid, found);
        pid = next;
    }
    out
}

fn ancestors(procs: &Procs, mut pid: u32) -> Vec<u32> {
    let mut out = Vec::new();
    while let Some((parent, _)) = procs
        .get(&pid)
        .filter(|(p, _)| *p != 0 && *p != pid && out.len() < 256)
    {
        pid = *parent;
        out.push(pid);
    }
    out
}

// The `claude` process `start` runs under: itself, or its nearest such ancestor.
#[must_use]
pub fn session(procs: &Procs, start: u32) -> Option<u32> {
    std::iter::once(start)
        .chain(ancestors(procs, start))
        .find(|p| procs.get(p).is_some_and(|(_, n)| n == NAME))
}

#[cfg(test)]
mod tests;
