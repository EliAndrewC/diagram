// The map project's commands: the program `karo-maps-commands`, whose verbs `.settings/project/commands.toml` lists. The gate starts it for
// its own verb of the same name, in the caller's folder and with the caller's input and output, and takes its exit as the answer.
//
// Each verb is the first word, as it was in the gate: the page sessions' runner starts this program again by it (`page-session`).

use karo_gate_core::Reply;
use karo_gate_tree::top;
use l7r_gate_claims::claims;

// The program's name, its `[[bin]]`.
pub const NAME: &str = "karo-maps-commands";

// The verbs, by their names in the list.
pub const VERBS: [&str; 9] = [
    "record",
    "registry",
    "impl-check",
    "tunables",
    "research-backlog",
    "page-session",
    "brief-load",
    "research-claims",
    "pool",
];

// The command line `<verb> <word>...`; its usage for any other, by which the build that is kept is known to start.
#[must_use]
pub fn dispatch(args: &[String]) -> Option<Reply> {
    let (verb, rest) = match args {
        [verb, rest @ ..] => (verb.as_str(), rest),
        [] => ("", args),
    };
    Some(match verb {
        "record" => l7r_gate_record::record::cli(rest),
        "registry" => l7r_gate_registry::cli::cli(rest),
        "impl-check" => claims::impl_check::cli(rest, &top()),
        "tunables" => claims::tunables_cli(rest),
        "research-backlog" => claims::backlog::backlog_cli(rest),
        "page-session" | "brief-load" | "research-claims" => l7r_gate_pages::cli(verb, rest),
        "pool" => pool(rest),
        _ => reply(
            String::new(),
            format!("usage: {NAME} {}\n", VERBS.join("|")),
            2,
        ),
    })
}

// The pool walk and its index, its triple made a reply.
fn pool(args: &[String]) -> Reply {
    let (stdout, stderr, code) = l7r_gate_pool::cli(args, &top());
    reply(stdout, stderr, code)
}

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
