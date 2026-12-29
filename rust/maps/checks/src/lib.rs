// The checks of the maps' and the research record's text: the map project's program `l7r-maps-checks`, which answers the names that
// `.settings/project/checks.toml` lists. It is asked as `l7r-gate` is, `check <name>`, so that what the gate's programs ask of a command
// line (`l7r_gate_core::via_make`) is asked of it too. The gate records and times each run (`checks.rs` of its `checks` crate).

mod partial_citations;

use l7r_gate_core::Reply;

// The program's name, its `[[bin]]`.
pub const NAME: &str = "l7r-maps-checks";

// The command line `check <name> <word>...`; its usage for any other, by which the build that is kept is known to start.
#[must_use]
pub fn dispatch(args: &[String]) -> Option<Reply> {
    Some(match args {
        [area, name, rest @ ..] if area == "check" && name == "partial-citations" => {
            partial_citations::cli(rest)
        }
        _ => reply(2, format!("usage: {NAME} check partial-citations [ROOT]\n")),
    })
}

// An answer that prints nothing but what is wrong, `stderr`.
fn reply(code: i32, stderr: String) -> Reply {
    Reply {
        stdout: String::new(),
        stderr,
        code,
    }
}

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;

#[cfg(test)]
mod tests;
