// WHAT EVERY PROGRAM OF THE GATE SHARES: each area's verbs are a program of their own (`rust/gate/programs/<area>`, `karo-gate-<area>`),
// built from that area's crates and what this one links, so that an edit of an area's crate that this one does not link rebuilds that
// area's program and `karo-gate`, and no other. `scripts/gates/karo-gate.sh` hands a verb to its program (`gate_program`); `karo-gate`
// itself, over every crate, answers every verb, the lane's among them. What they all do alike is here: the command line as the process
// gives it, make's task arguments read through the task map ([`moved_args`]), the state rule's close check, and a lane step asked
// through the launcher ([`lane_ask`]), by which the task and land programs reach the lane without its crates.

use std::ffi::OsString;
use std::path::Path;

use karo_gate_core::{logs, via_make, Reply};

pub mod lane_ask;
pub mod moved_args;
mod walked;

// A program's verbs: the reply where the verb is its own, `None` where it is not.
pub type Dispatch<'a> = dyn Fn(&[String]) -> Option<Reply> + 'a;

// What feature `d` owes its close check (`close_check::owed`), the project of its tree asked what the feature owes it (`close-owed` of its
// tasks' list).
//
// # Errors
//
// `close_check::owed`'s: a feature's records that cannot be read.
pub fn close_owed(d: &Path) -> Result<Vec<String>, String> {
    karo_gate_cohort::close_check::owed(d, karo_gate_task_base::project::close_owed)
}

// The program `name` run: its command line read as bytes, its reply printed and its exit code taken (`own_tool::run` repeating the
// launcher's kept-build line under a refusal).
pub fn main(name: &str, dispatch: &Dispatch<'_>) -> ! {
    karo_gate_core::program::started();
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let reply =
        karo_gate_core::own_tool::run(|| walked::by_name(&args, || cli_os(name, &args, dispatch)));
    print!("{}", reply.stdout);
    eprint!("{}", reply.stderr);
    std::process::exit(reply.code);
}

// The command line as the process was given it: `log guard` takes its arguments as bytes, because a gate's detail is `head -c 400` of its
// output, which can cut a character in two. Every other subcommand takes UTF-8, and an argument that is not is refused with exit 101,
// the code of a Rust panic. An operation started outside this project's make is refused here, before its verb runs (`via_make`).
#[must_use]
pub fn cli_os(name: &str, args: &[OsString], dispatch: &Dispatch<'_>) -> Reply {
    if let [verb, sub, rest @ ..] = args {
        if verb == "log" && sub == "guard" {
            return logs::guard::cli(rest, &mut std::io::stdin(), &karo_os::log::dir());
        }
    }
    match args
        .iter()
        .map(|a| a.clone().into_string())
        .collect::<Result<Vec<_>, _>>()
    {
        Ok(text) => via_make::refused_here(&text, karo_gate_tree::top)
            .unwrap_or_else(|| cli(name, &text, dispatch)),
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
    cli_at(name, args, &karo_gate_tree::top(), dispatch)
}

// [`cli`] with the task map read under `root`: a task named by its reference before a move (`make task-move`) run as the task it moved
// to, the reply saying so.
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

// `args` answered by the program's own verbs, the state rule's close check handed in first (a feature whose only open box is the GM
// review reads closed only where it passes); a verb that is not the program's refused by name, so that a recipe naming a tool that
// does not exist fails rather than passes.
fn answer(name: &str, args: &[String], dispatch: &Dispatch<'_>) -> Reply {
    karo_records::features::ask_close_check(close_owed);
    dispatch(args).unwrap_or_else(|| Reply {
        stdout: String::new(),
        stderr: format!(
            "{name}: no subcommand {}\n",
            args.first().map_or("(none given)", String::as_str)
        ),
        code: 2,
    })
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
