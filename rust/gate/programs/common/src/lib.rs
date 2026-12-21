// WHAT EVERY PROGRAM OF THE GATE SHARES (499 T38, step 2 of the split 499 T31 measured; the GM 2026-12-20 approving 499#0): each
// area's verbs are a program of their own (`rust/gate/programs/<area>`, `l7r-gate-<area>`), built from that area's crates alone, so an
// edit of one area's crate rebuilds that area's program and no other. `scripts/gates/l7r-gate.sh` hands a verb to its program
// (`gate_program`); `l7r-gate` itself, over every crate, answers every verb, the lane's among them. What they all do alike is here:
// the command line as the process gives it, make's task arguments read through the task map ([`moved_args`]), the state rule's close
// check, and a lane step asked of `l7r-gate` ([`lane_ask`]), by which the task and land programs reach the lane without its crates.

use std::ffi::OsString;
use std::path::Path;

use l7r_gate_core::{logs, Reply};

pub mod lane_ask;
pub mod moved_args;

// A program's verbs: the reply where the verb is its own, `None` where it is not.
pub type Dispatch<'a> = dyn Fn(&[String]) -> Option<Reply> + 'a;

// What feature `d` owes its close check, the claims crate's implementation check handed in (477 T07; `close_check::owed`).
//
// # Errors
//
// `close_check::owed`'s: a feature's records that cannot be read.
pub fn close_owed(d: &Path) -> Result<Vec<String>, String> {
    l7r_gate_cohort::close_check::owed(d, l7r_gate_claims::claims::impl_check::missing_each)
}

// The program `name` run: its command line read as bytes, its reply printed and its exit code taken (`own_tool::run` repeating the
// launcher's kept-build line under a refusal).
pub fn main(name: &str, dispatch: &Dispatch<'_>) -> ! {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let reply = l7r_gate_core::own_tool::run(|| cli_os(name, &args, dispatch));
    print!("{}", reply.stdout);
    eprint!("{}", reply.stderr);
    std::process::exit(reply.code);
}

// The command line as the process was given it (feature 449 T143): `log guard` reads its arguments' bytes, as `guard_log`'s Python read
// its `sys.argv` (a gate's detail is `head -c 400` of its output, which can cut a character), and every other subcommand takes UTF-8 as
// before - an argument that is not is refused with the exit (101) the old `std::env::args` panic gave.
#[must_use]
pub fn cli_os(name: &str, args: &[OsString], dispatch: &Dispatch<'_>) -> Reply {
    if let [verb, sub, rest @ ..] = args {
        if verb == "log" && sub == "guard" {
            return logs::guard::cli(rest, &mut std::io::stdin(), &l7r_base::log::dir());
        }
    }
    match args
        .iter()
        .map(|a| a.clone().into_string())
        .collect::<Result<Vec<_>, _>>()
    {
        Ok(text) => cli(name, &text, dispatch),
        Err(bad) => Reply {
            stdout: String::new(),
            stderr: format!(
                "{name}: an argument is not UTF-8: {}\n",
                bad.to_string_lossy()
            ),
            code: 101,
        },
    }
}

// The command line `args`, read under the repository here.
#[must_use]
pub fn cli(name: &str, args: &[String], dispatch: &Dispatch<'_>) -> Reply {
    cli_at(name, args, &l7r_gate_tree::top(), dispatch)
}

// [`cli`] with the task map read under `root` (489 T06): a task named by its reference before a move (`make task-move`) run as
// the task it moved to, the reply saying so.
fn cli_at(name: &str, args: &[String], root: &Path, dispatch: &Dispatch<'_>) -> Reply {
    match moved_args::resolved(args, root) {
        Some((now, said)) => {
            let mut reply = answer(name, &now, dispatch);
            reply.stderr.insert_str(0, &said);
            reply
        }
        None => answer(name, args, dispatch),
    }
}

// `args` answered by the program's own verbs, the state rule's close check handed in first (477 T07: a feature whose only open box
// is the GM review reads closed only where it passes); a verb that is not the program's refused by name, so a recipe that names a
// tool not ported fails rather than passes.
fn answer(name: &str, args: &[String], dispatch: &Dispatch<'_>) -> Reply {
    l7r_records::features::ask_close_check(close_owed);
    dispatch(args).unwrap_or_else(|| Reply {
        stdout: String::new(),
        stderr: format!(
            "{name}: no subcommand {}\n",
            args.first().map_or("(none given)", String::as_str)
        ),
        code: 2,
    })
}

#[cfg(test)]
mod tests;
