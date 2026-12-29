// `karo-gate checks-close`: what `make check-closed` runs.

use karo_check_rounds::checks::handle;

use crate::Reply;

// PROCESS: CHECKS_DECIDE_THEN_FREEZE.silent_check_closed
// `make check-closed SUBJECT= REASON= [AGENT=]`.
#[must_use]
pub fn close_cli(args: &[String]) -> Reply {
    close_in(&std::env::current_dir().unwrap_or_default(), args)
}

// [`close_cli`] on the tree at `root`, whose check state it reads and writes, so that a test gives it a scratch tree and never the
// one the tests run in.
fn close_in(root: &std::path::Path, args: &[String]) -> Reply {
    if !matches!(args.len(), 2 | 3) {
        return Reply {
            stdout: String::new(),
            stderr: "usage: karo-gate checks-close <subject> <reason> [agent]\n".to_owned(),
            code: 2,
        };
    }
    let (code, stdout, stderr) = handle::close(
        root,
        &args[0],
        &args[1],
        karo_os::iso::now(),
        args.get(2).map_or("", String::as_str),
    );
    Reply {
        stdout,
        stderr,
        code,
    }
}

#[cfg(test)]
mod tests;
