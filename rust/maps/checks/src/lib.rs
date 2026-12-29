// The checks of the maps' and the research record's text, and the project's switches: the map project's program `karo-maps-checks`, which
// answers the names that `.settings/project/checks.toml` lists and the command `switches` of `commands.toml` beside it.
// It is asked as `karo-gate` is, `check <name>`, so that what the gate's programs ask of a command line (`karo_gate_core::via_make`) is asked of
// it too. The gate records and times each run (`checks.rs` of its `checks` crate).

mod citation_inventory;
mod map_work;
mod modal_split_pointer;
mod partial_citations;
mod question_size;
mod research_boxes;
mod research_pointers;
mod settlement_review_contract;
mod switches;
mod tree_scans;

use karo_gate_core::Reply;
#[cfg(test)]
use karo_gate_tree::checks::scratch;
use karo_gate_tree::checks::{git_text, moves, Outcome};

// The program's name, its `[[bin]]`.
pub const NAME: &str = "karo-maps-checks";

// The command line `check <name> <word>...` or `switches <word>...`; its usage for any other, by which the build that is
// kept is known to start.
#[must_use]
pub fn dispatch(args: &[String]) -> Option<Reply> {
    let (name, rest) = match args {
        [area, rest @ ..] if area == "switches" => {
            let live = &karo_gate_core::via_make::Live;
            return Some(switches::guarded(rest, &karo_gate_tree::top(), live));
        }
        [area, name, rest @ ..] if area == "check" => (name.as_str(), rest),
        _ => ("", args),
    };
    Some(match name {
        "claims-rekey" => l7r_gate_claims::claims::cli(rest),
        // whether each map feature's `Entry:` names research questions that exist
        "entry-headings" => l7r_gate_registry::headings::cli(rest, &here()).0,
        "partial-citations" => partial_citations::cli(rest),
        "question-size" => whole(question_size::cli(rest, &here())),
        "research-pointers" => whole(research_pointers::cli(rest)),
        // what the gate's filing of specs asks of a copy
        "spec-rows" => whole(research_pointers::spec_rows(rest)),
        "tree-scans" => whole(tree_scans::cli(rest)),
        _ => reply(2, format!("usage: {NAME} check claims-rekey | entry-headings | partial-citations | question-size | research-pointers | spec-rows | tree-scans [args], or {NAME} switches <word>...\n")),
    })
}

// The tree judged where the words name none: the gate starts this program at its top.
fn here() -> std::path::PathBuf {
    std::env::current_dir().unwrap_or_default()
}

// A check's outcome as the program's reply.
fn whole(said: Outcome) -> Reply {
    Reply {
        stdout: said.stdout,
        stderr: said.stderr,
        code: said.code,
    }
}

// An answer that prints nothing but what is wrong, `stderr`.
fn reply(code: i32, stderr: String) -> Reply {
    Reply {
        stdout: String::new(),
        stderr,
        code,
    }
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
