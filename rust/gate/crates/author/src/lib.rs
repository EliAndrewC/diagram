// The authoring tools: `karo-gate claim` (`make claim`, [`claim`]) and `karo-gate patch` (the anchored-edit
// sweep, [`patch`]).

pub mod claim;
pub mod patch;

use karo_gate_core::Reply;

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// An unexpected failure: what was printed before it, then its message after a `Traceback` line, exit 1.
fn raised(tool: &str, stdout: String, stderr: &str, why: &str) -> Reply {
    reply(
        stdout,
        format!("{stderr}Traceback (most recent call last):\n  karo-gate {tool}\n{why}\n"),
        1,
    )
}

// A file as text: strictly UTF-8, every newline form read as `\n`; the error names what failed.
fn read_strict(path: &std::path::Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let text = String::from_utf8(bytes)
        .map_err(|e| format!("UnicodeDecodeError: {}: {e}", path.display()))?;
    Ok(karo_gate_core::record::repo::universal(&text))
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
