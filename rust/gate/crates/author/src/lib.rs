// The authoring tools: `l7r-gate claim` (`make claim`, [`claim`]), `l7r-gate trial-start` and `trial-review` (`make trial` and
// `make trial-review`, [`trial`]), and `l7r-gate patch` (the anchored-edit sweep, [`patch`]).

pub mod claim;
pub mod patch;
pub mod trial;

use l7r_gate_core::Reply;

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
        format!("{stderr}Traceback (most recent call last):\n  l7r-gate {tool}\n{why}\n"),
        1,
    )
}

// A file as text: strictly UTF-8, every newline form read as `\n`; the error names what failed.
fn read_strict(path: &std::path::Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let text = String::from_utf8(bytes)
        .map_err(|e| format!("UnicodeDecodeError: {}: {e}", path.display()))?;
    Ok(l7r_gate_core::record::repo::universal(&text))
}

#[cfg(test)]
mod tests;
