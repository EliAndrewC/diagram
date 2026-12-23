// A `make` RUN IN A TREE FOR THE LANE (494 T35, moved down from `lane_batch/src/run.rs` and `lane_batch/src/run/eject.rs`): the environment stripped from
// it, its outcome, and the round arbiter's ask, which the lane's hold and the correctness tier's both make.

use std::path::Path;
use std::process::{Command, Stdio};

use l7r_gate_land_base::branches;

use crate::tripwire;

// What `make` in the lane's tree never inherits from the runner's caller (the module's doc).
pub const STRIPPED: [&str; 14] = [
    "MSG",
    "GUARD",
    "T",
    "F",
    "L7R_GATE_TREE",
    "MAKEFLAGS",
    "MAKEOVERRIDES",
    "MFLAGS",
    "MAKELEVEL",
    "L7R_FEATURE_DIRECTORY",
    crate::locks::LOCK_FD,
    // an attempt's own and a fix-up's (468 T19, `fixup/across.rs`): told by the runner alone, never inherited
    ATTEMPT,
    ACROSS,
    // the critical slot's mark (477 T676): set on the correctness tier's `make`s (`snapshot::command`) and the lane gate's (`in_tree`,
    // 477 T700) alone, never inherited by a builder or a tool build
    l7r_gate_rustc_base::BUILD_CRITICAL,
];

// `c` with none of its caller's builder settings (502 T28): a runner started from a builder's shell serves the recorded counts and the
// pool's default tokens. Asked at the runner's start and its own replacement, so nothing it runs inherits them.
pub fn no_builder_settings(c: &mut Command) {
    for k in l7r_gate_rustc_base::BUILDER_COUNTS {
        c.env_remove(k);
    }
    c.env_remove(l7r_gate_rustc_base::BUILD_TOKENS);
}

// The attempts' directory, in the lane's directory.
pub const ATTEMPTS: &str = "attempts";

// A command in the lane's tree, its environment as the module's doc says.
#[must_use]
pub fn in_tree(tree: &Path, args: &[&str], env: &[(&str, &str)]) -> Command {
    program_in(tree, Path::new("make"), args, env)
}

// [`in_tree`] of another program than `make` (501 T15: the tree's gate launcher).
#[must_use]
pub fn program_in(tree: &Path, program: &Path, args: &[&str], env: &[(&str, &str)]) -> Command {
    let mut c = Command::new(program);
    c.args(args).current_dir(tree).stdin(Stdio::null());
    for k in STRIPPED {
        c.env_remove(k);
    }
    // the gate's lint of the batch's own crates (the module's doc, 468 T212)
    c.env("LINT_OWN", branches::MAIN);
    // the lane gate's builds, on the critical path, take the critical slot and the token pool's reserved tokens (477 T700, which
    // took 477 T685 in: `l7r_gate_rustc`'s `slot/pool.rs`)
    c.env(l7r_gate_rustc_base::BUILD_CRITICAL, "1");
    c.envs(env.iter().copied());
    c
}

// A command's exit, stdout and stderr; one that could not start is exit -1, its error the stderr.
#[must_use]
pub fn outcome(o: std::io::Result<std::process::Output>) -> (i32, String, String) {
    match o {
        Ok(o) => (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).into_owned(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        ),
        Err(e) => (-1, String::new(), e.to_string()),
    }
}

// `make arbiter-ask SUBJECT= WHY= FILES=` run in `tree` under the spec directory `spec`, its output kept beside `attempt`
// (`.arbiter.log`): what an owed line says of it - the bundle to dispatch the round arbiter on, or the ask to make by hand. The
// lane's hold ([`trip`]) and the correctness tier's (`snapshot::red`, 461 T180) both ask it so.
pub fn ask_in(
    tree: &Path,
    spec: &str,
    subject: &str,
    why: &str,
    files: &str,
    attempt: &str,
) -> String {
    let spec_dir = l7r_gate_core::spec_dir::rel(tree, spec);
    let env = [
        ("SPECIFY_FEATURE", spec),
        ("SPECIFY_FEATURE_DIRECTORY", spec_dir.as_str()),
    ];
    let words = [
        "--no-print-directory".to_owned(),
        "arbiter-ask".to_owned(),
        format!("SUBJECT={subject}"),
        format!("WHY={why}"),
        format!("FILES={files}"),
    ];
    let words: Vec<&str> = words.iter().map(String::as_str).collect();
    let (code, out, err) = outcome(in_tree(tree, &words, &env).output());
    let kept = format!("{attempt}.arbiter.log");
    let _ = std::fs::write(&kept, format!("{out}{err}"));
    match (code, tripwire::manifest(&out)) {
        (0, Some(m)) => format!("dispatch round-arbiter on {m}"),
        (0, None) => format!("dispatch round-arbiter on the bundle its output names ({kept})"),
        _ => format!(
            "make arbiter-ask SUBJECT={subject} FILES=\"{files}\" failed (exit {code}: {}), its output {kept}: ask it by hand, then dispatch round-arbiter on its bundle",
            err.lines().next().unwrap_or_default().trim()
        ),
    }
}

// The variable every attempt's `make land` is told its own attempt in: `<batch>-<n>`.
pub const ATTEMPT: &str = "L7R_LANE_ATTEMPT";
// The variable a fix-up's attempt is told what it keeps in: `<the fix-up's sha> <batch>-<red attempt> <check,check>`.
pub const ACROSS: &str = "L7R_KEPT_ACROSS";

#[cfg(test)]
mod tests;
